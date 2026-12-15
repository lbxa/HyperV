# How HyperV runs a dispute

A client sends a role-bound request to the Rust service. The service signs
the corresponding transaction and records its receipt. The Veracity contract
holds deposits and computes settlement. A second client can inspect the same
result through the [API](api.md) or directly on-chain.

## Where to change behavior

| Component | Responsibility |
| --- | --- |
| [Veracity.sol](../contracts/src/Veracity.sol) | Immutable registration, deadlines, deposits, votes, entitlements and global credits |
| [api](../core/src/api/) | HTTP routes, bearer authentication, request limits, error responses and OpenAPI |
| [protocol](../core/src/protocol/) | Role checks, artifact hashing, operation recovery and chain-backed reads |
| [chain](../core/src/chain/) | Typed calls, deployment checks, transaction preparation, signing and receipt evidence |
| [store](../core/src/store/) | SQLite transactions, immutable episode records, private ballot material and audit trails |
| [chat](../core/src/chat/) and [forum](../core/src/forum/) | Membership, history, message validation and audited access |
| [Python client](../python/) | Typed HTTP requests, operation polling and local process control |

The [protocol](../SPEC.md) defines the financial rules. The contract runs on
an EVM chain. A local server starts Anvil. A configured server connects to
an existing Anvil or Polygon Amoy deployment. Client applications choose
participants, schedule discussions and interpret outcomes.

## A vote through the service

1. A juror sends a verdict and an assessment to the commitment route. The
   service identifies the participant by bearer token. It compares the
   stored episode and signer addresses with the contract's configuration
   before accepting the action.
2. SQLite reserves the operation under a scoped idempotency key and a digest
   of the canonical request. The service persists the ballot, assessment
   and random salt before sending a commitment.
3. The chain adapter builds and signs a transaction using the registered
   bond. The service saves the signed bytes, hash, sender and nonce before
   broadcasting. A pending signed transaction can block a later action
   from that signer.
4. A successful receipt records the block identity and logs. The service
   tracks inclusion separately from confirmation depth. A transaction mined
   too late can revert even if the request arrived during the voting window.
5. During reveal, the same juror submits an empty JSON object. The service
   loads the saved ballot and signs a new reveal transaction. The contract
   checks it against the original commitment. Settlement still requires an
   explicit transaction after the reveal deadline.

## Recovery

Use one service process to manage the deployment's signing accounts. A
process-local lock serializes chain operations. On startup the service reserves
the HTTP port before recovery can submit a transaction. It checks the chain
ID, contract address, code hash, ABI and operator signer. It binds the
database to the deployment identity and tries to recover pending work
before serving HTTP requests.

After a lost response, retry the command with its original key or inspect
the operation ID. An operator can reconcile an unfinished operation. If a
signed transaction exists, the service checks its receipt and nonce before
rebroadcasting the same bytes. If the nonce has been consumed without a known
receipt, the operation remains unresolved. Check the chain before taking
further action. Issuing a fresh transfer could pay twice.

Startup, replay and event export check stored block hashes. A mismatch
rewinds affected evidence. Stored receipts also let the service rebuild
missing event rows after interruption. Episode, settlement and balance
reads query the contract. A public event export alone cannot recover a lost
database.

## Data visibility

| Audience | What they can retrieve |
| --- | --- |
| Anyone with API access | Participant addresses, public episode configuration and tags, claims, challenges, revealed votes, operation metadata, receipts, balances and contract events |
| Assigned participants | Shared [forum](public-forum.md) history and the [chats](private-chat.md) they belong to, subject to history settings |
| Operator credential | Episode registration and recovery actions, full transcripts and metadata audits |
| Service host | Signing credentials, private command bodies, unrevealed ballots, salts, signed transactions and stored messages |

Keep the database, its journal files and backups private. Reveal publishes
the salt, verdict and assessment hash on-chain. The API does not serve the
assessment text. Treat signers and the service host as trusted.

Message requests run independently of the chain lock. A single SQLite
transaction records a send, its retry response and its audit event. Read
events record the sequences offered in the response. A database error
prevents an unaudited send. Neither forum nor chat messages become contract
events.
