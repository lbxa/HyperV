# HyperV API v1

Use the HyperV service to register a dispute, submit claims and votes, and
inspect the settlement. `GET /v1/openapi.json` returns the schema for this
deployment. `GET /v1/docs` serves this guide. Both are public.

## Request identity

Every protocol action requires one bearer token, one idempotency key and a
JSON object. Send `{}` even for actions without arguments.

```http
Authorization: Bearer <credential>
Idempotency-Key: <unique-command-key>
Content-Type: application/json
```

The service maps a token to the operator or one participant. Only the
assigned principal can act in that role. Clients cannot select a signer,
change a deposit or set transaction fees. Use distinct, nonempty tokens
of visible ASCII characters without whitespace. Keep them out of URLs and
logs. Use the development tokens below only in local mode.

**Save the request and key before sending.** Use 1–128 visible ASCII characters
without whitespace for each key. On a timeout, retry the same body with the
same credentials, route and key. The service resumes the existing operation.
Changing its payload causes a `409` conflict. Registration keys belong to the
operator across all episodes. Episode actions scope keys to the actor, episode
and action. Using a new key for an uncertain transfer can move credit twice.

## Local walkthrough

Start a fresh service from the repository root after setup. The walkthrough
uses `curl` and `jq` and takes the registration from `examples/episode.json`.

```sh
cargo run --locked -p hyperv-core -- --local
```

The startup JSON gives the API URL, Anvil RPC URL, deployment identity and
participant IDs. Keep this process running. In another shell at the repository
root, set `RPC_URL` to that record's **local** `rpc_url` value. Use the
reported `api_url` for `API_URL` if you changed the listener.

```sh
API_URL=http://127.0.0.1:8080
EPISODE="$API_URL/v1/episodes/trial-001"
curl -fsS "$API_URL/v1/health" | jq
curl -fsS "$API_URL/v1/participants" | jq
```

The local token for each participant is `dev-` followed by its ID. The
operator uses `dev-operator`. This helper posts one command and displays its
operation ID and status. **Wait for `confirmed` before taking a dependent
step.** For any other status, follow the recovery instructions below.

```sh
hyperv_local_post() {
  curl -sS "$1" \
    -H "Authorization: Bearer dev-$2" \
    -H "Idempotency-Key: trial-001-$3" \
    -H 'Content-Type: application/json' \
    --data-binary "$4" | jq '{operation_id, status, error}'
}

hyperv_local_post "$API_URL/v1/episodes" operator register @examples/episode.json
hyperv_local_post "$EPISODE/claims" creator claim '{"content":"The sample contains 10 observations."}'
hyperv_local_post "$EPISODE/challenges" challenger challenge '{"evidence":"One row is a duplicate."}'
```

The example registers three jurors, sets each window to 300 seconds and
requires a bond of 1,000 base units per party. Each juror deposits 100 base
units with their commitment. Two jurors support the creator and the third
supports the challenger.

```sh
for juror in juror-1 juror-2; do
  hyperv_local_post "$EPISODE/commitments" "$juror" "$juror-commit" \
    '{"verdict":"CREATOR_SUPPORTED","assessment":"There are ten recorded observations."}'
done
hyperv_local_post "$EPISODE/commitments" juror-3 juror-3-commit \
  '{"verdict":"CHALLENGER_SUPPORTED","assessment":"I count nine distinct observations."}'
curl -fsS "$EPISODE" | jq '{phase, commit_deadline, reveal_deadline, jurors}'
```

The service saves each ballot and a random salt before broadcast. The
commitment hides the verdict from public API readers until reveal. The juror
uses the same credential to reveal, without resending the ballot.

### Advance a local test chain

The API has no command to advance a phase. On a persistent chain, wait for
blocks with the required timestamps. With the isolated Anvil instance only,
use the following helper to mine a block at each deadline. It needs the
`RPC_URL` from the same startup record as the API.

