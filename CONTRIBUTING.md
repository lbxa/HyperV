# Contributing to HyperV

Start with [local setup](README.md#run-locally) and install uv for the
Python checks. The [protocol](SPEC.md) describes the rules. The
[architecture guide](docs/architecture.md) maps them to the implementation.

## Change a behavior

Reproduce the issue with a focused test. Keep escrow, eligibility, deadlines
and settlement in the contract. The service signs and journals actions.
Clients should use the service's public API and verify receipts before
acting on a result.

| Change | Focused check from the repository root |
| --- | --- |
| Contract | `.tools/bin/forge test --root contracts` |
| Rust service | `cargo test --locked -p hyperv-core --test e2e_protocol` |
| Python client | `cargo build --locked` then `uv run --project python --locked pytest python/tests` |
| Documentation or tooling | `bash scripts/verify-fast.sh` and run the changed examples |

Use the [shared commitment fixture](contracts/fixtures/commitment.json) to
check compatibility across languages. For a change to transaction recovery,
exercise retries after a restart and check the actual deposit or credit
on the local chain.

## Keep interfaces in sync

- After a Solidity change, run `.tools/bin/forge build --root contracts`.
  Review the ABI and bytecode changes before updating the deployment input
  with `bash contracts/check-artifact.sh --write`. The [contract guide](contracts/README.md)
  explains the difference between build output and deployed code.
- For HTTP changes, update the Rust request types, responses, route
  annotations and [API guide](docs/api.md). Run
  `uv run --project python --locked python scripts/generate-core-client.py`
  to refresh the OpenAPI snapshot and matching Python bindings. Review
  both diffs. The generator rejects unrecognized schema constraints.
- Preserve the package name `hyperv-core`, the `hyperv_api` import,
  and existing wire formats for compatible releases. Describe any required
  upgrade of an existing client, deployment or database explicitly.

## Before opening a pull request

Run `cargo fmt --all` and `bash scripts/verify.sh`. The latter is also the
[CI command](.github/workflows/verify.yml). Include affected lockfiles and
generated artifacts. Explain the observed behavior, what changed and which
checks you ran. Report any checks that were blocked.

Keep credentials, databases, message transcripts and unrevealed ballots out
of examples, test output and issues. For sensitive reports follow the
[security policy](SECURITY.md).

## Publish a release

Use a stable `vMAJOR.MINOR.PATCH` tag. Update the workspace version in
`Cargo.toml` and the client version in `python/pyproject.toml` together.
Refresh both lockfiles with `cargo check -p hyperv-core` and
`uv lock --project python`. The protocol, HTTP API and contract ABI have
independent versions.

After CI passes and the change lands on `master`, run these commands from
a clean, up-to-date checkout of that branch.

```sh
tag=$(python3 scripts/release_version.py)
git tag -a "$tag" -m "HyperV $tag"
git push origin "refs/tags/$tag"
```

The [release workflow](.github/workflows/release.yml) reruns verification,
tests the [downloads](docs/releases.md) on Linux and macOS, then publishes
to GitHub Releases. To test packaging locally, run
`bash scripts/package-release.sh` with Python 3.12 and uv installed.
For a transient failure, rerun the failed jobs on the same tag. If the
code needs a fix, publish a new patch version.
