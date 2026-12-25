use dioxus::{core::AnyhowContext, CapturedError};
use serde::{Deserialize, Serialize};
use std::future::Future;

/// Public site URL for canonical / OG tags.
pub fn site_url() -> String {
    option_env!("SITE_URL")
        .map(str::to_string)
        .or_else(|| {
            #[cfg(not(target_arch = "wasm32"))]
            {
                std::env::var("SITE_URL").ok()
            }
            #[cfg(target_arch = "wasm32")]
            {
                None
            }
        })
        .unwrap_or_else(|| "https://www.jhintux.dev".to_string())
}

fn env_or_compile(name: &str, compile_time: Option<&'static str>) -> dioxus::Result<String> {
    // Prefer values embedded by build.rs / rustc-env (required for wasm).
    if let Some(v) = compile_time {
        if !v.is_empty() {
            return Ok(v.to_string());
        }
    }
    match name {
        "SUPABASE_URL" => {
            if let Some(v) = option_env!("SUPABASE_URL") {
                if !v.is_empty() {
                    return Ok(v.to_string());
                }
            }
        }
        "SUPABASE_ANON_KEY" => {
            if let Some(v) = option_env!("SUPABASE_ANON_KEY") {
                if !v.is_empty() {
                    return Ok(v.to_string());
                }
            }
        }
        _ => {}
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(v) = std::env::var(name) {
            if !v.is_empty() {
                return Ok(v);
            }
        }
    }
    Err(anyhow::anyhow!("{name} is not set — add it to .env and rebuild").into())
}

fn supabase_url() -> dioxus::Result<String> {
    env_or_compile("SUPABASE_URL", option_env!("SUPABASE_URL"))
}

fn supabase_anon_key() -> dioxus::Result<String> {
    env_or_compile("SUPABASE_ANON_KEY", option_env!("SUPABASE_ANON_KEY"))
}

