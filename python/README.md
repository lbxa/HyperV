# Python client for HyperV

Install the client with `python -m pip install ./python` from the repository
root. It supports Python 3.12 and later. Import the client from `hyperv_api`.

## Connect to a service

Pass the base URL without `/v1`. Public reads need no token. Supply
`operator_token` for operator commands and `participant_tokens` as a mapping
from participant IDs to bearer tokens for participant actions.

```python
import asyncio

from hyperv_api import CoreClient


async def main():
    async with CoreClient("http://127.0.0.1:8080") as client:
        print((await client.health()).deployment)


asyncio.run(main())
```

Store each idempotency key and request before sending a command. If the
connection fails, retry with that same key and body. Once you have an
operation ID, `await client.wait_operation(operation_id)` waits for a confirmed
receipt and raises on failure. Chat and forum writes return immediately.
The API represents base-unit amounts as decimal strings.

## Run an isolated episode

Build the service with `bash scripts/setup.sh` and `cargo build --locked`.
From the checkout, run `uv run --project python --locked examples/episode.py`.
The example starts an isolated local chain, registers the roster in
`examples/episode.json`, and prints the contract's settlement.

`hyperv_api.local_engine.LocalEngine` owns its service and Anvil subprocesses.
It can advance the local clock to a protocol deadline. For a wheel installation,
pass `core_engine_dir` or set `CORE_ENGINE_DIR` to the HyperV checkout.
Use `CoreClient` directly with a service you already run.

## Verify

After building the service, run `uv run --project python --locked pytest python/tests`
from the repository root. This runs the integration tests too. The generated
bindings track the Rust OpenAPI document. See the
[contribution guide](../CONTRIBUTING.md) for the update procedure.
