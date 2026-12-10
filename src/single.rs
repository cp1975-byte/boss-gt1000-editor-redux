//! Two copies can't share the unit, so a second start only shows the first one's window.

use crate::host::bring_to_front;
use std::io::{Read, Write};
use std::path::Path;
use std::thread::spawn;

#[cfg(unix)]
pub fn shown_by_first_copy(config: &Path) -> bool {
    use std::os::unix::net::{UnixListener, UnixStream};
    let dir = std::env::var_os("XDG_RUNTIME_DIR").map_or_else(|| config.to_path_buf(), Into::into);
    let _ = std::fs::create_dir_all(&dir);
    let socket = dir.join("boss-gt1000-editor-redux.sock");
    if let Ok(mut s) = UnixStream::connect(&socket) {
        return s.write_all(b"1").is_ok();
    }
    let _ = std::fs::remove_file(&socket); // left by a copy that ended badly
    if let Ok(listener) = UnixListener::bind(&socket) {
        spawn(move || {
            for mut s in listener.incoming().flatten() {
                let _ = s.read(&mut [0]);
                bring_to_front();
            }
        });
    }
    false
}

/// The first copy listens on this computer only, and leaves its port's number in a file.
#[cfg(not(unix))]
pub fn shown_by_first_copy(config: &Path) -> bool {
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::time::Duration;
    const HELLO: &[u8; 24] = b"boss-gt1000-editor-redux";
    let wait = Some(Duration::from_millis(500));
    let note = config.join("running");
    let port = std::fs::read_to_string(&note).ok().and_then(|p| p.trim().parse::<u16>().ok());
    if let Some(mut s) = port.and_then(|p| TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, p).into(), Duration::from_millis(500)).ok()) {
        // Another program may have that port by now; only a copy of this one answers.
        let mut answer = [0; HELLO.len()];
        let _ = s.set_read_timeout(wait);
        if s.write_all(HELLO).and_then(|_| s.read_exact(&mut answer)).is_ok() && &answer == HELLO {
            return true;
        }
    }
    if let Ok(listener) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) {
        if let Ok(at) = listener.local_addr() {
            let _ = crate::files::replace(&note, at.port().to_string().as_bytes());
        }
        spawn(move || {
            for mut s in listener.incoming().flatten() {
                let mut asked = [0; HELLO.len()];
                let _ = s.set_read_timeout(wait);
                if s.read_exact(&mut asked).is_ok() && &asked == HELLO {
                    let _ = s.write_all(HELLO);
                    bring_to_front();
                }
            }
        });
    }
    false
}