fn rest_headers(access_token: Option<&str>) -> dioxus::Result<reqwest::header::HeaderMap> {
    let key = supabase_anon_key()?;
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("apikey", key.parse().context("invalid SUPABASE_ANON_KEY")?);
    let bearer = access_token.unwrap_or(key.as_str());
    headers.insert(
        reqwest::header::AUTHORIZATION,
        format!("Bearer {bearer}")
            .parse()
            .context("invalid Authorization header")?,
    );
    headers.insert(
        reqwest::header::CONTENT_TYPE,
        "application/json".parse().unwrap(),
    );
    headers.insert("Prefer", "return=representation".parse().unwrap());
    Ok(headers)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Series {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub level: String,
    pub sort_order: i32,
    pub published: bool,
    pub meta_description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Article {
    pub id: String,
    pub series_id: String,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub body: String,
    pub sort_order: i32,
    pub published: bool,
    pub published_at: Option<String>,
    pub meta_description: Option<String>,
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub author_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ArticleInput {
    pub series_id: String,
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub body: String,
    pub sort_order: i32,
    pub published: bool,
    pub meta_description: Option<String>,
    pub cover_image_url: Option<String>,
}

async fn get_json<T: for<'de> Deserialize<'de>>(
    path_and_query: &str,
    access_token: Option<&str>,
) -> dioxus::Result<T> {
    let url = format!("{}/rest/v1/{path_and_query}", supabase_url()?);
    let response = reqwest::Client::new()
        .get(&url)
        .headers(rest_headers(access_token)?)
        .send()
        .await
        .context("Supabase request failed")?
        .error_for_status()
        .context("Supabase returned an error status")?;
    Ok(response
        .json::<T>()
        .await
        .context("Failed to parse Supabase JSON")?)
}

pub fn fetch_series_list(
    include_unpublished: bool,
    access_token: Option<String>,
) -> impl Future<Output = dioxus::Result<Vec<Series>>> {
    async move {
        let filter = if include_unpublished {
            "select=*&order=sort_order.asc"
        } else {
            "select=*&published=eq.true&order=sort_order.asc"
        };
        get_json::<Vec<Series>>(&format!("series?{filter}"), access_token.as_deref()).await
    }
}

pub fn fetch_series_by_slug(slug: String) -> impl Future<Output = dioxus::Result<Series>> {
    async move {
        let rows = get_json::<Vec<Series>>(
            &format!("series?slug=eq.{slug}&published=eq.true&select=*&limit=1"),
            None,
        )
        .await?;
        Ok(rows.into_iter().next().context("Series not found")?)
    }
}

pub fn fetch_articles_for_series(
    series_id: String,
    include_unpublished: bool,
    access_token: Option<String>,
) -> impl Future<Output = dioxus::Result<Vec<Article>>> {
    async move {
        let filter = if include_unpublished {
            format!("select=*&series_id=eq.{series_id}&order=sort_order.asc")
        } else {
            format!(
                "select=*&series_id=eq.{series_id}&published=eq.true&order=sort_order.asc"
            )
        };
        get_json::<Vec<Article>>(&format!("articles?{filter}"), access_token.as_deref()).await
    }
}

/// A lesson with what its page needs. `prev` and `next` are `(slug, title)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lesson {
    pub series: Series,
    pub article: Article,
    pub prev: Option<(String, String)>,
    pub next: Option<(String, String)>,
}

pub async fn fetch_lesson(series_slug: String, article_slug: String) -> dioxus::Result<Lesson> {
    let series = fetch_series_by_slug(series_slug).await?;
    let mut articles = fetch_articles_for_series(series.id.clone(), false, None).await?;
    let index = articles
        .iter()
        .position(|a| a.slug == article_slug)
        .context("Article not found")?;
    let link = |a: &Article| (a.slug.clone(), a.title.clone());
    let prev = index.checked_sub(1).and_then(|i| articles.get(i)).map(link);
    let next = articles.get(index + 1).map(link);
    Ok(Lesson { series, article: articles.swap_remove(index), prev, next })
}

/// Whether any lesson is publicly readable: published, in a published series.
pub async fn has_published_articles() -> dioxus::Result<bool> {
    let rows = get_json::<Vec<serde_json::Value>>(
        "articles?select=id,series!inner(id)&published=eq.true&series.published=eq.true&limit=1",
        None,
    )
    .await?;
    Ok(!rows.is_empty())
}

pub fn fetch_all_articles_admin(
    access_token: String,
) -> impl Future<Output = dioxus::Result<Vec<Article>>> {
    async move {
        get_json::<Vec<Article>>(
            "articles?select=*&order=updated_at.desc",
            Some(&access_token),
        )
        .await
    }
}

pub fn fetch_article_by_id(
    id: String,
    access_token: String,
) -> impl Future<Output = dioxus::Result<Article>> {
    async move {
        let rows = get_json::<Vec<Article>>(
            &format!("articles?id=eq.{id}&select=*&limit=1"),
            Some(&access_token),
        )
        .await?;
        Ok(rows.into_iter().next().context("Article not found")?)
    }
}

pub fn create_article(
    input: ArticleInput,
    access_token: String,
) -> impl Future<Output = dioxus::Result<Article>> {
    async move {
        let url = format!("{}/rest/v1/articles", supabase_url()?);
        let rows = reqwest::Client::new()
            .post(&url)
            .headers(rest_headers(Some(&access_token))?)
            .json(&input)
            .send()
            .await
            .context("Failed to create article")?
            .error_for_status()
            .context("Create article rejected")?
            .json::<Vec<Article>>()
            .await
            .context("Failed to parse created article")?;
        Ok(rows.into_iter()
            .next()
            .context("No article returned after create")?)
    }
}

pub fn update_article(
    id: String,
    input: ArticleInput,
    access_token: String,
) -> impl Future<Output = dioxus::Result<Article>> {
    async move {
        let url = format!("{}/rest/v1/articles?id=eq.{id}", supabase_url()?);
        let rows = reqwest::Client::new()
            .patch(&url)
            .headers(rest_headers(Some(&access_token))?)
            .json(&input)
            .send()
            .await
            .context("Failed to update article")?
            .error_for_status()
            .context("Update article rejected")?
            .json::<Vec<Article>>()
            .await
            .context("Failed to parse updated article")?;
        Ok(rows.into_iter()
            .next()
            .context("No article returned after update")?)
    }
}

/// Paths for SSG / sitemap: `/learn`, `/learn/:series`, `/learn/:series/:article`
#[allow(dead_code)] // used from `static_routes` server fn during SSG builds
pub fn fetch_all_static_paths() -> impl Future<Output = dioxus::Result<Vec<String>>> {
    async move {
        let mut paths = vec!["/learn".to_string()];
        let series = fetch_series_list(false, None).await?;
        for s in &series {
            paths.push(format!("/learn/{}", s.slug));
            let articles = fetch_articles_for_series(s.id.clone(), false, None).await?;
            for a in articles {
                paths.push(format!("/learn/{}/{}", s.slug, a.slug));
            }
        }
        Ok(paths)
    }
}

#[derive(Deserialize)]
struct AuthSession {
    access_token: String,
    refresh_token: Option<String>,
    #[allow(dead_code)]
    expires_in: Option<u64>,
}

#[derive(Serialize)]
struct PasswordLoginBody<'a> {
    email: &'a str,
    password: &'a str,
}

/// Sign in with email + password (create the user in the Supabase dashboard).
pub async fn sign_in_with_password(
    email: &str,
    password: &str,
) -> dioxus::Result<(String, Option<String>)> {
    let url = format!(
        "{}/auth/v1/token?grant_type=password",
        supabase_url()?
    );
    let response = reqwest::Client::new()
        .post(&url)
        .headers(rest_headers(None)?)
        .json(&PasswordLoginBody { email, password })
        .send()
        .await
        .context("Failed to sign in")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(anyhow::anyhow!("Sign in rejected ({status}): {body}").into());
    }

    let session = response
        .json::<AuthSession>()
        .await
        .context("Failed to parse auth session")?;
    Ok((session.access_token, session.refresh_token))
}

// silence unused import if CapturedError only used via dioxus::Result
#[allow(dead_code)]
fn _assert_captured(_: CapturedError) {}
