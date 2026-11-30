//! Sottoreti locali su Windows con `GetAdaptersAddresses`: indirizzi unicast e
//! `OnLinkPrefixLength` degli adattatori attivi.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use defguard_wireguard_rs::net::IpAddrMask;
use windows_sys::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, NO_ERROR};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses,
    IF_TYPE_SOFTWARE_LOOPBACK, IP_ADAPTER_ADDRESSES_LH,
};
use windows_sys::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR, SOCKADDR_IN, SOCKADDR_IN6};

use super::OWN_PREFIX;
use crate::tunnel::prefix;

/// SAFETY: `sa` punta a un `SOCKADDR` valido fornito da `GetAdaptersAddresses`.
unsafe fn ip(sa: *const SOCKADDR) -> Option<IpAddr> {
    if sa.is_null() {
        return None;
    }
    match unsafe { (*sa).sa_family } {
        AF_INET => {
            let addr = unsafe { (*sa.cast::<SOCKADDR_IN>()).sin_addr.S_un.S_addr };
            Some(IpAddr::V4(Ipv4Addr::from(addr.to_ne_bytes())))
        }
        AF_INET6 => Some(IpAddr::V6(Ipv6Addr::from(unsafe { (*sa.cast::<SOCKADDR_IN6>()).sin6_addr.u.Byte }))),
        _ => None,
    }
}

/// SAFETY: `p` è nullo o una stringa UTF-16 terminata da zero.
unsafe fn wide(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let len = (0..).take_while(|&i| unsafe { *p.add(i) } != 0).count();
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, len) })
}

/// Buffer dell'elenco degli adattatori (allineato a 8 byte, come le strutture).
fn adapters() -> Result<Vec<u64>, String> {
    let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
    let mut size: u32 = 16 * 1024;
    for _ in 0..4 {
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let first = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: buffer scrivibile di almeno `size` byte; `size` viene aggiornato se non basta.
        let rc = unsafe { GetAdaptersAddresses(u32::from(AF_UNSPEC), flags, std::ptr::null(), first, &mut size) };
        match rc {
            NO_ERROR => return Ok(buf),
            ERROR_BUFFER_OVERFLOW => continue,
            other => return Err(format!("GetAdaptersAddresses: errore {other}")),
        }
    }
    Err("GetAdaptersAddresses: elenco degli adattatori in continuo cambiamento".into())
}

pub fn local_subnets() -> Result<Vec<IpAddrMask>, String> {
    let mut buf = adapters()?;
    let mut out = Vec::new();
    let mut adapter = buf.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>().cast_const();
    // SAFETY: lista concatenata scritta da `GetAdaptersAddresses` dentro `buf`, viva fin qui.
    while let Some(a) = unsafe { adapter.as_ref() } {
        adapter = a.Next;
        let name = unsafe { wide(a.FriendlyName) };
        if a.OperStatus != IfOperStatusUp || a.IfType == IF_TYPE_SOFTWARE_LOOPBACK || name.starts_with(OWN_PREFIX) {
            continue;
        }
        let mut unicast = a.FirstUnicastAddress.cast_const();
        while let Some(u) = unsafe { unicast.as_ref() } {
            unicast = u.Next;
            if let Some(addr) = unsafe { ip(u.Address.lpSockaddr) } {
                let net = prefix::network(addr, u.OnLinkPrefixLength);
                if !addr.is_loopback() && !out.contains(&net) {
                    out.push(net);
                }
            }
        }
    }
    Ok(out)
}
