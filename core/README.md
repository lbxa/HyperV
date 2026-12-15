# Veracity protocol service

`hyperv-core` runs HyperV's HTTP API and manages the signers for
one Veracity deployment. Start with the [repository setup](../README.md)
and the [local walkthrough](../docs/api.md#local-walkthrough).

## Running the service

Run commands from the repository root. Local mode resolves `.tools/bin/anvil`
and the default deployment artifact relative to the working directory.
Port zero lets the OS choose a free API port.

```sh
cargo run --locked -p hyperv-core -- --local --bind 127.0.0.1:0
```

Read the JSON line on stdout for `api_url`, `rpc_url`, `deployment` and
`participant_ids`. Diagnostics go to stderr. Local mode starts a fresh
Anvil node, deploys the artifact and uses a new database under
`.hyperv/runs/`. The process owns the node's lifetime. Reusing an old,
nonempty database with a new local chain is rejected.

Use `--local-key-seed` to reproduce test accounts and
`--local-genesis-timestamp` to position the local clock. The service uses
independent randomness for each new ballot's salt. Both flags require
`--local`.

For an existing deployment, use `--config` with a private configuration
based on the [example](../configs/server.example.toml). The service reads
tokens and signing keys from the named environment variables. The
`operator_id` must identify a signer whose address matches the contract's
operator. Use a separate token for operator actions even when that account
also serves as treasury.

Use `--database` to select a deployment-specific SQLite file. Configured
deployments default to `.hyperv/protocol.sqlite` and require a persistent file.
When upgrading, pass the original journal path with `--database`. If the
default file is missing and another `.sqlite` file exists directly in
`.hyperv/`, startup asks for an explicit path. Keep the original file,
the exact deployment identity and the same signer mapping for recovery.
See [architecture](../docs/architecture.md) for restart behavior and data
visibility.

## Development

Run the Rust suite or focus on the end-to-end protocol tests. Both require
the repository's pinned Anvil binary. The schema exporter works without
starting the service or a chain.

```sh
cargo test --locked -p hyperv-core
cargo test --locked -p hyperv-core --test e2e_protocol
cargo run --locked -p hyperv-core --example export_openapi
```

Update [the API guide](../docs/api.md) with any route changes. The Rust
binary embeds it at compile time. Check the served schema against
[OpenAPI](../docs/openapi.json) and the [Python client](../python/README.md)
with `bash scripts/verify.sh`.
