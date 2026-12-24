use crate::components::{HoverCaption, PortfolioTag, SectionLabel, SECTION_CLASS};
use crate::contentful::Project;
use dioxus::prelude::*;

#[component]
fn ProjectCard(project: Project) -> Element {
    let surface = if project.featured {
        "relative flex min-w-0 flex-col gap-4 rounded-xl bg-sand p-6"
    } else {
        "relative flex min-w-0 flex-col gap-4 rounded-xl border border-clay bg-paper p-6"
    };
    let meta = if project.featured {
        "CARD / SAND SURFACE"
    } else {
        "CARD / PAPER + CLAY"
    };
    let title_class = if project.badge.is_some() {
        "break-words pr-28 font-display text-[32px] font-extrabold leading-none text-ink sm:text-[48px]"
    } else {
        "break-words font-display text-[32px] font-extrabold leading-none text-ink sm:text-[48px]"
    };

    rsx! {
        div {
            class: "{surface}",
            if let Some(ref badge) = project.badge {
                span {
                    class: "absolute top-6 right-6 rounded-full bg-ember px-3 py-1 font-brand-mono text-[13px] font-semibold text-paper",
                    "{badge}"
                }
            }
            div { class: "flex flex-col gap-3",
                h3 { class: "{title_class}", "{project.title}" }
                p { class: "font-display text-[22px] font-normal leading-snug text-forest",
                    "{project.description}"
                }
                p { class: "font-brand-mono text-[13px] font-semibold uppercase tracking-[2.4px] text-forest",
                    "{meta}"
                }
            }
            div { class: "mt-auto flex flex-wrap gap-2",
                for tag in project.tags.iter() {
                    PortfolioTag { label: tag.clone() }
                }
            }
            if project.github.is_some() || project.live.is_some() {
                div { class: "flex flex-wrap items-start gap-6 border-t border-clay pt-4",
                    if let Some(ref url) = project.github {
                        a {
                            class: "group inline-flex flex-col text-ink hover:text-ember",
                            href: "{url}",
                            target: "_blank",
                            rel: "noreferrer",
                            span { class: "inline-flex items-center gap-1.5 font-display text-sm font-semibold",
                                svg {
                                    width: "12",
                                    height: "12",
                                    view_box: "0 0 24 24",
                                    fill: "currentColor",
                                    path { d: "M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.035-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.99.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0 0 24 12c0-6.63-5.37-12-12-12z" }
                                }
                                "source"
                            }
                            HoverCaption {}
                        }
                    }
                    if let Some(ref url) = project.live {
                        a {
                            class: "group inline-flex flex-col text-ink hover:text-ember",
                            href: "{url}",
                            target: "_blank",
                            rel: "noreferrer",
                            span { class: "inline-flex items-center gap-1.5 font-display text-sm font-semibold",
                                svg {
                                    width: "11",
                                    height: "11",
                                    view_box: "0 0 24 24",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    path { d: "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" }
                                    polyline { points: "15 3 21 3 21 9" }
                                    line { x1: "10", y1: "14", x2: "21", y2: "3" }
                                }
                                "live"
                            }
                            HoverCaption {}
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ProjectsSection(projects: Vec<Project>) -> Element {
    rsx! {
        section {
            id: "projects",
            class: "{SECTION_CLASS}",
            SectionLabel { cms: true, "Projects" }
            div { class: "grid grid-cols-1 gap-6 xl:grid-cols-2",
                for p in projects {
                    ProjectCard {
                        key: "{p.id}",
                        project: p,
                    }
                }
            }
        }
    }
}

#[component]
pub fn Projects() -> Element {
    rsx! {}
}
