use dioxus::prelude::*;

#[component]
pub fn Footer() -> Element {
    rsx! {
        footer {
            class: "flex flex-col gap-4 px-6 py-8 md:flex-row md:items-center md:justify-between md:px-[72px]",
            span { class: "font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-forest",
                "jhintux.dev · 2026"
            }
            div { class: "flex flex-col gap-3 sm:flex-row sm:items-center",
                span { class: "font-brand-mono text-[13px] font-semibold text-forest",
                    "projects & TILs powered by Contentful"
                }
                span { class: "w-fit whitespace-nowrap rounded-full bg-forest px-3 py-1 font-brand-mono text-[13px] font-semibold text-paper",
                    "built with Dioxus"
                }
            }
        }
    }
}
