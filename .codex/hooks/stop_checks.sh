#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
retry="$(jq -r '.stop_hook_active == true')"
if bash "$repo_root/scripts/verify-fast.sh" >&2; then
  printf '{}\n'
elif [ "$retry" = true ]; then
  printf '%s\n' '{"systemMessage":"Fast checks still fail. Report the outstanding failure."}'
else
  printf '%s\n' '{"decision":"block","reason":"Fast checks failed. Run bash scripts/verify-fast.sh and fix the failure."}'
fi
