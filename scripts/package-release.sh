#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
tag="$(uv run --no-project --python 3.12 python scripts/release_version.py "$@")"
version="${tag#v}"
host="$(rustc -vV | awk '/^host:/ {print $2}')"
name="hyperv-core-$tag-$host"
output="$PWD/target/dist/$tag"
temp="$(mktemp -d "${TMPDIR:-/tmp}/hyperv-release.XXXXXX")"
trap 'rm -rf "$temp"' EXIT

cargo build --locked --release -p hyperv-core --bin hyperv-core
uv build python --out-dir "$temp"
wheel="hyperv_api-$version-py3-none-any.whl"
sdist="hyperv_api-$version.tar.gz"

bundle="$temp/build/$name"
mkdir -p "$bundle"/{configs,contracts/artifacts,docs,scripts}
cp target/release/hyperv-core LICENSE .foundry-version "$bundle/"
cp scripts/install-foundry.sh "$bundle/scripts/"
cp contracts/artifacts/Veracity.json "$bundle/contracts/artifacts/"
cp configs/server.example.toml "$bundle/configs/"
cp docs/openapi.json docs/releases.md "$bundle/docs/"
COPYFILE_DISABLE=1 tar -czf "$temp/$name.tar.gz" -C "$temp/build" "$name"

# Test exactly what a user downloads, outside the checkout.
tar -xzf "$temp/$name.tar.gz" -C "$temp"
(
  cd "$temp/$name"
  test "$(./hyperv-core --version)" = "hyperv-core $version"
  bash scripts/install-foundry.sh
)
uv run --isolated --python 3.12 --with "$temp/$wheel" \
  python scripts/smoke_release.py "$temp/$name" "$version"

mkdir -p "$output"
cp "$temp/$name.tar.gz" "$temp/$wheel" "$temp/$sdist" "$output/"
printf 'Verified release files in %s\n' "$output"
