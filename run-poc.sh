#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

cargo test -q --test coin_vault_reload_poc

echo ""
echo "OK: PoC tests passed"
