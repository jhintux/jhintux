#!/usr/bin/env bash
# Apply pending SQL migrations in supabase/migrations/ to the remote DB.
#
# Prerequisites:
#   - supabase CLI: https://supabase.com/docs/guides/cli
#   - .env with SUPABASE_DB_URL (see .env.example)
#
# Usage (from repo root):
#   ./scripts/migrate.sh
#   ./scripts/migrate.sh --dry-run
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

ENV_FILE="${ENV_FILE:-$ROOT/.env}"
if [[ -f "$ENV_FILE" ]]; then
  set -a
  # shellcheck disable=SC1090
  source "$ENV_FILE"
  set +a
else
  echo "Missing $ENV_FILE — copy .env.example to .env and set SUPABASE_DB_URL" >&2
  exit 1
fi

if [[ -z "${SUPABASE_DB_URL:-}" ]]; then
  echo "SUPABASE_DB_URL is required in .env" >&2
  echo "Dashboard → Project Settings → Database → Connection string (URI)." >&2
  echo "Use the Session mode URI; percent-encode special characters in the password." >&2
  exit 1
fi

if ! command -v supabase >/dev/null 2>&1; then
  echo "supabase CLI not found. Install: brew install supabase/tap/supabase" >&2
  exit 1
fi

EXTRA_ARGS=()
for arg in "$@"; do
  case "$arg" in
    --dry-run) EXTRA_ARGS+=(--dry-run) ;;
    --include-all) EXTRA_ARGS+=(--include-all) ;;
    -h|--help)
      echo "Usage: $0 [--dry-run] [--include-all]"
      exit 0
      ;;
    *)
      echo "Unknown flag: $arg" >&2
      echo "Usage: $0 [--dry-run] [--include-all]" >&2
      exit 1
      ;;
  esac
done

echo "Pushing migrations from supabase/migrations/ …"
exec supabase db push --db-url "$SUPABASE_DB_URL" --yes ${EXTRA_ARGS[@]+"${EXTRA_ARGS[@]}"}
