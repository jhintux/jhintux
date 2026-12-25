use crate::auth_store::{clear_session, get_access_token};
use crate::components::{Error, Loading, PageHead, PageMeta};
use crate::route::Route;
use crate::supabase::{fetch_all_articles_admin, fetch_series_list, Article, Series};
use dioxus::core::AnyhowContext;
use dioxus::prelude::*;

#[component]
pub fn AdminLearn() -> Element {
    let nav = use_navigator();
    let token = use_signal(|| get_access_token());

    use_effect(move || {
        if token().is_none() {
            nav.push(Route::AdminLogin {});
        }
    });

    let articles = use_resource({
        let token = token.clone();
        move || {
            let t = token();
            async move {
                let access = t.context("Not authenticated")?;
                fetch_all_articles_admin(access).await
            }
        }
    });

    let series = use_resource({
        let token = token.clone();
        move || {
            let t = token();
            async move {
                let access = t;
                fetch_series_list(true, access).await
            }
        }
    });

    rsx! {
        PageHead { meta: PageMeta::admin("Learn Admin | Jhintux") }
        div { class: "flex items-center justify-between mb-6 gap-4 flex-wrap",
            h1 { class: "text-2xl font-semibold", "Articles" }
            div { class: "flex gap-2",
                Link {
                    to: Route::AdminLearnNew {},
                    class: "text-sm px-4 py-2 bg-zinc-900 text-white rounded-lg dark:bg-zinc-100 dark:text-zinc-900",
                    "New article"
                }
                button {
                    class: "text-sm px-4 py-2 border border-zinc-200 rounded-lg dark:border-zinc-700",
                    onclick: move |_| {
                        clear_session();
                        nav.push(Route::AdminLogin {});
                    },
                    "Sign out"
                }
            }
        }
        match (&*articles.read(), &*series.read()) {
            (Some(Ok(arts)), Some(Ok(series_list))) => rsx! {
                ArticleTable { articles: arts.clone(), series: series_list.clone() }
            },
            (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! { Error { error: e.to_string() } },
            _ => rsx! { Loading {} },
        }
    }
}

#[component]
fn ArticleTable(articles: Vec<Article>, series: Vec<Series>) -> Element {
    let series_title = move |id: &str| -> String {
        series
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.title.clone())
            .unwrap_or_else(|| id.to_string())
    };

    if articles.is_empty() {
        return rsx! {
            p { class: "text-sm text-zinc-500",
                "No articles yet. Create your first lesson."
            }
        };
    }

    rsx! {
        div { class: "flex flex-col gap-2",
            for a in articles {
                div {
                    key: "{a.id}",
                    class: "flex flex-col sm:flex-row sm:items-center justify-between gap-2 p-4 border border-zinc-200 rounded-xl bg-white dark:bg-zinc-900 dark:border-zinc-800",
                    div {
                        p { class: "text-sm font-medium", "{a.title}" }
                        p { class: "text-xs text-zinc-400 mt-1",
                            "{series_title(&a.series_id)} · /{a.slug}"
                        }
                    }
                    div { class: "flex items-center gap-3",
                        span {
                            class: if a.published {
                                "text-xs px-2 py-0.5 rounded-md bg-emerald-50 text-emerald-700 border border-emerald-100 dark:bg-emerald-500/15 dark:text-emerald-300 dark:border-emerald-500/30"
                            } else {
                                "text-xs px-2 py-0.5 rounded-md bg-zinc-100 text-zinc-500 border border-zinc-200 dark:bg-zinc-800 dark:text-zinc-400 dark:border-zinc-700"
                            },
                            if a.published { "published" } else { "draft" }
                        }
                        Link {
                            to: Route::AdminLearnEdit { id: a.id.clone() },
                            class: "text-sm text-blue-600 dark:text-blue-400",
                            "Edit"
                        }
                    }
                }
            }
        }
    }
}
