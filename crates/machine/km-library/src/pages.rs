//! The owner's page, served by the library at `/admin/`, and the summary its Library tab draws.
//!
//! **The machine's page set, as its third host.** `km-admin-pages` draws Songs, Pictures, Problems
//! and a Library tab from [`Capabilities::library`], and every trait but the Library tab's is
//! answered by `km_admin_pages::in_process::ThisMachine` over the library's own `ApiState` — the
//! same implementation the machine serves its own `/admin/` from, through the same `Catalog` the
//! JSON routes answer from. So installing a package from this page is the act `POST
//! /api/v1/admin/packages/upload` is, and the Problems tab lists what the library's own scan
//! refused, by the folder it was found in.
//!
//! **The guard is the library's admin password on every route**, by
//! `km_admin_pages::in_process::AclGuard`, the machine's own: a library binds the home network as a
//! machine does, so its page is gated the way the machine's is.
//!
//! What is the library's own is the Library tab's answer, [`Library::summary`], which
//! `GET /library/v1/admin/summary` serves as JSON for a tool managing a library over the network.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use km_admin_pages::in_process::{AclGuard, ThisMachine};
use km_admin_pages::machine::{AdminError, Capabilities};
use km_api::dto::{AutostartDto, LibrarySummaryDto};
use km_api::{Access, ApiError};

use crate::Library;

/// The owner's page, to be nested under `/admin`.
pub(crate) fn router(library: &Library) -> axum::Router {
    let state = library.state().clone();
    let this = Arc::new(ThisMachine::new(state.clone()));
    km_admin_pages::router(
        km_admin_pages::Admin::over(
            Capabilities::library(),
            km_admin_pages::ICON_LIBRARY_PNG,
            Arc::new(AclGuard::new(state)),
            this.clone(),
        )
        .with_problems(this)
        .with_library(Arc::new(Summary(library.clone()))),
    )
}

/// The Library tab's answer, in the library's own process.
struct Summary(Library);

#[async_trait::async_trait]
impl km_admin_pages::machine::Library for Summary {
    async fn summary(&self) -> Result<LibrarySummaryDto, AdminError> {
        self.0
            .summary()
            .await
            .map_err(|error| AdminError::Failed(error.to_string()))
    }

    /// The window's checkbox, through the same two functions the route answers from.
    async fn autostart(&self) -> Result<AutostartDto, AdminError> {
        crate::autostart::current()
            .await
            .map_err(|error| AdminError::Failed(error.to_string()))
    }

    /// A refusal is the system's own sentence, which the page shows as it arrived.
    async fn set_autostart(&self, on: bool) -> Result<AutostartDto, AdminError> {
        crate::autostart::change(on)
            .await
            .map_err(|error| match error {
                ApiError::Conflict { message, .. } => AdminError::Refused(message),
                other => AdminError::Failed(other.to_string()),
            })
    }

    /// The Library tab's read-password box, through the function the route answers from.
    ///
    /// **Off the runtime**, because hashing a password is deliberately slow.
    async fn set_read_password(&self, password: Option<&str>) -> Result<bool, AdminError> {
        let library = self.0.clone();
        let password = password.map(ToOwned::to_owned);
        tokio::task::spawn_blocking(move || library.change_read_password(password.as_deref()))
            .await
            .map_err(|error| AdminError::Failed(error.to_string()))?
            .map_err(|error| match error {
                ApiError::BadRequest(message) => AdminError::Refused(message),
                other => AdminError::Failed(other.to_string()),
            })
    }
}

impl Library {
    /// What the library is and whether it is well: the name, the addresses, the PIN while it is the
    /// generated one, and the counts.
    ///
    /// **Off the runtime**, because counting the packages takes the catalog lock an install holds
    /// for seconds — `Songs::packages`' reason, on the machine.
    ///
    /// # Errors
    ///
    /// A catalog that will not answer.
    pub async fn summary(&self) -> Result<LibrarySummaryDto, ApiError> {
        let library = self.clone();
        tokio::task::spawn_blocking(move || library.summary_now())
            .await
            .map_err(|error| ApiError::Internal(format!("the summary was not read: {error}")))?
    }

    fn summary_now(&self) -> Result<LibrarySummaryDto, ApiError> {
        let settings = self.host.settings();
        let catalog = self.state.catalog();
        let packages = catalog.packages().map_err(ApiError::from)?;
        Ok(LibrarySummaryDto {
            id: settings.id,
            // The running name rather than the file's, which is what `/discover` answers; a rename
            // moves both.
            name: self.state.machine_name(),
            urls: self.state.discovery().urls,
            factory_pin: settings.admin_factory_pin,
            songs: packages.iter().map(|package| package.song_count).sum(),
            packages: packages.len(),
            wallpaper_packs: km_install::wallpapers::packs_in(&self.host.dirs().wallpapers_dir())
                .len(),
            problems: catalog.package_problems().len(),
            read_password: self.read.is_set(),
        })
    }
}

/// `GET /library/v1/admin/summary` — [`Library::summary`], for an admin.
///
/// **Admin always, because it carries the PIN**, which is the admin password while nobody has set
/// one. Under `/library/v1/admin/`, which the read password lets through, so this is the check.
pub(crate) async fn summary(
    State(library): State<Library>,
    headers: HeaderMap,
) -> Result<Json<LibrarySummaryDto>, ApiError> {
    if library.state.caller_access(&headers) != Access::Admin {
        return Err(ApiError::Unauthorized(
            "the library's summary needs the admin password".to_owned(),
        ));
    }
    Ok(Json(library.summary().await?))
}
