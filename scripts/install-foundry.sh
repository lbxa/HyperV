#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
version="$(cat .foundry-version)"

# The service and integration tests launch this checkout's Anvil by absolute path.
check_foundry() {
  local directory="$1" tool first_line
  for tool in forge anvil; do
    [ -x "$directory/$tool" ] || return 1
    first_line="$("$directory/$tool" --version | sed -n '1p')" || return 1
    [ "$first_line" = "$tool Version: ${version#v}" ] || return 1
  done
}

case "$#:${1:-}" in
  0:) ;;
  1:--check)
    if ! check_foundry .tools/bin; then
      printf 'HyperV needs Forge and Anvil %s in .tools/bin. Run bash scripts/setup.sh.\n' "$version" >&2
      exit 1
    fi
    exit 0
    ;;
  *) printf 'Usage: bash scripts/install-foundry.sh [--check]\n' >&2; exit 2 ;;
esac

if check_foundry .tools/bin; then
  exit 0
fi

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64) platform=darwin_arm64 ;;
  Darwin-x86_64) platform=darwin_amd64 ;;
  Linux-x86_64) platform=linux_amd64 ;;
  Linux-aarch64) platform=linux_arm64 ;;
  *) printf 'Unsupported Foundry platform\n' >&2; exit 1 ;;
esac

archive="foundry_${version}_${platform}.tar.gz"
release_url="https://github.com/foundry-rs/foundry/releases/download/$version"
download_dir="$(mktemp -d "${TMPDIR:-/tmp}/hyperv-foundry.XXXXXX")"
trap 'rm -rf "$download_dir"' EXIT
curl --fail --location --retry 3 "$release_url/$archive" -o "$download_dir/$archive"
curl --fail --location --retry 3 "$release_url/${archive%.tar.gz}.sha256" -o "$download_dir/checksum"
expected="$(awk 'NR == 1 { print $1 }' "$download_dir/checksum")"
if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "$download_dir/$archive" | awk '{print $1}')"
else
  actual="$(shasum -a 256 "$download_dir/$archive" | awk '{print $1}')"
fi
if [ "$expected" != "$actual" ]; then
  printf 'Foundry release checksum mismatch\n' >&2
  exit 1
fi

tar -xzf "$download_dir/$archive" -C "$download_dir" forge anvil cast chisel
if ! check_foundry "$download_dir"; then
  printf 'The release did not contain Forge and Anvil %s.\n' "$version" >&2
  exit 1
fi
mkdir -p .tools/bin
mv "$download_dir"/{forge,anvil,cast,chisel} .tools/bin/
printf 'Installed Foundry %s in .tools/bin\n' "$version"
