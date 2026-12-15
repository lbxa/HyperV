#!/usr/bin/env bash
set -euo pipefail

# The Codex Stop hook runs these checks after setup. Keep builds and downloads out.
cd "$(dirname "${BASH_SOURCE[0]}")/.."
cmp LICENSE python/LICENSE
for script in scripts/*.sh contracts/check-artifact.sh .codex/hooks/*.sh; do
  bash -n "$script"
done
for file in contracts/artifacts/Veracity.json contracts/fixtures/commitment.json \
            examples/episode.json docs/openapi.json .codex/hooks.json; do
  if ! jq -es 'length == 1 and (.[0] | type == "object")' "$file" >/dev/null; then
    printf 'Expected one JSON object in %s.\n' "$file" >&2
    exit 1
  fi
done
bash scripts/install-foundry.sh --check
.tools/bin/forge fmt --check --root contracts
RUSTUP_AUTO_INSTALL=0 cargo fmt --all -- --check
