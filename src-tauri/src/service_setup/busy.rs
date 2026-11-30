//! Una sola installazione per volta (la finestra della password può restare aperta).

use std::sync::atomic::{AtomicBool, Ordering};

use crate::error::{AppError, AppResult};

static BUSY: AtomicBool = AtomicBool::new(false);

pub struct BusyGuard;

impl BusyGuard {
    pub fn take() -> AppResult<Self> {
        if BUSY.swap(true, Ordering::SeqCst) {
            return Err(AppError::new("busy"));
        }
        Ok(Self)
    }
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        BUSY.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_per_volta() {
        let first = BusyGuard::take().unwrap();
        assert_eq!(BusyGuard::take().err().unwrap().code, "busy");
        drop(first);
        assert!(BusyGuard::take().is_ok());
    }
}
