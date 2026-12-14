//! Contracts for the compiler flags the workflows hand to their Rust setup and
//! coverage steps.
//!
//! The workflows are parsed as YAML and the flag values are inspected, so a
//! reformat of a workflow changes nothing. CI and coverage must keep `-D warnings`
//! in force (through the shared action's default or an explicit value), the
//! release setup must keep a non-empty value, and no route may carry the
//! retired Polonius flag or a Cranelift backend flag.

use std::collections::BTreeMap;

use serde::Deserialize;

const CI: &str = include_str!("../.github/workflows/ci.yml");
const COVERAGE_MAIN: &str = include_str!("../.github/workflows/coverage-main.yml");
const RELEASE: &str = include_str!("../.github/workflows/release.yml");

/// The parsed workflow, reduced to its steps.
#[derive(Deserialize)]
struct Workflow {
    /// Every job by name.
    jobs: BTreeMap<String, Job>,
}

/// One workflow job.
#[derive(Deserialize)]
struct Job {
    /// The job's steps; reusable-workflow jobs have none.
    #[serde(default)]
    steps: Vec<Step>,
}

/// The step fields these contracts read.
#[derive(Deserialize)]
struct Step {
    /// The action the step uses.
    uses: Option<String>,
    /// The action inputs the step passes.
    with: Option<Inputs>,
    /// The environment the step sets.
    env: Option<Environment>,
}

/// The one action input these contracts read.
#[derive(Deserialize)]
struct Inputs {
    /// The `setup-rust` base `RUSTFLAGS`.
    rustflags: Option<String>,
}

/// The environment variables these contracts read.
#[derive(Deserialize)]
struct Environment {
    /// The compiler flags the step exports.
    #[serde(rename = "RUSTFLAGS")]
    rustflags: Option<String>,
    /// The rustdoc flags the step exports.
    #[serde(rename = "RUSTDOCFLAGS")]
    rustdocflags: Option<String>,
}

/// Which warning policy a workflow's setup step must keep.
#[derive(Clone, Copy)]
enum Route {
    /// `-D warnings` must stay in force.
    DenyWarnings,
    /// A non-empty value must stay, so an inherited one cannot displace the
    /// Cargo configuration's linker flag.
    NonEmpty,
}

/// One workflow document and the name its complaints carry.
#[derive(Clone, Copy)]
struct Document<'a> {
    /// The workflow's file name.
    name: &'a str,
    /// The workflow's YAML text.
    text: &'a str,
}

/// The flag value under inspection, named for the complaint.
#[derive(Clone, Copy)]
struct Subject<'a> {
    /// The workflow's file name.
    name: &'a str,
    /// What the flags belong to, such as the coverage `RUSTFLAGS`.
    what: &'a str,
}

/// Returns the steps of every job in a workflow.
fn steps(document: Document<'_>) -> Result<Vec<Step>, String> {
    let parsed: Workflow = serde_saphyr::from_str(document.text)
        .map_err(|error| format!("{}: {error}", document.name))?;
    Ok(parsed
        .jobs
        .into_values()
        .flat_map(|job| job.steps)
        .collect())
}

/// Complains when a flag value names the retired Polonius flag or Cranelift.
fn retired_flag_problems(subject: Subject<'_>, flags: &str) -> Vec<String> {
    let lowered = flags.to_lowercase();
    ["-zpolonius", "cranelift"]
        .into_iter()
        .filter(|retired| lowered.contains(retired))
        .map(|retired| {
            format!(
                "{}: {} carries a retired flag ({retired}): {flags:?}",
                subject.name, subject.what
            )
        })
        .collect()
}

/// Returns every complaint about one `setup-rust` step's `rustflags` input.
fn setup_problems(name: &str, flags: Option<&str>, route: Route) -> Vec<String> {
    let mut found = match (route, flags) {
        (Route::DenyWarnings, Some(value)) if !value.contains("-D warnings") => {
            vec![format!(
                "{name}: setup-rust rustflags drop -D warnings: {value:?}"
            )]
        }
        (Route::NonEmpty, None | Some("")) => {
            vec![format!("{name}: setup-rust rustflags must stay non-empty")]
        }
        _ => Vec::new(),
    };
    found.extend(retired_flag_problems(
        Subject {
            name,
            what: "setup-rust rustflags",
        },
        flags.unwrap_or_default(),
    ));
    found
}

