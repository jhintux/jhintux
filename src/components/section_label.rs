use dioxus::prelude::*;

#[component]
fn CmsBadge() -> Element {
    rsx! {
        span {
            class: "inline-flex items-center rounded-full bg-forest px-3 py-1 font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-paper",
            "CMS managed"
        }
    }
}

#[derive(PartialEq, Clone, Props)]
pub struct SectionLabelProps {
    children: Element,
    #[props(default = false)]
    cms: bool,
}

#[component]
pub fn SectionLabel(props: SectionLabelProps) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-3",
            span { class: "font-brand-mono text-base font-semibold uppercase tracking-[2.4px] text-forest",
                {props.children}
            }
            if props.cms {
                CmsBadge {}
            }
        }
    }
}
