---
name: quality-assurance
description: Review changes to HyperV for protocol invariants, transaction recovery, authorization and privacy. Use when choosing regression tests or reviewing a diff.
---

# Quality assurance

Trace each changed action from its caller to the state it can change. Check
the matching test suites and cover any missing case that matters to this diff.

| Changed behavior | Evidence to look for |
| --- | --- |
| Bonds, credits or withdrawals | Foundry tests account for rounding, forfeitures and refunds. A credit transfer preserves the original entitlement and total liabilities. |
| Roster or deadlines | Tests exercise exact boundaries and a majority of the full roster even when a juror abstains. |
| Commitment encoding | Rust and Solidity reproduce the same digest from `contracts/fixtures/commitment.json`. |
| Signing or recovery | `chain_rpc`, `store_records` and `e2e_protocol` check retries, nonce reservations, restart and orphaned receipts. |
| HTTP commands | `api_boundary` and `e2e_protocol` bind the actor to its token and reject conflicting uses of a key. |
| API schema or client | Check the OpenAPI export and exercise the updated Python client against the service. |
| Chat or forum | Test membership, participant history, operator access and audit durability. An audit failure must roll back the message. |

For each finding, state how to reproduce it, what the caller observes and
where the behavior originates. Distinguish tests you ran from tests you read.