/// Returns every complaint about one coverage step's environment.
fn coverage_problems(name: &str, env: Option<&Environment>) -> Vec<String> {
    let rustflags = env.and_then(|vars| vars.rustflags.as_deref());
    let rustdocflags = env.and_then(|vars| vars.rustdocflags.as_deref());
    let mut found = Vec::new();
    if !rustflags.is_some_and(|value| value.contains("-D warnings")) {
        found.push(format!(
            "{name}: the coverage RUSTFLAGS must contain -D warnings"
        ));
    }
    found.extend(retired_flag_problems(
        Subject {
            name,
            what: "coverage RUSTFLAGS",
        },
        rustflags.unwrap_or_default(),
    ));
    found.extend(retired_flag_problems(
        Subject {
            name,
            what: "coverage RUSTDOCFLAGS",
        },
        rustdocflags.unwrap_or_default(),
    ));
    found
}

/// Returns every complaint about one workflow's flag values.
fn problems(document: Document<'_>, route: Route) -> Result<Vec<String>, String> {
    let name = document.name;
    let mut found = Vec::new();
    let mut setups = 0_usize;
    for step in steps(document)? {
        let uses = step.uses.as_deref().unwrap_or_default();
        if uses.contains("setup-rust@") {
            setups += 1;
            let flags = step
                .with
                .as_ref()
                .and_then(|inputs| inputs.rustflags.as_deref());
            found.extend(setup_problems(name, flags, route));
        } else if uses.contains("generate-coverage@") {
            found.extend(coverage_problems(name, step.env.as_ref()));
        }
    }
    if setups == 0 {
        found.push(format!(
            "{name}: no setup-rust step was found, so the check proves nothing"
        ));
    }
    Ok(found)
}

/// CI, coverage and release keep their flag policy and carry no retired flag.
#[test]
fn workflows_keep_their_flag_policy() -> Result<(), String> {
    let mut found = problems(
        Document {
            name: "ci.yml",
            text: CI,
        },
        Route::DenyWarnings,
    )?;
    found.extend(problems(
        Document {
            name: "coverage-main.yml",
            text: COVERAGE_MAIN,
        },
        Route::DenyWarnings,
    )?);
    found.extend(problems(
        Document {
            name: "release.yml",
            text: RELEASE,
        },
        Route::NonEmpty,
    )?);
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!("workflow flags drifted: {found:#?}"))
    }
}

/// Each way of losing the policy is refused, so the check cannot pass vacuously.
#[test]
fn flag_mutations_are_refused() -> Result<(), String> {
    let cases = [
        (
            "coverage drops -D warnings",
            problems(
                Document {
                    name: "ci.yml",
                    text: &CI.replacen(
                        "\n          RUSTFLAGS: -D warnings -C link-arg",
                        "\n          RUSTFLAGS: -C link-arg",
                        1,
                    ),
                },
                Route::DenyWarnings,
            )?,
        ),
        (
            "coverage regains the Polonius flag",
            problems(
                Document {
                    name: "ci.yml",
                    text: &CI.replacen(
                        "\n          RUSTFLAGS: -D warnings",
                        "\n          RUSTFLAGS: -Zpolonius=next -D warnings",
                        1,
                    ),
                },
                Route::DenyWarnings,
            )?,
        ),
        (
            "release setup empties its flags",
            problems(
                Document {
                    name: "release.yml",
                    text: &RELEASE.replacen("rustflags: -Zthreads=8", "rustflags: ''", 1),
                },
                Route::NonEmpty,
            )?,
        ),
        (
            "release setup selects Cranelift",
            problems(
                Document {
                    name: "release.yml",
                    text: &RELEASE.replacen(
                        "rustflags: -Zthreads=8",
                        "rustflags: -Zcodegen-backend=cranelift",
                        1,
                    ),
                },
                Route::NonEmpty,
            )?,
        ),
    ];
    for (description, found) in cases {
        if found.is_empty() {
            return Err(format!("the contract accepted: {description}"));
        }
    }
    Ok(())
}
