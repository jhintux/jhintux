use dioxus::prelude::*;

/// `inline`: skip the page padding when the parent already has it.
#[component]
pub fn Loading(#[props(default)] inline: bool) -> Element {
    rsx! {
        p {
            class: if !inline { "px-6 py-12 md:px-[72px]" },
            class: "font-brand-mono text-base font-semibold uppercase tracking-[2.4px] text-forest",
            "Loading"
        }
    }
}
