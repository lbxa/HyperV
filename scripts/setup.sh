#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
for prerequisite in cargo rustc cc curl tar jq; do
  if ! command -v "$prerequisite" >/dev/null 2>&1; then
    printf 'Missing prerequisite: %s\n' "$prerequisite" >&2
    exit 1
  fi
done
if ! command -v sha256sum >/dev/null 2>&1 && ! command -v shasum >/dev/null 2>&1; then
  printf 'Install sha256sum or shasum to verify Foundry releases.\n' >&2
  exit 1
fi

bash scripts/install-foundry.sh
.tools/bin/forge build --root contracts
bash contracts/check-artifact.sh
cargo fmt --version
cargo clippy --version
cargo fetch --locked
printf 'HyperV setup complete. Run bash scripts/verify.sh with uv installed for the full test suite.\n'
