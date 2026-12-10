use std::os::unix::net::UnixDatagram;
use std::path::Path;

/// Whether `NOTIFY_SOCKET` names a socket in the abstract namespace rather than a file.
///
/// **A named predicate rather than an `if` inside `send`, so that it can be tested.** systemd
/// uses the abstract namespace when told to, and Rust cannot open one by path: `send_to` on a
/// name beginning `@` looks for a *file* so called and fails. That failure is indistinguishable
/// from any other — no file appears either way — so a test of `send`'s behaviour cannot tell
/// whether this branch exists. Testing the decision is the only way to hold it.
///
/// Skipped rather than supported because the filesystem socket is what systemd uses by default
/// and what the appliance gets. Reported rather than ignored, because the consequence is a boot
/// splash held until the unit's start timeout, with nothing anywhere saying why.
pub fn is_abstract(socket: &Path) -> bool {
    socket.to_string_lossy().starts_with('@')
}

pub fn send(socket: &Path, message: &str) {
    if is_abstract(socket) {
        tracing::debug!(
            socket = %socket.display(),
            "NOTIFY_SOCKET is an abstract socket, which this cannot open; not notifying"
        );
        return;
    }

    // Bound to nothing: a datagram socket needs no address of its own to send, and binding one
    // would leave a file behind for systemd to have opinions about.
    match UnixDatagram::unbound().and_then(|sock| sock.send_to(message.as_bytes(), socket)) {
        Ok(_) => tracing::debug!(%message, "told the service manager"),
        Err(error) => tracing::debug!(
            %error,
            socket = %socket.display(),
            "could not tell the service manager; it will fall back to its own timeout"
        ),
    }
}
