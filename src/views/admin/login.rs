use dioxus::prelude::*;

use crate::auth_store::{clear_session, get_access_token, set_session};
use crate::components::{PageHead, PageMeta};
use crate::route::Route;
use crate::supabase::sign_in_with_password;

#[component]
pub fn AdminLogin() -> Element {
    let nav = use_navigator();
    let mut email = use_signal(|| String::new());
    let mut password = use_signal(|| String::new());
    let mut status = use_signal(|| String::new());
    let mut busy = use_signal(|| false);

    use_effect(move || {
        if get_access_token().is_some() {
            nav.push(Route::AdminLearn {});
        }
    });

    rsx! {
        PageHead { meta: PageMeta::admin("Admin Login | Jhintux") }
        div { class: "max-w-md mx-auto",
            h1 { class: "text-2xl font-semibold mb-2", "Admin login" }
            p { class: "text-sm text-zinc-500 mb-6 dark:text-zinc-400",
                "Sign in with the email and password for your Supabase Auth user."
            }
            if !status().is_empty() {
                p { class: "text-sm text-zinc-600 mb-4 p-3 rounded-lg bg-zinc-100 dark:bg-zinc-900 dark:text-zinc-300",
                    "{status}"
                }
            }
            form {
                class: "flex flex-col gap-3",
                onsubmit: move |e| {
                    e.prevent_default();
                    let email_v = email();
                    let password_v = password();
                    spawn(async move {
                        *busy.write() = true;
                        *status.write() = String::new();
                        match sign_in_with_password(&email_v, &password_v).await {
                            Ok((access, refresh)) => {
                                set_session(&access, refresh.as_deref());
                                nav.push(Route::AdminLearn {});
                            }
                            Err(err) => *status.write() = format!("Sign in failed: {err}"),
                        }
                        *busy.write() = false;
                    });
                },
                label { class: "text-xs uppercase tracking-widest text-zinc-400", "Email" }
                input {
                    class: "w-full px-3 py-2 border border-zinc-200 rounded-lg bg-white dark:bg-zinc-900 dark:border-zinc-700",
                    r#type: "email",
                    name: "email",
                    autocomplete: "username",
                    required: true,
                    value: "{email}",
                    oninput: move |e| *email.write() = e.value(),
                    placeholder: "you@example.com",
                }
                label { class: "text-xs uppercase tracking-widest text-zinc-400 mt-2", "Password" }
                input {
                    class: "w-full px-3 py-2 border border-zinc-200 rounded-lg bg-white dark:bg-zinc-900 dark:border-zinc-700",
                    r#type: "password",
                    name: "password",
                    autocomplete: "current-password",
                    required: true,
                    value: "{password}",
                    oninput: move |e| *password.write() = e.value(),
                    placeholder: "••••••••",
                }
                button {
                    class: "mt-2 text-sm px-4 py-2 bg-zinc-900 text-white rounded-lg disabled:opacity-50 dark:bg-zinc-100 dark:text-zinc-900",
                    r#type: "submit",
                    disabled: busy() || email().is_empty() || password().is_empty(),
                    if busy() { "Signing in…" } else { "Sign in" }
                }
            }
            button {
                class: "text-sm text-zinc-400 hover:text-zinc-600 mt-4",
                onclick: move |_| {
                    clear_session();
                    *status.write() = "Signed out.".into();
                },
                "Clear local session"
            }
        }
    }
}
