use std::str::FromStr;

pub use bip322::compat::DetectedVariant;
pub use bip322::Variant;
use bip322::{Verification, VerifyReport};
use bitcoin::Address;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerificationStatus {
    Valid,
    Inconclusive,
    Invalid,
}

impl VerificationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Inconclusive => "inconclusive",
            Self::Invalid => "invalid",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationResult {
    pub status: VerificationStatus,
    pub format: Option<DetectedVariant>,
    pub detail: Option<String>,
}

fn format_error(err: &dyn std::error::Error) -> String {
    let mut msg = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        let cause_str = cause.to_string();
        if !msg.contains(&cause_str) {
            msg.push_str(": ");
            msg.push_str(&cause_str);
        }
        source = cause.source();
    }
    msg
}

fn valid_detail(variant: DetectedVariant, claimed_utxos: usize) -> Option<String> {
    match variant {
        DetectedVariant::Standard(Variant::ProofOfFunds) => {
            let noun = if claimed_utxos == 1 { "UTXO" } else { "UTXOs" };
            Some(format!(
                "Cryptographically valid proof of funds ({claimed_utxos} claimed {noun}); claimed UTXOs were not checked on-chain."
            ))
        }
        DetectedVariant::Standard(_) => None,
        DetectedVariant::P2shSimple => Some(
            "Verified using non-standard P2SH-P2WPKH witness compatibility (not strict BIP-322; e.g. Xverse)."
                .to_string(),
        ),
        DetectedVariant::Bip137P2shP2wpkh | DetectedVariant::Bip137P2wpkh => Some(
            "Verified using non-standard BIP-137 SegWit compatibility (not strict BIP-322; e.g. Sparrow, Trezor, Xverse)."
                .to_string(),
        ),
        _ => Some(
            "Verified using non-standard wallet compatibility (not strict BIP-322).".to_string(),
        ),
    }
}

fn map_report(report: VerifyReport<DetectedVariant>) -> VerificationResult {
    let variant = report.variant;
    match report.verification {
        Verification::Valid { .. } => VerificationResult {
            status: VerificationStatus::Valid,
            format: Some(variant),
            detail: valid_detail(variant, report.claimed_utxos.len()),
        },
        Verification::Inconclusive => VerificationResult {
            status: VerificationStatus::Inconclusive,
            format: Some(variant),
            detail: Some(
                "Validator could not establish full consensus validity; proof is neither accepted nor rejected."
                    .to_string(),
            ),
        },
        Verification::Invalid(err) => VerificationResult {
            status: VerificationStatus::Invalid,
            format: Some(variant),
            detail: Some(format_error(&err)),
        },
    }
}

/// Auto-detects the signature variant (`simple`, `full`, `pof`, `legacy`, or a
/// wallet compatibility format) and verifies it, attaching a detail note when a
/// non-strict compatibility path matched or when a proof of funds requires
/// on-chain UTXO verification.
pub fn verify(address: &str, message: &str, signature: &str) -> VerificationResult {
    let parsed_addr = match Address::from_str(address) {
        Ok(addr) => addr.assume_checked(),
        Err(err) => {
            return VerificationResult {
                status: VerificationStatus::Invalid,
                format: None,
                detail: Some(format!("Failed to parse address: {}", format_error(&err))),
            };
        }
    };

    map_report(bip322::compat::verify_detailed(
        &parsed_addr,
        message,
        signature,
    ))
}

