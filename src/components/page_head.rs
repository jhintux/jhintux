use dioxus::prelude::*;

use crate::supabase::site_url;

#[derive(Clone, PartialEq)]
pub struct PageMeta {
    pub title: String,
    pub description: String,
    pub path: String,
    pub og_type: String,
    pub noindex: bool,
    pub json_ld: Option<String>,
}

impl PageMeta {
    pub fn website(title: impl Into<String>, description: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            path: path.into(),
            og_type: "website".into(),
            noindex: false,
            json_ld: None,
        }
    }

    pub fn article(
        title: impl Into<String>,
        description: impl Into<String>,
        path: impl Into<String>,
        json_ld: Option<String>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            path: path.into(),
            og_type: "article".into(),
            noindex: false,
            json_ld,
        }
    }

    pub fn admin(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: "Admin".into(),
            path: "/admin-learn".into(),
            og_type: "website".into(),
            noindex: true,
            json_ld: None,
        }
    }

    pub fn canonical(&self) -> String {
        let base = site_url().trim_end_matches('/').to_string();
        let path = if self.path.starts_with('/') {
            self.path.clone()
        } else {
            format!("/{}", self.path)
        };
        format!("{base}{path}")
    }
}

/// Injects title, description, Open Graph, Twitter, canonical, and optional JSON-LD.
#[component]
pub fn PageHead(meta: PageMeta) -> Element {
    let canonical = meta.canonical();
    let robots = if meta.noindex {
        "noindex, nofollow"
    } else {
        "index, follow"
    };

    rsx! {
        document::Title { "{meta.title}" }
        document::Meta { name: "description", content: "{meta.description}" }
        document::Meta { name: "robots", content: "{robots}" }
        document::Meta { property: "og:title", content: "{meta.title}" }
        document::Meta { property: "og:description", content: "{meta.description}" }
        document::Meta { property: "og:url", content: "{canonical}" }
        document::Meta { property: "og:type", content: "{meta.og_type}" }
        document::Meta { property: "og:site_name", content: "Jhintux" }
        document::Meta { name: "twitter:card", content: "summary" }
        document::Meta { name: "twitter:title", content: "{meta.title}" }
        document::Meta { name: "twitter:description", content: "{meta.description}" }
        document::Link { rel: "canonical", href: "{canonical}" }
        if let Some(ref json_ld) = meta.json_ld {
            document::Script {
                r#type: "application/ld+json",
                dangerous_inner_html: "{json_ld}",
            }
        }
    }
}

/// Build Article JSON-LD for financial education content (YMYL-friendly author attribution).
pub fn article_json_ld(
    headline: &str,
    description: &str,
    path: &str,
    date_published: Option<&str>,
) -> String {
    let url = format!("{}{}", site_url().trim_end_matches('/'), path);
    let date = date_published.unwrap_or("");
    format!(
        r#"{{"@context":"https://schema.org","@type":"LearningResource","headline":{},"description":{},"url":{},"datePublished":{},"author":{{"@type":"Person","name":"Eduardo (Jhintux)","url":"{}/"}},"publisher":{{"@type":"Person","name":"Jhintux"}},"learningResourceType":"Article","inLanguage":"en"}}"#,
        json_escape(headline),
        json_escape(description),
        json_escape(&url),
        json_escape(date),
        site_url().trim_end_matches('/'),
    )
}

/// Quote a string for JSON inside a `<script>`: an escaped `<` cannot close the tag.
fn json_escape(s: &str) -> String {
    serde_json::to_string(s)
        .unwrap_or_else(|_| "\"\"".into())
        .replace('<', "\\u003c")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_ld_cannot_close_its_script_tag() {
        let json_ld = article_json_ld("</script><script>alert(1)", "", "/learn/a/b", None);
        assert!(!json_ld.contains('<'));
        let parsed: serde_json::Value = serde_json::from_str(&json_ld).unwrap();
        assert_eq!(parsed["headline"], "</script><script>alert(1)");
    }
}
