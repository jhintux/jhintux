use dioxus::prelude::*;

mod components;
mod views;
mod route;
mod utils;
mod contentful;
mod supabase;
mod markdown;
mod auth_store;

use dioxus_google_fonts::google_fonts;
use route::Route;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/styling/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(server_only! {{
            // Not streaming: a page is complete, title included, before it is written to disk.
            let config = dioxus::server::ServeConfig::builder();
            // Only release builds (scripts/vercel-build.sh) write pages to disk. In `dx serve` those
            // files outlive code changes and shadow nested routes.
            #[cfg(not(debug_assertions))]
            let config = config.incremental(
                dioxus::server::IncrementalRendererConfig::new()
                    .static_dir(
                        std::env::current_exe()
                            .unwrap()
                            .parent()
                            .unwrap()
                            .join("public"),
                    )
                    .clear_cache(false),
            );
            config
        }})
        .launch(App);
}

/// Called by scripts/vercel-build.sh to discover routes to pre-render.
#[server(endpoint = "static_routes", output = server_fn::codec::Json)]
async fn static_routes() -> Result<Vec<String>, ServerFnError> {
    use crate::supabase::fetch_all_static_paths;

    let mut routes: Vec<String> = Route::static_routes()
        .iter()
        .map(ToString::to_string)
        .collect();

    // A TIL loads in the browser, so one page in its loading state serves every `/tils/:id`
    // (see the rewrite in vercel.json).
    routes.push(Route::TilDetail { id: "_til".to_string() }.to_string());

    // Fail the build rather than publish the site without its lessons.
    let lessons = fetch_all_static_paths()
        .await
        .map_err(|e| ServerFnError::new(format!("could not list the lessons: {e}")))?;
    routes.extend(lessons);

    routes.sort();
    routes.dedup();
    Ok(routes)
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        document::Link { rel: "stylesheet", href: MAIN_CSS }

        {
            google_fonts!([
                ("Manrope", wght = ["400", "800"]),
                ("IBM Plex Mono", wght = ["600"]),
                ("DM Sans", wght = ["300", "400", "500"]),
                ("DM Mono", wght = ["400", "500"]),
            ])
        }

        Router::<Route> {}
    }
}
