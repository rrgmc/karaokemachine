//! Starting the library when its owner signs in.
//!
//! **The program owns the registration, and everything else asks it.** `km-library --autostart on`
//! and `off` make and remove it; the window's **Start when I sign in** checkbox reads and sets it
//! through [`registration`] and [`set`], over `GET` and `PUT /library/v1/admin/autostart`. So there
//! is one definition of what "starts at sign-in" writes and one way to take it back. See `The
//! library can start when its owner signs in` in docs/decisions/library.md.
//!
//! | Platform | What [`set`] writes |
//! |---|---|
//! | Windows | a value named [`RUN_VALUE`] under `HKCU\…\Run`, the command [`Launch::command_line`] builds |
//! | macOS | the app's own login item, through `SMAppService.mainAppService` |
//! | Linux | nothing: the `.deb`'s systemd unit is enabled with `systemctl enable` instead |
//!
//! **The registration is never copied into `settings.json`.** It is a fact the operating system
//! holds and the owner can change there too — Task Manager's Startup tab, System Settings' Login
//! Items — so [`registration`] asks the system every time. The one thing the library remembers is
//! that the macOS first start has asked, in [`Settings::autostart_asked`](crate::Settings).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use km_api::handlers::Body;
use km_api::{Access, ApiError};
use serde::{Deserialize, Serialize};

use crate::Library;

#[cfg(windows)]
#[path = "autostart/windows.rs"]
mod platform;

#[cfg(target_os = "macos")]
#[path = "autostart/macos.rs"]
mod platform;

#[cfg(not(any(windows, target_os = "macos")))]
#[path = "autostart/other.rs"]
mod platform;

/// The name of the value under the current user's `Run` key.
///
/// The product's full name, because Task Manager's Startup tab lists the value by it and that list
/// is where somebody goes to see what starts with them.
pub const RUN_VALUE: &str = "KaraokeMachine Library";

/// The flag a start at sign-in passes: to the icon in the bar, with no window.
pub const BACKGROUND_FLAG: &str = "--background";

/// The route the window's checkbox reads and sets.
pub const ROUTE: &str = "/library/v1/admin/autostart";

/// Whether the first start asks about starting at sign-in.
///
/// **macOS only.** There the `.pkg` installs as root and cannot register a login item for one
/// user, so the app asks once itself. The Windows setup asks instead, as a task ticked by default,
/// and a Linux library is a service rather than a login.
pub const ASKS_AT_FIRST_START: bool = cfg!(target_os = "macos");

/// `on` or `off`, for `--autostart`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Switch {
    /// Start the library when you sign in.
    On,
    /// Stop starting it when you sign in.
    Off,
}

impl Switch {
    /// Whether this switch turns the registration on.
    pub fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}

/// What the operating system says about starting the library at sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Registration {
    /// It starts at sign-in.
    On,
    /// It does not.
    Off,
    /// macOS has the login item and is waiting for the owner to allow it in System Settings, or
    /// they took that permission back.
    NeedsApproval,
    /// This platform has no sign-in to start at. The sentence says what to do instead.
    Unavailable(String),
}

/// Asks the operating system whether the library starts at sign-in.
pub fn registration() -> Registration {
    platform::registration()
}

/// Makes or removes the registration, and answers with what the system now says.
///
/// Turning it off when it is already off, or on when it is on, is not an error: the second write
/// replaces the first, so a library that moved folder starts from where it is now.
///
/// # Errors
///
/// The system refused, or this platform has nothing to register; the message says which, and on
/// Linux what to type instead.
pub fn set(on: bool, launch: &Launch) -> anyhow::Result<Registration> {
    platform::set(on, launch)?;
    Ok(registration())
}

/// What a start at sign-in runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    /// The windowed executable.
    pub exe: PathBuf,
    /// The `--data-dir` this run was given, if any, so a start at sign-in opens the same library.
    pub data_dir: Option<PathBuf>,
}

impl Launch {
    /// This executable, with the data folder this run was told to use.
    ///
    /// **The console twin registers the windowed one**, which sits beside it: a start at sign-in
    /// wants the icon and no console, whichever of the two the owner typed `--autostart on` at.
    ///
    /// # Errors
    ///
    /// When the running executable cannot be found.
    pub fn current(data_dir: Option<&Path>) -> std::io::Result<Self> {
        let exe = windowed_sibling(&std::env::current_exe()?);
        let data_dir = data_dir.map(std::path::absolute).transpose()?;
        Ok(Self { exe, data_dir })
    }

    /// The command a `Run` value holds: the executable, [`BACKGROUND_FLAG`], and `--data-dir`
    /// when this run had one. Every path quoted the way Windows splits a command line.
    pub fn command_line(&self) -> String {
        let mut line = format!(
            "{} {BACKGROUND_FLAG}",
            quote_windows_argument(&self.exe.to_string_lossy())
        );
        if let Some(dir) = &self.data_dir {
            line.push_str(" --data-dir ");
            line.push_str(&quote_windows_argument(&dir.to_string_lossy()));
        }
        line
    }
}

