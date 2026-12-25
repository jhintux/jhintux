use dioxus::prelude::*;

#[derive(PartialEq, Clone, Props)]
pub struct PortfolioTagProps {
    label: String,
}

#[component]
pub fn PortfolioTag(props: PortfolioTagProps) -> Element {
    rsx! {
        span {
            class: "inline-flex items-center rounded-full bg-clay px-3 py-1 font-brand-mono text-[13px] font-semibold text-ink",
            "{props.label}"
        }
    }
}
