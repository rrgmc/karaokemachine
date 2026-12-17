//! The song library server: one computer holds the household's packages and wallpaper packs for
//! every machine.
//!
//! **No screen and no sound.** It needs the catalog, the package reader and the API, and nothing
//! that draws or plays, so it runs on a desktop in another room or a box in a cupboard. The
//! decisions are in `docs/decisions/library.md`, and how it is built in `docs/architecture/api.md`
//! and `docs/architecture/persistence.md`.
//!
//! **The machine's routes, from the machine's code.** Discovery, the whole catalog surface and the
//! package and wallpaper routes are `km_api::routes::shared_router`, over a catalog that is
//! `km_install::HostCatalog` — the same two pieces the machine serves them from. What this crate
//! adds is beside them, under [`LIBRARY_PREFIX`]:
//!
//! * `GET /library/v1/catalog` — the whole catalog, page by page, every column a machine plays
//!   from, for the copy each machine keeps (`km_api::library::CopiedSongDto`).
//! * `GET /library/v1/packages/{id}` — a package's file, by byte range (`sm-range`).
//! * `GET /library/v1/packages/{id}/linked/{path}` — one file of a linked package, read only from
//!   inside the library's folder for linked packages.
//! * `GET /library/v1/wallpapers/manifest.json` and `…/files/{name}` — the wallpaper packs, for a
//!   machine to mirror (`sm-mirror`).
//! * `POST /library/v1/login` — the read password for a token, when one is set.
//! * `PUT /library/v1/admin/read-password` — setting or clearing it, with the admin password.
//! * `GET` and `PUT /library/v1/admin/autostart` — whether the library starts when its owner signs
//!   in, read from and written to the operating system ([`autostart`]).
//! * `GET /library/v1/admin/summary` — the name, the addresses, the PIN while it is the generated
//!   one, and the counts, with the admin password.
//! * `/admin/` — the owner's page, `km-admin-pages` as its third host: Library, Songs, Pictures
//!   and Problems, behind the admin password. See [`pages`].
//!
//! Where to look: [`settings`] for the files, [`host`] for the catalog and the controller, and
//! [`Library`] for how they are put together and served.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post, put};
use km_api::handlers::{Body, Params, Peer, Segment};
use km_api::routes::ADMIN_PAGE_PATH;
use km_api::{Access, ApiConfig, ApiError, ApiState, Events};
use km_install::{HostCatalog, Installer};
use sm_web_guard::{LoginError, PasswordGate};

pub mod autostart;
#[cfg(feature = "desktop")]
mod desktop;
pub mod host;
pub mod pages;
pub mod run;
pub mod settings;
mod stop;

pub use crate::host::LibraryHost;
pub use crate::settings::{Dirs, Settings};

/// The library's port: the next after `km-admin`'s, by `The ports are adjacent, and the order is
/// the order they arrived`.
pub const DEFAULT_PORT: u16 = km_api::LIBRARY_DEFAULT_PORT;

/// What the library is called where a person reads it: its window, its icon's tooltip, its menu.
///
/// `km-library` is what it is called to a shell, which is what `--help` and the console say.
pub const APP_NAME: &str = "KaraokeMachine Library";

/// Where the library's own routes live. `km_api::library` holds them, for the machine to read.
pub const LIBRARY_PREFIX: &str = km_api::library::PREFIX;

pub use km_api::library::{PasswordRequest, ReadPasswordDto, ReadToken};

/// The TXT record saying whether reading needs a password.
pub const AUTH_TXT: &str = "auth";

/// The address the library binds by default: every interface, so machines can reach it.
///
/// **`0.0.0.0` and not loopback**, unlike the workstation tools: a library no machine can reach
/// is not one. It is for the home network, on the judgment `Network reach` makes about the
/// machine.
#[must_use]
pub fn default_bind() -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), DEFAULT_PORT)
}

/// A library, opened and ready to serve.
#[derive(Clone)]
pub struct Library {
    host: Arc<LibraryHost>,
    state: ApiState,
    read: Arc<PasswordGate>,
}

impl std::fmt::Debug for Library {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Library")
            .field("host", &self.host)
            .finish_non_exhaustive()
    }
}