/// `km-library` for `km-library-console`, where it is beside it; anything else unchanged.
fn windowed_sibling(exe: &Path) -> PathBuf {
    let Some(stem) = exe.file_stem().and_then(|stem| stem.to_str()) else {
        return exe.to_path_buf();
    };
    let Some(windowed) = stem.strip_suffix("-console") else {
        return exe.to_path_buf();
    };
    let mut sibling = exe.with_file_name(windowed);
    if let Some(extension) = exe.extension() {
        sibling.set_extension(extension);
    }
    if sibling.is_file() {
        sibling
    } else {
        exe.to_path_buf()
    }
}

/// One argument, quoted for `CommandLineToArgvW`.
///
/// **Always quoted**, since `Program Files` has a space in it. The one trap is a trailing
/// backslash: `"D:\library\"` reads as an escaped quote, so backslashes before the closing quote
/// are doubled. A quote inside a path cannot happen on Windows and is escaped all the same.
fn quote_windows_argument(argument: &str) -> String {
    let mut quoted = String::with_capacity(argument.len() + 2);
    quoted.push('"');
    let mut backslashes = 0usize;
    for character in argument.chars() {
        match character {
            '\\' => backslashes += 1,
            '"' => {
                quoted.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            _ => {
                quoted.extend(std::iter::repeat_n('\\', backslashes));
                backslashes = 0;
                quoted.push(character);
            }
        }
    }
    quoted.extend(std::iter::repeat_n('\\', backslashes * 2));
    quoted.push('"');
    quoted
}

/// How this process was started, for the route to register the same way.
static LAUNCH: OnceLock<Launch> = OnceLock::new();

/// Remembers how this process was started, for the window's checkbox to register the same way.
pub fn remember(launch: Launch) {
    let _ = LAUNCH.set(launch);
}

/// What the checkbox registers: what [`remember`] was told, or this executable with no data folder.
pub(crate) fn launch() -> std::io::Result<Launch> {
    match LAUNCH.get() {
        Some(launch) => Ok(launch.clone()),
        None => Launch::current(None),
    }
}

/// Whether this start should ask about starting at sign-in.
///
/// Only where [`ASKS_AT_FIRST_START`], only once, and never when the library already starts at
/// sign-in — a login item that was registered some other way has had its question answered.
pub fn should_ask(platform_asks: bool, asked_before: bool, registration: &Registration) -> bool {
    platform_asks && !asked_before && *registration == Registration::Off
}

/// Whether this library's first start has asked already.
pub fn asked(library: &Library) -> bool {
    library.host().lock_settings().autostart_asked
}

/// Writes down that the first start has asked, whatever the answer was.
///
/// # Errors
///
/// When the settings file cannot be written.
pub fn note_asked(library: &Library) -> Result<(), km_api::machine::ControlError> {
    library
        .host()
        .change(|settings| settings.autostart_asked = true)
}

/// The checkbox's state, as both routes answer it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutostartDto {
    /// Whether this platform has a sign-in to start at. `false` on Linux: hide the checkbox.
    pub available: bool,
    /// Whether the library starts at sign-in. The checkbox's tick.
    pub on: bool,
    /// macOS has the login item but is waiting for the owner to allow it in System Settings.
    pub needs_approval: bool,
    /// What to say beside the checkbox, in English, when there is something to say: what to do on
    /// Linux, or that System Settings is waiting.
    pub detail: Option<String>,
}

impl From<Registration> for AutostartDto {
    fn from(registration: Registration) -> Self {
        match registration {
            Registration::On => Self {
                available: true,
                on: true,
                needs_approval: false,
                detail: None,
            },
            Registration::Off => Self {
                available: true,
                on: false,
                needs_approval: false,
                detail: None,
            },
            Registration::NeedsApproval => Self {
                available: true,
                on: true,
                needs_approval: true,
                detail: Some(
                    "Allow KaraokeMachine Library in System Settings, under General, Login Items."
                        .to_owned(),
                ),
            },
            Registration::Unavailable(detail) => Self {
                available: false,
                on: false,
                needs_approval: false,
                detail: Some(detail),
            },
        }
    }
}

/// The body of `PUT /library/v1/admin/autostart`.
#[derive(Debug, Clone, Deserialize)]
pub struct AutostartRequest {
    /// Start at sign-in, or stop.
    pub on: bool,
}

/// Refuses anybody but the admin.
fn admin_only(library: &Library, headers: &HeaderMap) -> Result<(), ApiError> {
    if library.state().caller_access(headers) == Access::Admin {
        Ok(())
    } else {
        Err(ApiError::Unauthorized(
            "starting at sign-in is the admin's to see and change".to_owned(),
        ))
    }
}

