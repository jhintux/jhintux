use crate::components::{Footer, Loading, PortfolioNav};
use crate::route::Route;
use dioxus::prelude::*;

#[component]
pub fn Main() -> Element {
    rsx! {
        div { class: "min-h-screen bg-paper font-display text-base text-ink antialiased",
            div { class: "flex min-h-screen flex-col",
                PortfolioNav {}
                main { class: "flex-1",
                    // Keeps the menu and footer in place while a page waits for its data.
                    SuspenseBoundary {
                        fallback: |_| rsx! { Loading {} },
                        Outlet::<Route> {}
                    }
                }
                Footer {}
            }
        }
    }
}
