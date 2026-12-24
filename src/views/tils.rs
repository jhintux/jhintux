use crate::components::{Error, Loading, PortfolioTag, SectionLabel, SECTION_CLASS};
use crate::contentful::{fetch_til, fetch_tils, Til};
use crate::route::Route;
use dioxus::prelude::*;

fn format_til_date(date: &str) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() < 2 {
        return date.to_string();
    }

    let month = match parts[1] {
        "01" => "Jan",
        "02" => "Feb",
        "03" => "Mar",
        "04" => "Apr",
        "05" => "May",
        "06" => "Jun",
        "07" => "Jul",
        "08" => "Aug",
        "09" => "Sep",
        "10" => "Oct",
        "11" => "Nov",
        "12" => "Dec",
        _ => return date.to_string(),
    };

    format!("{month} {}", parts[0])
}

#[component]
fn TilRow(til: Til) -> Element {
    let nav = use_navigator();
    let til_id = til.id.clone();
    let formatted_date = format_til_date(&til.date);
    rsx! {
        div {
            class: "group flex cursor-pointer flex-col gap-3 rounded-xl border border-clay bg-paper px-5 py-4 sm:flex-row sm:items-center sm:justify-between",
            onclick: move |_| {
                nav.push(Route::TilDetail { id: til_id.clone() });
            },
            div { class: "flex items-center gap-3 min-w-0",
                svg {
                    width: "12",
                    height: "12",
                    view_box: "0 0 24 24",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    class: "shrink-0 text-ink transition-colors duration-150 group-hover:text-ember",
                    line { x1: "5", y1: "12", x2: "19", y2: "12" }
                    polyline { points: "12 5 19 12 12 19" }
                }
                span { class: "break-words font-display text-xl font-extrabold leading-snug text-ink group-hover:underline group-hover:decoration-ember group-hover:decoration-2 group-hover:underline-offset-4", "{til.title}" }
            }
            div { class: "flex flex-wrap items-center gap-2 sm:gap-3 sm:shrink-0 sm:ml-4",
                for tag in til.tags.iter() {
                    PortfolioTag {
                        key: "{tag}",
                        label: tag.to_string(),
                    }
                }
                span { class: "whitespace-nowrap font-brand-mono text-[13px] font-semibold text-forest", "{formatted_date}" }
            }
        }
    }
}

#[component]
pub fn TilsSection(tils: Vec<Til>) -> Element {
    rsx! {
        section {
            id: "TILs",
            class: "{SECTION_CLASS}",
            SectionLabel { cms: true, "TILs — today I learned" }
            div { class: "flex flex-col gap-2",
                for til in tils {
                    TilRow {
                        key: "{til.id}",
                        til,
                    }
                }
            }
            p { class: "font-display text-[22px] font-normal leading-snug text-forest",
                "Short notes on things I pick up while learning Rust, Java, and systems programming."
            }
        }
    }
}

#[component]
pub fn TilDetail(id: String) -> Element {
    // The static page starts with a placeholder id and gets the real one after hydration.
    let til_resource = use_resource(use_reactive!(|id| fetch_til(id)));

    rsx! {
        div { class: "px-6 py-12 md:px-[72px]",
            match &*til_resource.read() {
                Some(Ok(til)) => rsx! {
                    section { class: "mx-auto flex max-w-3xl flex-col gap-8",
                        div { class: "flex flex-col gap-4",
                            p { class: "font-brand-mono text-base font-semibold uppercase tracking-[2.4px] text-forest",
                                "TIL"
                            }
                            h1 { class: "font-display text-[32px] font-extrabold leading-none text-ink sm:text-[48px]",
                                "{til.title}"
                            }
                            span { class: "font-brand-mono text-[15px] font-semibold text-forest",
                                "{format_til_date(&til.date)}"
                            }
                            div { class: "flex flex-wrap items-center gap-2",
                                for tag in til.tags.iter() {
                                    PortfolioTag {
                                        key: "{tag}",
                                        label: tag.to_string(),
                                    }
                                }
                            }
                        }

                        article { class: "whitespace-pre-wrap font-display text-base leading-7 text-ink",
                            "{til.article}"
                        }
                    }
                },
                Some(Err(e)) => rsx! { Error { error: e.to_string(), inline: true } },
                None => rsx! { Loading { inline: true } },
            }
        }
    }
}

#[component]
pub fn Tils() -> Element {
    let tils = use_resource(|| fetch_tils(Some(100), None));

    rsx! {
        match &*tils.read() {
            Some(Ok(tils)) => rsx! { TilsSection { tils: tils.clone() } },
            Some(Err(e)) => rsx! { Error { error: e.to_string() } },
            None => rsx! { Loading {} },
        }
    }
}
