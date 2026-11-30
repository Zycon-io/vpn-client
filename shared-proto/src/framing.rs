//! Una riga JSON per messaggio, al massimo [`MAX_FRAME`] byte (`\n` compreso).

use std::io::{self, BufRead, Read, Write};

use serde::Serialize;

use crate::MAX_FRAME;

/// Legge una riga. `Ok(None)` = l'altro capo ha chiuso. Riga oltre il limite o non
/// terminata alla chiusura → `InvalidData`.
pub fn read_frame<R: BufRead>(reader: &mut R) -> io::Result<Option<Vec<u8>>> {
    let mut buf = Vec::new();
    let n = reader.by_ref().take(MAX_FRAME as u64).read_until(b'\n', &mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    if buf.last() != Some(&b'\n') {
        let msg = if n >= MAX_FRAME { "riga oltre 64 KiB" } else { "riga troncata" };
        return Err(io::Error::new(io::ErrorKind::InvalidData, msg));
    }
    buf.pop();
    Ok(Some(buf))
}

/// Serializza `value` su una riga sola e la scrive con `\n`.
pub fn write_frame<W: Write, T: Serialize>(writer: &mut W, value: &T) -> io::Result<()> {
    let mut line = serde_json::to_vec(value).map_err(io::Error::other)?;
    line.push(b'\n');
    if line.len() > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "messaggio oltre 64 KiB"));
    }
    writer.write_all(&line)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legge_righe_e_fine() {
        let mut r = io::Cursor::new(b"{\"a\":1}\n{}\n".to_vec());
        assert_eq!(read_frame(&mut r).unwrap().unwrap(), b"{\"a\":1}");
        assert_eq!(read_frame(&mut r).unwrap().unwrap(), b"{}");
        assert!(read_frame(&mut r).unwrap().is_none());
    }

    #[test]
    fn rifiuta_righe_lunghe_o_troncate() {
        let mut long = vec![b'x'; MAX_FRAME + 10];
        long.push(b'\n');
        assert!(read_frame(&mut io::Cursor::new(long)).is_err());
        assert!(read_frame(&mut io::Cursor::new(b"{}".to_vec())).is_err());
        let mut exact = vec![b'x'; MAX_FRAME - 1];
        exact.push(b'\n');
        assert_eq!(read_frame(&mut io::Cursor::new(exact)).unwrap().unwrap().len(), MAX_FRAME - 1);
    }

    #[test]
    fn scrive_una_riga() {
        let mut out = Vec::new();
        write_frame(&mut out, &serde_json::json!({"id": 1})).unwrap();
        assert_eq!(out, b"{\"id\":1}\n");
    }
}
