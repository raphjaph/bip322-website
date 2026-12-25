use js_sys::{Array, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WalletId {
    Xverse,
    Sparrow,
}

impl WalletId {
    pub const ALL: [Self; 2] = [Self::Xverse, Self::Sparrow];

    pub fn id(self) -> &'static str {
        match self {
            Self::Xverse => "xverse",
            Self::Sparrow => "sparrow",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Xverse => "Xverse",
            Self::Sparrow => "Sparrow",
        }
    }

    pub fn download_url(self) -> &'static str {
        match self {
            Self::Xverse => "https://www.xverse.app/download",
            Self::Sparrow => "https://sparrowwallet.com/",
        }
    }

    pub fn is_desktop_only(self) -> bool {
        matches!(self, Self::Sparrow)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
pub struct WalletAccount {
    pub wallet: WalletId,
    pub address: String,
    #[allow(dead_code)]
    pub public_key: String,
    pub address_type: String,
    pub purpose: String,
}

impl WalletAccount {
    pub fn resolved_address_type(&self) -> &'static str {
        match self.address_type.to_ascii_lowercase().as_str() {
            "p2tr" => return "p2tr",
            "p2wpkh" => return "p2wpkh",
            "p2sh" | "p2sh-p2wpkh" => return "p2sh",
            "p2pkh" => return "p2pkh",
            "p2wsh" => return "p2wsh",
            _ => {}
        }

        let lower = self.address.to_ascii_lowercase();
        if lower.starts_with("bc1p") || lower.starts_with("tb1p") || lower.starts_with("bcrt1p") {
            "p2tr"
        } else if lower.starts_with("bc1q")
            || lower.starts_with("tb1q")
            || lower.starts_with("bcrt1q")
        {
            if lower.len() <= 46 {
                "p2wpkh"
            } else {
                "p2wsh"
            }
        } else if self.address.starts_with('3') || self.address.starts_with('2') {
            "p2sh"
        } else if self.address.starts_with('1')
            || self.address.starts_with('m')
            || self.address.starts_with('n')
        {
            "p2pkh"
        } else {
            "address"
        }
    }

    pub fn is_taproot(&self) -> bool {
        self.resolved_address_type() == "p2tr"
    }

    pub fn supports_ecdsa(&self) -> bool {
        !self.is_taproot()
    }

    pub fn signature_scheme(&self) -> &'static str {
        if self.is_taproot() {
            "schnorr"
        } else {
            "ecdsa"
        }
    }

    pub fn kind_label(&self) -> String {
        format!(
            "{} · {}",
            self.resolved_address_type(),
            self.signature_scheme()
        )
    }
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

pub async fn connect(wallet: WalletId) -> Result<Vec<WalletAccount>, String> {
    let val = JsFuture::from(js_connect_wallet(wallet.id()))
        .await
        .map_err(format_js_error)?;

    let accounts: Vec<WalletAccount> = Array::from(&val)
        .iter()
        .filter_map(|item| {
            let address = get_string_prop(&item, "address");
            if address.is_empty() {
                return None;
            }
            Some(WalletAccount {
                wallet,
                address,
                public_key: get_string_prop(&item, "publicKey"),
                address_type: get_string_prop(&item, "addressType"),
                purpose: get_string_prop(&item, "purpose"),
            })
        })
        .collect();

    if accounts.is_empty() {
        return Err("Wallet did not return a Bitcoin address".to_string());
    }

    Ok(accounts)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn acct(address: &str, address_type: &str) -> WalletAccount {
        WalletAccount {
            wallet: WalletId::Xverse,
            address: address.to_string(),
            public_key: String::new(),
            address_type: address_type.to_string(),
            purpose: String::new(),
        }
    }

    #[test]
    fn classifies_address_types_and_signature_schemes() {
        let taproot = acct(
            "bc1pcquvhrqv0q68t4m0hfq6tpn006qrskyc7yrqnp2uyrf2emg3wynsdjyk38",
            "P2TR",
        );
        assert_eq!(taproot.resolved_address_type(), "p2tr");
        assert!(!taproot.supports_ecdsa());
        assert_eq!(taproot.kind_label(), "p2tr · schnorr");

        let p2sh = acct("3J98t1WpEZ73CNmQviecrnyiWrnqRhWNLy", "p2sh");
        assert_eq!(p2sh.resolved_address_type(), "p2sh");
        assert!(p2sh.supports_ecdsa());
        assert_eq!(p2sh.kind_label(), "p2sh · ecdsa");

        let inferred_wpkh = acct("bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v", "");
        assert_eq!(inferred_wpkh.resolved_address_type(), "p2wpkh");
        assert!(inferred_wpkh.supports_ecdsa());
        assert_eq!(inferred_wpkh.kind_label(), "p2wpkh · ecdsa");

        let inferred_wsh = acct(
            "bc1qw6g0rgrpuxvj4edkwtvzpmt3c5m08mhp8nuk3mrk4erufvlczp5ssdscjd",
            "",
        );
        assert_eq!(inferred_wsh.resolved_address_type(), "p2wsh");
        assert!(inferred_wsh.supports_ecdsa());
    }
}
