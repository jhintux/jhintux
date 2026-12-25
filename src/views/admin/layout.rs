use dioxus::prelude::*;

use crate::route::Route;

#[component]
pub fn AdminLayout() -> Element {
    rsx! {
        div { class: "min-h-screen bg-zinc-50 font-sans text-base antialiased text-zinc-900 dark:bg-zinc-950 dark:text-zinc-100",
            header { class: "border-b border-zinc-200 bg-white px-6 py-4 dark:border-zinc-800 dark:bg-zinc-900",
                div { class: "max-w-5xl mx-auto flex items-center justify-between",
                    div { class: "flex items-center gap-4",
                        Link {
                            to: Route::AdminLearn {},
                            class: "text-sm font-semibold tracking-tight",
                            "Learn Admin"
                        }
                        span { class: "text-xs text-zinc-400", "hidden from public nav" }
                    }
                    Link {
                        to: Route::Home {},
                        class: "text-sm text-zinc-500 hover:text-zinc-800 dark:hover:text-zinc-200",
                        "← Portfolio"
                    }
                }
            }
            main { class: "max-w-5xl mx-auto px-6 py-8",
                Outlet::<Route> {}
            }
        }
    }
}
