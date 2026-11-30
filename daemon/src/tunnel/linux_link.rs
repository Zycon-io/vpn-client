//! Ultima risorsa per abbassare il tunnel su Linux. `remove_interface` della libreria pulisce
//! il DNS *prima* di cancellare il link e, se il sistema non ha né systemd-resolved né
//! resolvconf, si ferma con un errore lasciando l'interfaccia su: qui la si cancella
//! direttamente via netlink (`RTM_DELLINK`).

use std::io;

use netlink_packet_core::{NLM_F_ACK, NLM_F_REQUEST, NetlinkMessage, NetlinkPayload};
use netlink_packet_route::RouteNetlinkMessage;
use netlink_packet_route::link::{LinkAttribute, LinkMessage};
use netlink_sys::{Socket, SocketAddr, protocols::NETLINK_ROUTE};

/// Cancella il link `ifname`; se non esiste già più va bene lo stesso.
pub fn delete(ifname: &str) -> io::Result<()> {
    let mut link = LinkMessage::default();
    link.attributes.push(LinkAttribute::IfName(ifname.into()));
    let mut request = NetlinkMessage::from(RouteNetlinkMessage::DelLink(link));
    request.header.flags = NLM_F_REQUEST | NLM_F_ACK;
    request.finalize();
    let mut buf = vec![0u8; request.buffer_len()];
    request.serialize(&mut buf);

    let socket = Socket::new(NETLINK_ROUTE)?;
    socket.connect(&SocketAddr::new(0, 0))?;
    socket.send(&buf, 0)?;
    let mut reply = Vec::with_capacity(8192);
    socket.recv(&mut reply, 0)?;
    let reply = NetlinkMessage::<RouteNetlinkMessage>::deserialize(&reply).map_err(io::Error::other)?;
    match reply.payload {
        NetlinkPayload::Error(e) => match e.code {
            None => Ok(()),
            Some(code) if -code.get() == nix::libc::ENODEV => Ok(()),
            Some(code) => Err(io::Error::from_raw_os_error(-code.get())),
        },
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    const INNER: &str = "ZYCON_LINK_TEST_INNER";

    /// Dentro `unshare -rn` (root solo nel proprio namespace): crea un link e lo cancella.
    #[test]
    fn cancella_link_in_namespace() {
        if std::env::var_os(INNER).is_none() {
            let status = Command::new("unshare")
                .args(["--user", "--map-root-user", "--net", "--"])
                .arg(std::env::current_exe().unwrap())
                .args(["--exact", "tunnel::linux_link::tests::cancella_link_in_namespace"])
                .env(INNER, "1")
                .status()
                .expect("unshare (util-linux)");
            assert!(status.success(), "test nel namespace fallito o user namespace non disponibili");
            return;
        }
        let ip = |args: &[&str]| Command::new("ip").args(args).status().unwrap().success();
        assert!(ip(&["link", "add", "zycon99", "type", "dummy"]));
        super::delete("zycon99").unwrap();
        assert!(!ip(&["link", "show", "zycon99"]));
        super::delete("zycon99").unwrap();
    }
}
