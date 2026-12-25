use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::connect_wallet::ConnectWalletForm;
use crate::components::form_wrapper::FormWrapper;
use crate::components::tooltip_copy::TooltipCopy;
use crate::wallets::{self, SignProtocol, WalletAccount};

#[derive(Clone, Debug, PartialEq, Eq)]
struct SignedData {
    address: String,
    message: String,
    signature: String,
}

#[component]
pub fn SignMessageForm() -> impl IntoView {
    let (is_visible, set_is_visible) = signal(false);
    let (account, set_account) = signal(Option::<WalletAccount>::None);
    let (message, set_message) = signal(String::new());
    let (signed_data, set_signed_data) = signal(Option::<SignedData>::None);
    let (signing, set_signing) = signal(false);
    let (error, set_error) = signal(Option::<String>::None);
    let (request_gen, set_request_gen) = signal(0_u64);

    let reset_sign = move || {
        set_request_gen.update(|g| *g = g.wrapping_add(1));
        set_signing.set(false);
        set_message.set(String::new());
        set_signed_data.set(None);
        set_error.set(None);
    };

    let handle_back_from_sign = move |_| {
        reset_sign();
        set_account.set(None);
    };

    let handle_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if signing.get_untracked() {
            return;
        }
        let Some(acct) = account.get_untracked() else {
            return;
        };
        let msg = message.get_untracked();
        if msg.is_empty() {
            return;
        }
        let req_id = request_gen.get_untracked().wrapping_add(1);
        set_request_gen.set(req_id);
        set_error.set(None);
        set_signing.set(true);
        spawn_local(async move {
            let outcome =
                wallets::sign_message(acct.wallet, &acct.address, &msg, SignProtocol::Bip322).await;
            if request_gen.try_get_untracked() != Some(req_id) {
                return;
            }
            set_signing.set(false);
            match outcome {
                Ok(signature) => {
                    set_signed_data.set(Some(SignedData {
                        address: acct.address,
                        message: msg,
                        signature,
                    }));
                }
                Err(err) => {
                    set_error.set(Some(err));
                }
            }
        });
    };

    let displayed_address = Signal::derive(move || {
        if let Some(signed) = signed_data.get() {
            signed.address
        } else {
            account.get().map(|a| a.address).unwrap_or_default()
        }
    });

    let displayed_message = Signal::derive(move || {
        if let Some(signed) = signed_data.get() {
            signed.message
        } else {
            message.get()
        }
    });

    let displayed_signature =
        Signal::derive(move || signed_data.get().map(|s| s.signature).unwrap_or_default());

    let is_signed = Signal::derive(move || signed_data.get().is_some());

    view! {
        {move || {
            if !is_visible.get() {
                view! {
                    <button
                        type="button"
                        class="button-large"
                        on:click=move |_| set_is_visible.set(true)
                    >
                        "sign"
                    </button>
                }
                .into_any()
            } else {
                view! {
                    <div class="panel-wrapper">
                        <div class="panel-surface">
                            {move || {
                                if account.get().is_none() {
                                    view! {
                                        <ConnectWalletForm
                                            on_back=move |_| set_is_visible.set(false)
                                            on_connected=move |acct| {
                                                set_error.set(None);
                                                set_account.set(Some(acct));
                                            }
                                        />
                                    }
                                    .into_any()
                                } else {
                                    view! {
                                        <FormWrapper
                                            title="sign message"
                                            on_back=handle_back_from_sign
                                            on_reset=move |_| reset_sign()
                                            show_reset=is_signed
                                        >
                                            <form on:submit=handle_submit class="form-stack">
                                                <TooltipCopy
                                                    value=displayed_address
                                                    enabled=Signal::derive(|| true)
                                                    label="address"
                                                >
                                                    <input
                                                        type="text"
                                                        class="common-component common-input"
                                                        placeholder="connected wallet"
                                                        aria-label="Connected wallet address"
                                                        prop:value=displayed_address
                                                        disabled=true
                                                    />
                                                </TooltipCopy>

                                                <TooltipCopy
                                                    value=displayed_message
                                                    enabled=is_signed
                                                    label="message"
                                                >
                                                    <textarea
                                                        class="common-component common-textarea three-lines"
                                                        placeholder="message"
                                                        aria-label="Message to sign"
                                                        required=true
                                                        prop:value=displayed_message
                                                        disabled=is_signed
                                                        on:input=move |ev| {
                                                            if !is_signed.get_untracked() {
                                                                set_message.set(event_target_value(&ev));
                                                            }
                                                        }
                                                    ></textarea>
                                                </TooltipCopy>

                                                {move || {
                                                    if is_signed.get() {
                                                        view! {
                                                            <TooltipCopy
                                                                value=displayed_signature
                                                                enabled=Signal::derive(|| true)
                                                                label="signature"
                                                            >
                                                                <input
                                                                    type="text"
                                                                    class="common-component common-input"
                                                                    placeholder="signature"
                                                                    aria-label="Signature"
                                                                    prop:value=displayed_signature
                                                                    disabled=true
                                                                />
                                                            </TooltipCopy>
                                                        }
                                                        .into_any()
                                                    } else {
                                                        view! {
                                                            <button
                                                                type="submit"
                                                                class="common-component button-default"
                                                                disabled=move || signing.get()
                                                            >
                                                                {move || if signing.get() { "signing..." } else { "sign" }}
                                                            </button>
                                                        }
                                                        .into_any()
                                                    }
                                                }}

                                                <Show when=move || error.get().is_some()>
                                                    <div
                                                        role="status"
                                                        class="common-component verification-detail verification-detail-error"
                                                    >
                                                        {move || error.get().unwrap_or_default()}
                                                    </div>
                                                </Show>
                                            </form>
                                        </FormWrapper>
                                    }
                                    .into_any()
                                }
                            }}
                        </div>
                    </div>
                }
                .into_any()
            }
        }}
    }
}
