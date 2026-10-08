use crate::components::{
    article_json_ld, Error, Loading, MarkdownBody, PageHead, PageMeta,
};
use crate::route::Route;
use crate::supabase::{
    fetch_article, fetch_articles_for_series, fetch_series_by_slug, fetch_series_list,
};
use dioxus::prelude::*;

const DISCLAIMER: &str = "Educational content only — not financial, investment, or tax advice. Do your own research.";

#[component]
pub fn Learn() -> Element {
    let series = use_resource(|| fetch_series_list(false, None));

    rsx! {
        PageHead {
            meta: PageMeta::website(
                "Learn — How to think about money & crypto | Jhintux",
                "Beginner-friendly lessons on money, investing frameworks, and crypto mechanics — teaching how to think, not what to buy.",
                "/learn",
            ),
        }
        main { class: "px-8 py-10 max-w-3xl mx-auto",
            p { class: "text-xs tracking-widest uppercase text-zinc-400 mb-3 dark:text-zinc-500", "Learn" }
            h1 { class: "text-4xl font-semibold tracking-tight text-zinc-900 mb-3 dark:text-zinc-100",
                "How to think about money & crypto"
            }
            p { class: "text-base text-zinc-500 leading-relaxed mb-4 max-w-2xl dark:text-zinc-400",
                "A structured series for curious beginners. Frameworks and mechanics — not tips or tickers."
            }
            p { class: "text-sm text-amber-800 bg-amber-50 border border-amber-100 rounded-lg px-3 py-2 mb-10 dark:bg-amber-500/10 dark:text-amber-200 dark:border-amber-500/20",
                "{DISCLAIMER}"
            }
            match &*series.read() {
                Some(Ok(list)) if list.is_empty() => rsx! {
                    p { class: "text-sm text-zinc-500 dark:text-zinc-400", "No series published yet. Check back soon." }
                },
                Some(Ok(list)) => rsx! {
                    div { class: "flex flex-col gap-4",
                        for s in list.clone() {
                            Link {
                                to: Route::LearnSeries { series_slug: s.slug.clone() },
                                class: "block p-5 border border-zinc-100 rounded-xl hover:border-zinc-200 hover:bg-zinc-50/50 transition-all dark:border-zinc-800 dark:hover:border-zinc-700 dark:hover:bg-zinc-900/60",
                                div { class: "flex items-center gap-2 mb-2",
                                    span { class: "text-xs uppercase tracking-widest text-zinc-400 dark:text-zinc-500", "{s.level}" }
                                    span { class: "text-xs text-zinc-300 dark:text-zinc-600", "·" }
                                    span { class: "text-xs text-zinc-400 dark:text-zinc-500", "Series" }
                                }
                                h2 { class: "text-lg font-medium text-zinc-900 mb-1 dark:text-zinc-100", "{s.title}" }
                                p { class: "text-sm text-zinc-500 leading-relaxed dark:text-zinc-400", "{s.description}" }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { Error { error: e.to_string() } },
                None => rsx! { Loading {} },
            }
        }
    }
}

#[component]
pub fn LearnSeries(series_slug: String) -> Element {
    let slug = series_slug.clone();
    let data = use_resource(move || {
        let slug = slug.clone();
        async move {
            let series = fetch_series_by_slug(slug).await?;
            let articles = fetch_articles_for_series(series.id.clone(), false, None).await?;
                    Ok::<_, dioxus::CapturedError>((series, articles))
        }
    });

    rsx! {
        main { class: "px-8 py-10 max-w-3xl mx-auto",
            match &*data.read() {
                Some(Ok((series, articles))) => {
                    let desc = series
                        .meta_description
                        .clone()
                        .unwrap_or_else(|| series.description.clone());
                    let path = format!("/learn/{}", series.slug);
                    rsx! {
                        PageHead {
                            meta: PageMeta::website(
                                format!("{} | Learn | Jhintux", series.title),
                                desc,
                                path,
                            ),
                        }
                        Link {
                            to: Route::Learn {},
                            class: "text-sm text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200",
                            "← All series"
                        }
                        h1 { class: "text-3xl font-semibold tracking-tight text-zinc-900 mt-4 mb-2 dark:text-zinc-100",
                            "{series.title}"
                        }
                        p { class: "text-base text-zinc-500 leading-relaxed mb-4 dark:text-zinc-400",
                            "{series.description}"
                        }
                        p { class: "text-sm text-amber-800 bg-amber-50 border border-amber-100 rounded-lg px-3 py-2 mb-8 dark:bg-amber-500/10 dark:text-amber-200 dark:border-amber-500/20",
                            "{DISCLAIMER}"
                        }
                        if articles.is_empty() {
                            p { class: "text-sm text-zinc-500", "No published lessons in this series yet." }
                        } else {
                            ol { class: "flex flex-col gap-2 list-none p-0 m-0",
                                for (i, a) in articles.iter().enumerate() {
                                    li {
                                        Link {
                                            to: Route::LearnArticle {
                                                series_slug: series.slug.clone(),
                                                article_slug: a.slug.clone(),
                                            },
                                            class: "flex gap-3 items-start p-4 border border-zinc-100 rounded-xl hover:border-zinc-200 hover:bg-zinc-50/50 transition-all dark:border-zinc-800 dark:hover:border-zinc-700 dark:hover:bg-zinc-900/60",
                                            span { class: "text-sm text-zinc-400 font-mono w-6 shrink-0", "{i + 1}." }
                                            div {
                                                p { class: "text-sm font-medium text-zinc-900 dark:text-zinc-100", "{a.title}" }
                                                if !a.excerpt.is_empty() {
                                                    p { class: "text-sm text-zinc-500 mt-1 dark:text-zinc-400", "{a.excerpt}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { Error { error: e.to_string() } },
                None => rsx! { Loading {} },
            }
        }
    }
}

#[component]
pub fn LearnArticle(series_slug: String, article_slug: String) -> Element {
    let series_slug_c = series_slug.clone();
    let article_slug_c = article_slug.clone();
    let data = use_resource(move || {
        fetch_article(series_slug_c.clone(), article_slug_c.clone())
    });

    // Sibling articles for prev/next
    let nav_data = use_resource({
        let series_slug = series_slug.clone();
        move || {
            let series_slug = series_slug.clone();
            async move {
                let series = fetch_series_by_slug(series_slug).await?;
                let articles = fetch_articles_for_series(series.id.clone(), false, None).await?;
                Ok::<_, dioxus::CapturedError>((series.slug, articles))
            }
        }
    });

    rsx! {
        main { class: "px-8 py-10 max-w-3xl mx-auto",
            match &*data.read() {
                Some(Ok((series, article))) => {
                    let description = article
                        .meta_description
                        .clone()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| {
                            if article.excerpt.is_empty() {
                                format!("{} — {}", article.title, series.title)
                            } else {
                                article.excerpt.clone()
                            }
                        });
                    let path = format!("/learn/{}/{}", series.slug, article.slug);
                    let json_ld = article_json_ld(
                        &article.title,
                        &description,
                        &path,
                        article.published_at.as_deref(),
                    );
                    rsx! {
                        PageHead {
                            meta: PageMeta::article(
                                format!("{} | Learn | Jhintux", article.title),
                                description,
                                path,
                                Some(json_ld),
                            ),
                        }
                        Link {
                            to: Route::LearnSeries { series_slug: series.slug.clone() },
                            class: "text-sm text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200",
                            "← {series.title}"
                        }
                        h1 { class: "text-4xl font-semibold tracking-tight text-zinc-900 mt-4 mb-2 dark:text-zinc-100",
                            "{article.title}"
                        }
                        if !article.excerpt.is_empty() {
                            p { class: "text-lg text-zinc-500 leading-relaxed mb-6 dark:text-zinc-400",
                                "{article.excerpt}"
                            }
                        }
                        p { class: "text-sm text-amber-800 bg-amber-50 border border-amber-100 rounded-lg px-3 py-2 mb-8 dark:bg-amber-500/10 dark:text-amber-200 dark:border-amber-500/20",
                            "{DISCLAIMER}"
                        }
                        MarkdownBody { markdown: article.body.clone() }
                        p { class: "text-xs text-zinc-400 mt-12 pt-6 border-t border-zinc-100 dark:border-zinc-800 dark:text-zinc-500",
                            "{DISCLAIMER}"
                        }
                        // Prev / next
                        {
                            let current = article.slug.clone();
                            match &*nav_data.read() {
                                Some(Ok((s_slug, articles))) => {
                                    let idx = articles.iter().position(|a| a.slug == current);
                                    let prev = idx.and_then(|i| i.checked_sub(1)).and_then(|i| articles.get(i));
                                    let next = idx.and_then(|i| articles.get(i + 1));
                                    rsx! {
                                        nav { class: "flex justify-between gap-4 mt-10 pt-6 border-t border-zinc-100 dark:border-zinc-800",
                                            if let Some(p) = prev {
                                                Link {
                                                    to: Route::LearnArticle {
                                                        series_slug: s_slug.clone(),
                                                        article_slug: p.slug.clone(),
                                                    },
                                                    class: "text-sm text-zinc-500 hover:text-zinc-900 dark:hover:text-zinc-100",
                                                    "← {p.title}"
                                                }
                                            } else {
                                                span {}
                                            }
                                            if let Some(n) = next {
                                                Link {
                                                    to: Route::LearnArticle {
                                                        series_slug: s_slug.clone(),
                                                        article_slug: n.slug.clone(),
                                                    },
                                                    class: "text-sm text-zinc-500 hover:text-zinc-900 dark:hover:text-zinc-100 text-right",
                                                    "{n.title} →"
                                                }
                                            }
                                        }
                                    }
                                },
                                _ => rsx! {},
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { Error { error: e.to_string() } },
                None => rsx! { Loading {} },
            }
        }
    }
}
