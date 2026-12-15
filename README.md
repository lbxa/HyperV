# HyperV

[![Vimalakirti sits on a raised platform surrounded by listeners during a debate.](docs/vimalakirti.jpg)](https://www.metmuseum.org/art/collection/search/40513)

HyperV runs the Veracity dispute protocol on an EVM chain. A creator posts
a claim and a bond. A challenger can post evidence and match the bond.
An odd jury of 3–15 commits votes and reveals them after the voting
deadline. The contract settles the dispute when a majority of the full
jury agrees. Without a majority, both parties recover their bonds.

The Rust service exposes the protocol over HTTP, signs transactions and
keeps a SQLite journal for recovery. A Python client can drive an entire
episode on a local chain. The same service underlies the collusion-bench
and macro-epistemics research projects. HyperV runs independently of both.

**Use local accounts or testnet funds only.** The service supports Anvil
and Polygon Amoy. It holds the participants' signing keys and sees votes
before reveal. A verdict records what the jury decided. It cannot establish
whether a claim is true.

## Active work

We’re prioritizing RPC batching and concurrent transactions across independent
signers. We’re also evaluating [HotStuff](https://arxiv.org/abs/1803.05069)
for a future native consensus layer.

## Run locally

Download a [prebuilt release](docs/releases.md) or build from source below.

On macOS or Linux with an x86-64 or ARM64 CPU, install Rust through rustup
and have a C compiler, Bash, curl, tar, jq and either shasum or sha256sum
on your path. Run these commands from the checkout root.

```sh
bash scripts/setup.sh
cargo run --locked -- --local
```

Setup uses Rust 1.94.0, installs Foundry v1.8.6 in `.tools/bin`, and
checks the committed deployment artifact against a Solidity 0.8.28 build.
Initial setup downloads dependencies. Local operation needs no wallet
credentials or external RPC endpoint.

The service starts Anvil, deploys Veracity and prints a JSON line with the
API and RPC URLs. In a second terminal, check the service and register the
[example episode](examples/episode.json).

```sh
curl -fsS http://127.0.0.1:8080/v1/health | jq
curl -fsS http://127.0.0.1:8080/v1/episodes \
  -H 'Authorization: Bearer dev-operator' \
  -H 'Idempotency-Key: trial-001-register' \
  -H 'Content-Type: application/json' \
  --data-binary @examples/episode.json | jq
```

The [HTTP walkthrough](docs/api.md#local-walkthrough) uses that same key,
so repeating the registration returns the original operation. Follow it to
challenge the claim, reveal votes, settle, transfer credit and withdraw.
Use `--bind 127.0.0.1:0` to pick a free port and substitute the reported
`api_url` in the commands.

Press Ctrl-C to stop the service and its local chain. Each local start
creates a fresh deployment and a new private database under `.hyperv/runs/`.
Keep the database with its original chain for recovery. For a persistent
deployment, see [service configuration](core/README.md) and the
[configuration template](configs/server.example.toml).

## Run a complete dispute

With uv and Python 3.12 or later, run the [Python example](examples/episode.py)
after setup. It starts its own service and advances only its own local chain.

```sh
cargo build --locked
uv run --project python --locked examples/episode.py
```

The example deposits 1,000 base units per party and 100 per juror. All three
jurors support the creator. The contract credits 1,600 to the creator, 200 to
each juror and 100 to the treasury. Both `total_deposited` and `total_credited`
should equal `"2300"`.

## Find your way around

| Goal | Start here |
| --- | --- |
| Understand commitments, deadlines and payout arithmetic | [Protocol v0.2](SPEC.md) and [Solidity contract](contracts/README.md) |
| Integrate a client | [HTTP API v1](docs/api.md), [OpenAPI](docs/openapi.json) and [Python SDK](python/README.md) |
| Understand transaction recovery and data visibility | [Architecture](docs/architecture.md) and [Rust service](core/README.md) |
| Add deliberation to an episode | [Participant forum](docs/public-forum.md) and [private chat](docs/private-chat.md) |
| Change the project | [Contributing](CONTRIBUTING.md), [security reporting](SECURITY.md) and [agent workflows](.agents/skills/README.md) |

The original [Truthcoin simulation](legacy/truthcoin/) remains available
via `cargo run --locked -p truthcoin`. It has no role in Veracity settlement.

## Verify

```sh
bash scripts/verify-fast.sh
bash scripts/verify.sh
```

The full check runs contract fuzz and invariant tests, builds and tests the
Rust workspace with real local Anvil nodes, compares the schema and Python
bindings, and tests and packages the client. It requires uv and permission
to listen on loopback. No experiment harness or Docker daemon is required.

HyperV is distributed under the [MIT License](LICENSE).

The banner shows a detail from Wang Zhenpeng’s
[*Vimalakirti and the Doctrine of Nonduality*](https://www.metmuseum.org/art/collection/search/40513)
(1308). The Metropolitan Museum of Art, public domain.
