# Deferred: Contentful → Supabase for projects & TILs

This is **intentionally not done** in the learn-first rollout.

## Keep for now

- [`src/contentful.rs`](../src/contentful.rs) continues to power home-page projects and TILs
- Learn content lives only in Supabase (`series`, `articles`)

## When to migrate

Unify the CMS when you want one admin for portfolio + learn, or when Contentful free limits become an issue.

## Suggested steps later

1. Add `projects` and `tils` tables (with `slug`, `meta_description`, optional `contentful_id`)
2. Export Contentful entries → insert into Supabase
3. Replace fetch call sites in `home.rs` / `tils.rs` / `projects.rs`
4. Delete `src/contentful.rs` and rotate any exposed tokens
5. Optionally extend `/admin` for projects/TILs