impl Library {
    /// Opens the library in `dirs`, generating an id and an admin PIN at the first start, and
    /// reads its packages folders.
    ///
    /// # Errors
    ///
    /// A settings file that will not read or write, and a catalog that will not open.
    pub fn open(dirs: Dirs, bind: SocketAddr) -> anyhow::Result<Self> {
        std::fs::create_dir_all(&dirs.config)?;
        std::fs::create_dir_all(&dirs.data)?;
        // Both made up front: a machine mirroring the wallpapers wants an empty list from a library
        // with none, not a 404, and an owner wants to find the packages folder.
        std::fs::create_dir_all(dirs.packages_dir())?;
        std::fs::create_dir_all(dirs.wallpapers_dir())?;
        let settings_file = dirs.settings_file();
        let fresh = !settings_file.is_file();
        let mut settings = Settings::load(&settings_file)?;
        let generated = settings.ensure_admin_password();
        if fresh || generated.is_some() {
            settings.save(&settings_file)?;
        }
        // A staged upload a killed run left behind is nobody's.
        let _ = std::fs::remove_dir_all(dirs.upload_dir());

        let catalog = km_catalog::Library::open(dirs.catalog_file())
            .map_err(|error| anyhow::anyhow!("{}: {error}", dirs.catalog_file().display()))?;
        let config = ApiConfig {
            bind,
            admin_password_hash: settings.admin_password_hash.clone(),
            factory_password: settings.admin_factory_pin.is_some(),
            session_epoch: settings.session_epoch,
            machine_name: settings.name.clone(),
            instance_id: settings.id.clone(),
            ..ApiConfig::default()
        };
        let read = Arc::new(PasswordGate::read().with_hash(settings.read_password_hash.clone()));
        let host = Arc::new(LibraryHost::new(dirs, Installer::new(catalog), settings));

        let report = km_install::CatalogHost::installer(host.as_ref()).rescan(host.as_ref());
        tracing::info!(
            installed = report.installed,
            removed = report.removed.len(),
            problems = report.problems,
            "the packages folders have been read"
        );

        let state = ApiState::with_events(
            Arc::new(HostCatalog::new(Arc::clone(&host))),
            Arc::clone(&host) as Arc<dyn km_api::Controller>,
            config,
            Events::new(),
        );
        let gate = Arc::clone(&read);
        state.advertise_as(km_api::HostAdvert {
            service: &km_api::LIBRARY_SERVICE,
            txt: Arc::new(move || vec![(AUTH_TXT.to_owned(), auth_word(&gate).to_owned())]),
        });
        Ok(Self { host, state, read })
    }

    /// The API state, shared with the machine's handlers.
    pub fn state(&self) -> &ApiState {
        &self.state
    }

    /// The catalog, folders and settings.
    pub fn host(&self) -> &Arc<LibraryHost> {
        &self.host
    }

    /// The PIN the library generated, while it is still the admin password.
    pub fn factory_pin(&self) -> Option<String> {
        self.host.lock_settings().admin_factory_pin.clone()
    }

    /// Whether reading needs a password.
    pub fn read_protected(&self) -> bool {
        self.read.is_set()
    }

    /// Every route the library answers.
    pub fn router(&self) -> Router {
        let own = Router::new()
            .route(km_api::library::CATALOG_PATH, get(catalog_page))
            .route(
                &format!("{LIBRARY_PREFIX}/packages/{{id}}"),
                get(package_file),
            )
            .route(
                &format!("{LIBRARY_PREFIX}/packages/{{id}}/linked/{{*path}}"),
                get(linked_file),
            )
            .route(&format!("{LIBRARY_PREFIX}/login"), post(read_login))
            .route(
                km_api::routes::LIBRARY_READ_PASSWORD_PATH,
                put(set_read_password),
            )
            .route(
                autostart::ROUTE,
                get(autostart::get_autostart).put(autostart::put_autostart),
            )
            .route(
                &format!("{LIBRARY_PREFIX}/admin/summary"),
                get(pages::summary),
            )
            .with_state(self.clone())
            .nest(
                &format!("{LIBRARY_PREFIX}/wallpapers"),
                sm_mirror::router(self.host.dirs().wallpapers_dir()),
            )
            // The owner's page, where the machine mounts its own. `nest` matches `/admin` and not
            // `/admin/`, so the slash a person types is redirected -- temporarily, for
            // `km_api::routes`' reason: a browser keeps a permanent redirect for good.
            .nest(ADMIN_PAGE_PATH, pages::router(self))
            .route(
                &format!("{ADMIN_PAGE_PATH}/"),
                get(|| async { Redirect::temporary(ADMIN_PAGE_PATH) }),
            )
            // A library's address, typed into a browser, is its owner's page: it has no singer's
            // remote to put at the root. `On Linux it runs without an icon or a window` names this
            // as how the page is reached there.
            .route("/", get(|| async { Redirect::temporary(ADMIN_PAGE_PATH) }));
        km_api::routes::shared_router(self.state.clone())
            .merge(own)
            .layer(from_fn_with_state(self.clone(), read_gate))
            .layer(tower_http::trace::TraceLayer::new_for_http())
    }

