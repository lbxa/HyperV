# Veracity contract

[Veracity.sol](src/Veracity.sol) implements [protocol v0.2](../SPEC.md)
with ABI 2. The constructor fixes the operator. Each episode has immutable
participants, deadlines, bonds and payout rules. The contract holds deposits
and records credits on settlement. Only a withdrawal sends currency.

## Reading the contract

- `getEpisode` and `phase` expose the current phase. The clock opens reveal
  automatically. A transaction must settle or expire an episode.
- `getJuror` returns a commitment and reveal data. Check `revealed` before
  interpreting `verdict`, because zero also encodes support for the creator.
  The [shared test vector](fixtures/commitment.json) gives the exact encoding.
- `getSettlement` reports the terminal outcome. Its `winnerPayout` includes
  the winner's bond. Its `jurorReward` excludes the juror's bond and
  `protocolFee` excludes forfeited bonds.
- `entitlement(episodeId, recipient)` records the historical amount awarded.
  `credits(recipient)` reports the amount available to withdraw across all
  episodes. A call to `transferCredits` changes current balances only.

## Building and testing

After [setup](../README.md), run these commands from the repository root.

```sh
.tools/bin/forge fmt --check --root contracts
.tools/bin/forge build --root contracts
bash contracts/check-artifact.sh
.tools/bin/forge test --root contracts
```

[Foundry settings](foundry.toml) pin Solidity 0.8.28 and the Cancun EVM
target. [Unit and fuzz tests](test/Veracity.t.sol) cover action boundaries
and payout arithmetic. [Stateful tests](test/VeracityInvariant.t.sol)
exercise sequences of deposits, settlements, transfers and withdrawals.

## Updating deployment input

The Rust adapter derives its ABI bindings from the Solidity source and
uses [Veracity.json](artifacts/Veracity.json) to deploy locally. After an
intentional contract change, rebuild and run
`bash contracts/check-artifact.sh --write`. Review the resulting ABI,
bytecode and compiler settings, then run `bash scripts/verify.sh`.

The normalized artifact omits compiler AST identifiers. Runtime bytecode in
the artifact still has placeholders for immutable values. Use the hash of
the deployed code when configuring a running service.