/// `GET /library/v1/admin/autostart` — whether the library starts at sign-in, asked of the system.
pub(crate) async fn get_autostart(
    State(library): State<Library>,
    headers: HeaderMap,
) -> Result<Json<AutostartDto>, ApiError> {
    admin_only(&library, &headers)?;
    let registration = tokio::task::spawn_blocking(registration)
        .await
        .map_err(|error| ApiError::Internal(error.to_string()))?;
    Ok(Json(registration.into()))
}

/// `PUT /library/v1/admin/autostart` — `{"on": true}` or `{"on": false}`. The same code as
/// `--autostart`, and the answer is what the system says afterwards.
pub(crate) async fn put_autostart(
    State(library): State<Library>,
    headers: HeaderMap,
    Body(body): Body<AutostartRequest>,
) -> Result<Json<AutostartDto>, ApiError> {
    admin_only(&library, &headers)?;
    let on = body.on;
    let registration = tokio::task::spawn_blocking(move || {
        let launch = launch().map_err(|error| error.to_string())?;
        set(on, &launch).map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| ApiError::Internal(error.to_string()))?
    .map_err(|message| ApiError::Conflict {
        code: ApiError::UNAVAILABLE,
        message,
    })?;
    tracing::info!(on, "starting at sign-in changed");
    Ok(Json(registration.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch(exe: &str, data_dir: Option<&str>) -> Launch {
        Launch {
            exe: PathBuf::from(exe),
            data_dir: data_dir.map(PathBuf::from),
        }
    }

    #[test]
    fn the_run_value_starts_the_windowed_program_in_the_background() {
        assert_eq!(
            launch(r"C:\Program Files\KaraokeMachine\km-library.exe", None).command_line(),
            r#""C:\Program Files\KaraokeMachine\km-library.exe" --background"#
        );
    }

    #[test]
    fn a_data_folder_goes_with_it_so_the_same_library_starts() {
        assert_eq!(
            launch(r"D:\tunes\km-library.exe", Some(r"D:\tunes\library")).command_line(),
            r#""D:\tunes\km-library.exe" --background --data-dir "D:\tunes\library""#
        );
    }

    #[test]
    fn a_trailing_backslash_does_not_escape_the_closing_quote() {
        assert_eq!(quote_windows_argument(r"D:\"), r#""D:\\""#);
        assert_eq!(quote_windows_argument(r"D:\a b\\"), r#""D:\a b\\\\""#);
        // Backslashes inside a path are literal and stay single.
        assert_eq!(quote_windows_argument(r"D:\a\b"), r#""D:\a\b""#);
        assert_eq!(quote_windows_argument(r#"a"b"#), r#""a\"b""#);
    }

    #[test]
    fn the_console_twin_registers_the_windowed_program_beside_it() {
        let scratch = km_testkit::Scratch::new("library-autostart-sibling");
        let console = scratch.join("km-library-console.exe");
        let windowed = scratch.join("km-library.exe");
        std::fs::write(&console, b"").expect("the console twin");
        assert_eq!(
            windowed_sibling(&console),
            console,
            "no windowed program beside it: itself"
        );
        std::fs::write(&windowed, b"").expect("the windowed program");
        assert_eq!(windowed_sibling(&console), windowed);
        assert_eq!(windowed_sibling(&windowed), windowed);
    }

    #[test]
    fn the_first_start_asks_once_and_only_where_it_is_the_way_in() {
        assert!(should_ask(true, false, &Registration::Off));
        assert!(!should_ask(true, true, &Registration::Off), "asked before");
        assert!(
            !should_ask(false, false, &Registration::Off),
            "the setup asks"
        );
        assert!(
            !should_ask(true, false, &Registration::On),
            "already starts at sign-in"
        );
        assert!(!should_ask(true, false, &Registration::NeedsApproval));
        assert!(!should_ask(
            true,
            false,
            &Registration::Unavailable(String::new())
        ));
    }

    #[test]
    fn the_checkbox_hides_where_there_is_no_sign_in() {
        let dto = AutostartDto::from(Registration::Unavailable("systemctl".to_owned()));
        assert!(!dto.available);
        assert!(!dto.on);
        assert_eq!(dto.detail.as_deref(), Some("systemctl"));
        let dto = AutostartDto::from(Registration::NeedsApproval);
        assert!(dto.available && dto.on && dto.needs_approval);
        assert!(AutostartDto::from(Registration::On).on);
        assert!(!AutostartDto::from(Registration::Off).on);
    }

    #[test]
    fn linux_registers_nothing_and_says_what_to_type() {
        // Reads nothing: the answer on Linux is a sentence, never a system call.
        if !cfg!(any(windows, target_os = "macos")) {
            assert!(matches!(registration(), Registration::Unavailable(_)));
            let refused = set(true, &launch("/usr/bin/km-library", None));
            let message = refused.expect_err("Linux registers nothing").to_string();
            assert!(message.contains("systemctl enable"), "{message}");
        }
    }
}
