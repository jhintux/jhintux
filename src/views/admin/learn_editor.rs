use dioxus::prelude::*;

use crate::auth_store::get_access_token;
use crate::components::{Error, Loading, MarkdownBody, PageHead, PageMeta};
use crate::route::Route;
use crate::supabase::{
    create_article, fetch_article_by_id, fetch_series_list, update_article, ArticleInput,
};

#[component]
pub fn AdminLearnNew() -> Element {
    rsx! {
        PageHead { meta: PageMeta::admin("New article | Admin") }
        ArticleEditor { article_id: None }
    }
}

#[component]
pub fn AdminLearnEdit(id: String) -> Element {
    rsx! {
        PageHead { meta: PageMeta::admin("Edit article | Admin") }
        ArticleEditor { article_id: Some(id) }
    }
}

#[component]
fn ArticleEditor(article_id: Option<String>) -> Element {
    let nav = use_navigator();
    let token = use_memo(|| get_access_token());

    use_effect(move || {
        if token().is_none() {
            nav.push(Route::AdminLogin {});
        }
    });

    let mut series_id = use_signal(|| String::new());
    let mut slug = use_signal(|| String::new());
    let mut title = use_signal(|| String::new());
    let mut excerpt = use_signal(|| String::new());
    let mut meta_description = use_signal(|| String::new());
    let mut body = use_signal(|| String::new());
    let mut sort_order = use_signal(|| 0i32);
    let mut published = use_signal(|| false);
    let mut status = use_signal(|| String::new());
    let mut busy = use_signal(|| false);
    let mut loaded = use_signal(|| article_id.is_none());

    let series_list = use_resource({
        let token = token.clone();
        move || {
            let t = token();
            async move { fetch_series_list(true, t).await }
        }
    });

    // Default to first series when creating
    use_effect(move || {
        if series_id().is_empty() {
            if let Some(Ok(list)) = &*series_list.read() {
                if let Some(first) = list.first() {
                    *series_id.write() = first.id.clone();
                }
            }
        }
    });

    // Opened by its address, the static page has an empty id until hydration ends.
    let load_id = article_id.clone().filter(|id| !id.is_empty());
    use_effect(use_reactive!(|load_id| {
        if let Some(id) = load_id {
            if let Some(access) = get_access_token() {
                spawn(async move {
                    match fetch_article_by_id(id, access).await {
                        Ok(a) => {
                            *series_id.write() = a.series_id;
                            *slug.write() = a.slug;
                            *title.write() = a.title;
                            *excerpt.write() = a.excerpt;
                            *meta_description.write() =
                                a.meta_description.unwrap_or_default();
                            *body.write() = a.body;
                            *sort_order.write() = a.sort_order;
                            *published.write() = a.published;
                            *loaded.write() = true;
                        }
                        Err(e) => *status.write() = format!("Load failed: {e}"),
                    }
                });
            }
        }
    }));

    if !loaded() {
        return rsx! { Loading {} };
    }

    let field = "w-full px-3 py-2 border border-zinc-200 rounded-lg bg-white text-sm dark:bg-zinc-900 dark:border-zinc-700";
    let editing_id = article_id.clone();

    rsx! {
        div { class: "mb-4",
            Link {
                to: Route::AdminLearn {},
                class: "text-sm text-zinc-500 hover:text-zinc-800",
                "← Dashboard"
            }
            h1 { class: "text-2xl font-semibold mt-2",
                if article_id.is_some() { "Edit article" } else { "New article" }
            }
        }
        if !status().is_empty() {
            p { class: "text-sm mb-4 p-3 rounded-lg bg-zinc-100 dark:bg-zinc-900", "{status}" }
        }
        match &*series_list.read() {
            Some(Err(e)) => rsx! { Error { error: e.to_string() } },
            Some(Ok(list)) => {
                let series_options = list.clone();
                rsx! {
                    div { class: "grid grid-cols-1 lg:grid-cols-2 gap-6",
                        div { class: "flex flex-col gap-3",
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Series" }
                            select {
                                class: "{field}",
                                value: "{series_id}",
                                onchange: move |e| *series_id.write() = e.value(),
                                for s in series_options.iter() {
                                    option { key: "{s.id}", value: "{s.id}", "{s.title}" }
                                }
                            }
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Title" }
                            input {
                                class: "{field}",
                                value: "{title}",
                                oninput: move |e| {
                                    let v = e.value();
                                    *title.write() = v.clone();
                                    if slug().is_empty() {
                                        *slug.write() = slug_from_title(&v);
                                    }
                                },
                            }
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Slug" }
                            input {
                                class: "{field}",
                                value: "{slug}",
                                oninput: move |e| *slug.write() = e.value(),
                            }
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Excerpt" }
                            textarea {
                                class: "{field} min-h-[72px]",
                                value: "{excerpt}",
                                oninput: move |e| *excerpt.write() = e.value(),
                            }
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Meta description (SEO)" }
                            textarea {
                                class: "{field} min-h-[56px]",
                                value: "{meta_description}",
                                oninput: move |e| *meta_description.write() = e.value(),
                            }
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Sort order" }
                            input {
                                class: "{field}",
                                r#type: "number",
                                value: "{sort_order}",
                                oninput: move |e| {
                                    if let Ok(n) = e.value().parse::<i32>() {
                                        *sort_order.write() = n;
                                    }
                                },
                            }
                            label { class: "text-xs uppercase tracking-widest text-zinc-400", "Body (Markdown)" }
                            textarea {
                                class: "{field} min-h-[320px] font-mono text-xs leading-5",
                                value: "{body}",
                                oninput: move |e| *body.write() = e.value(),
                                placeholder: "## Heading\n\nWrite in **markdown**…",
                            }
                            div { class: "flex flex-wrap gap-2 mt-2",
                                button {
                                    class: "text-sm px-4 py-2 border border-zinc-200 rounded-lg disabled:opacity-50 dark:border-zinc-700",
                                    disabled: busy(),
                                    onclick: {
                                        let editing_id = editing_id.clone();
                                        move |_| {
                                            let editing_id = editing_id.clone();
                                            spawn(async move {
                                                if let Some(id) = save_article(
                                                    editing_id,
                                                    false,
                                                    series_id,
                                                    slug,
                                                    title,
                                                    excerpt,
                                                    meta_description,
                                                    body,
                                                    sort_order,
                                                    published,
                                                    status,
                                                    busy,
                                                )
                                                .await
                                                {
                                                    nav.push(Route::AdminLearnEdit { id });
                                                }
                                            });
                                        }
                                    },
                                    "Save draft"
                                }
                                button {
                                    class: "text-sm px-4 py-2 bg-zinc-900 text-white rounded-lg disabled:opacity-50 dark:bg-zinc-100 dark:text-zinc-900",
                                    disabled: busy(),
                                    onclick: {
                                        let editing_id = editing_id.clone();
                                        move |_| {
                                            let editing_id = editing_id.clone();
                                            spawn(async move {
                                                if let Some(id) = save_article(
                                                    editing_id,
                                                    true,
                                                    series_id,
                                                    slug,
                                                    title,
                                                    excerpt,
                                                    meta_description,
                                                    body,
                                                    sort_order,
                                                    published,
                                                    status,
                                                    busy,
                                                )
                                                .await
                                                {
                                                    nav.push(Route::AdminLearnEdit { id });
                                                }
                                            });
                                        }
                                    },
                                    if published() { "Update & keep published" } else { "Publish" }
                                }
                                span { class: "text-xs text-zinc-400 self-center",
                                    if published() { "Status: published" } else { "Status: draft" }
                                }
                            }
                        }
                        div { class: "border border-zinc-200 rounded-xl p-5 bg-white dark:bg-zinc-900 dark:border-zinc-800 min-h-[400px]",
                            p { class: "text-xs uppercase tracking-widest text-zinc-400 mb-4", "Preview" }
                            if body().is_empty() {
                                p { class: "text-sm text-zinc-400", "Markdown preview appears here." }
                            } else {
                                MarkdownBody { markdown: body() }
                            }
                        }
                    }
                }
            },
            None => rsx! { Loading {} },
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn save_article(
    editing_id: Option<String>,
    publish: bool,
    series_id: Signal<String>,
    slug: Signal<String>,
    title: Signal<String>,
    excerpt: Signal<String>,
    meta_description: Signal<String>,
    body: Signal<String>,
    sort_order: Signal<i32>,
    mut published: Signal<bool>,
    mut status: Signal<String>,
    mut busy: Signal<bool>,
) -> Option<String> {
    let Some(access) = get_access_token() else {
        *status.write() = "Not authenticated".into();
        return None;
    };
    *busy.write() = true;
    let input = ArticleInput {
        series_id: series_id(),
        slug: slug(),
        title: title(),
        excerpt: excerpt(),
        body: body(),
        sort_order: sort_order(),
        published: publish,
        meta_description: {
            let m = meta_description();
            if m.is_empty() {
                None
            } else {
                Some(m)
            }
        },
        cover_image_url: None,
    };
    let is_new = editing_id.is_none();
    let result = if let Some(id) = editing_id {
        update_article(id, input, access).await
    } else {
        create_article(input, access).await
    };
    let new_id = match result {
        Ok(a) => {
            *published.write() = a.published;
            *status.write() = if a.published {
                "Published. If webhooks are configured, a site rebuild will start shortly.".into()
            } else {
                "Draft saved.".into()
            };
            if is_new {
                Some(a.id)
            } else {
                None
            }
        }
        Err(e) => {
            *status.write() = format!("Save failed: {e}");
            None
        }
    };
    *busy.write() = false;
    new_id
}

fn slug_from_title(title: &str) -> String {
    title
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else if c.is_whitespace() || c == '-' || c == '_' {
                '-'
            } else {
                '\0'
            }
        })
        .filter(|c| *c != '\0')
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}
