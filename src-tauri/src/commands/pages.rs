//! Pagine del server aperte nel browser di sistema. La UI sceglie fra pagine
//! note; l'URL lo compone l'app (nessun indirizzo arbitrario dalla UI).

use std::sync::Arc;

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::core::AppCore;
use crate::error::{codes, AppError, AppResult};

/// Percorso della pagina per `lang` (`it` o `en`), o `None` se sconosciuta.
pub fn page_path(page: &str, lang: &str, vai_a: Option<&str>) -> Option<String> {
    let lang = if lang == "en" { "en" } else { "it" };
    Some(match page {
        "setup_2fa" => format!("/{lang}/account/setup/"),
        "signup" => format!("/{lang}/account/signup/"),
        "password_reset" => format!("/{lang}/password_reset/"),
        "panel" => format!("/{lang}/"),
        // `vai_a` del server: solo percorsi relativi (niente `//host`).
        "redirect" => vai_a.filter(|p| p.starts_with('/') && !p.starts_with("//"))?.to_owned(),
        _ => return None,
    })
}

#[tauri::command]
pub async fn open_server_page(
    app: AppHandle,
    core: State<'_, Arc<AppCore>>,
    page: String,
    lang: String,
    vai_a: Option<String>,
) -> AppResult<()> {
    let path = page_path(&page, &lang, vai_a.as_deref()).ok_or_else(|| AppError::new(codes::INVALID_INPUT))?;
    let url = core.api.url(&path);
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| AppError::new(codes::INTERNAL).with_detail(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::page_path;

    #[test]
    fn pagine_note_nella_lingua() {
        assert_eq!(page_path("setup_2fa", "it", None).unwrap(), "/it/account/setup/");
        assert_eq!(page_path("signup", "en", None).unwrap(), "/en/account/signup/");
        assert_eq!(page_path("password_reset", "fr", None).unwrap(), "/it/password_reset/");
        assert!(page_path("altro", "it", None).is_none());
    }

    #[test]
    fn redirect_solo_relativo() {
        assert_eq!(page_path("redirect", "it", Some("/it/account/in-attesa/")).unwrap(), "/it/account/in-attesa/");
        assert!(page_path("redirect", "it", Some("//evil.example/")).is_none());
        assert!(page_path("redirect", "it", Some("https://evil.example/")).is_none());
        assert!(page_path("redirect", "it", None).is_none());
    }
}
