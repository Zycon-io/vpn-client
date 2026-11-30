//! Accesso al canale VPN: password (+ TOTP o codice di backup), OAuth con
//! PKCE, ripristino all'avvio, uscita. Credenziali e token restano qui: la UI
//! riceve solo l'esito e l'utente.

mod flow;
mod oauth;
pub mod pkce;

pub use flow::{Auth, LoginOutcome};

#[cfg(test)]
mod tests;
