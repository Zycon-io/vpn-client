//! Chi sta chiamando: l'utente del sistema operativo letto dal trasporto
//! (`SO_PEERCRED` / `getpeereid` / token del client della pipe), mai dichiarato dal client.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// Identificativo stabile dell'utente: uid (Unix) o SID (Windows). Lega le chiavi.
    pub owner: String,
    /// Per i log (pid del processo, se noto).
    pub pid: Option<u32>,
}

impl std::fmt::Display for Caller {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.pid {
            Some(pid) => write!(f, "utente {} (pid {pid})", self.owner),
            None => write!(f, "utente {}", self.owner),
        }
    }
}
