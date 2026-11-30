//! Apertura del trasporto locale: socket Unix o named pipe Windows.

use std::io;
use std::time::Duration;

#[cfg(unix)]
/// Tempo massimo di attesa di una risposta (alzare un tunnel può risolvere DNS).
pub const RESPONSE_TIMEOUT: Duration = Duration::from_secs(30);

#[cfg(unix)]
pub type Stream = std::os::unix::net::UnixStream;

#[cfg(unix)]
pub fn connect(endpoint: &str) -> io::Result<Stream> {
    let stream = Stream::connect(endpoint)?;
    stream.set_read_timeout(Some(RESPONSE_TIMEOUT))?;
    stream.set_write_timeout(Some(RESPONSE_TIMEOUT))?;
    Ok(stream)
}

#[cfg(windows)]
pub type Stream = std::fs::File;

/// Le istanze della pipe sono tutte occupate: si riprova.
#[cfg(windows)]
const ERROR_PIPE_BUSY: i32 = 231;

#[cfg(windows)]
pub fn connect(endpoint: &str) -> io::Result<Stream> {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        match std::fs::OpenOptions::new().read(true).write(true).open(endpoint) {
            Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                if std::time::Instant::now() >= deadline {
                    return Err(e);
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            other => return other,
        }
    }
}
