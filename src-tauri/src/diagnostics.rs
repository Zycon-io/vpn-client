//! Registro breve degli eventi (ultimi 300) e rapporto copiabile per il
//! supporto. Mai token, password o chiavi private: solo fatti e codici.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LINES: usize = 300;

#[derive(Default)]
pub struct Diagnostics {
    lines: Mutex<VecDeque<String>>,
}

impl Diagnostics {
    pub fn log(&self, message: impl AsRef<str>) {
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let line = format!("[{}] {}", utc_time(secs), message.as_ref());
        eprintln!("{line}");
        let mut lines = self.lines.lock().unwrap();
        if lines.len() == MAX_LINES {
            lines.pop_front();
        }
        lines.push_back(line);
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().iter().cloned().collect()
    }
}

/// `AAAA-MM-GG hh:mm:ss UTC` senza dipendenze (algoritmo dei giorni civili).
pub fn utc_time(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Abbrevia una chiave pubblica per il rapporto.
pub fn short_key(key: &str) -> String {
    key.chars().take(8).collect::<String>() + "…"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_utc() {
        assert_eq!(utc_time(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc_time(1_795_770_088), "2026-11-27 09:01:28 UTC");
    }

    #[test]
    fn registro_limitato() {
        let d = Diagnostics::default();
        for i in 0..(MAX_LINES + 5) {
            d.log(format!("riga {i}"));
        }
        let lines = d.lines();
        assert_eq!(lines.len(), MAX_LINES);
        assert!(lines[0].ends_with("riga 5"));
    }
}