    /// Claims the port, ready to serve.
    ///
    /// # Errors
    ///
    /// When the port cannot be bound.
    pub async fn bind(&self) -> std::io::Result<km_api::Listening> {
        km_api::bind_router(self.state.clone(), self.router()).await
    }
}

/// Reads `--api-bind`: a port alone keeps `default`'s interface, an `ADDRESS:PORT` is taken whole.
///
/// The machine's rule for the same flag, and an error rather than a fallback for its reason: a value
/// that will not read, quietly replaced by the default port, is the collision the flag was typed to
/// avoid.
///
/// # Errors
///
/// A value that is neither.
pub fn resolve_bind(value: &str, default: SocketAddr) -> anyhow::Result<SocketAddr> {
    let value = value.trim();
    if let Ok(port) = value.parse::<u16>() {
        return Ok(SocketAddr::new(default.ip(), port));
    }
    value.parse::<SocketAddr>().map_err(|_| {
        anyhow::anyhow!(
            "could not read '{value}' as an address to bind: give a port on its own, like `8183`, \
             or a full address, like `0.0.0.0:8183`"
        )
    })
}

/// What the `auth` TXT record says.
fn auth_word(gate: &PasswordGate) -> &'static str {
    if gate.is_set() { "password" } else { "none" }
}

/// Whether a path is open whatever the read password says.
///
/// Discovery, because it is how a client learns that a password is needed at all. The logins,
/// because they are how it gets past one. And the admin routes, which the admin password guards —
/// the owner's page among them, whose own guard sends a browser with no admin token to its login.
fn open_to_all(path: &str) -> bool {
    path == "/"
        || path == ADMIN_PAGE_PATH
        || path.starts_with(&format!("{ADMIN_PAGE_PATH}/"))
        || path == "/api/v1/discover"
        || path == km_api::routes::LOGIN_PATH
        || path == km_api::routes::ADMIN_LOGIN_PATH
        || path.starts_with("/api/v1/admin/")
        || path == format!("{LIBRARY_PREFIX}/login")
        || path.starts_with(&format!("{LIBRARY_PREFIX}/admin/"))
}

/// The read password, over every route that reads.
///
/// **Optional**: with none set every request passes, which is `PasswordGate::read`'s own rule. A
/// token for the read level passes, and so does an admin token: whoever may change the library may
/// read it.
async fn read_gate(State(library): State<Library>, request: Request, next: Next) -> Response {
    let path = request.uri().path();
    if open_to_all(path)
        || library.read.allows_headers(request.headers())
        || library.state.caller_access(request.headers()) == Access::Admin
    {
        return next.run(request).await;
    }
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, "Bearer")],
        ApiError::Unauthorized(
            "this library requires a read password: POST /library/v1/login".to_owned(),
        ),
    )
        .into_response()
}

/// `GET /library/v1/catalog` — one page of the whole catalog, for a machine's copy.
///
/// **`export_after`, as `/api/v1/songs/export` pages it**, with the same cap and the same version
/// header, but every column a machine plays from rather than what a remote lists. The version is
/// read under the same lock as the page, so a page and the number it carries cannot straddle an
/// install.
async fn catalog_page(
    State(library): State<Library>,
    Params(params): Params<km_api::dto::ExportParams>,
) -> Response {
    let limit = km_api::dto::export_limit(params.limit);
    let read = {
        let catalog = km_install::CatalogHost::installer(library.host.as_ref()).lock_library();
        catalog
            .export_after(params.after, limit)
            .and_then(|songs| Ok((songs, catalog.catalog_version()?)))
    };
    let (songs, version) = match read {
        Ok(read) => read,
        Err(error) => return ApiError::Internal(error.to_string()).into_response(),
    };
    let mut body = String::with_capacity(songs.len() * 300);
    for song in &songs {
        match serde_json::to_string(&km_api::library::CopiedSongDto::from(song)) {
            Ok(line) => {
                body.push_str(&line);
                body.push('\n');
            }
            // A row that will not serialize fails the page, for the export's reason: a copy quietly
            // missing one song is worse than a copy that waits for the next try.
            Err(error) => {
                return ApiError::Internal(format!("serializing song {}: {error}", song.number))
                    .into_response();
            }
        }
    }
    (
        [
            (header::CONTENT_TYPE, "application/x-ndjson".to_owned()),
            (
                header::HeaderName::from_static(km_api::library::CATALOG_VERSION_HEADER),
                version.to_string(),
            ),
        ],
        body,
    )
        .into_response()
}