/// Upgrades a non-standard P2SH-P2WPKH BIP-322 simple witness (such as emitted by Xverse)
/// into a spec-compliant BIP-322 Full `to_sign` transaction (Base64-encoded).
///
/// Returns `Some(full_base64)` only if `address` is P2SH, `signature` decodes as an
/// unprefixed 2-item witness `[ecdsa_sig, compressed_pubkey]` matching `address`, and
/// the reconstructed Full proof passes strict BIP-322 verification. Otherwise returns `None`.
pub fn upgrade_p2sh_simple_to_full(
    address: &str,
    message: &str,
    signature: &str,
) -> Option<String> {
    let parsed_addr = Address::from_str(address).ok()?.assume_checked();
    bip322::compat::upgrade_p2sh_simple_to_full(&parsed_addr, message, signature)
        .ok()
        .map(|proof| proof.to_unprefixed_base64())
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;
    use bitcoin::hashes::Hash;
    use bitcoin::secp256k1::{Message, Secp256k1};
    use bitcoin::sign_message::signed_msg_hash;
    use bitcoin::{Amount, CompressedPublicKey, Network, OutPoint, PrivateKey, TxOut, Witness};

    fn sign_bip137_compat(key: &PrivateKey, flag_base: u8, message: &str) -> String {
        let secp = Secp256k1::new();
        let hash = signed_msg_hash(message);
        let msg = Message::from_digest(hash.to_byte_array());
        let sig = secp.sign_ecdsa_recoverable(&msg, &key.inner);
        let (recid, compact) = sig.serialize_compact();
        let mut raw = [0_u8; 65];
        raw[0] = flag_base + recid.to_i32() as u8;
        raw[1..].copy_from_slice(&compact);
        STANDARD.encode(raw)
    }

    #[test]
    fn valid_simple_vectors() {
        let cases = [
            (
                "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
                "2V6TUTMSH4VQ3Z7WZWKYD7DFNH",
                "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
            ),
            (
                "bc1pcquvhrqv0q68t4m0hfq6tpn006qrskyc7yrqnp2uyrf2emg3wynsdjyk38",
                "PURVOQ544B6HUATVBJZN5EZJUU",
                "AUB6B2Rbupzua8LTQIF06516wzl+cwKy1be8RgoiW0riyXdKwe6GTz/5Hnb37m67pJwIKCh+D5jDueG6KpvYpmu8",
            ),
            (
                "bc1qw6g0rgrpuxvj4edkwtvzpmt3c5m08mhp8nuk3mrk4erufvlczp5ssdscjd",
                "G7ZTXXOVJFHGDD6XYJAGBAMT5A",
                "BABIMEUCIQCKl1f9Cj26k0fFWE48+O4ibhYJYPytbDZWJRaaG9BybwIgCbk+3BViWkpuu2RI+41dwtlQ/m/01G860pTFCzDFfokBSDBFAiEA0O77DJsaM7IO+Ht06sp3umzXB64CNNOwf2isZuPfdmwCIGlggOwRSkXsqlPhE1gMdd5hf7ycL33Orfrr4v/XnMGSAUdSIQNsu/OwZurHvJMoiJoSAmmCHLoqIc5Wblh+rek+7rhASCECgYVkUspeAxwRfM6v4GRBhN/gGxTfpPqZuOlBIYZxTJZSrg==",
            ),
        ];

        for (address, message, signature) in cases {
            let result = verify(address, message, signature);
            assert_eq!(result.status, VerificationStatus::Valid);
            assert_eq!(
                result.format,
                Some(DetectedVariant::Standard(Variant::Simple))
            );
            assert_eq!(result.detail, None);
        }
    }

    #[test]
    fn upgrades_xverse_p2sh_witness_and_auto_detects_full() {
        let address = "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY";
        let message = "hello";
        let xverse_witness = "AkcwRAIgftxN+awUPJMnz+eYHTWjWbAU1f2wiEuKDUp3a3RfyXoCIFEq/kYZ4zHMzxZQ66Tpm2MCAQ6ium54Hu53LeaW/QNlASED40LL6vwbWvyDmQPWBXlvPfrioNoA9teQlW54HJ2IJrc=";

        // Direct verification succeeds via compat path and warns that it is non-strict.
        let direct = verify(address, message, xverse_witness);
        assert_eq!(direct.status, VerificationStatus::Valid);
        assert_eq!(direct.format, Some(DetectedVariant::P2shSimple));
        let note = direct.detail.expect("expected non-strict compat note");
        assert!(note.contains("not strict BIP-322"), "got: {note}");

        // Upgrading yields a strict spec-compliant Full proof with no compat note.
        let full = upgrade_p2sh_simple_to_full(address, message, xverse_witness)
            .expect("expected valid BIP-322 Full upgrade");

        let res = verify(address, message, &full);
        assert_eq!(res.status, VerificationStatus::Valid);
        assert_eq!(res.format, Some(DetectedVariant::Standard(Variant::Full)));
        assert_eq!(res.detail, None);

        // Already-full signature returns None (not double-wrapped)
        assert_eq!(upgrade_p2sh_simple_to_full(address, message, &full), None);

        // Wrong message fails verification and returns None
        assert_eq!(
            upgrade_p2sh_simple_to_full(address, "wrong", xverse_witness),
            None
        );

        // Native segwit addresses are never upgraded
        assert_eq!(
            upgrade_p2sh_simple_to_full(
                "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
                "2V6TUTMSH4VQ3Z7WZWKYD7DFNH",
                "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
            ),
            None
        );
    }

    #[test]
    fn auto_detects_legacy_p2pkh_and_compat_bip137_segwit() {
        let key =
            PrivateKey::from_wif("L3VFeEujGtevx9w18HD1fhRbCH67Az2dpCymeRE1SoPK6XQtaN2k").unwrap();
        let secp = Secp256k1::new();
        let compressed = CompressedPublicKey::from_private_key(&secp, &key).unwrap();

        // Strict BIP-137 P2PKH: valid with no compat note.
        let p2pkh_addr = Address::from_str("14vV3aCHBeStb5bkenkNHbe2YAFinYdXgc")
            .unwrap()
            .require_network(Network::Bitcoin)
            .unwrap();
        let message = "Hello World";
        let sig = bip322::sign_legacy(&p2pkh_addr, message, &key)
            .unwrap()
            .to_string();

        let valid = verify(&p2pkh_addr.to_string(), message, &sig);
        assert_eq!(valid.status, VerificationStatus::Valid);
        assert_eq!(
            valid.format,
            Some(DetectedVariant::Standard(Variant::Legacy))
        );
        assert_eq!(valid.detail, None);

        let wrong_msg = verify(&p2pkh_addr.to_string(), "wrong", &sig);
        assert_eq!(wrong_msg.status, VerificationStatus::Invalid);
        assert_eq!(
            wrong_msg.format,
            Some(DetectedVariant::Standard(Variant::Legacy))
        );
        assert!(wrong_msg.detail.is_some());

        // Non-standard BIP-137 on P2SH-P2WPKH (flags 35..=38) verifies with compat note.
        let p2sh_addr = Address::p2shwpkh(&compressed, Network::Bitcoin);
        let p2sh_sig = sign_bip137_compat(&key, 35, message);
        let p2sh_res = verify(&p2sh_addr.to_string(), message, &p2sh_sig);
        assert_eq!(p2sh_res.status, VerificationStatus::Valid);
        assert_eq!(p2sh_res.format, Some(DetectedVariant::Bip137P2shP2wpkh));
        let note = p2sh_res.detail.expect("expected non-strict compat note");
        assert!(note.contains("not strict BIP-322"), "got: {note}");

        // Non-standard BIP-137 on P2WPKH (flags 39..=42) verifies with compat note.
        let p2wpkh_addr = Address::p2wpkh(&compressed, Network::Bitcoin);
        let p2wpkh_sig = sign_bip137_compat(&key, 39, message);
        let p2wpkh_res = verify(&p2wpkh_addr.to_string(), message, &p2wpkh_sig);
        assert_eq!(p2wpkh_res.status, VerificationStatus::Valid);
        assert_eq!(p2wpkh_res.format, Some(DetectedVariant::Bip137P2wpkh));
        let note = p2wpkh_res.detail.expect("expected non-strict compat note");
        assert!(note.contains("not strict BIP-322"), "got: {note}");

        // Bogus 65-byte flag-35 signature is still rejected.
        let mut bogus_p2sh = [0_u8; 65];
        bogus_p2sh[0] = 35;
        let bogus = verify(
            &p2sh_addr.to_string(),
            message,
            &STANDARD.encode(bogus_p2sh),
        );
        assert_eq!(bogus.status, VerificationStatus::Invalid);
        assert_eq!(bogus.format, Some(DetectedVariant::Bip137P2shP2wpkh));
        assert!(bogus.detail.is_some());
    }

    #[test]
    fn verifies_pof_with_onchain_caveat() {
        let key =
            PrivateKey::from_wif("L3VFeEujGtevx9w18HD1fhRbCH67Az2dpCymeRE1SoPK6XQtaN2k").unwrap();
        let secp = Secp256k1::new();
        let compressed = CompressedPublicKey::from_private_key(&secp, &key).unwrap();
        let addr = Address::p2wpkh(&compressed, Network::Bitcoin);
        let message = "Proof of funds test";

        let proof_input = bip322::ProofInput {
            outpoint: OutPoint::new(
                "1111111111111111111111111111111111111111111111111111111111111111"
                    .parse()
                    .unwrap(),
                0,
            ),
            prevout: TxOut {
                value: Amount::from_sat(100_000),
                script_pubkey: addr.script_pubkey(),
            },
            prev_tx: None,
            private_keys: vec![key],
            witness_script: None,
        };

        let pof = bip322::sign_pof(&addr, message, &[key], None, &[proof_input])
            .unwrap()
            .to_string();
        assert!(pof.starts_with(bip322::POF_SIGNATURE_PREFIX));

        let res = verify(&addr.to_string(), message, &pof);
        assert_eq!(res.status, VerificationStatus::Valid);
        assert_eq!(
            res.format,
            Some(DetectedVariant::Standard(Variant::ProofOfFunds))
        );
        let caveat = res.detail.expect("expected PoF on-chain caveat");
        assert!(caveat.contains("1 claimed UTXO"), "got: {caveat}");
        assert!(caveat.contains("not checked on-chain"), "got: {caveat}");
    }

    #[test]
    fn detects_prefixed_simple_and_full_signatures() {
        let simple_prefixed = format!(
            "{}AUB6B2Rbupzua8LTQIF06516wzl+cwKy1be8RgoiW0riyXdKwe6GTz/5Hnb37m67pJwIKCh+D5jDueG6KpvYpmu8",
            bip322::SIMPLE_SIGNATURE_PREFIX
        );
        let simple_res = verify(
            "bc1pcquvhrqv0q68t4m0hfq6tpn006qrskyc7yrqnp2uyrf2emg3wynsdjyk38",
            "PURVOQ544B6HUATVBJZN5EZJUU",
            &simple_prefixed,
        );
        assert_eq!(simple_res.status, VerificationStatus::Valid);
        assert_eq!(
            simple_res.format,
            Some(DetectedVariant::Standard(Variant::Simple))
        );
        assert_eq!(simple_res.detail, None);

        let full = upgrade_p2sh_simple_to_full(
            "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY",
            "hello",
            "AkcwRAIgftxN+awUPJMnz+eYHTWjWbAU1f2wiEuKDUp3a3RfyXoCIFEq/kYZ4zHMzxZQ66Tpm2MCAQ6ium54Hu53LeaW/QNlASED40LL6vwbWvyDmQPWBXlvPfrioNoA9teQlW54HJ2IJrc=",
        )
        .unwrap();
        let full_prefixed = format!("{}{}", bip322::FULL_SIGNATURE_PREFIX, full);
        let full_res = verify(
            "3L1h99dovCEBpWR5WxYnnpjQbA2gqTmMdY",
            "hello",
            &full_prefixed,
        );
        assert_eq!(full_res.status, VerificationStatus::Valid);
        assert_eq!(
            full_res.format,
            Some(DetectedVariant::Standard(Variant::Full))
        );
        assert_eq!(full_res.detail, None);
    }

    #[test]
    fn sixty_five_byte_segwit_witness_is_not_misclassified_as_legacy() {
        // 1 witness item of 63 bytes => 1 + 1 + 63 = 65 bytes total.
        let mut witness = Witness::new();
        witness.push([0xab_u8; 63]);
        let encoded = bip322::Proof::Simple(witness).to_unprefixed_base64();
        assert_eq!(STANDARD.decode(&encoded).unwrap().len(), 65);

        let res = verify("bc1zw508d6qejxtdg4y5r3zarvaryvaxxpcs", "hello", &encoded);
        assert_eq!(res.format, Some(DetectedVariant::Standard(Variant::Simple)));
        assert_eq!(res.status, VerificationStatus::Inconclusive);
    }

    #[test]
    fn inconclusive_unknown_segwit_version() {
        let result = verify("bc1zw508d6qejxtdg4y5r3zarvaryvaxxpcs", "hello", "AQEA");
        assert_eq!(result.status, VerificationStatus::Inconclusive);
        assert!(result.detail.is_some());
    }

    #[test]
    fn invalid_reports_specific_errors() {
        let wrong_msg = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "wrong message",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(wrong_msg.status, VerificationStatus::Invalid);
        let msg = wrong_msg.detail.unwrap();
        assert!(msg.contains("Invalid signature"), "got: {msg}");

        let wrong_signer = verify(
            "bc1qgg6lpr05az2l5kz402ddz5ez7fdu25kgmd40lf",
            "2V6TUTMSH4VQ3Z7WZWKYD7DFNH",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(wrong_signer.status, VerificationStatus::Invalid);
        assert_eq!(
            wrong_signer.detail.as_deref(),
            Some("Public key does not match")
        );

        let p2pkh = verify("1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa", "hello", "AAAA");
        assert_eq!(p2pkh.status, VerificationStatus::Invalid);
        let msg = p2pkh.detail.unwrap();
        assert!(msg.contains("native segwit"), "got: {msg}");

        let bad_addr = verify("not-an-address", "hello", "AAAA");
        assert_eq!(bad_addr.status, VerificationStatus::Invalid);
        assert_eq!(bad_addr.format, None);
        let msg = bad_addr.detail.unwrap();
        assert!(msg.contains("Failed to parse address"), "got: {msg}");
        assert!(msg.contains("base58"), "expected source cause, got: {msg}");

        let bad_b64 = verify("bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v", "hello", "!!!");
        assert_eq!(bad_b64.status, VerificationStatus::Invalid);
        let msg = bad_b64.detail.unwrap();
        assert!(msg.contains("Decode error for signature"), "got: {msg}");

        let empty_witness = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "hello",
            "AA==",
        );
        assert_eq!(empty_witness.status, VerificationStatus::Invalid);
        assert_eq!(empty_witness.detail.as_deref(), Some("Witness empty"));

        let empty_inputs = verify("", "", "");
        assert_eq!(empty_inputs.status, VerificationStatus::Invalid);
        assert_eq!(empty_inputs.format, None);
        assert!(empty_inputs.detail.is_some());

        // Whitespace in the message is cryptographically significant and must not be trimmed.
        let trailing_space_msg = verify(
            "bc1qqthe0hz8klx90e7stf6shclhsvqd5ly96pn53v",
            "2V6TUTMSH4VQ3Z7WZWKYD7DFNH ",
            "AkgwRQIhALC6hdfxNy1n45d7UXSskRBdfZW0Al259E1kDMpipdYkAiAJPfZqb+WurZuf1apU5xeE6Igui9dvt5tihQLDvxlY1AEhAqbnruyo677ktQjio7XOchO3w51Dh9AbRVngha5jtNfT",
        );
        assert_eq!(trailing_space_msg.status, VerificationStatus::Invalid);
    }

    #[test]
    fn format_error_deduplicates_embedded_source() {
        #[derive(Debug)]
        struct Inner;
        impl std::fmt::Display for Inner {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("root cause")
            }
        }
        impl std::error::Error for Inner {}

        #[derive(Debug)]
        struct OuterEmbedded(Inner);
        impl std::fmt::Display for OuterEmbedded {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "outer failed: {}", self.0)
            }
        }
        impl std::error::Error for OuterEmbedded {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }

        assert_eq!(
            format_error(&OuterEmbedded(Inner)),
            "outer failed: root cause"
        );
    }
}
