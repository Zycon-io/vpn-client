//! Lettura e scrittura atomica di `settings.json` (file temporaneo + rename).

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::Settings;
use crate::error::{codes, AppError, AppResult};

pub struct SettingsStore {
    path: Option<PathBuf>,
    data: Mutex<Settings>,
}

impl SettingsStore {
    /// Carica da `dir/settings.json`; un file illeggibile riparte dai predefiniti.
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("settings.json");
        let data = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self { path: Some(path), data: Mutex::new(data) }
    }

    /// Solo in memoria (test).
    #[cfg(test)]
    pub fn in_memory(data: Settings) -> Self {
        Self { path: None, data: Mutex::new(data) }
    }

    pub fn get(&self) -> Settings {
        self.data.lock().unwrap().clone()
    }

    pub fn update<F: FnOnce(&mut Settings)>(&self, f: F) -> AppResult<Settings> {
        let mut data = self.data.lock().unwrap();
        f(&mut data);
        if let Some(path) = &self.path {
            write_private(path, &serde_json::to_vec_pretty(&*data).expect("settings"))?;
        }
        Ok(data.clone())
    }
}

fn write_private(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let io_err = |e: std::io::Error| AppError::new(codes::INTERNAL).with_detail(e.to_string());
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(io_err)?;
    }
    let tmp = path.with_extension("json.tmp");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).map_err(io_err)?;
    file.write_all(bytes).map_err(io_err)?;
    file.sync_all().map_err(io_err)?;
    fs::rename(&tmp, path).map_err(io_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salva_e_rilegge_con_permessi_privati() {
        let dir = tempfile::tempdir().unwrap();
        let store = SettingsStore::open(dir.path());
        assert_eq!(store.get().server_url, "https://console.zycon.io");
        store.update(|s| s.language = "en".into()).unwrap();
        let again = SettingsStore::open(dir.path());
        assert_eq!(again.get().language, "en");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(dir.path().join("settings.json")).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn file_rovinato_riparte_dai_predefiniti() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), b"{non json").unwrap();
        assert_eq!(SettingsStore::open(dir.path()).get(), Settings::default());
    }
}
