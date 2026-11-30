//! Divide il testo in sezioni `[Interface]` / `[Peer]` con le coppie `Chiave = valore`.

use super::{ConfError, reject};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Interface,
    Peer,
}

#[derive(Debug, Clone)]
pub struct Entry {
    /// Nome della chiave in minuscolo (WireGuard non distingue maiuscole).
    pub key: String,
    pub value: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub kind: SectionKind,
    pub line: usize,
    pub entries: Vec<Entry>,
}

pub fn split(text: &str) -> Result<Vec<Block>, ConfError> {
    let mut blocks: Vec<Block> = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let content = raw.split('#').next().unwrap_or("").trim();
        if content.is_empty() {
            continue;
        }
        if content.chars().any(|c| c.is_control() && c != '\t') {
            return reject(line, "caratteri di controllo");
        }
        if let Some(name) = content.strip_prefix('[') {
            let Some(name) = name.strip_suffix(']') else {
                return reject(line, "intestazione di sezione malformata");
            };
            let kind = match name.trim().to_ascii_lowercase().as_str() {
                "interface" => SectionKind::Interface,
                "peer" => SectionKind::Peer,
                other => return reject(line, format!("sezione [{other}] non ammessa")),
            };
            blocks.push(Block { kind, line, entries: Vec::new() });
            continue;
        }
        let Some((key, value)) = content.split_once('=') else {
            return reject(line, "atteso «Chiave = valore»");
        };
        let Some(block) = blocks.last_mut() else {
            return reject(line, "chiave fuori da una sezione");
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim().to_owned();
        block.entries.push(Entry { key, value, line });
    }
    Ok(blocks)
}
