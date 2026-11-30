//! DPAPI in ambito macchina dentro una cartella con ACL solo SYSTEM e Administrators.
//! L'ambito macchina permetterebbe a qualunque processo locale di decifrare: per questo
//! il file è leggibile solo dagli amministratori.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_LOCAL_MACHINE, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
    CryptUnprotectData,
};

use crate::winsec::{STATE_DIR_SDDL, set_dacl};

pub fn secure_dir(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    set_dacl(dir, STATE_DIR_SDDL)
}

pub fn read_secret(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(blob) => dpapi(&blob, false).map(Some),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write_secret(path: &Path, data: &[u8]) -> io::Result<()> {
    let blob = dpapi(data, true)?;
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&blob)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path)
}

fn dpapi(input: &[u8], protect: bool) -> io::Result<Vec<u8>> {
    let len = u32::try_from(input.len()).map_err(io::Error::other)?;
    let data_in = CRYPT_INTEGER_BLOB { cbData: len, pbData: input.as_ptr() as *mut u8 };
    let mut out = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    let flags = CRYPTPROTECT_UI_FORBIDDEN | if protect { CRYPTPROTECT_LOCAL_MACHINE } else { 0 };
    // SAFETY: i blob puntano a memoria valida per la durata della chiamata; `out` viene
    // allocato da Windows e liberato qui sotto con LocalFree.
    let ok = unsafe {
        use std::ptr::{null, null_mut};
        if protect {
            CryptProtectData(&data_in, null(), null(), null(), null(), flags, &mut out)
        } else {
            CryptUnprotectData(&data_in, null_mut(), null(), null(), null(), flags, &mut out)
        }
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `out.pbData` contiene `out.cbData` byte allocati da DPAPI.
    let result = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec() };
    unsafe { LocalFree(out.pbData as _) };
    Ok(result)
}
