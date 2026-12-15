#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
bash scripts/verify-fast.sh
if ! command -v uv >/dev/null 2>&1; then
  printf 'Install uv to run the Python client tests.\n' >&2
  exit 1
fi

.tools/bin/forge build --root contracts
bash contracts/check-artifact.sh
.tools/bin/forge test --root contracts

cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo build --workspace --all-targets --all-features --locked
cargo test --workspace --all-features --locked

uv run --project python --locked python -m unittest discover -s scripts
uv run --project python --locked python scripts/generate-core-client.py --check
(
  cd python
  files=(src tests ../examples/episode.py ../scripts/*release*.py)
  uv run --locked ruff check --config pyproject.toml "${files[@]}"
  uv run --locked ruff format --check --config pyproject.toml "${files[@]}"
)
uv run --project python --locked pytest python/tests
uv build python --out-dir python/dist
