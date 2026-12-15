# Veracity protocol v0.2

HyperV implements the Veracity dispute protocol with contract ABI 2 and HTTP
API v1. The [Solidity contract](contracts/src/Veracity.sol) enforces the
voting and payment rules. The [API guide](docs/api.md) shows how to run
a complete episode.

## 1. Purpose

A creator backs a claim with a bond. A designated challenger may dispute it
by posting evidence and an equal bond. A registered jury votes by commitment
and reveal. The result determines who receives the deposits. A majority can
be wrong, and an unchallenged claim has no jury verdict.

## 2. Versions

ABI 2 supports odd juries of 3–15 and transfers of existing withdrawal credit.
ABI 1 limited juries to 3–7. A change of deployment requires a separate
database. Existing contracts have no upgrade path.

## 3. Trust and authority

The operator chooses the roster and parameters at registration. The contract
checks distinct addresses. It cannot establish whether different people
control them. The service holds the signing keys and sees ballots before
reveal, so participants must trust the service operator with both.

## 4. Deployment

The Rust service supports Anvil (chain ID 31337) and Polygon Amoy (80002).
The deployment identity includes chain ID, contract address, runtime code
hash, ABI version and confirmation depth. A receipt can be reorganized even
after it reaches the configured confirmation depth.

## 5. Identifiers and artifacts

The service derives the on-chain episode ID as the Keccak-256 hash of the
UTF-8 episode ID. To derive the configuration hash, it parses the
[registration](examples/episode.json), applies defaults and computes
Keccak-256 over the canonical JSON (RFC 8785). The hash includes the
ordered jury and public metadata.
Omitted `experiment_id` and `scenario_id` default to empty strings and
`provenance` defaults to an empty object.

Each claim, challenge and assessment is a UTF-8 string of at most 65,536
bytes. The service rejects carriage returns and hashes the exact bytes
with Keccak-256. The contract rejects zero episode IDs, configuration
hashes, artifact hashes and commitments.

## 6. Client actions

The service maps a bearer token to one principal. It selects the signer,
derives the deposit and builds the transaction. Registration, settlement
and expiry use the operator credential. Each party and juror submits their
own actions. The [forum](docs/public-forum.md) and [chat](docs/private-chat.md)
use the same credentials. Messages remain off-chain and have no effect on
votes, deadlines or payouts.

## 7. On-chain protocol

### 7.1 Registration

The constructor fixes a nonzero operator address. Only the operator can
call `registerEpisode`. Each episode ID can be registered once. The creator,
challenger, treasury and all jurors must have distinct, nonzero addresses.
The number of jurors must be odd and between 3 and 15 inclusive. Registration
fixes the configuration hash, addresses, bond parameters, payout shares and
four positive durations. No caller can cancel or edit an episode.

### 7.2 Lifecycle

Deadlines use block timestamps in Unix seconds. A transaction must be
included in a block inside the relevant window. Sending it before a deadline
does not reserve a place in that window.

| Phase | Deadline | Accepted action |
| --- | --- | --- |
| `REGISTERED` | Registration time + posting duration | Creator posts before the posting deadline |
| `OPEN` | Claim time + challenge duration | Challenger challenges before the challenge deadline |
| `COMMIT` | Challenge time + commit duration | Each juror can commit once before the commit deadline |
| `REVEAL` | Commit deadline + reveal duration | Each committer can reveal once, from the commit deadline inclusive until the reveal deadline exclusive |

Registration rejects a sum of durations that would overflow a `uint64`
timestamp. The API limits each duration to 1 through 9,007,199,254,740,991
seconds. The contract derives `REVEAL` from the clock. It keeps reporting
that phase after the reveal window closes until someone calls `settle`.
Expiry likewise requires a transaction.

| Condition | Call | Outcome |
| --- | --- | --- |
| No claim by the posting deadline | `expire` | `EXPIRED_UNFUNDED`, no deposits |
| No challenge by the challenge deadline | `expire` | `EXPIRED_UNCHALLENGED`, full creator refund |
| Reveal deadline reached, one side has a majority | `settle` | `SETTLED_CREATOR` or `SETTLED_CHALLENGER` |
| Reveal deadline reached, neither side has a majority | `settle` | `ABORTED`, both parties refunded |

