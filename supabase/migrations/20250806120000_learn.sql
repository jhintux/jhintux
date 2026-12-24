-- Learn series + articles (markdown body)
-- Public read: published = true
-- Authenticated write: admin UI via Supabase Auth

create extension if not exists "pgcrypto";

create table if not exists public.series (
  id uuid primary key default gen_random_uuid(),
  slug text not null unique,
  title text not null,
  description text not null default '',
  level text not null default 'beginner',
  sort_order integer not null default 0,
  published boolean not null default false,
  meta_description text,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);

create table if not exists public.articles (
  id uuid primary key default gen_random_uuid(),
  series_id uuid not null references public.series (id) on delete cascade,
  slug text not null,
  title text not null,
  excerpt text not null default '',
  body text not null default '', -- raw markdown
  sort_order integer not null default 0,
  published boolean not null default false,
  published_at timestamptz,
  meta_description text,
  cover_image_url text,
  author_id uuid references auth.users (id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  unique (series_id, slug)
);

create index if not exists articles_series_id_idx on public.articles (series_id);
create index if not exists articles_published_idx on public.articles (published);
create index if not exists series_published_idx on public.series (published);

create or replace function public.set_updated_at()
returns trigger
language plpgsql
as $$
begin
  new.updated_at = now();
  return new;
end;
$$;

drop trigger if exists series_set_updated_at on public.series;
create trigger series_set_updated_at
  before update on public.series
  for each row execute function public.set_updated_at();

drop trigger if exists articles_set_updated_at on public.articles;
create trigger articles_set_updated_at
  before update on public.articles
  for each row execute function public.set_updated_at();

-- When publishing, stamp published_at if empty
create or replace function public.set_article_published_at()
returns trigger
language plpgsql
as $$
begin
  if new.published = true and (old.published is distinct from true) then
    new.published_at = coalesce(new.published_at, now());
  end if;
  return new;
end;
$$;

drop trigger if exists articles_set_published_at on public.articles;
create trigger articles_set_published_at
  before update on public.articles
  for each row execute function public.set_article_published_at();

alter table public.series enable row level security;
alter table public.articles enable row level security;

-- Public (anon): read published only
drop policy if exists "anon read published series" on public.series;
create policy "anon read published series"
  on public.series for select to anon
  using (published = true);

drop policy if exists "anon read published articles" on public.articles;
create policy "anon read published articles"
  on public.articles for select to anon
  using (published = true);

-- Authenticated admin: full access
drop policy if exists "authenticated read series" on public.series;
create policy "authenticated read series"
  on public.series for select to authenticated
  using (true);

drop policy if exists "authenticated write series" on public.series;
create policy "authenticated write series"
  on public.series for all to authenticated
  using (true) with check (true);

drop policy if exists "authenticated read articles" on public.articles;
create policy "authenticated read articles"
  on public.articles for select to authenticated
  using (true);

drop policy if exists "authenticated write articles" on public.articles;
create policy "authenticated write articles"
  on public.articles for all to authenticated
  using (true) with check (true);

-- Seed starter series (unpublished until you publish via admin)
insert into public.series (slug, title, description, level, sort_order, published, meta_description)
values
  (
    'money-basics',
    'How money actually works',
    'Foundations for curious beginners: what money is, inflation, and how to think about value.',
    'beginner',
    1,
    true,
    'Learn how money works — inflation, value, and the foundations of financial thinking.'
  ),
  (
    'investing-frameworks',
    'Frameworks for beginners',
    'Mental models for risk, time horizon, diversification, and emotional traps.',
    'beginner',
    2,
    false,
    'Beginner investing frameworks: risk, diversification, and how to think — not what to buy.'
  ),
  (
    'crypto-decoded',
    'Crypto mechanics without hype',
    'Wallets, keys, and what blockchain actually solves — mechanics, not marketing.',
    'beginner',
    3,
    false,
    'Decode crypto mechanics: wallets, keys, and the problems blockchains try to solve.'
  ),
  (
    'evaluate-anything',
    'How to evaluate ideas and spot red flags',
    'Due diligence habits, scam patterns, and frameworks for evaluating claims.',
    'beginner',
    4,
    false,
    'Learn how to evaluate investments and crypto claims — red flags, diligence, and clear thinking.'
  )
on conflict (slug) do nothing;
