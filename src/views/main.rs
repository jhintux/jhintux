use crate::components::{Footer, PortfolioNav};
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn Main() -> Element {
    rsx! {
        div { class: "min-h-screen bg-paper font-display text-base text-ink antialiased",
            div { class: "flex min-h-screen flex-col",
                PortfolioNav {}
                main { class: "flex-1",
                    Outlet::<Route> {}
                }
                Footer {}
            }
        }
    }
}
