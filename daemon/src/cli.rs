//! Riga di comando di `zycon-vpnd`.

use std::path::PathBuf;

use crate::platform;

pub const USAGE: &str = "\
uso: zycon-vpnd [run] [--endpoint PERCORSO|PIPE] [--state-dir CARTELLA] [--group GRUPPO]
     zycon-vpnd install | uninstall     (solo Windows: registra/rimuove il servizio)
     zycon-vpnd --version | --help

  --endpoint   socket Unix o named pipe (predefinito: quello di shared-proto)
  --state-dir  dove custodire le chiavi (predefinito: cartella di sistema)
  --group      gruppo Unix autorizzato a usare il socket (predefinito: zycon-vpn)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub endpoint: String,
    pub state_dir: PathBuf,
    pub group: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            endpoint: shared_proto::DEFAULT_ENDPOINT.to_owned(),
            state_dir: platform::default_state_dir(),
            group: shared_proto::UNIX_GROUP.to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Run(Options),
    /// Avviato dal gestore dei servizi di Windows.
    Service,
    Install,
    Uninstall,
    Help,
    Version,
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut args = args.into_iter().peekable();
    let command = match args.peek().map(String::as_str) {
        Some("service") => Some(Command::Service),
        Some("install") => Some(Command::Install),
        Some("uninstall") => Some(Command::Uninstall),
        Some("--help" | "-h") => Some(Command::Help),
        Some("--version" | "-V") => Some(Command::Version),
        Some("run") => {
            args.next();
            None
        }
        _ => None,
    };
    if let Some(c) = command {
        args.next();
        return match args.next() {
            Some(extra) => Err(format!("argomento inatteso: {extra}")),
            None => Ok(c),
        };
    }
    let mut o = Options::default();
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{flag} vuole un valore"));
        match flag.as_str() {
            "--endpoint" => o.endpoint = value()?,
            "--state-dir" => o.state_dir = PathBuf::from(value()?),
            "--group" => o.group = value()?,
            other => return Err(format!("opzione sconosciuta: {other}")),
        }
    }
    Ok(Command::Run(o))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(args: &[&str]) -> Result<Command, String> {
        parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn comandi() {
        assert_eq!(p(&[]), Ok(Command::Run(Options::default())));
        assert_eq!(p(&["install"]), Ok(Command::Install));
        assert!(p(&["install", "x"]).is_err());
        let Ok(Command::Run(o)) = p(&["run", "--endpoint", "/tmp/s", "--group", "wheel"]) else {
            panic!("atteso run");
        };
        assert_eq!((o.endpoint.as_str(), o.group.as_str()), ("/tmp/s", "wheel"));
        assert!(p(&["--state-dir"]).is_err());
        assert!(p(&["--boh"]).is_err());
    }
}
