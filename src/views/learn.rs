use crate::components::{
    article_json_ld, Error, Loading, MarkdownBody, PageHead, PageMeta, TEXT_LINK_CLASS,
};
use crate::route::Route;
use crate::supabase::{
    fetch_article, fetch_articles_for_series, fetch_series_by_slug, fetch_series_list,
};
use dioxus::prelude::*;

const DISCLAIMER: &str = "Educational content only — not financial, investment, or tax advice. Do your own research.";

/// Same page frame as a TIL, without its own `main`: the layout already provides one.
const PAGE_CLASS: &str = "mx-auto box-content flex max-w-3xl flex-col gap-8 px-6 py-12 md:px-[72px]";
const EYEBROW_CLASS: &str =
    "font-brand-mono text-base font-semibold uppercase tracking-[2.4px] text-forest";
const HEADLINE_CLASS: &str =
    "font-display text-[32px] font-extrabold leading-none text-ink sm:text-[48px]";
const DESCRIPTION_CLASS: &str = "font-display text-[22px] font-normal leading-snug text-forest";
const META_CLASS: &str =
    "font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-forest";
const CARD_CLASS: &str = "group rounded-xl border border-clay bg-paper p-5";
const CARD_TITLE_CLASS: &str = "font-display text-xl font-extrabold leading-snug text-ink group-hover:underline group-hover:decoration-ember group-hover:decoration-2 group-hover:underline-offset-4";

#[component]
fn Disclaimer() -> Element {
    rsx! {
        p { class: "rounded-xl bg-sand p-5 font-display text-base text-ink", "{DISCLAIMER}" }
    }
}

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
        div { class: PAGE_CLASS,
            p { class: EYEBROW_CLASS, "Learn" }
            h1 { class: HEADLINE_CLASS,
                "How to think about money & crypto"
            }
            p { class: DESCRIPTION_CLASS,
                "A structured series for curious beginners. Frameworks and mechanics — not tips or tickers."
            }
            Disclaimer {}
            match &*series.read() {
                Some(Ok(list)) if list.is_empty() => rsx! {
                    p { class: DESCRIPTION_CLASS, "No series published yet. Check back soon." }
                },
                Some(Ok(list)) => rsx! {
                    div { class: "flex flex-col gap-4",
                        for s in list.clone() {
                            Link {
                                to: Route::LearnSeries { series_slug: s.slug.clone() },
                                class: "{CARD_CLASS} flex flex-col gap-3",
                                p { class: META_CLASS, "{s.level} · Series" }
                                h2 { class: CARD_TITLE_CLASS, "{s.title}" }
                                p { class: "font-display text-base text-forest", "{s.description}" }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { Error { error: e.to_string(), inline: true } },
                None => rsx! { Loading { inline: true } },
            }
        }
    }
}

#[component]
pub fn LearnSeries(series_slug: String) -> Element {
    let data = use_resource(use_reactive!(|series_slug| async move {
        let series = fetch_series_by_slug(series_slug).await?;
        let articles = fetch_articles_for_series(series.id.clone(), false, None).await?;
        Ok::<_, dioxus::CapturedError>((series, articles))
    }));

    rsx! {
        div { class: PAGE_CLASS,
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
                            class: "w-fit {TEXT_LINK_CLASS}",
                            "← All series"
                        }
                        h1 { class: HEADLINE_CLASS,
                            "{series.title}"
                        }
                        p { class: DESCRIPTION_CLASS,
                            "{series.description}"
                        }
                        Disclaimer {}
                        if articles.is_empty() {
                            p { class: DESCRIPTION_CLASS, "No published lessons in this series yet." }
                        } else {
                            ol { class: "flex flex-col gap-2 list-none p-0 m-0",
                                for (i, a) in articles.iter().enumerate() {
                                    li {
                                        Link {
                                            to: Route::LearnArticle {
                                                series_slug: series.slug.clone(),
                                                article_slug: a.slug.clone(),
                                            },
                                            class: "{CARD_CLASS} flex items-baseline gap-4",
                                            span { class: "shrink-0 font-brand-mono text-[15px] font-semibold text-forest", "{i + 1}." }
                                            div {
                                                p { class: CARD_TITLE_CLASS, "{a.title}" }
                                                if !a.excerpt.is_empty() {
                                                    p { class: "mt-1 font-display text-base text-forest", "{a.excerpt}" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! { Error { error: e.to_string(), inline: true } },
                None => rsx! { Loading { inline: true } },
            }
        }
    }
}

#[component]
pub fn LearnArticle(series_slug: String, article_slug: String) -> Element {
    // Prev/next stay on this route, so the fetches must follow the props.
    let nav_slug = series_slug.clone();
    let data = use_resource(use_reactive!(|series_slug, article_slug| fetch_article(
        series_slug,
        article_slug
    )));

    // Sibling articles for prev/next
    let nav_data = use_resource(use_reactive!(|nav_slug| async move {
        let series = fetch_series_by_slug(nav_slug).await?;
        let articles = fetch_articles_for_series(series.id.clone(), false, None).await?;
        Ok::<_, dioxus::CapturedError>((series.slug, articles))
    }));

    rsx! {
        div { class: PAGE_CLASS,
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
                            class: "w-fit {TEXT_LINK_CLASS}",
                            "← {series.title}"
                        }
                        h1 { class: HEADLINE_CLASS,
                            "{article.title}"
                        }
                        if !article.excerpt.is_empty() {
                            p { class: DESCRIPTION_CLASS,
                                "{article.excerpt}"
                            }
                        }
                        Disclaimer {}
                        MarkdownBody { markdown: article.body.clone() }
                        Disclaimer {}
                        // Prev / next
                        {
                            let current = article.slug.clone();
                            match &*nav_data.read() {
                                Some(Ok((s_slug, articles))) => {
                                    let idx = articles.iter().position(|a| a.slug == current);
                                    let prev = idx.and_then(|i| i.checked_sub(1)).and_then(|i| articles.get(i));
                                    let next = idx.and_then(|i| articles.get(i + 1));
                                    rsx! {
                                        nav { class: "flex justify-between gap-4 border-t border-clay pt-6",
                                            if let Some(p) = prev {
                                                Link {
                                                    to: Route::LearnArticle {
                                                        series_slug: s_slug.clone(),
                                                        article_slug: p.slug.clone(),
                                                    },
                                                    class: TEXT_LINK_CLASS,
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
                                                    class: "text-right {TEXT_LINK_CLASS}",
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
                Some(Err(e)) => rsx! { Error { error: e.to_string(), inline: true } },
                None => rsx! { Loading { inline: true } },
            }
        }
    }
}
