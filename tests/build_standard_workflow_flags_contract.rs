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
#[derive(Clone, Deserialize)]
struct Step {
    /// The action the step uses.
    uses: Option<String>,
    /// The action inputs the step passes.
    with: Option<Inputs>,
    /// The environment the step sets.
    env: Option<Environment>,
}

/// The one action input these contracts read.
#[derive(Clone, Deserialize)]
struct Inputs {
    /// The `setup-rust` base `RUSTFLAGS`.
    rustflags: Option<String>,
}

/// The environment variables these contracts read.
#[derive(Clone, Deserialize)]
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
fn problems(name: &str, workflow: &[Step], route: Route) -> Vec<String> {
    let mut found = Vec::new();
    let mut setups = 0_usize;
    let mut coverage_steps = 0_usize;
    for step in workflow {
        let uses = step.uses.as_deref().unwrap_or_default();
        if uses.contains("setup-rust@") {
            setups += 1;
            let flags = step
                .with
                .as_ref()
                .and_then(|inputs| inputs.rustflags.as_deref());
            found.extend(setup_problems(name, flags, route));
        } else if uses.contains("generate-coverage@") {
            coverage_steps += 1;
            found.extend(coverage_problems(name, step.env.as_ref()));
        }
    }
    if matches!(route, Route::DenyWarnings) && coverage_steps == 0 {
        found.push(format!(
            "{name}: no generate-coverage step was found, so its RUSTFLAGS are unchecked"
        ));
    }
    if setups == 0 {
        found.push(format!(
            "{name}: no setup-rust step was found, so the check proves nothing"
        ));
    }
    found
}

/// One workflow's name, parsed steps and the policy it must keep.
type Entry = (&'static str, Vec<Step>, Route);

/// The three workflows, parsed once, with the policy each must keep.
fn corpus() -> Result<Vec<Entry>, String> {
    let documents = [
        (CI, "ci.yml", Route::DenyWarnings),
        (COVERAGE_MAIN, "coverage-main.yml", Route::DenyWarnings),
        (RELEASE, "release.yml", Route::NonEmpty),
    ];
    documents
        .into_iter()
        .map(|(text, name, route)| Ok((name, steps(Document { name, text })?, route)))
        .collect()
}

/// CI, coverage and release keep their flag policy and carry no retired flag.
#[test]
fn workflows_keep_their_flag_policy() -> Result<(), String> {
    let found: Vec<String> = corpus()?
        .iter()
        .flat_map(|(name, workflow, route)| problems(name, workflow, *route))
        .collect();
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!("workflow flags drifted: {found:#?}"))
    }
}

/// Edits the parsed steps in place and reports how many fields it changed.
type Mutation = fn(&mut [Step]) -> usize;

/// Whether a step runs the shared `setup-rust` action.
fn is_setup_rust(step: &Step) -> bool {
    step.uses
        .as_deref()
        .is_some_and(|uses| uses.contains("setup-rust@"))
}

/// Whether a step runs the shared coverage action.
fn is_coverage(step: &Step) -> bool {
    step.uses
        .as_deref()
        .is_some_and(|uses| uses.contains("generate-coverage@"))
}

/// Rewrites every coverage `RUSTFLAGS` value.
fn edit_coverage_flags(steps: &mut [Step], edit: fn(&str) -> String) -> usize {
    let mut changed = 0;
    for vars in steps.iter_mut().filter_map(|step| step.env.as_mut()) {
        if let Some(flags) = vars.rustflags.as_mut() {
            *flags = edit(flags);
            changed += 1;
        }
    }
    changed
}

/// Rewrites every `setup-rust` `rustflags` input.
fn set_setup_flags(steps: &mut [Step], value: &str) -> usize {
    let mut changed = 0;
    for step in steps.iter_mut().filter(|step| is_setup_rust(step)) {
        step.with = Some(Inputs {
            rustflags: Some(value.to_owned()),
        });
        changed += 1;
    }
    changed
}

/// Removes the `rustflags` input from every `setup-rust` step.
fn remove_setup_flags(steps: &mut [Step]) -> usize {
    let mut changed = 0;
    for step in steps.iter_mut().filter(|step| is_setup_rust(step)) {
        step.with = None;
        changed += 1;
    }
    changed
}

/// Gives every coverage step a retired flag in `RUSTDOCFLAGS`.
fn poison_coverage_docflags(steps: &mut [Step]) -> usize {
    let mut changed = 0;
    for step in steps.iter_mut().filter(|step| is_coverage(step)) {
        let vars = step.env.get_or_insert(Environment {
            rustflags: None,
            rustdocflags: None,
        });
        vars.rustdocflags = Some("-Zpolonius=next".to_owned());
        changed += 1;
    }
    changed
}

/// Stops every coverage step being detected, as if the step were removed.
fn remove_coverage_steps(steps: &mut [Step]) -> usize {
    let mut changed = 0;
    for step in steps.iter_mut().filter(|step| is_coverage(step)) {
        step.uses = None;
        changed += 1;
    }
    changed
}

/// Each way of losing the policy is refused, so the check cannot pass vacuously.
///
/// The `Makefile` and `.cargo/config.toml` are out of scope here: their flag
/// policy belongs to `build_standard_make_contract.rs` and
/// `build_standard_contract.rs`, which parse those files.
#[test]
fn flag_mutations_are_refused() -> Result<(), String> {
    let cases: [(&str, &str, Mutation); 10] = [
        (
            "CI setup replaces the flags without -D warnings",
            "ci.yml",
            |steps| set_setup_flags(steps, "-Zthreads=8"),
        ),
        (
            "coverage setup replaces the flags without -D warnings",
            "coverage-main.yml",
            |steps| set_setup_flags(steps, "-Zthreads=8"),
        ),
        (
            "release setup loses its flags input",
            "release.yml",
            remove_setup_flags,
        ),
        (
            "coverage RUSTDOCFLAGS regain the Polonius flag",
            "ci.yml",
            poison_coverage_docflags,
        ),
        (
            "CI loses its coverage step",
            "ci.yml",
            remove_coverage_steps,
        ),
        (
            "coverage workflow loses its coverage step",
            "coverage-main.yml",
            remove_coverage_steps,
        ),
        ("coverage drops -D warnings", "ci.yml", |steps| {
            edit_coverage_flags(steps, |flags| flags.replace("-D warnings", ""))
        }),
        ("coverage regains the Polonius flag", "ci.yml", |steps| {
            edit_coverage_flags(steps, |flags| format!("-Zpolonius=next {flags}"))
        }),
        ("release setup empties its flags", "release.yml", |steps| {
            set_setup_flags(steps, "")
        }),
        ("release setup selects Cranelift", "release.yml", |steps| {
            set_setup_flags(steps, "-Zcodegen-backend=cranelift")
        }),
    ];
    for (description, workflow_name, mutate) in cases {
        let (name, mut workflow, route) = corpus()?
            .into_iter()
            .find(|(name, ..)| *name == workflow_name)
            .ok_or_else(|| format!("no {workflow_name} in the corpus"))?;
        if mutate(&mut workflow) == 0 {
            return Err(format!(
                "the mutation found nothing to change: {description}"
            ));
        }
        if problems(name, &workflow, route).is_empty() {
            return Err(format!("the contract accepted: {description}"));
        }
    }
    Ok(())
}
