#!/usr/bin/env bash
# Build the static site. Vercel runs this (see vercel.json); it also works locally.
# Any failure stops the deployment, so the version already online stays up.
#
# Needs SUPABASE_URL and SUPABASE_ANON_KEY (environment or .env). SITE_URL is optional.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

DX_VERSION=0.7.5
RUST_VERSION=1.99.1
WEB_DIR=target/dx/jhintux/release/web
PUBLIC_DIR=$WEB_DIR/public
PORT="${PRERENDER_PORT:-9999}"

fail() {
  echo "error: $*" >&2
  exit 1
}

# Same rule as build.rs: the environment wins, then .env.
for key in SUPABASE_URL SUPABASE_ANON_KEY SITE_URL; do
  if [[ -z "${!key:-}" && -f .env ]]; then
    value="$(sed -n "s/^$key=//p" .env | tail -1 | tr -d "\"'")"
    export "$key=$value"
  fi
done
export SITE_URL="${SITE_URL:-https://www.jhintux.dev}"
[[ -n "${SUPABASE_URL:-}" ]] || fail "SUPABASE_URL is not set"
[[ -n "${SUPABASE_ANON_KEY:-}" ]] || fail "SUPABASE_ANON_KEY is not set"
# Both end up in files anyone can download, so refuse a database password or a secret key.
[[ "$SUPABASE_URL" =~ ^https?://[^@]+$ ]] ||
  fail "SUPABASE_URL must be the project URL (https://<ref>.supabase.co), not the database one"
python3 - <<'PY' || fail "SUPABASE_ANON_KEY must be the publishable key, not a secret one"
import base64, os, sys
key = os.environ["SUPABASE_ANON_KEY"]
payload = key.split(".")[1] if key.count(".") == 2 else ""
role = base64.urlsafe_b64decode(payload + "=" * (-len(payload) % 4))
sys.exit(key.startswith("sb_secret_") or b"service_role" in role)
PY

echo "==> Listing published pages for $SITE_URL"
sitemap="$(mktemp)"
server_pid=""
cleanup() {
  rm -f "$sitemap"
  [[ -z "$server_pid" ]] || kill "$server_pid" 2>/dev/null || true
}
trap cleanup EXIT
./scripts/generate-sitemap.sh "$sitemap" ||
  fail "could not read lessons from Supabase (are the migrations applied?)"

export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v rustup >/dev/null; then
  echo "==> Installing Rust $RUST_VERSION"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs |
    sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION"
fi
rustup target add wasm32-unknown-unknown

# The published Linux binary of dx needs a newer glibc than Vercel's image has, so it is
# compiled there. Vercel keeps .vercel/cache between builds: only the first one pays for it.
dx_root="$PWD/.vercel/cache/dx-$DX_VERSION"
export PATH="$dx_root/bin:$PATH"
if ! dx --version 2>/dev/null | grep -qF "dioxus $DX_VERSION "; then
  echo "==> Compiling dx $DX_VERSION"
  # Optimizing dx itself would cost more than it saves.
  CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_LTO=off \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_TARGET_DIR="$(mktemp -d)" \
    cargo install dioxus-cli --version "$DX_VERSION" --locked --root "$dx_root"
fi

echo "==> Building"
rm -rf "$PUBLIC_DIR" # pages of lessons that are no longer published
# wasm-opt crashes on debug symbols, and dx then ships the unoptimized file.
dx bundle --web --release --debug-symbols false

# dx 0.7.5 cannot do this part: `dx bundle --ssg` skips it, and `dx build --ssg` may render
# before the web build is ready, which leaves pages without their script.
echo "==> Prerendering"
base="http://127.0.0.1:$PORT"
IP=127.0.0.1 PORT="$PORT" "$WEB_DIR/server" &
server_pid=$!
routes="$(curl -sS --fail-with-body --retry 20 --retry-delay 1 --retry-connrefused \
  -X POST -H 'Content-Type: application/json' -d '{}' "$base/api/static_routes")" ||
  fail "could not list the routes: $routes"
kill -0 "$server_pid" 2>/dev/null || fail "the server stopped; is port $PORT in use?"
# The server writes each page it renders to $PUBLIC_DIR.
python3 -c 'import json, sys; print("\n".join(json.load(sys.stdin)))' <<<"$routes" |
  while read -r route; do
    curl -sS --fail -o /dev/null -H 'Accept: text/html' "$base$route" || fail "could not render $route"
  done
kill "$server_pid"
server_pid=""

cp assets/robots.txt "$PUBLIC_DIR/"
cp "$sitemap" "$PUBLIC_DIR/sitemap.xml"

echo "==> Checking the result"
while read -r url; do
  page="$PUBLIC_DIR${url#"${SITE_URL%/}"}"
  [[ -s "${page%/}/index.html" ]] || fail "missing page: $url"
done < <(sed -n 's:.*<loc>\(.*\)</loc>.*:\1:p' "$sitemap")
[[ -s "$PUBLIC_DIR/tils/_til/index.html" ]] || fail "missing page: /tils/_til"
while read -r page; do
  grep -q '<script type="module"' "$page" || fail "page without its script: $page"
  ! grep -q "COULD NOT LOAD THIS SECTION" "$page" || fail "page has an error: $page"
done < <(find "$PUBLIC_DIR" -name index.html)

echo "Built $(find "$PUBLIC_DIR" -name index.html | wc -l | tr -d ' ') pages in $PUBLIC_DIR"
