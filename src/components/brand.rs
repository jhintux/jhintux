use dioxus::prelude::*;

/// Shared landing-page section frame: 72px desktop padding, 48px stack gap.
pub const SECTION_CLASS: &str =
    "flex scroll-mt-24 flex-col gap-12 border-b border-clay px-6 py-12 md:px-[72px]";

const BUTTON_BASE: &str = "inline-flex items-center justify-center rounded-lg px-5 py-2 font-display text-sm font-semibold transition-colors duration-150 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-forest";

#[derive(Clone, Copy, PartialEq, Default)]
pub enum ButtonKind {
    #[default]
    Primary,
    Secondary,
    /// Filled brick button. Kept for the brand set; the landing page has no danger action.
    #[allow(dead_code)]
    Danger,
    Quiet,
    /// Slate wash, not clickable. Kept for the brand set.
    #[allow(dead_code)]
    Disabled,
}

pub fn button_class(kind: ButtonKind) -> String {
    let kind_class = match kind {
        ButtonKind::Primary => "cursor-pointer bg-forest text-paper",
        ButtonKind::Secondary => "cursor-pointer border border-ink bg-paper text-ink",
        ButtonKind::Danger => "cursor-pointer bg-brick text-paper",
        ButtonKind::Quiet => "cursor-pointer bg-transparent text-forest",
        ButtonKind::Disabled => "cursor-not-allowed bg-slate/20 text-slate",
    };
    format!("{BUTTON_BASE} {kind_class}")
}

#[component]
pub fn BrandButton(
    children: Element,
    #[props(default)] kind: ButtonKind,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let disabled = kind == ButtonKind::Disabled;
    rsx! {
        button {
            class: button_class(kind),
            disabled,
            onclick: move |event| {
                if !disabled {
                    onclick.call(event);
                }
            },
            {children}
        }
    }
}

#[component]
pub fn BrandLink(
    href: String,
    children: Element,
    #[props(default)] kind: ButtonKind,
    #[props(default)] target: Option<String>,
    #[props(default)] rel: Option<String>,
) -> Element {
    rsx! {
        a {
            class: button_class(kind),
            href: "{href}",
            target,
            rel,
            {children}
        }
    }
}

/// Caption shown under a hovered ink link.
#[component]
pub fn HoverCaption() -> Element {
    rsx! {
        span {
            class: "mt-1 hidden font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-ember group-hover:block",
            "HOVER / EMBER"
        }
    }
}
