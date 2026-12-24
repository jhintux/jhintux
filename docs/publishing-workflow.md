# Publishing workflow

## One-time setup

### 1. Supabase project

1. Create a project at [supabase.com/dashboard](https://supabase.com/dashboard)
2. Copy [`.env.example`](../.env.example) → `.env` and fill `SUPABASE_URL`, `SUPABASE_ANON_KEY`, and `SUPABASE_DB_URL` (Database → Connection string → URI)
3. Apply schema: `./scripts/migrate.sh` (requires [Supabase CLI](https://supabase.com/docs/guides/cli); use `--dry-run` first if you want)
4. Authentication → Providers → enable **Email**, and turn **off** “Confirm email” if you create users manually (avoids magic-link / OTP email limits)
5. Authentication → Users → **Add user** → create your admin with email + password (Auto Confirm User)
6. Make yourself an admin. Dashboard → SQL Editor (without this the admin panel shows nothing and cannot save):

   ```sql
   insert into private.admins (user_id)
   select id from auth.users where email = 'you@example.com';
   ```
7. Authentication → Sign In / Providers → turn **off** "Allow new users to sign up". Only listed admins can write, but nobody else needs an account.
8. Add `SUPABASE_URL`, `SUPABASE_ANON_KEY`, and `SITE_URL` in **Vercel → Project → Settings → Environment Variables** (Production + Preview) — do **not** put `SUPABASE_DB_URL` on Vercel

### 2. Vercel Deploy Hook (auto-rebuild on publish)

1. Vercel → Project → **Settings → Git → Deploy Hooks**
2. Create hook: name `supabase-content-publish`, branch `main`
3. Copy the hook URL

### 3. Supabase Database Webhooks

Supabase → **Database → Webhooks** → Create:

| Name | Table | Events | HTTP |
|------|-------|--------|------|
| `rebuild-on-article-publish` | `articles` | INSERT, UPDATE | POST → Vercel Deploy Hook URL |
| `rebuild-on-series-publish` | `series` | INSERT, UPDATE | POST → Vercel Deploy Hook URL |

**Draft tip:** keep `published = false` while editing so you do not trigger rebuilds. Set `published = true` only when ready.

Optional filter: only fire when `published` is true (configure in webhook payload conditions if available).

### 4. Local env

```bash
cp .env.example .env
# fill SUPABASE_URL, SUPABASE_ANON_KEY, SUPABASE_DB_URL, SITE_URL
./scripts/migrate.sh
```

For SSG / production builds, ensure `SUPABASE_URL` / `SUPABASE_ANON_KEY` / `SITE_URL` are available as environment variables (Vercel injects them at build time). Keep `SUPABASE_DB_URL` local-only.

---

## Day-to-day: write a lesson

1. Open `/admin-login` (not linked in the public nav)
2. Sign in with the email and password you created in Supabase Auth
3. **New article** → pick series, title, slug, excerpt, meta description
4. Write the body in **Markdown** (preview on the right)
5. **Save draft** — no site rebuild
6. **Publish** — sets `published = true` → webhook → Vercel runs `dx bundle --web --ssg`
7. Wait ~2–5 minutes, then verify:
   - Page loads at `/learn/{series}/{slug}`
   - View Source shows `<title>` and `og:description`
   - [opengraph.xyz](https://www.opengraph.xyz/) shows the preview

### Regenerate sitemap locally (optional)

```bash
./scripts/generate-sitemap.sh
```

Vercel builds also copy `assets/sitemap.xml` and `assets/robots.txt` into the static output. Prefer regenerating the sitemap after publishing a batch of articles (or as a CI step before deploy).

---

## What does not auto-redeploy

- Rust / UI code changes → `git push`
- Env var changes → redeploy from Vercel dashboard
- Unpublished drafts → no public page until Publish

---

## Unpublish

1. Edit article in `/admin-learn`
2. Save as draft (`published = false`) or set published false and update
3. Trigger rebuild (webhook on UPDATE) so SSG + sitemap drop the page
