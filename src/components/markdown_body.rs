use dioxus::prelude::*;

use crate::markdown::render_markdown;

/// Renders markdown as styled HTML.
#[component]
pub fn MarkdownBody(markdown: String) -> Element {
    let html = render_markdown(&markdown);
    rsx! {
        article {
            class: "learn-md",
            dangerous_inner_html: "{html}",
        }
    }
}
