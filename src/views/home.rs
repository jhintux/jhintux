use crate::components::{
    button_class, BrandButton, BrandLink, ButtonKind, Error, Loading, PageHead,
    PageMeta, PortfolioTag, SectionLabel, SECTION_CLASS,
};
use crate::contentful::{fetch_projects, fetch_tils};
use crate::utils::scroll_to_id;
use crate::views::{ExperienceSection, ProjectsSection, TilsSection};
use dioxus::prelude::*;

const TECH_TAGS: &[&str] = &["Axum", "Springboot", "Next.js", "Dioxus", "PostgreSQL"];

const CONTACT: &[(&str, &str, &str)] = &[
    ("GitHub", "github.com/jhintux", "https://github.com/jhintux"),
    (
        "LinkedIn",
        "linkedin.com/in/eduardolanasca",
        "https://www.linkedin.com/in/eduardolanasca",
    ),
    ("Email", "edujlac@gmail.com", "mailto:edujlac@gmail.com"),
];

#[component]
fn HeroSection() -> Element {
    rsx! {
        section {
            id: "about",
            class: "{SECTION_CLASS}",
            div { class: "flex max-w-3xl flex-col gap-8",
                div { class: "flex flex-col gap-4",
                    p { class: "font-brand-mono text-base font-semibold uppercase tracking-[2.4px] text-forest",
                        "Fullstack engineer"
                    }
                    h1 { class: "font-display text-[40px] font-extrabold leading-none text-ink sm:text-[64px]",
                        "Jhintux"
                    }
                    p { class: "font-display text-[22px] font-normal leading-snug text-forest",
                        "Building backend systems in Rust & Java with a crypto background."
                        br {}
                        "Frontend in React / Next.js — and pushing into Dioxus (Rust → WASM)."
                    }
                    p { class: "font-brand-mono text-[15px] font-semibold text-forest",
                        "Based in Medellín, Colombia. Open to remote opportunities."
                    }
                }
                div { class: "flex flex-wrap gap-2",
                    for label in TECH_TAGS.iter().copied() {
                        PortfolioTag { key: "{label}", label: label.to_string() }
                    }
                }
                div { class: "flex flex-wrap items-center gap-3",
                    BrandButton {
                        onclick: move |_| scroll_to_id("projects"),
                        "View projects"
                    }
                    a {
                        class: "{button_class(ButtonKind::Secondary)}",
                        href: "https://drive.google.com/file/d/1gyg_F7ty8_4jwfvzIhscb366cJJBSub-/view?usp=sharing",
                        download: true,
                        "Download CV"
                    }
                    BrandLink {
                        kind: ButtonKind::Quiet,
                        href: "https://github.com/jhintux".to_string(),
                        target: Some("_blank".to_string()),
                        rel: Some("noreferrer".to_string()),
                        "GitHub"
                    }
                }
            }
        }
    }
}

#[component]
fn ContactSection() -> Element {
    rsx! {
        section {
            id: "contact",
            class: "{SECTION_CLASS}",
            SectionLabel { cms: false, "Contact" }
            div { class: "grid grid-cols-1 gap-6 lg:grid-cols-3",
                for (label, value, href) in CONTACT.iter().copied() {
                    a {
                        key: "{label}",
                        class: "group flex flex-col rounded-xl border border-clay bg-paper p-5",
                        href,
                        target: if href.starts_with("mailto:") { None } else { Some("_blank") },
                        rel: "noreferrer",
                        p { class: "font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-forest",
                            "{label}"
                        }
                        p { class: "mt-3 break-words font-display text-base font-semibold text-ink group-hover:underline group-hover:decoration-ember group-hover:decoration-2 group-hover:underline-offset-4",
                            "{value}"
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-4 rounded-xl border border-clay bg-paper p-5 sm:flex-row sm:items-center",
                span { class: "w-fit rounded-full bg-forest px-3 py-1 font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-paper",
                    "Open"
                }
                p { class: "font-display text-[22px] font-normal leading-snug text-forest",
                    "Open to remote fullstack / backend roles. Particularly interested in Rust, systems programming, or fintech."
                }
            }
        }
    }
}

/// Full portfolio landing page: hero, projects, experience, TILs, and contact.
#[component]
pub fn Home() -> Element {
    let projects = use_resource(|| fetch_projects(None, None));
    let tils = use_resource(|| fetch_tils(None, None));

    rsx! {
        PageHead {
            meta: PageMeta::website(
                "Jhintux — Fullstack Engineer",
                "Building backend systems in Rust & Java with a crypto background. Portfolio of Eduardo (Jhintux).",
                "/",
            ),
        }
        HeroSection {}
            match &*projects.read() {
                Some(Ok(projects)) => rsx! { ProjectsSection { projects: projects.clone() } },
                Some(Err(e)) => rsx! { Error { error: e } },
                None => rsx! { Loading {} },
            }
            ExperienceSection {}
            match &*tils.read() {
                Some(Ok(tils)) => rsx! { TilsSection { tils: tils.clone() } },
                Some(Err(e)) => rsx! { Error { error: e.to_string() } },
                None => rsx! { Loading {} },
            }
        ContactSection {}
    }
}
