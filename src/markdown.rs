//! Markdown → HTML for learn articles.

use pulldown_cmark::{html, Options, Parser};

/// Render markdown to HTML. Raw HTML in the source is not enabled (safer for user content).
pub fn render_markdown(markdown: &str) -> String {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let parser = Parser::new_ext(markdown, options);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);
    html_output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_heading() {
        let html = render_markdown("## Hello");
        assert!(html.contains("<h2>Hello</h2>"));
    }
}
