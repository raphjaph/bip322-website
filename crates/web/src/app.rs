use leptos::prelude::*;

use crate::components::sign_message::SignMessageForm;
use crate::components::verify_form::VerifyForm;

#[component]
pub fn App() -> impl IntoView {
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
                            <SignMessageForm />
                        </div>
                        <div class="main-col main-col-verify">
                            <VerifyForm />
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
