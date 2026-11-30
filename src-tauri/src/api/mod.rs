//! Canale `/api/vpn/` del backend Zycon.

mod client;
mod endpoints;
mod errors;
mod refresh;
pub mod server_url;
mod session;
pub mod types;

pub use client::ApiClient;

#[cfg(test)]
mod tests;
