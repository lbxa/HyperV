# Security and private reports

Use the repository's private vulnerability reporting option if available.
If you cannot reach a maintainer privately, open a public issue requesting
a private contact channel. Omit the sensitive details from the issue.

In a private report, include the affected revision, a minimal reproduction
on an isolated local chain, and the expected and observed outcomes. Remove
credentials, private RPC URLs, databases, raw signed transactions, ballot
secrets and transcripts.

## Operating assumptions

- Use disposable test accounts. Development credentials are public and
  local Anvil gives its caller control over the test chain's clock.
- The service signs on behalf of its participants. Anyone with the relevant
  token can request actions under that role. Keep tokens separate and use
  a protected connection when the service leaves loopback.
- The operator can read retained chat and forum transcripts. The host can
  read the SQLite journal, including unrevealed ballots. Protect the
  database, its sidecar files, backups and the environment holding signing keys.
- Use one service process per set of signing accounts. A chain export
  cannot reconstruct lost reveal material or a pending transaction journal.

The [architecture guide](docs/architecture.md#data-visibility) describes
what each caller can see. This project targets local and testnet use.