```sh
hyperv_local_mine_at() {
  deadline=$(curl -fsS "$EPISODE" | jq -er --arg field "$1" '.[$field]') || return 1
  curl -fsS "${RPC_URL:?Set RPC_URL to the local Anvil URL}" \
    -H 'Content-Type: application/json' \
    -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"evm_setNextBlockTimestamp\",\"params\":[$deadline]}" \
    | jq -e 'has("result")' || return 1
  curl -fsS "$RPC_URL" -H 'Content-Type: application/json' \
    -d '{"jsonrpc":"2.0","id":2,"method":"evm_mine","params":[]}' | jq -e 'has("result")'
}

hyperv_local_mine_at commit_deadline
for juror in juror-1 juror-2 juror-3; do
  hyperv_local_post "$EPISODE/reveals" "$juror" "$juror-reveal" '{}'
done
hyperv_local_mine_at reveal_deadline
hyperv_local_post "$EPISODE/settle" operator settle '{}'
curl -fsS "$EPISODE/settlement" | jq
curl -fsS "$EPISODE/balances" | jq
```

Expect `SETTLED_CREATOR` and 2,300 total credited. The creator receives 1,600.
Each juror, including the minority voter, receives 200. The treasury receives
100. Amounts include returned bonds. A majority always requires more than
half of the **registered** jury, even if some jurors never vote.

### Transfer and withdraw credit

The creator can transfer 40 base units to a juror and then withdraw the
remaining 1,560. The episode's `entitlements` stay fixed while the addresses'
`withdrawal_credits` change. Withdrawal pays the caller's **entire balance
across all episodes** on this contract.

```sh
hyperv_local_post "$EPISODE/transfers" creator transfer '{"recipient_id":"juror-1","amount_wei":"40"}'
hyperv_local_post "$EPISODE/withdrawals" creator withdraw '{}'
curl -fsS "$EPISODE/balances" | jq
```

## Route reference

All paths below include the `/v1` prefix. Read the operation status on every
transaction response. Read the episode for phase, deadlines, claim, evidence,
commitments and revealed votes.

| Method and path | Caller | Body or result |
| --- | --- | --- |
| `GET /v1/health` | Public | API version and deployment identity |
| `GET /v1/participants` | Public | Configured actor IDs and addresses |
| `POST /v1/episodes` | Operator | Registration as in `examples/episode.json` |
| `GET /v1/episodes/{id}` | Public | Episode snapshot |
| `POST /v1/episodes/{id}/claims` | Creator | `{"content":"..."}` |
| `POST /v1/episodes/{id}/challenges` | Challenger | `{"evidence":"..."}` |
| `POST /v1/episodes/{id}/commitments` | Juror | `{"verdict":"CREATOR_SUPPORTED","assessment":"..."}` |
| `POST /v1/episodes/{id}/reveals` | Same juror | `{}` |
| `POST /v1/episodes/{id}/settle` | Operator | `{}` at or after the reveal deadline |
| `POST /v1/episodes/{id}/expire` | Operator | `{}` after a missed posting or challenge window |
| `POST /v1/episodes/{id}/transfers` | Party or juror | `{"recipient_id":"juror-1","amount_wei":"40"}` to another party or juror in this episode |
| `POST /v1/episodes/{id}/withdrawals` | Assigned participant, including treasury | `{}` |
| `GET /v1/episodes/{id}/settlement` | Public | Terminal payout and votes, or `409` before settlement or expiry |
| `GET /v1/episodes/{id}/balances` | Public | Episode entitlements and current global credits |
| `GET /v1/operations/{id}` | Public | Operation status and transaction evidence |
| `POST /v1/operations/{id}/reconcile` | Operator | `{}` to resume the saved operation |
| `POST /v1/chain/replay` | Operator | Inclusive block range, no idempotency key |
| `GET /v1/chain/events?from_block=N&to_block=M` | Public | Stored chain events as JSON Lines |

The `/v1/episodes/{id}/chats` and `/v1/episodes/{id}/forum/messages` routes
also require authentication for reads. Chat creation and message sends return
the saved chat or message immediately. The repository's `docs/private-chat.md`
and `docs/public-forum.md` cover access, pagination, transcripts and audit.

