//! AppImage su Linux: l'app si registra da sé nel menu e nel dock dell'utente.
//!
//! Un'AppImage non viene installata, quindi nessun file `.desktop` la descrive e il dock
//! mostra l'icona generica (GNOME e KDE associano la finestra al `.desktop` con lo stesso
//! `StartupWMClass`). All'avvio da AppImage si scrivono in `$XDG_DATA_HOME` (di solito
//! `~/.local/share`) il `.desktop` che punta al file `.AppImage` e le icone nel tema
//! `hicolor`: niente privilegi, niente file di sistema. Il `.deb` installa già i suoi.

use std::fs;
use std::io;
use std::path::Path;

const ID: &str = "zycon-vpn";

const ICONS: [(&str, &[u8]); 3] = [
    ("32x32", include_bytes!("../icons/32x32.png")),
    ("128x128", include_bytes!("../icons/128x128.png")),
    ("256x256", include_bytes!("../icons/128x128@2x.png")),
];

/// Argomento di `Exec=` tra virgolette (Desktop Entry Specification, «The Exec key»): `"`,
/// `` ` ``, `$` e `\` vanno preceduti da `\`, e nel file la regola generale delle stringhe
/// (`\\` per `\`) si applica prima, quindi `$` diventa `\\$` e `\` diventa `\\\\`.
fn quoted(path: &Path) -> String {
    let mut out = String::from("\"");
    for c in path.to_string_lossy().chars() {
        match c {
            '\\' => out.push_str(r"\\\\"),
            '"' | '`' | '$' => {
                out.push_str(r"\\");
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn desktop_text(appimage: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Zycon VPN\nComment=Client VPN di Zycon\n\
         Exec={}\nIcon={ID}\nStartupWMClass={ID}\nCategories=Network;\nTerminal=false\n",
        quoted(appimage)
    )
}

/// Scrive un file solo se il contenuto è diverso; `true` se l'ha scritto.
fn write_if_changed(path: &Path, content: &[u8]) -> io::Result<bool> {
    if fs::read(path).is_ok_and(|old| old == content) {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, content)?;
    Ok(true)
}

/// Registra (o aggiorna, se l'AppImage è stata spostata) `.desktop` e icone sotto `data_dir`.
pub fn register(data_dir: &Path, appimage: &Path) -> io::Result<bool> {
    let mut changed = false;
    for (size, png) in ICONS {
        let path = data_dir.join("icons/hicolor").join(size).join("apps").join(format!("{ID}.png"));
        changed |= write_if_changed(&path, png)?;
    }
    let desktop = data_dir.join("applications").join(format!("{ID}.desktop"));
    changed |= write_if_changed(&desktop, desktop_text(appimage).as_bytes())?;
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrive_desktop_e_icone_e_la_seconda_volta_non_tocca_niente() {
        let dir = tempfile::tempdir().unwrap();
        let img = Path::new("/home/anna/App/Zycon VPN_2.0.1_amd64.AppImage");
        assert!(register(dir.path(), img).unwrap());
        let text = fs::read_to_string(dir.path().join("applications/zycon-vpn.desktop")).unwrap();
        assert!(text.contains("Exec=\"/home/anna/App/Zycon VPN_2.0.1_amd64.AppImage\"\n"));
        assert!(text.contains("StartupWMClass=zycon-vpn\n"));
        assert!(dir.path().join("icons/hicolor/256x256/apps/zycon-vpn.png").is_file());
        assert!(!register(dir.path(), img).unwrap());
        assert!(register(dir.path(), Path::new("/opt/zycon.AppImage")).unwrap());
    }

    #[test]
    fn virgolette_e_caratteri_riservati_nel_percorso() {
        assert_eq!(quoted(Path::new(r#"/a/$b"c`d\e"#)), r#""/a/\\$b\\"c\\`d\\\\e""#);
    }
}
