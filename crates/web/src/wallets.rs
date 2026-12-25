use js_sys::{Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WalletId {
    Xverse,
    Phantom,
    Sparrow,
}

impl WalletId {
    pub const ALL: [Self; 3] = [Self::Xverse, Self::Phantom, Self::Sparrow];

    pub fn id(self) -> &'static str {
        match self {
            Self::Xverse => "xverse",
            Self::Phantom => "phantom",
            Self::Sparrow => "sparrow",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Xverse => "Xverse",
            Self::Phantom => "Phantom",
            Self::Sparrow => "Sparrow",
        }
    }

    pub fn download_url(self) -> &'static str {
        match self {
            Self::Xverse => "https://www.xverse.app/download",
            Self::Phantom => "https://phantom.app/download",
            Self::Sparrow => "https://sparrowwallet.com/",
        }
    }

    pub fn is_desktop_only(self) -> bool {
        matches!(self, Self::Sparrow)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SignProtocol {
    Bip322,
    Ecdsa,
}

impl SignProtocol {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bip322 => "BIP322",
            Self::Ecdsa => "ECDSA",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub struct WalletAccount {
    pub wallet: WalletId,
    pub address: String,
    pub public_key: String,
    pub address_type: String,
    pub purpose: String,
}

#[wasm_bindgen(module = "/js/wallets.mjs")]
extern "C" {
    #[wasm_bindgen(js_name = isWalletInstalled)]
    fn js_is_wallet_installed(wallet_id: &str) -> bool;

    #[wasm_bindgen(js_name = connectWallet)]
    fn js_connect_wallet(wallet_id: &str) -> Promise;

    #[wasm_bindgen(js_name = signWalletMessage)]
    fn js_sign_wallet_message(
        wallet_id: &str,
        address: &str,
        message: &str,
        protocol: &str,
    ) -> Promise;

    #[wasm_bindgen(js_name = signWalletPsbt)]
    fn js_sign_wallet_psbt(
        wallet_id: &str,
        psbt_base64: &str,
        sign_inputs_json: Option<&str>,
    ) -> Promise;
}

fn format_js_error(err: JsValue) -> String {
    if let Some(s) = err.as_string() {
        return s;
    }
    if let Ok(msg) = Reflect::get(&err, &JsValue::from_str("message")) {
        if let Some(s) = msg.as_string() {
            return s;
        }
    }
    "Wallet request failed".to_string()
}

fn get_string_prop(obj: &JsValue, key: &str) -> String {
    Reflect::get(obj, &JsValue::from_str(key))
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

pub fn is_installed(wallet: WalletId) -> bool {
    if wallet.is_desktop_only() {
        return false;
    }
    js_is_wallet_installed(wallet.id())
}

pub async fn connect(wallet: WalletId) -> Result<WalletAccount, String> {
    let val = JsFuture::from(js_connect_wallet(wallet.id()))
        .await
        .map_err(format_js_error)?;

    let address = get_string_prop(&val, "address");
    if address.is_empty() {
        return Err("Wallet did not return a Bitcoin address".to_string());
    }

    Ok(WalletAccount {
        wallet,
        address,
        public_key: get_string_prop(&val, "publicKey"),
        address_type: get_string_prop(&val, "addressType"),
        purpose: get_string_prop(&val, "purpose"),
    })
}

pub async fn sign_message(
    wallet: WalletId,
    address: &str,
    message: &str,
    protocol: SignProtocol,
) -> Result<String, String> {
    let val = JsFuture::from(js_sign_wallet_message(
        wallet.id(),
        address,
        message,
        protocol.as_str(),
    ))
    .await
    .map_err(format_js_error)?;

    val.as_string()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Wallet did not return a signature".to_string())
}

#[allow(dead_code)]
pub async fn sign_psbt(
    wallet: WalletId,
    psbt_base64: &str,
    sign_inputs_json: Option<&str>,
) -> Result<String, String> {
    let val = JsFuture::from(js_sign_wallet_psbt(
        wallet.id(),
        psbt_base64,
        sign_inputs_json,
    ))
    .await
    .map_err(format_js_error)?;

    val.as_string()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Wallet did not return a signed PSBT".to_string())
}
