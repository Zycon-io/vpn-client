//! Versioni di `zycon-vpnd`: riga di `--version` e confronto «x.y.z».

/// `zycon-vpnd 0.1.0` → `0.1.0`.
pub fn parse_version_line(out: &str) -> Option<String> {
    let v = out.trim().strip_prefix("zycon-vpnd ")?.trim();
    (!v.is_empty() && !v.contains(char::is_whitespace)).then(|| v.to_owned())
}

fn numbers(v: &str) -> Option<Vec<u64>> {
    let core = v.split(['-', '+']).next()?;
    core.split('.').map(|p| p.parse().ok()).collect()
}

/// `installed` è più vecchio di `bundled`? Con versioni non numeriche basta che differiscano.
/// Un servizio più nuovo (es. dal `.deb`) non va «aggiornato» all'indietro.
pub fn older(installed: &str, bundled: &str) -> bool {
    match (numbers(installed), numbers(bundled)) {
        (Some(a), Some(b)) => a < b,
        _ => installed != bundled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riga_della_versione() {
        assert_eq!(parse_version_line("zycon-vpnd 0.1.0\n").as_deref(), Some("0.1.0"));
        assert_eq!(parse_version_line("altro 1.0"), None);
        assert_eq!(parse_version_line("zycon-vpnd "), None);
    }

    #[test]
    fn confronto() {
        assert!(older("0.1.0", "0.2.0"));
        assert!(older("0.9.9", "0.10.0"));
        assert!(older("1.0", "1.0.1"));
        assert!(!older("0.2.0", "0.2.0"));
        assert!(!older("0.3.0", "0.2.0"));
        assert!(!older("0.2.0-rc1", "0.2.0"));
        assert!(older("dev", "0.2.0"));
        assert!(!older("dev", "dev"));
    }
}
