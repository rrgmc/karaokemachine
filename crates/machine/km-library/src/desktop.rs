//! The icon in the bar, and the window behind it. Behind the `desktop` feature, on Windows and
//! macOS.
//!
//! **The window is the library's own owner's page**, `/admin` on the library's own port, in a
//! webview: one page set, served by the library, whether it is looked at here, in a browser, or
//! from `km-admin` on another computer.
//!
//! **Closing the window hides it; `Quit` on the icon stops the library.** That is the exception
//! `A running server has an icon in the bar` makes for the library alone: machines in other rooms
//! depend on it for the whole evening, and somebody closing its window wants it out of the way,
//! not gone. The icon is there from the first start, so it never runs unannounced.
//!
//! **The window opens signed in.** It is the owner's own process on the owner's own computer, so it
//! mints an admin token in process — the one `POST /api/v1/admin/login` would issue — and hands it
//! to the webview as the `km_token` cookie the owner's page reads, refreshed each time the window is
//! shown. Never in a URL. `Open in browser` stays a plain link, to the login page.
//!
//! **A start at sign-in shows the icon and no window** — `--background` on Windows, the launch's
//! own Apple Event on macOS — and the first start on macOS asks once whether to start at sign-in
//! at all. Both are [`platform`]'s, in `desktop/<platform>.rs`.
//!
//! **Never on Linux**: `wry` links libwebkit2gtk and `tray-icon` libayatana-appindicator at load
//! time, which is the `desktop` feature's standing refusal there.

use std::path::PathBuf;

use anyhow::Result;
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy};
use tao::window::{Window, WindowBuilder};
use wry::WebViewBuilder;

use crate::autostart;
use crate::run::{Running, shows_the_window_at_start};
use crate::{APP_NAME, Library};

#[cfg(target_os = "macos")]
#[path = "desktop/macos.rs"]
mod platform;

#[cfg(not(target_os = "macos"))]
#[path = "desktop/other.rs"]
mod platform;

/// The size to open at, before the screen is consulted: the owner's page's tabs, not a dashboard.
const WANTED: (f64, f64) = (1100.0, 800.0);

/// The library's mark, for the icon in the bar. Read on macOS; Windows reads the executable's own
/// resource, which `build.rs` attaches.
const TRAY_ICON_PNG: &[u8] = include_bytes!("../../../../icon/km-library-256.png");

/// The cookie the owner's page reads its admin token from: `km_admin_pages::handlers::TOKEN_COOKIE`.
const TOKEN_COOKIE: &str = "km_token";

/// Why the loop was woken from somewhere that is not the window.
enum Wake {
    /// The icon in the bar, or the macOS application menu, was used.
    Tray(km_tray::Command),
    /// The server ended on its own: nothing is left for the icon to stand for.
    ServerEnded,
}

/// Puts the icon in the bar, keeps the window behind it, and runs the event loop. Never returns.
pub(crate) fn run(
    mut running: Running,
    library: Library,
    url: &str,
    background: bool,
) -> Result<()> {
    let event_loop: EventLoop<Wake> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();

    running.when_ended({
        let proxy = proxy.clone();
        move || {
            let _ = proxy.send_event(Wake::ServerEnded);
        }
    });

    // **Built hidden**, and shown at the first turn of the loop unless this is a start at sign-in:
    // on macOS that is only knowable once the application has finished launching.
    let window = build_window(&event_loop, url, &library);

    // ⌘Q, ⌘C and ⌘V on macOS, which a shell with no menu bar has none of. Nothing on Windows.
    let _app_menu = km_tray::install_app_menu(APP_NAME, {
        let proxy = proxy.clone();
        move |command| {
            let _ = proxy.send_event(Wake::Tray(command));
        }
    })
    .inspect_err(|error| {
        tracing::debug!(%error, "no menu bar; the library is serving all the same");
    })
    .ok();

    if window.is_none() {
        km_console::say(format!(
            "could not open a window; km-library is still serving at {url}"
        ));
    }

    let opened = url.to_owned();
    // **Made on `StartCause::Init`, not before the loop**: `tray-icon`'s rule on macOS, and
    // harmless on Windows. Held here, because dropping it takes the icon out of the bar.
    let mut tray: Option<km_tray::Tray> = None;
    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::NewEvents(StartCause::Init) => {
                tray = build_tray(&opened, window.is_some(), &proxy);
                if shows_the_window_at_start(
                    background,
                    platform::launched_at_sign_in(),
                    tray.is_some(),
                ) {
                    show(window.as_ref(), &library, &opened);
                }
                ask_once(&library);
            }
            // **Closing hides.** The library goes on serving the machines that depend on it.
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if tray.is_some() {
                    if let Some((window, _)) = window.as_ref() {
                        window.set_visible(false);
                    }
                } else {
                    // No icon to come back from: closing the only sign of the library is quitting it.
                    running.stop();
                    *control_flow = ControlFlow::Exit;
                }
            }
            // The Dock tile, clicked while the window is hidden.
            Event::Reopen { .. } => show(window.as_ref(), &library, &opened),
            Event::UserEvent(Wake::ServerEnded) => {
                tracing::error!("the library stopped serving; closing its icon");
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(Wake::Tray(command)) => match command {
                km_tray::Command::Quit => {
                    running.stop();
                    *control_flow = ControlFlow::Exit;
                }
                km_tray::Command::OpenInBrowser => {
                    let _ = sm_osopen::open_url(&opened);
                }
                km_tray::Command::Show => show(window.as_ref(), &library, &opened),
                // The machine's three pages. `Pages::JustThisOne` means the menu never offers them;
                // spelled out so a fourth is a compile error here.
                km_tray::Command::OpenTheRemote
                | km_tray::Command::OpenTheWatchPage
                | km_tray::Command::OpenTheSetupPage => {}
            },
            Event::LoopDestroyed => {
                tray = None;
            }
            _ => {}
        }
    });
}

