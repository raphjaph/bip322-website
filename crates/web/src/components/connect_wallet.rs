use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::form_wrapper::FormWrapper;
use crate::components::modal::Modal;
use crate::icons::WalletIcon;
use crate::wallets::{self, WalletAccount, WalletId};

#[component]
pub fn ConnectWalletForm(
    #[prop(into)] on_back: Callback<()>,
    #[prop(into)] on_connected: Callback<WalletAccount>,
) -> impl IntoView {
    let (sparrow_open, set_sparrow_open) = signal(false);
    let (connecting, set_connecting) = signal(false);
    let (error, set_error) = signal(Option::<String>::None);

    let (has_xverse, set_has_xverse) = signal(wallets::is_installed(WalletId::Xverse));
    let (has_phantom, set_has_phantom) = signal(wallets::is_installed(WalletId::Phantom));

    let refresh_wallets = move || {
        set_has_xverse.set(wallets::is_installed(WalletId::Xverse));
        set_has_phantom.set(wallets::is_installed(WalletId::Phantom));
    };

    // Browser extensions occasionally inject their providers shortly after initial load.
    set_timeout(refresh_wallets, Duration::from_millis(400));
    set_timeout(refresh_wallets, Duration::from_millis(1200));

    let is_wallet_available = move |wallet: WalletId| match wallet {
        WalletId::Xverse => has_xverse.get(),
        WalletId::Phantom => has_phantom.get(),
        WalletId::Sparrow => false,
    };

    let handle_connect = move |wallet: WalletId| {
        if connecting.get_untracked() {
            return;
        }
        set_error.set(None);
        set_connecting.set(true);
        spawn_local(async move {
            match wallets::connect(wallet).await {
                Ok(account) => {
                    set_connecting.set(false);
                    on_connected.run(account);
                }
                Err(msg) => {
                    set_connecting.set(false);
                    set_error.set(Some(msg));
                }
            }
        });
    };

    view! {
        <FormWrapper title="connect wallet" on_back=on_back>
            <div class="form-stack">
                <div class="wallet-grid">
                    {WalletId::ALL
                        .into_iter()
                        .map(|wallet| {
                            let name = wallet.display_name();
                            let url = wallet.download_url();
                            view! {
                                <div class="wallet-cell">
                                    {if wallet.is_desktop_only() {
                                        view! {
                                            <button
                                                type="button"
                                                class="common-component button-icon"
                                                title=name
                                                aria-label=name
                                                on:click=move |_| set_sparrow_open.set(true)
                                            >
                                                <WalletIcon wallet=wallet />
                                            </button>
                                        }
                                        .into_any()
                                    } else {
                                        view! {
                                            {move || {
                                                if is_wallet_available(wallet) {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="common-component button-icon wallet-button-available"
                                                            title=format!("Connect {name}")
                                                            aria-label=format!("Connect {name}")
                                                            disabled=move || connecting.get()
                                                            on:click=move |_| handle_connect(wallet)
                                                        >
                                                            <WalletIcon wallet=wallet />
                                                        </button>
                                                    }
                                                    .into_any()
                                                } else {
                                                    view! {
                                                        <a
                                                            href=url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="common-component button-icon"
                                                            title=format!("Install {name}")
                                                            aria-label=format!("Install {name}")
                                                        >
                                                            <WalletIcon wallet=wallet />
                                                        </a>
                                                    }
                                                    .into_any()
                                                }
                                            }}
                                        }
                                        .into_any()
                                    }}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>

                <Show when=move || error.get().is_some()>
                    <div
                        role="status"
                        class="common-component verification-detail verification-detail-error"
                    >
                        {move || error.get().unwrap_or_default()}
                    </div>
                </Show>

                <div class="input-placeholder"></div>
            </div>
        </FormWrapper>

        <Modal
            is_open=sparrow_open
            on_close=move |_| set_sparrow_open.set(false)
            title="connect sparrow"
        >
            <p>"Steps to sign a message with Sparrow wallet:"</p>

            <div class="modal-steps">
                <div>
                    <p>"1. Get Sparrow ready:"</p>
                    <ul class="modal-list">
                        <li>
                            "Download Sparrow Wallet from "
                            <a
                                href="https://sparrowwallet.com"
                                target="_blank"
                                rel="noopener noreferrer"
                                class="modal-link"
                            >
                                "sparrowwallet.com"
                            </a>
                        </li>
                        <li>"Install and launch the application"</li>
                        <li>"Create a new wallet or import existing one"</li>
                    </ul>
                </div>

                <div>
                    <p>"2. Sign your message:"</p>
                    <ul class="modal-list">
                        <li>"Go to Tools → Sign/Verify Message"</li>
                        <li>"Select the address you want to sign with"</li>
                        <li>"Enter your message in the text field"</li>
                        <li>"Click \"Sign Message\""</li>
                        <li>"Copy the signature for verification"</li>
                    </ul>
                </div>
            </div>
        </Modal>
    }
}
