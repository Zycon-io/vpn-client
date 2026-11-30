//! PKCE S256 (RFC 7636) per l'accesso OAuth dal browser di sistema (RFC 8252).
//!
//! Il browser porta solo la `code_challenge`; il `code_verifier` resta in
//! questo processo e viaggia solo nel corpo del polling (mai in un URL).

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use url::form_urlencoded;
use zeroize::Zeroizing;

pub struct Pkce {
    pub session_id: String,
    pub verifier: Zeroizing<String>,
    pub challenge: String,
}

fn random_bytes() -> [u8; 32] {
    let mut buf = [0u8; 32];
    OsRng.fill_bytes(&mut buf);
    buf
}

pub fn challenge_for(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

impl Pkce {
    pub fn generate() -> Self {
        let session_id: String = random_bytes().iter().map(|b| format!("{b:02x}")).collect();
        let verifier = Zeroizing::new(URL_SAFE_NO_PAD.encode(random_bytes()));
        let challenge = challenge_for(&verifier);
        Self { session_id, verifier, challenge }
    }

    /// `{origin}/oauth/login/<backend>/?next=/api/vpn/auth/oauth-exchange/?…`
    pub fn login_url(&self, origin: &str, backend: &str) -> String {
        let exchange: String = form_urlencoded::Serializer::new(String::new())
            .append_pair("session_id", &self.session_id)
            .append_pair("code_challenge", &self.challenge)
            .append_pair("code_challenge_method", "S256")
            .finish();
        let next = format!("{origin}/api/vpn/auth/oauth-exchange/?{exchange}");
        let query: String = form_urlencoded::Serializer::new(String::new()).append_pair("next", &next).finish();
        format!("{origin}/oauth/login/{backend}/?{query}")
    }
}

/// Nome del backend di python-social-auth per il provider.
pub fn backend_for(provider: &str) -> Option<&'static str> {
    match provider {
        "google" => Some("google-oauth2"),
        "microsoft" => Some("microsoft-graph"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vettore_rfc7636_appendice_b() {
        assert_eq!(
            challenge_for("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn valori_casuali_e_formato() {
        let a = Pkce::generate();
        let b = Pkce::generate();
        assert_ne!(a.session_id, b.session_id);
        assert_eq!(a.session_id.len(), 64);
        assert_eq!(a.verifier.len(), 43);
        assert_eq!(a.challenge, challenge_for(&a.verifier));
    }

    #[test]
    fn url_porta_la_challenge_non_il_verifier() {
        let p = Pkce::generate();
        let url = p.login_url("https://console.zycon.io", "google-oauth2");
        assert!(url.starts_with("https://console.zycon.io/oauth/login/google-oauth2/?next="));
        assert!(url.contains(&p.challenge));
        assert!(url.contains("S256"));
        assert!(!url.contains(p.verifier.as_str()));
        assert_eq!(backend_for("microsoft"), Some("microsoft-graph"));
        assert_eq!(backend_for("github"), None);
    }
}
