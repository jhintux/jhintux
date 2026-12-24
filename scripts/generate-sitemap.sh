#!/usr/bin/env bash
# Regenerates assets/sitemap.xml from published learn content in Supabase.
# Usage:
#   export SUPABASE_URL=...
#   export SUPABASE_ANON_KEY=...
#   export SITE_URL=https://www.jhintux.dev
#   ./scripts/generate-sitemap.sh
set -euo pipefail

SITE_URL="${SITE_URL:-https://www.jhintux.dev}"
SITE_URL="${SITE_URL%/}"
OUT="${1:-assets/sitemap.xml}"

if [[ -z "${SUPABASE_URL:-}" || -z "${SUPABASE_ANON_KEY:-}" ]]; then
  echo "SUPABASE_URL and SUPABASE_ANON_KEY are required" >&2
  exit 1
fi

export SITE_URL SUPABASE_URL SUPABASE_ANON_KEY

python3 - "$OUT" <<'PY'
import json, os, sys, urllib.request

out = sys.argv[1]
site = os.environ["SITE_URL"].rstrip("/")
supabase = os.environ["SUPABASE_URL"].rstrip("/")
key = os.environ["SUPABASE_ANON_KEY"]

def get(path: str):
    req = urllib.request.Request(
        f"{supabase}/rest/v1/{path}",
        headers={"apikey": key, "Authorization": f"Bearer {key}"},
    )
    with urllib.request.urlopen(req) as r:
        return json.load(r)

urls = [f"{site}{path}" for path in ("/", "/projects", "/experience", "/tils", "/learn")]
series = get("series?select=id,slug&published=eq.true&order=sort_order.asc")
for s in series:
    urls.append(f"{site}/learn/{s['slug']}")
    articles = get(
        f"articles?select=slug&series_id=eq.{s['id']}&published=eq.true&order=sort_order.asc"
    )
    for a in articles:
        urls.append(f"{site}/learn/{s['slug']}/{a['slug']}")

lines = [
    '<?xml version="1.0" encoding="UTF-8"?>',
    '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">',
]
for u in urls:
    lines.append(f"  <url><loc>{u}</loc></url>")
lines.append("</urlset>")
lines.append("")

with open(out, "w", encoding="utf-8") as f:
    f.write("\n".join(lines))
print(f"Wrote {out} ({len(urls)} urls)")
PY