### 7.3 Transactions

Only `postClaim`, `challenge` and `commitVote` accept currency. Each requires
the exact bond. The first two record a claim hash and evidence hash,
respectively. A commitment cannot be replaced. The same juror must call
`revealVote` with matching material. Anyone can call `settle` or `expire`
directly on-chain once the corresponding deadline arrives. Each terminal
transition occurs once and records credits without sending currency.

## 8. Voting

The verdict is a `uint8` with two valid values, `0` for `CREATOR_SUPPORTED`
and `1` for `CHALLENGER_SUPPORTED`. The commitment uses standard Solidity
ABI encoding.

```solidity
keccak256(abi.encode(
    block.chainid, address(this), episodeId, jurorAddress,
    verdict, assessmentHash, salt
))
```

The episode ID, assessment hash and salt are each `bytes32`. The Rust and
Solidity tests share a [commitment vector](contracts/fixtures/commitment.json).
The service generates a fresh random 32-byte salt for a new ballot and
persists the reveal material before broadcast. A successful reveal makes
the verdict, hash and salt public in `VoteRevealed`. The assessment text
stays in the service database.

For a jury of size `n`, either side needs `floor(n / 2) + 1` valid reveals.
Absence and failure to reveal leave this threshold unchanged. For example,
with five jurors, two votes for the creator and one for the challenger
result in an abort if nobody else reveals.

## 9. Bonds and settlement

### 9.1 Parameters

Amounts are integer native base units. The party bond `beta` must be
positive and `beta * 10000` must fit in a `uint256`. The juror bond is
`floor(beta * gammaBps / 10000)`, which must be at least one base unit.
`gammaBps` ranges from 1 through 9999. The three payout shares must sum to
10000 basis points. The API defaults are 6000 for the winner, 3000 for the
jury and 1000 for the protocol.

### 9.2 Payouts

For a majority decision, let `m` count **all** valid reveals, including
minority votes. The losing party receives zero. The winner receives their
bond plus the remainder of the losing bond after the protocol and jury shares.

```text
baseProtocol = floor(beta * protocolBps / 10000)
juryPool     = floor(beta * jurorBps / 10000)
winnerPayout = 2 * beta - baseProtocol - juryPool
jurorReward  = floor(juryPool / m)
protocolFee  = baseProtocol + juryPool - m * jurorReward
```

The winner receives any remainder from the initial percentage calculations.
The treasury receives the remainder from splitting the jury pool. On abort,
both parties recover their bonds and `jurorReward` and `protocolFee` are zero.
Expiry also carries no fee.

In both resolved and aborted disputes, each valid revealer receives
`jurorBond + jurorReward`. Committers who failed to reveal forfeit their
deposits. Absent jurors deposited nothing. The treasury receives
`protocolFee + forfeitedBonds`.

For example, suppose both parties deposit 1,000 and each of five jurors
deposits 100. Three jurors support the creator, one supports the challenger
and one fails to reveal. With the default split, the creator receives 1,600,
each revealer receives 175, and the treasury receives 100 in fees plus 100
in forfeitures. The credits sum to `1600 + 4 × 175 + 200 = 2500`.

### 9.3 Withdrawals and accounting

An episode's final entitlements sum to its deposits and remain fixed. The
contract pools each address's available credit across episodes. A call to
`withdraw` debits the caller's full positive balance before sending it to
the caller. Nested withdrawals revert. A failed payment restores the credit.
Gas is outside this accounting.

```text
totalDeposited = totalLocked + totalCredits + totalWithdrawn
contract balance >= totalLocked + totalCredits
```

Unsolicited currency can leave a surplus. No operator function can sweep it.

### 9.4 Credit transfers

`transferCredits(recipient, amount)` moves positive credit from the caller to
a different nonzero address and emits `CreditsTransferred`. It rejects amounts
above the caller's balance. Total credit and historical entitlements stay
unchanged. The HTTP route further requires both accounts to be parties or
jurors in the selected episode. The treasury can withdraw through the API
but cannot send or receive an API credit transfer.
