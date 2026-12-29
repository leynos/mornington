# Architectural decision record (ADR) 0003: Bounded JSON long polling

## Status

Accepted on 2026-12-29. The first release uses bounded JSON long polling for
browser, command-line and agent observation.

## Date

2026-12-29

## Context and problem statement

Mornington clients need to discover which resources have changed and fetch
their current authorized state. They can tolerate duplicate notifications and
coalesced versions. A scan can reach its limit without finding a visible
change. The client must still receive an opaque continuation cursor without
learning the identifiers or count of hidden resources.

The [design](../mornington-design.md#71-resumable-state-synchronization)
requires a fresh authority check before delivery, even if a credential was
valid when the wait began. Both transports must support revocation, checkpoint
expiry and a fresh snapshot after permission expansion.

## Options considered

| Concern               | Bounded JSON long polling                                                                        | Server-Sent Events (SSE)                                                                             |
| --------------------- | ------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------- |
| Delivery              | An outstanding poll can return immediately on change. Each subsequent batch needs a new request. | One stream can deliver successive batches without a request round trip between them.                 |
| Progress              | An empty batch can carry the next cursor.                                                        | Event IDs support reconnection. Clients still need rules for recording progress after an empty scan. |
| Failure during a wait | The server can return an HTTP error before committing the response.                              | Once headers have been sent, failures need a stream message or a disconnect and recovery policy.     |
| Slow consumers        | The client can finish processing a batch before requesting more.                                 | The server must bound pending writes and decide when to disconnect a stalled reader.                 |

## Decision outcome

Use one bounded JSON response per poll. This lets all clients use the same HTTP
error handling and renew credentials between requests. A client can save its
position after processing a batch. Keep resumption in the existing
`ChangeSource` contract so changes during request renewal remain observable.

## Consequences

Idle polls incur renewal traffic. With the proposed 100 clients each holding
one poll for the full 25 seconds, renewals average four requests per second.
This estimate excludes retries and early returns. The proposed limit of 128
waiters leaves little room for multiple watches per client.

During
[roadmap §5.1](../roadmap.md#51-synchronize-snapshots-and-bounded-changes),
measure notification latency and renewal costs under idle and burst traffic,
including many agents watching the same thread. Reconsider SSE if request
renewal materially contributes to missing an agreed latency or resource budget.
Compare both transports under the same authorization, recovery and resource
limits before changing the contract.