/// Brings the window up and to the front, signed in afresh.
///
/// **The token is renewed at every showing**, so a window left in the bar for longer than a token
/// lives does not come back to a login page.
fn show(window: Option<&(Window, wry::WebView)>, library: &Library, url: &str) {
    if let Some((window, webview)) = window {
        sign_in(webview, library, url);
        window.set_visible(true);
        window.set_focus();
    }
}

/// Puts a fresh admin token in the webview's `km_token` cookie for the library's own origin.
///
/// Returns the token too, for the first navigation's own `Cookie` header: a cookie store may take
/// the cookie a moment after the call returns, and the first page must not race it to the login.
fn sign_in(webview: &wry::WebView, library: &Library, url: &str) -> Option<String> {
    let grant = library.state().auth().issue()?;
    let host = url
        .parse::<wry::http::Uri>()
        .ok()
        .and_then(|uri| uri.host().map(str::to_owned))?;
    let cookie = wry::cookie::Cookie::build((TOKEN_COOKIE, grant.token.clone()))
        .domain(host)
        .path("/")
        .http_only(true)
        .same_site(wry::cookie::SameSite::Lax)
        .max_age(wry::cookie::time::Duration::seconds(
            i64::try_from(grant.expires_in_secs).unwrap_or(i64::MAX),
        ))
        .build();
    if let Err(error) = webview.set_cookie(&cookie) {
        tracing::warn!(%error, "the window could not be signed in; it will ask for the password");
    }
    Some(grant.token)
}

/// The first start's question, where the platform asks one, once.
///
/// Remembered as *asked*, whatever the answer: the answer is the registration, which the operating
/// system holds.
fn ask_once(library: &Library) {
    if !autostart::should_ask(
        autostart::ASKS_AT_FIRST_START,
        autostart::asked(library),
        &autostart::registration(),
    ) {
        return;
    }
    if let Some(wanted) = platform::ask_about_sign_in() {
        match autostart::launch() {
            Ok(launch) => {
                if let Err(error) = autostart::set(wanted, &launch) {
                    tracing::warn!(%error, "could not change starting at sign-in");
                }
            }
            Err(error) => tracing::warn!(%error, "could not find this program to register"),
        }
    }
    if let Err(error) = autostart::note_asked(library) {
        tracing::warn!(%error, "could not write down that the first start asked");
    }
}

/// Puts the icon in the bar, or says why not and carries on.
fn build_tray(
    url: &str,
    has_a_window: bool,
    proxy: &EventLoopProxy<Wake>,
) -> Option<km_tray::Tray> {
    let spec = km_tray::Spec {
        title: APP_NAME,
        url: url.to_owned(),
        icon_png: TRAY_ICON_PNG,
        // A tile, so not a template: its silhouette would be a solid square.
        icon_is_template: false,
        icon_ordinal: km_tray::DEFAULT_ICON_ORDINAL,
        has_a_window,
        // `Show window`, `Open in browser`, `Quit`.
        pages: km_tray::Pages::JustThisOne,
    };
    let proxy = proxy.clone();
    match km_tray::build(spec, move |command| {
        let _ = proxy.send_event(Wake::Tray(command));
    }) {
        Ok(tray) => Some(tray),
        Err(error) => {
            tracing::warn!(%error, "no icon in the bar; the window stays the way in");
            None
        }
    }
}

/// Builds the window, hidden, and the webview in it, or says why not.
fn build_window(
    event_loop: &EventLoop<Wake>,
    url: &str,
    library: &Library,
) -> Option<(Window, wry::WebView)> {
    let (size, position) = sm_webshell::opening_geometry(event_loop, WANTED);
    let mut builder = WindowBuilder::new()
        .with_title(APP_NAME)
        .with_inner_size(size)
        .with_visible(false);
    if let Some(position) = position {
        builder = builder.with_position(position);
    }
    let window = match sm_webshell::with_icons(builder).build(event_loop) {
        Ok(window) => window,
        Err(error) => {
            tracing::warn!(%error, "could not open a window");
            return None;
        }
    };

    let mut context = wry::WebContext::new(webview_data_dir(library));
    // **No URL yet**: the page is loaded once the webview holds the admin cookie, below.
    let webview = match WebViewBuilder::new_with_web_context(&mut context)
        // A link out of the owner's page belongs in a browser, not in this window.
        .with_new_window_req_handler(|url, _features| {
            let _ = sm_osopen::open_url(&url);
            wry::NewWindowResponse::Deny
        })
        .build(&window)
    {
        Ok(webview) => webview,
        Err(error) => {
            tracing::warn!(%error, "could not open a webview");
            return None;
        }
    };
    let mut headers = wry::http::HeaderMap::new();
    if let Some(token) = sign_in(&webview, library, url)
        && let Ok(value) = format!("{TOKEN_COOKIE}={token}").parse()
    {
        headers.insert(wry::http::header::COOKIE, value);
    }
    if let Err(error) = webview.load_url_with_headers(url, headers) {
        tracing::warn!(%error, "the window could not load the owner's page");
    }
    Some((window, webview))
}

/// Where WebView2 keeps its profile: the library's data folder, not beside the executable.
///
/// **Windows only**, as in the other shells: WKWebView keeps its state in the application's own
/// container and discards the path, so one returned there would be a folder nothing opens. Made
/// here, so a folder that cannot be made is a default profile rather than no window.
fn webview_data_dir(library: &Library) -> Option<PathBuf> {
    if !cfg!(windows) {
        return None;
    }
    let dir = library.host().dirs().webview_dir();
    std::fs::create_dir_all(&dir).ok().map(|()| dir)
}
