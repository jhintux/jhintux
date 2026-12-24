use dioxus::{logger, prelude::*};

/// `inline`: skip the page padding when the parent already has it.
#[component]
pub fn Error(error: String, #[props(default)] inline: bool) -> Element {
    logger::tracing::error!("Error loading content: {}", error);

    rsx! {
        p {
            class: if !inline { "px-6 py-12 md:px-[72px]" },
            class: "font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-brick",
            "ERROR / COULD NOT LOAD THIS SECTION"
        }
    }
}
