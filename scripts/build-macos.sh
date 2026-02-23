#!/usr/bin/env bash
set -euo pipefail

SECRETS_FILE="$(dirname "$0")/../.env.secrets"
if [[ -f "$SECRETS_FILE" ]]; then
  set -a
  source "$SECRETS_FILE"
  set +a
fi

cd "$(dirname "$0")/../apps/desktop"
pnpm tauri build
