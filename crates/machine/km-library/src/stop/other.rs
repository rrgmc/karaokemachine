//! Everywhere else: Ctrl-C at the console. Windows has no signal of SIGTERM's shape to handle; a
//! console closed or a process ended from outside gives nothing a chance to run.

pub(super) async fn requested() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => tracing::info!("asked to stop (Ctrl-C)"),
        Err(error) => {
            tracing::warn!(%error, "could not listen for Ctrl-C; it will end the library without a clean stop");
            std::future::pending::<()>().await;
        }
    }
}
