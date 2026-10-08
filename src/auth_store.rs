//! Persist admin auth session in the browser.

#[cfg(feature = "web")]
mod web {
    use web_sys::window;

    const ACCESS_KEY: &str = "jhintux_sb_access";
    const REFRESH_KEY: &str = "jhintux_sb_refresh";

    pub fn get_access_token() -> Option<String> {
        window()?
            .local_storage()
            .ok()
            .flatten()?
            .get_item(ACCESS_KEY)
            .ok()
            .flatten()
    }

    pub fn set_session(access: &str, refresh: Option<&str>) {
        if let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.set_item(ACCESS_KEY, access);
            if let Some(r) = refresh {
                let _ = storage.set_item(REFRESH_KEY, r);
            }
        }
    }

    pub fn clear_session() {
        if let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.remove_item(ACCESS_KEY);
            let _ = storage.remove_item(REFRESH_KEY);
        }
    }
}

#[cfg(feature = "web")]
pub use web::*;

#[cfg(not(feature = "web"))]
pub fn get_access_token() -> Option<String> {
    None
}

#[cfg(not(feature = "web"))]
pub fn set_session(_access: &str, _refresh: Option<&str>) {}

#[cfg(not(feature = "web"))]
pub fn clear_session() {}