/// `GET /library/v1/packages/{id}` — the package's file, whole or by range.
async fn package_file(
    State(library): State<Library>,
    Segment(id): Segment<String>,
    headers: HeaderMap,
) -> Response {
    let Some(path) = library.host.package_file(&id) else {
        return ApiError::NotFound(format!("package '{id}'")).into_response();
    };
    sm_range::serve_file(path, &headers).await
}

/// `GET /library/v1/packages/{id}/linked/{path}` — one of a linked package's song files.
///
/// **Checked before anything is opened**, by the rule `A linked file is read only from inside one
/// folder`: the path is lexically safe, and once resolved it is still inside the library's folder
/// for linked packages, below the package's own folder there. Only a linked package has any.
async fn linked_file(
    State(library): State<Library>,
    axum::extract::Path((id, relative)): axum::extract::Path<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let Some((package, folder)) = library.host.linked_package(&id) else {
        return ApiError::NotFound(format!("linked package '{id}'")).into_response();
    };
    if let Err(error) = km_kmpkg::linked::open_in(&folder, package.linked_root(), &relative) {
        return ApiError::NotFound(format!("{relative}: {error}")).into_response();
    }
    let base = match package.linked_root() {
        Some(root) => folder.join(root),
        None => folder,
    };
    sm_range::serve_file(base.join(&relative), &headers).await
}

/// `POST /library/v1/login` — the read password for a token.
async fn read_login(
    State(library): State<Library>,
    peer: Peer,
    Body(body): Body<PasswordRequest>,
) -> Result<Json<ReadToken>, ApiError> {
    let password = body.password.unwrap_or_default();
    let grant = library
        .read
        .login(peer.rate_limit_key(), &password)
        .map_err(|error| match error {
            LoginError::NotConfigured => {
                ApiError::NotFound("this library has no read password; reading is open".to_owned())
            }
            LoginError::Rejected => ApiError::Unauthorized("incorrect password".to_owned()),
            LoginError::RateLimited { retry_after_secs } => ApiError::TooManyRequests {
                retry_after_secs,
                message: format!("too many attempts; try again in {retry_after_secs}s"),
            },
            LoginError::BadStoredHash => {
                ApiError::Internal("the stored password hash is unreadable".to_owned())
            }
        })?;
    Ok(Json(ReadToken {
        token: grant.token,
        expires_in_secs: grant.expires_in_secs,
    }))
}

/// `PUT /library/v1/admin/read-password` — sets the read password, or clears it with `null`.
///
/// **Admin always**: reading may be open, changing who may read never is.
async fn set_read_password(
    State(library): State<Library>,
    headers: HeaderMap,
    Body(body): Body<PasswordRequest>,
) -> Result<Json<ReadPasswordDto>, ApiError> {
    if library.state.caller_access(&headers) != Access::Admin {
        return Err(ApiError::Unauthorized(
            "setting the read password needs the admin password".to_owned(),
        ));
    }
    Ok(Json(ReadPasswordDto {
        read_password_set: library.change_read_password(body.password.as_deref())?,
    }))
}

impl Library {
    /// Sets the read password, or clears it with `None` or a blank one, and answers whether reading
    /// needs one now.
    ///
    /// **One function for the route and the owner's page**, so the Library tab's box is the act
    /// `PUT /library/v1/admin/read-password` is. Whoever calls it has already checked for the admin.
    ///
    /// # Errors
    ///
    /// A password shorter than `km_api::MIN_PASSWORD_CHARS`, or settings that will not save.
    pub fn change_read_password(&self, password: Option<&str>) -> Result<bool, ApiError> {
        let hash = match password.map(str::trim) {
            None | Some("") => None,
            Some(password) => {
                if password.chars().count() < km_api::MIN_PASSWORD_CHARS {
                    return Err(ApiError::BadRequest(format!(
                        "the password must be at least {} characters",
                        km_api::MIN_PASSWORD_CHARS
                    )));
                }
                Some(sm_web_guard::hash_password(password).map_err(|error| {
                    ApiError::Internal(format!("the password could not be stored: {error}"))
                })?)
            }
        };
        self.host
            .change(|settings| settings.read_password_hash.clone_from(&hash))?;
        self.read.set_hash(hash);
        tracing::info!(set = self.read.is_set(), "the read password changed");
        Ok(self.read.is_set())
    }
}
