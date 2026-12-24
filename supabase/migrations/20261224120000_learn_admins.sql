-- Learn: only listed admins can read drafts or write.
-- Before this, any user signed in to the project could edit and publish.
--
-- After applying it, add yourself (Dashboard → SQL Editor):
--   insert into private.admins (user_id)
--   select id from auth.users where email = 'you@example.com';
-- Until then nobody can use the admin panel; published lessons stay public.

-- Not exposed by the REST API, unlike `public`.
create schema if not exists private;

create table if not exists private.admins (
  user_id uuid primary key references auth.users (id) on delete cascade,
  created_at timestamptz not null default now()
);

alter table private.admins enable row level security;
revoke all on private.admins from public, anon, authenticated;

-- Runs as its owner, so callers can ask "am I an admin?" without reading the list.
create or replace function private.is_admin()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select exists (
    select 1 from private.admins where user_id = (select auth.uid())
  );
$$;

revoke all on function private.is_admin() from public, anon;
grant usage on schema private to authenticated;
grant execute on function private.is_admin() to authenticated;

-- Table privileges. Row level security then decides which rows.
-- `revoke all` also removes TRUNCATE, which row level security does not cover.
revoke all on public.series, public.articles from anon, authenticated;
grant usage on schema public to anon, authenticated;
grant select on public.series, public.articles to anon, authenticated;
grant insert, update, delete on public.series, public.articles to authenticated;

drop policy if exists "authenticated read series" on public.series;
drop policy if exists "authenticated write series" on public.series;
drop policy if exists "authenticated read articles" on public.articles;
drop policy if exists "authenticated write articles" on public.articles;

-- Signed-in visitors see what the public sees.
drop policy if exists "authenticated read published series" on public.series;
create policy "authenticated read published series"
  on public.series for select to authenticated
  using (published = true);

drop policy if exists "authenticated read published articles" on public.articles;
create policy "authenticated read published articles"
  on public.articles for select to authenticated
  using (published = true);

drop policy if exists "admins manage series" on public.series;
create policy "admins manage series"
  on public.series for all to authenticated
  using ((select private.is_admin())) with check ((select private.is_admin()));

drop policy if exists "admins manage articles" on public.articles;
create policy "admins manage articles"
  on public.articles for all to authenticated
  using ((select private.is_admin())) with check ((select private.is_admin()));
