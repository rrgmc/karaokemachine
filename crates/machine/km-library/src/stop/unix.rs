//! Unix: SIGTERM, which is what `systemctl stop` sends, and SIGINT, which is Ctrl-C in a terminal.

use tokio::signal::unix::{signal, SignalKind};

pub(super) async fn requested() {
    let terminate = listen(SignalKind::terminate(), "SIGTERM");
    let interrupt = listen(SignalKind::interrupt(), "SIGINT");
    tokio::select! {
        () = terminate => tracing::info!("asked to stop (SIGTERM)"),
        () = interrupt => tracing::info!("asked to stop (SIGINT)"),
    }
}

/// Resolves on the first `kind`, and never when the handler cannot be installed.
///
/// A handler that cannot be installed is said out loud rather than swallowed, because the
/// consequence is specific: that signal then ends the library on its default action, with no
/// goodbye on the network.
async fn listen(kind: SignalKind, name: &'static str) {
    match signal(kind) {
        Ok(mut signals) => {
            signals.recv().await;
        }
        Err(error) => {
            tracing::warn!(%error, signal = name, "could not listen for the signal; it will end the library without a clean stop");
            std::future::pending::<()>().await;
        }
    }
}
