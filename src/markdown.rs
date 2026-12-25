//! Markdown → HTML for learn articles.

use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag, TagEnd};

/// Render markdown to HTML. The result is safe to insert as is: raw HTML in the source is shown
/// as text, and links or images keep only targets that cannot run code.
pub fn render_markdown(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let parser = Parser::new_ext(markdown, options).map(make_safe);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

fn make_safe(event: Event) -> Event {
    match event {
        // `push_html` escapes text, so the tags are printed instead of applied.
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        Event::Start(Tag::HtmlBlock) => Event::Start(Tag::Paragraph),
        Event::End(TagEnd::HtmlBlock) => Event::End(TagEnd::Paragraph),
        Event::Start(Tag::Link { link_type, dest_url, title, id }) => {
            Event::Start(Tag::Link { link_type, dest_url: safe_target(dest_url), title, id })
        }
        Event::Start(Tag::Image { link_type, dest_url, title, id }) => {
            Event::Start(Tag::Image { link_type, dest_url: safe_target(dest_url), title, id })
        }
        other => other,
    }
}

/// Keep relative, http(s) and mailto targets; empty anything else (`javascript:`, `data:`…).
fn safe_target(target: CowStr) -> CowStr {
    // Browsers ignore control characters and whitespace around and inside a scheme.
    let cleaned: String = target
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .collect();
    let is_safe = match cleaned.find([':', '/', '?', '#']) {
        Some(end) if cleaned[end..].starts_with(':') => {
            ["http", "https", "mailto"].contains(&cleaned[..end].to_ascii_lowercase().as_str())
        }
        _ => true,
    };
    if is_safe {
        target
    } else {
        "".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_heading() {
        let html = render_markdown("## Hello");
        assert!(html.contains("<h2>Hello</h2>"));
    }

    #[test]
    fn shows_raw_html_as_text() {
        for source in [
            "<script>alert(1)</script>",
            "Hi <img src=x onerror=alert(1)> there",
            "- item\n\n  <iframe src=\"https://example.com\"></iframe>",
        ] {
            let html = render_markdown(source);
            for tag in ["<script", "<img", "<iframe"] {
                assert!(!html.contains(tag), "{source:?} rendered {html:?}");
            }
            assert!(html.contains("&lt;"), "{source:?} rendered {html:?}");
        }
    }

    #[test]
    fn drops_unsafe_link_targets() {
        for source in [
            "[x](javascript:alert(1))",
            "[x](JaVaScRiPt:alert(1))",
            "[x](java&#9;script:alert(1))",
            "[x](&#1;javascript:alert(1))",
            "<javascript:alert(1)>",
            "![x](data:text/html,hi)",
            "[x][r]\n\n[r]: vbscript:x",
        ] {
            let html = render_markdown(source);
            assert!(
                html.contains("href=\"\"") || html.contains("src=\"\""),
                "{source:?} rendered {html:?}"
            );
        }
    }

    #[test]
    fn keeps_safe_link_targets() {
        for target in [
            "https://example.com/a:b",
            "http://example.com",
            "mailto:a@example.com",
            "/learn/money-basics",
            "#section",
            "page?x=a:b",
        ] {
            let html = render_markdown(&format!("[x]({target})"));
            assert!(html.contains(&format!("href=\"{target}\"")), "{html:?}");
        }
        assert!(render_markdown("<a@example.com>").contains("href=\"mailto:a@example.com\""));
    }
}
