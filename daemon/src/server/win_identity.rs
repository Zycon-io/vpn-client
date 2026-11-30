//! Identità del client della named pipe: SID dell'utente (impersonazione del client,
//! lettura del token, ritorno all'identità del servizio) e pid del processo.

use std::io;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LocalFree};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{
    GetTokenInformation, RevertToSelf, TOKEN_QUERY, TOKEN_USER, TokenUser,
};
use windows_sys::Win32::System::Pipes::{GetNamedPipeClientProcessId, ImpersonateNamedPipeClient};
use windows_sys::Win32::System::Threading::{GetCurrentThread, OpenThreadToken};

use crate::caller::Caller;

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(()) }
}

/// Token del client, letto impersonandolo per il tempo minimo indispensabile.
fn client_token(pipe: HANDLE) -> io::Result<HANDLE> {
    // SAFETY: `pipe` è un'istanza connessa; RevertToSelf annulla sempre l'impersonazione.
    unsafe {
        check(ImpersonateNamedPipeClient(pipe))?;
        let mut token: HANDLE = std::ptr::null_mut();
        let opened = OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, 1, &mut token);
        let err = io::Error::last_os_error();
        if RevertToSelf() == 0 {
            // Restare con l'identità del client sarebbe peggio che fermarsi.
            panic!("RevertToSelf fallita: {}", io::Error::last_os_error());
        }
        if opened == 0 { Err(err) } else { Ok(token) }
    }
}

fn sid_string(token: HANDLE) -> io::Result<String> {
    let mut len = 0u32;
    // SAFETY: prima chiamata per la dimensione, seconda col buffer allineato a u64.
    unsafe {
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut len);
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        check(GetTokenInformation(token, TokenUser, buf.as_mut_ptr().cast(), len, &mut len))?;
        let user = &*(buf.as_ptr() as *const TOKEN_USER);
        let mut wide: *mut u16 = std::ptr::null_mut();
        check(ConvertSidToStringSidW(user.User.Sid, &mut wide))?;
        let n = (0..).take_while(|&i| *wide.add(i) != 0).count();
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(wide, n));
        LocalFree(wide.cast());
        Ok(sid)
    }
}

pub fn caller(pipe: HANDLE) -> io::Result<Caller> {
    let token = client_token(pipe)?;
    let sid = sid_string(token);
    // SAFETY: `token` è stato aperto da OpenThreadToken.
    unsafe { CloseHandle(token) };
    let mut pid = 0u32;
    // SAFETY: `pipe` è un'istanza valida, `pid` è scrivibile.
    let pid = (unsafe { GetNamedPipeClientProcessId(pipe, &mut pid) } != 0).then_some(pid);
    Ok(Caller { owner: sid?, pid })
}
