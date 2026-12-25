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
    let (accounts, set_accounts) = signal(Vec::<WalletAccount>::new());
    let (selected, set_selected) = signal(Option::<WalletAccount>::None);
    let (protocol, set_protocol) = signal(SignProtocol::Bip322);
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

    let disconnect_wallet = move || {
        reset_sign();
        set_selected.set(None);
        set_accounts.set(Vec::new());
        set_protocol.set(SignProtocol::Bip322);
    };

    let select_account = move |acct: WalletAccount| {
        reset_sign();
        set_protocol.set(SignProtocol::Bip322);
        set_selected.set(Some(acct));
    };

    let handle_connected = move |connected: Vec<WalletAccount>| {
        set_error.set(None);
        if connected.len() == 1 {
            let only = connected[0].clone();
            set_accounts.set(connected);
            select_account(only);
        } else {
            set_selected.set(None);
            set_accounts.set(connected);
        }
    };

    let handle_back_from_sign = move |_| {
        reset_sign();
        set_protocol.set(SignProtocol::Bip322);
        if accounts.with_untracked(|a| a.len() > 1) {
            set_selected.set(None);
        } else {
            set_selected.set(None);
            set_accounts.set(Vec::new());
        }
    };

    let handle_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        if signing.get_untracked() {
            return;
        }
        let Some(acct) = selected.get_untracked() else {
            return;
        };
        let msg = message.get_untracked();
        if msg.is_empty() {
            return;
        }
        let chosen_protocol = if acct.supports_legacy_signing() {
            protocol.get_untracked()
        } else {
            SignProtocol::Bip322
        };
        let req_id = request_gen.get_untracked().wrapping_add(1);
        set_request_gen.set(req_id);
        set_error.set(None);
        set_signing.set(true);
        spawn_local(async move {
            let outcome =
                wallets::sign_message(acct.wallet, &acct.address, &msg, chosen_protocol).await;
            if request_gen.try_get_untracked() != Some(req_id) {
                return;
            }
            set_signing.set(false);
            match outcome {
                Ok(raw_signature) => {
                    // Xverse emits a non-standard simple witness for P2SH-P2WPKH (`3...`)
                    // addresses; upgrade it to a spec-compliant BIP-322 Full transaction.
                    let signature = if chosen_protocol == SignProtocol::Bip322 {
                        bip322_core::upgrade_p2sh_simple_to_full(
                            &acct.address,
                            &msg,
                            &raw_signature,
                        )
                        .unwrap_or(raw_signature)
                    } else {
                        raw_signature
                    };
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
            selected.get().map(|a| a.address).unwrap_or_default()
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
    let supports_legacy = Signal::derive(move || {
        selected
            .get()
            .map(|a| a.supports_legacy_signing())
            .unwrap_or(false)
    });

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
                                let accts = accounts.get();
                                if accts.is_empty() {
                                    view! {
                                        <ConnectWalletForm
                                            on_back=move |_| set_is_visible.set(false)
                                            on_connected=handle_connected
                                        />
                                    }
                                    .into_any()
                                } else if selected.get().is_none() {
                                    view! {
                                        <FormWrapper
                                            title="choose address"
                                            on_back=move |_| disconnect_wallet()
                                        >
                                            <div class="form-stack">
                                                {accts
                                                    .into_iter()
                                                    .map(|acct| {
                                                        let kind = acct.kind_label();
                                                        let purpose = acct.purpose.clone();
                                                        let addr = acct.address.clone();
                                                        let pick = acct.clone();
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="common-component address-option"
                                                                on:click=move |_| select_account(pick.clone())
                                                            >
                                                                <span class="address-option-header">
                                                                    <span class="address-option-kind">{kind}</span>
                                                                    {(!purpose.is_empty()).then(|| {
                                                                        view! {
                                                                            <span class="address-option-purpose">
                                                                                {purpose}
                                                                            </span>
                                                                        }
                                                                    })}
                                                                </span>
                                                                <span class="address-option-value">{addr}</span>
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </FormWrapper>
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

                                                <Show when=move || !is_signed.get() && supports_legacy.get()>
                                                    <div
                                                        class="protocol-toggle"
                                                        role="radiogroup"
                                                        aria-label="Signature protocol"
                                                    >
                                                        <button
                                                            type="button"
                                                            role="radio"
                                                            aria-checked=move || {
                                                                (protocol.get() == SignProtocol::Bip322)
                                                                    .to_string()
                                                            }
                                                            class="common-component protocol-option"
                                                            class:protocol-option-active=move || {
                                                                protocol.get() == SignProtocol::Bip322
                                                            }
                                                            disabled=move || signing.get()
                                                            on:click=move |_| {
                                                                set_protocol.set(SignProtocol::Bip322);
                                                            }
                                                        >
                                                            "bip-322"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            role="radio"
                                                            aria-checked=move || {
                                                                (protocol.get() == SignProtocol::Ecdsa)
                                                                    .to_string()
                                                            }
                                                            class="common-component protocol-option"
                                                            class:protocol-option-active=move || {
                                                                protocol.get() == SignProtocol::Ecdsa
                                                            }
                                                            disabled=move || signing.get()
                                                            on:click=move |_| {
                                                                set_protocol.set(SignProtocol::Ecdsa);
                                                            }
                                                        >
                                                            "legacy"
                                                        </button>
                                                    </div>
                                                </Show>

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
