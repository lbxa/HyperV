# Working on HyperV

Read [SPEC.md](SPEC.md) for the rules of a Veracity episode. Use the
[project skills](.agents/skills/README.md) for test-driven changes, review,
verification and dependency documentation.

## Ownership

- `contracts/src/Veracity.sol` enforces deposits, phase deadlines, votes,
  settlement and credits. Keep the normalized deployment artifact in
  `contracts/artifacts/` in sync with intentional contract changes.
- `core/src/api` authenticates HTTP requests. `protocol` coordinates commands,
  `chain` signs and submits transactions, and `store` persists the operation
  journal and private reveal material. Preserve the original signed transaction
  across retries. Check the chain before treating a receipt as final.
- `chat` and `forum` enforce membership and keep message and audit records
  off-chain. Keep ballot material, credentials and message bodies out of
  logs, public exports and test diagnostics.
- `python/src/hyperv_api/` is the Python HTTP client. Keep the service,
  OpenAPI document and client compatible. Exercise protocol changes across
  the affected layers.
- `legacy/truthcoin/` preserves the original prototype as a non-default
  workspace member. The Veracity service runs independently of it.

## Local development

Run commands from the repository root.

```sh
bash scripts/setup.sh
cargo run --locked -- --local
```

The service starts its own Anvil node. Use disposable local accounts and
temporary databases for tests. Default checks must run without public RPC
access, funded wallets or private credentials.

Add a focused regression test before changing behavior. Rust integration
tests live in `core/tests/`, Foundry tests in `contracts/test/` and client
tests in `python/tests/`. Use the pinned toolchains and committed lockfiles.
Run `bash scripts/verify.sh` with uv installed before handing off runtime changes. The Codex
Stop hook runs only `bash scripts/verify-fast.sh`. Report incomplete checks
and failures, including any blocked loopback tests.

## Documentation

For questions that depend on external libraries, SDKs, APIs, CLI tools or
cloud services, follow the [Context7 workflow](.agents/skills/context7-mcp/SKILL.md).
Edit source and prose directly. If the user's `ai-writing` skill is installed,
apply it to every task. When behavior changes, update the affected examples
and explain any compatibility limits.
