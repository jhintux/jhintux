use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=.env");
    println!("cargo:rerun-if-env-changed=SUPABASE_URL");
    println!("cargo:rerun-if-env-changed=SUPABASE_ANON_KEY");
    println!("cargo:rerun-if-env-changed=SITE_URL");

    // Prefer process env; fall back to .env file for local dx serve / wasm embeds.
    load_dotenv_if_present();

    for key in ["SUPABASE_URL", "SUPABASE_ANON_KEY", "SITE_URL"] {
        if let Ok(val) = env::var(key) {
            if !val.is_empty() {
                println!("cargo:rustc-env={key}={val}");
            }
        }
    }
}

fn load_dotenv_if_present() {
    let path = Path::new(".env");
    if !path.exists() {
        return;
    }
    let Ok(contents) = fs::read_to_string(path) else {
        return;
    };
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let k = k.trim();
        let v = v.trim().trim_matches('"').trim_matches('\'');
        if env::var_os(k).is_none() {
            // SAFETY: build script only; sets process env for subsequent rustc-env emission.
            unsafe { env::set_var(k, v) };
        }
    }
}
