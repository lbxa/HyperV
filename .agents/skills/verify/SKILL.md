---
name: verify
description: Run and interpret HyperV's fast checks, focused Rust, Python or Foundry tests and full verification.
---

# Verify

Run commands from the repository root. On a fresh checkout, use
`bash scripts/setup.sh` first. For direct Cargo and Forge commands, include
the local binaries on your path.

```sh
export PATH="$PWD/.tools/bin:$PATH"
cargo test --locked -p hyperv-core --test e2e_protocol restart_retains_reveal_secret_and_idempotency_without_another_bond
forge test --root contracts --match-test test_shared_commitment_vector_matches_standard_abi
uv run --project python --locked pytest python/tests
```

Choose a test relevant to the change. The examples cover restart recovery,
the commitment fixture and client behavior. `bash scripts/verify-fast.sh` runs the quick
checks used by the Codex Stop hook.

Run `bash scripts/verify.sh` for the full checks. They exercise the contract,
check the deployment artifact, lint and build Rust, run tests with local Anvil,
compare the OpenAPI document and run the Python tests. If a sandbox blocks
loopback listeners, report that failure and seek permission to rerun the
affected checks. Never skip chain tests or substitute a public RPC endpoint
to make the suite pass.
