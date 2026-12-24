use dioxus::prelude::*;

#[component]
pub fn Loading() -> Element {
    rsx! {
        p {
            class: "px-6 py-12 font-brand-mono text-base font-semibold uppercase tracking-[2.4px] text-forest md:px-[72px]",
            "Loading"
        }
    }
}
