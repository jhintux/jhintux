#!/usr/bin/env bash
# Apply pending SQL migrations in supabase/migrations/ to the remote DB.
#
# Prerequisites:
#   - supabase CLI: https://supabase.com/docs/guides/cli
#   - the project linked (`supabase link --project-ref <ref>`), or SUPABASE_DB_URL in .env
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

# Without a connection string, use the project linked with `supabase link`.
if [[ -n "${SUPABASE_DB_URL:-}" ]]; then
  TARGET=(--db-url "$SUPABASE_DB_URL")
elif [[ -s supabase/.temp/project-ref ]]; then
  TARGET=(--linked)
  echo "Using the linked project $(cat supabase/.temp/project-ref)"
else
  echo "Link the project first: supabase link --project-ref <ref>" >&2
  echo "Or set SUPABASE_DB_URL in .env (Dashboard → Connect → Session mode URI)." >&2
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
exec supabase db push "${TARGET[@]}" --yes ${EXTRA_ARGS[@]+"${EXTRA_ARGS[@]}"}