## Wire formats and timing

- Episode and actor IDs use 1–128 ASCII letters, digits, periods, underscores
  or hyphens. The service rejects `.` and `..` as episode IDs because URL
  clients can resolve them as relative paths.
  Episode IDs are immutable. The service returns the corresponding on-chain
  ID as a `0x`-prefixed 32-byte hash.
- Send amounts as decimal strings of integer native base units without leading
  zeros. Bonds and transfers must be positive. Rates use integer basis points.
  The payout shares default to 6000 for the winner, 3000 for the jury and
  1000 for the protocol. The full arithmetic appears in `SPEC.md` §9.
- Choose distinct signers for the creator, challenger, treasury and each of
  3–15 jurors. Jury size must be odd. The registration and its optional
  `experiment_id`, `scenario_id` and `provenance` fields are public.
  Include no secrets.
- The total request limit is 128 KiB. Claim, evidence and assessment text
  each allow up to 64 KiB of UTF-8. Use LF line endings. The service rejects
  carriage returns and hashes exact bytes with Keccak-256.
- Deadlines are Unix seconds. The block timestamp must precede the deadline
  for posting, challenging, committing and revealing. The reveal window opens
  at the commit deadline. Until a settlement transaction succeeds, the phase
  can still read `REVEAL` after the reveal deadline.
- Call `expire` at or after the posting deadline if no claim arrived, or the
  challenge deadline if nobody challenged. The first case has no deposits.
  The second refunds the creator in full.

## Operations and recovery

A confirmed registration returns HTTP `201`. Other confirmed actions return
`200`. A pending operation returns `202`. **A `200` can also report a reverted
transaction.** Check the JSON `status` field.

| Status | What to do |
| --- | --- |
| `accepted`, `prepared`, `submitted`, `included` | Poll by operation ID. Even a failed receipt stays `included` until the configured depth. Ask the operator to reconcile stalled work. |
| `confirmed` | The transaction succeeded at the configured confirmation depth. Proceed. |
| `reverted`, `failed` | Inspect the error and episode state before attempting another action. |

For example, set `OPERATION_ID` to a saved ID. The public read checks
receipts. Operator reconciliation can also prepare an unsigned intent or
rebroadcast the exact stored signed transaction.

```sh
curl -fsS "$API_URL/v1/operations/$OPERATION_ID" | jq
hyperv_local_post "$API_URL/v1/operations/$OPERATION_ID/reconcile" operator reconcile '{}'
```

If the initial response was lost, retry that command with its original key.
If a new command gets a `409` because its signer has a pending transaction,
the new command has been rejected. Reconcile the pending transaction first.
To submit the rejected command again, use a fresh key after reconciliation.

Preserve the private SQLite database, chain and signer mapping when restarting
a configured deployment. Each `--local` process creates a new chain.

An error response has the following shape.

```json
{"error":{"code":"INVALID_REQUEST","message":"Request JSON is invalid."}}
```

Expect `401` for invalid credentials, `403` for disallowed roles, `404` for
unknown resources, `409` for conflicts or rejected actions, `413` for oversized
requests and `422` for invalid input. A `503` can indicate an RPC failure,
insufficient funds or an exceeded gas budget. Check the existing operation
before retrying.

## Chain events

Replaying queries the contract for logs and deduplicates them by chain,
contract, block hash, transaction hash and log index. Each ordered range
includes both endpoints and can span at most 10,000 blocks. Use an end block
already mined. After the local walkthrough, the first two blocks can be read
with the following commands.

```sh
curl -fsS "$API_URL/v1/chain/replay" -H 'Authorization: Bearer dev-operator' \
  -H 'Content-Type: application/json' -d '{"from_block":1,"to_block":2}' | jq
curl -fsS "$API_URL/v1/chain/events?from_block=1&to_block=2"
```

Replay changes stored evidence only. The export contains one public log per
line, including encoded reveal data once a juror reveals. It cannot restore
the private journal, artifact text, unrevealed ballots or message transcripts.
