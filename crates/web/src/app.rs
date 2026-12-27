use leptos::prelude::*;

use crate::components::sign_message::SignMessageForm;
use crate::components::verify_form::VerifyForm;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifyRequest {
    pub seq: u64,
    pub address: String,
    pub message: String,
    pub signature: String,
}

#[component]
pub fn App() -> impl IntoView {
    let (verify_request, set_verify_request) = signal(Option::<VerifyRequest>::None);

    let reload = move |ev: web_sys::MouseEvent| {
        ev.prevent_default();
        if let Some(win) = web_sys::window() {
            let _ = win.location().reload();
        }
    };

    view! {
        <div class="page">
            <header class="hero">
                <div class="hero-inner">
                    <h1>
                        <a href="." on:click=reload>
                            "bip322"
                        </a>
                    </h1>
                </div>
            </header>

            <main class="main">
                <div class="main-inner">
                    <div class="main-columns">
                        <div class="main-col main-col-sign">
                            <SignMessageForm
                                on_verify=move |req| set_verify_request.set(Some(req))
                            />
                        </div>
                        <div class="main-col main-col-verify">
                            <VerifyForm prefill=verify_request />
                        </div>
                    </div>
                </div>
            </main>

            <footer class="footer">
                <nav class="footer-nav" aria-label="External links">
                    <div class="footer-links">
                        <a
                            class="button-nav"
                            href="https://github.com/bitcoin/bips/blob/master/bip-0322.mediawiki"
                        >
                            "bip"
                        </a>
                        <a
                            class="button-nav"
                            href="https://github.com/rust-bitcoin/bip322"
                        >
                            "github"
                        </a>
                        <a
                            class="button-nav"
                            href="https://crates.io/crates/bip322"
                        >
                            "crate"
                        </a>
                    </div>
                </nav>
            </footer>
        </div>
    }
}
