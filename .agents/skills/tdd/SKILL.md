---
name: tdd
description: Use failing-test-first development for service, client and contract behavior changes in HyperV.
---

# Test-driven development

1. Add a focused test for an observable outcome or invariant. A useful
   regression case replays the same request after a restart and checks that
   only one bond was deposited.
2. Run the test. Confirm that the failure comes from the behavior under test.
   Fix missing tools or fixtures before drawing conclusions.
3. Make the smallest change that satisfies the requirement. Keep payout
   decisions in the contract.
4. Run the test again and keep it passing as you refactor. Use the
   [verification workflow](../verify/SKILL.md) for the broader checks.

Put Rust unit tests beside their implementation and integration tests in
`core/tests/`. Exercise contract rules in `contracts/test/`. For commitment
encoding changes, test both implementations against the shared fixture in
`contracts/fixtures/`. Check client requests and responses in `python/tests/`.

Use controlled block timestamps for deadline tests. Check the last eligible
second and the first ineligible second. Use temporary stores for restart tests
and isolated Anvil nodes for RPC behavior.
