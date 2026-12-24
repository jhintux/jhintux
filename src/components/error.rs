use dioxus::{logger, prelude::*};

#[component]
pub fn Error(error: String) -> Element {
    logger::tracing::error!("Error loading content: {}", error);

    rsx! {
        p {
            class: "px-6 py-12 font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-brick md:px-[72px]",
            "ERROR / COULD NOT LOAD THIS SECTION"
        }
    }
}
