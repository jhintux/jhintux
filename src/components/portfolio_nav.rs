use crate::components::{BrandButton, ButtonKind};
use crate::route::Route;
use crate::supabase::has_published_articles;
use crate::utils::scroll_to_id;
use dioxus::prelude::*;

const NAV_LINKS: &[&str] = &["about", "projects", "experience", "TILs"];

fn nav_link_class(active: bool) -> &'static str {
    if active {
        "font-brand-mono text-sm font-semibold uppercase tracking-[2.4px] text-ink"
    } else {
        "font-brand-mono text-sm font-semibold uppercase tracking-[2.4px] text-forest transition-colors duration-150 hover:text-ink hover:underline hover:decoration-ember hover:decoration-2 hover:underline-offset-4"
    }
}

#[component]
pub fn PortfolioNav() -> Element {
    let nav = use_navigator();
    let route = use_route::<Route>();
    let mut home_active = use_signal(|| "about".to_string());
    let mut mobile_menu_open = use_signal(|| false);
    // "learn" joins the menu once there is a lesson to read. On error it stays out.
    let has_lessons = use_resource(has_published_articles);
    let show_learn = matches!(&*has_lessons.read(), Some(Ok(true)));
    let links: Vec<&'static str> = NAV_LINKS
        .iter()
        .copied()
        .chain(show_learn.then_some("learn"))
        .collect();

    let highlight = match route {
        Route::Home {} => home_active(),
        Route::Projects {} => "projects".to_string(),
        Route::TilDetail { .. } => "TILs".to_string(),
        Route::Experience {} => "experience".to_string(),
        Route::Tils {} => "TILs".to_string(),
        Route::Learn {} | Route::LearnSeries { .. } | Route::LearnArticle { .. } => {
            "learn".to_string()
        }
        Route::AdminLogin {}
        | Route::AdminLearn {}
        | Route::AdminLearnNew {}
        | Route::AdminLearnEdit { .. } => String::new(),
    };

    rsx! {
        div {
            class: "sticky top-0 z-50 border-b border-clay bg-paper/95 backdrop-blur-sm",
            nav {
                class: "flex items-center justify-between px-6 py-4 md:px-[72px]",
                button {
                    class: "cursor-pointer font-display text-2xl font-extrabold tracking-tight text-ink",
                    onclick: move |_| { nav.push(Route::Home {}); },
                    "JT"
                }
                div { class: "hidden items-center gap-8 md:flex",
                    for link in links.iter().copied() {
                        button {
                            class: nav_link_class(highlight == link),
                            onclick: {
                                let link = link.to_string();
                                move |_| {
                                    if link == "learn" {
                                        nav.push(Route::Learn {});
                                        *mobile_menu_open.write() = false;
                                    } else {
                                        *home_active.write() = link.clone();
                                        nav.push(Route::Home {});
                                        scroll_to_id(&link);
                                        *mobile_menu_open.write() = false;
                                    }
                                }
                            },
                            "{link}"
                        }
                    }
                }
                div { class: "flex items-center gap-2 sm:gap-3",
                    BrandButton {
                        kind: ButtonKind::Secondary,
                        onclick: move |_| {
                            *home_active.write() = "contact".to_string();
                            nav.push(Route::Home {});
                            scroll_to_id("contact");
                            *mobile_menu_open.write() = false;
                        },
                        "Contact"
                    }
                    button {
                        class: "inline-flex h-9 w-9 cursor-pointer items-center justify-center rounded-lg border border-ink bg-paper text-ink md:hidden",
                        "aria-label": "Open navigation menu",
                        onclick: move |_| *mobile_menu_open.write() = !mobile_menu_open(),
                        svg {
                            width: "18",
                            height: "18",
                            view_box: "0 0 24 24",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            line { x1: "3", y1: "6", x2: "21", y2: "6" }
                            line { x1: "3", y1: "12", x2: "21", y2: "12" }
                            line { x1: "3", y1: "18", x2: "21", y2: "18" }
                        }
                    }
                }
            }
            if mobile_menu_open() {
                div { class: "border-t border-clay px-6 pb-4 pt-3 md:hidden",
                    div { class: "flex flex-col gap-2",
                        for link in links.iter().copied() {
                            button {
                                class: if highlight == link {
                                    "rounded-full bg-forest px-3 py-2 text-left font-brand-mono text-sm font-semibold uppercase tracking-[2.4px] text-paper"
                                } else {
                                    "rounded-full px-3 py-2 text-left font-brand-mono text-sm font-semibold uppercase tracking-[2.4px] text-forest hover:text-ink hover:underline hover:decoration-ember hover:decoration-2 hover:underline-offset-4"
                                },
                                onclick: {
                                    let link = link.to_string();
                                    move |_| {
                                        if link == "learn" {
                                            nav.push(Route::Learn {});
                                            *mobile_menu_open.write() = false;
                                        } else {
                                            *home_active.write() = link.clone();
                                            nav.push(Route::Home {});
                                            scroll_to_id(&link);
                                            *mobile_menu_open.write() = false;
                                        }
                                    }
                                },
                                "{link}"
                            }
                        }
                    }
                }
            }
        }
    }
}
