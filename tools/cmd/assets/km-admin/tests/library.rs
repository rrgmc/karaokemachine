//! This program pointed at a song library: the library's tabs, and nothing of a machine's.
//!
//! **A stub library, not `km-library`.** That crate is in the other cargo workspace and brings
//! SQLite and an HTTP client of its own, which is the trade this workspace's `exclude` line refuses.
//! So the stub answers the routes a library answers — the shared ones under `/api/v1` and the
//! summary under `/library/v1` — and `km-library`'s own `tests/surface.rs` holds those names to the
//! real library. Every path here is built from `km_api`'s constants or this program's `Call`, never
//! typed.
//!
//! `wiremock` binds an ephemeral loopback port, which is this repository's rule: a test binary's
//! path carries a build hash, so one that bound a non-loopback address would raise a fresh Windows
//! firewall prompt on every rebuild. Nothing here opens an mDNS socket.

mod common;

use axum::http::StatusCode;
use common::{get, post_form, wire_path};
use km_admin::machine::Call;
use km_admin::server::State;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// What the stub library says about itself at `/discover`.
fn discovery(port: u16) -> km_api::Discovery {
    let info = km_api::connect::resolve_from(
        std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        &[],
        false,
    );
    km_api::Discovery::new("lib-1", "Upstairs", &info, Some(1))
        .with_app(km_api::discover::LIBRARY_APP)
}

/// A library standing in for the real one, holding one package and one wallpaper pack, and this
/// program pointed at it and signed in.
async fn library() -> (MockServer, State, tempfile::TempDir) {
    let (server, state, dir) = common::machine().await;
    let port = server.address().port();

    Mock::given(method("GET"))
        .and(path(wire_path(Call::Discover)))
        .respond_with(ResponseTemplate::new(200).set_body_json(discovery(port)))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(km_api::routes::LIBRARY_SUMMARY_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(km_api::dto::LibrarySummaryDto {
                id: "lib-1".to_owned(),
                name: "Upstairs".to_owned(),
                urls: vec!["http://192.168.1.20:8183".to_owned()],
                factory_pin: None,
                packages: 1,
                songs: 1,
                wallpaper_packs: 1,
                problems: 0,
                read_password: false,
            }),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(km_api::routes::LIBRARY_AUTOSTART_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(km_api::dto::AutostartDto {
                available: true,
                on: true,
                needs_approval: false,
                detail: None,
            }),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(wire_path(Call::Packages)))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "packages": [{
                "id": "vol1",
                "name": "Volume One",
                "version": "1.0.0",
                "song_count": 1,
                "installed_at": "2026-12-01T00:00:00Z",
                "bank": 1,
                "removable": true,
            }],
            "song_count": 1,
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(wire_path(Call::Wallpapers)))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "current": null,
            "count": 3,
            "interval_secs": 60,
            "shuffle": false,
            "problem": null,
            "source": "owner",
            "pictures": [{
                "id": "beach-zip",
                "name": "beach.zip",
                "images": 3,
                "bytes": 1024,
                "removable": true,
            }],
        })))
        .mount(&server)
        .await;
    common::log_in(&server, &state).await;
    (server, state, dir)
}

/// The paths this program asked the stub for, in order.
async fn asked(server: &MockServer) -> Vec<String> {
    server
        .received_requests()
        .await
        .expect("recorded")
        .into_iter()
        .map(|request| request.url.path().to_owned())
        .collect()
}

/// Opened on a library, the tabs are the library's: Library, Songs and Pictures.
///
/// **And the Library tab is the summary the library serves**, read with the token, because the
/// route is admin.
#[tokio::test]
async fn a_library_opens_on_its_own_tabs_and_its_summary() {
    let (server, state, _dir) = library().await;

    // `/admin/` lands on the first tab, which on a library is Library.
    let answer = km_testkit::http::send(
        km_admin::server::router(state.clone()),
        km_testkit::http::get("/admin/machine"),
    )
    .await;
    assert!(answer.status.is_redirection(), "{}", answer.text());
    assert_eq!(answer.location(), "/admin/library");

    let (status, text) = get(&state, "/admin/library").await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(text.contains("Upstairs"), "the library's name: {text}");
    assert!(
        text.contains("http://192.168.1.20:8183"),
        "the library's address: {text}"
    );
    for present in [
        r#"href="/admin/connect""#,
        r#"href="/admin/library""#,
        r#"href="/admin/songs""#,
        r#"href="/admin/pictures""#,
    ] {
        assert!(text.contains(present), "{present} is missing: {text}");
    }
    for absent in [
        r#"href="/admin/machine""#,
        r#"href="/admin/sound""#,
        r#"href="/admin/problems""#,
    ] {
        assert!(!text.contains(absent), "{absent} is drawn: {text}");
    }

    let sent = server
        .received_requests()
        .await
        .expect("recorded")
        .into_iter()
        .find(|request| request.url.path() == km_api::routes::LIBRARY_SUMMARY_PATH)
        .expect("the summary was never asked for");
    assert_eq!(
        sent.headers
            .get("authorization")
            .map(|value| value.to_str().expect("text")),
        Some(format!("Bearer {}", common::TOKEN).as_str()),
        "the summary is admin, and went without the token"
    );
}

/// Songs and Pictures list what the library holds, and a page asks nothing a library does not
/// mount.
///
/// **The second half is the one a page cannot show.** A tab that asked a library for a machine's
/// switches would draw the same with its answers missing, at four refused requests a page.
#[tokio::test]
async fn songs_and_pictures_list_what_the_library_holds_and_ask_nothing_else() {
    let (server, state, _dir) = library().await;

    let (status, text) = get(&state, "/admin/songs").await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(text.contains("Volume One"), "{text}");

    let (status, text) = get(&state, "/admin/pictures").await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(text.contains("beach.zip"), "{text}");
    assert!(
        text.contains(r#"href="/admin/pictures/find""#),
        "the picture search is reached from a library too: {text}"
    );

    let shared: Vec<String> = km_api::routes::SHARED_SURFACE
        .iter()
        .map(|(_, path)| format!("{}{path}", km_api::routes::API_PREFIX))
        .chain([
            km_api::routes::LIBRARY_SUMMARY_PATH.to_owned(),
            km_api::routes::LIBRARY_AUTOSTART_PATH.to_owned(),
        ])
        .collect();
    for path in asked(&server).await {
        assert!(
            shared.contains(&path),
            "a page asked a library for {path}, which a library does not mount"
        );
    }
}

/// A machine's own pages are sent to the Library tab, the bank fetching included.
#[tokio::test]
async fn a_machines_pages_are_sent_to_the_library_tab() {
    let (_server, state, _dir) = library().await;
    for page in ["/admin/machine", "/admin/sound", "/admin/sound/fetch"] {
        let answer = km_testkit::http::send(
            km_admin::server::router(state.clone()),
            km_testkit::http::get(page),
        )
        .await;
        assert!(answer.status.is_redirection(), "{page}: {}", answer.status);
        assert_eq!(answer.location(), "/admin/library", "{page}");
    }
}

/// The Library tab's rename goes through the route a library shares with a machine.
#[tokio::test]
async fn renaming_a_library_reaches_the_shared_route() {
    let (server, state, _dir) = library().await;
    Mock::given(method("PUT"))
        .and(path(wire_path(Call::Rename)))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "name": "Attic" })),
        )
        .mount(&server)
        .await;

    let (status, body) = post_form(&state, "/admin/library/name", "name=Attic").await;
    assert!(status.is_redirection(), "{status} {body}");
    assert!(
        asked(&server).await.contains(&wire_path(Call::Rename)),
        "the rename never reached the library"
    );
}

/// The door's own page asks nothing, whatever is at the address.
#[tokio::test]
async fn the_door_asks_a_library_nothing() {
    let (server, state, _dir) = library().await;
    let before = asked(&server).await.len();
    let (status, _) = get(&state, "/admin/connect").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(asked(&server).await.len(), before);
}

/// The Library tab's *Start when I sign in* checkbox reads and sets the library's own registration
/// over its admin route, with the token.
///
/// **Drawn here as in the library's window**, by `km-admin manages a library too`: the registration
/// is the library computer's, and the route that changes it is the admin's.
#[tokio::test]
async fn starting_at_sign_in_is_read_and_set_over_the_librarys_route() {
    let (server, state, _dir) = library().await;
    let (status, text) = get(&state, "/admin/library").await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(
        text.contains(r#"action="/admin/library/autostart?at=autostart""#),
        "the switch is drawn: {text}"
    );
    let form = text
        .split_once(r#"action="/admin/library/autostart?at=autostart""#)
        .and_then(|(_, after)| after.split_once("</form>"))
        .map(|(form, _)| form)
        .expect("the switch's form closes");
    assert!(
        form.contains(r#"role="switch" aria-checked="true""#) && !form.contains(r#"name="on""#),
        "on, as the library says, and pressing it posts nothing, which is off: {form}"
    );

    Mock::given(method("PUT"))
        .and(path(km_api::routes::LIBRARY_AUTOSTART_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(km_api::dto::AutostartDto {
                available: true,
                on: false,
                needs_approval: false,
                detail: None,
            }),
        )
        .mount(&server)
        .await;
    let (status, body) = post_form(&state, "/admin/library/autostart", "").await;
    assert!(status.is_redirection(), "{status} {body}");
    let sent = server
        .received_requests()
        .await
        .expect("recorded")
        .into_iter()
        .find(|request| {
            request.method.as_str() == "PUT"
                && request.url.path() == km_api::routes::LIBRARY_AUTOSTART_PATH
        })
        .expect("the change never reached the library");
    let body: km_api::dto::AutostartRequest =
        serde_json::from_slice(&sent.body).expect("an autostart body");
    assert!(!body.on, "an empty post turns it off");
    assert_eq!(
        sent.headers
            .get("authorization")
            .map(|value| value.to_str().expect("text")),
        Some(format!("Bearer {}", common::TOKEN).as_str()),
        "the change is admin, and went without the token"
    );
}

/// The Library tab's read-password box sets the library's read password over its admin route, with
/// the token, and its Open reading button clears it with `null`.
#[tokio::test]
async fn the_read_password_is_set_and_cleared_over_the_librarys_route() {
    let (server, state, _dir) = library().await;
    let (status, text) = get(&state, "/admin/library").await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(
        text.contains(r#"action="/admin/library/read-password?at=read-password""#),
        "the box is drawn: {text}"
    );
    assert!(
        text.contains("Anyone on the network can read"),
        "as the library says: {text}"
    );

    Mock::given(method("PUT"))
        .and(path(km_api::routes::LIBRARY_READ_PASSWORD_PATH))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(km_api::library::ReadPasswordDto {
                read_password_set: true,
            }),
        )
        .mount(&server)
        .await;
    let (status, body) = post_form(&state, "/admin/library/read-password", "password=family").await;
    assert!(status.is_redirection(), "{status} {body}");
    let (status, body) = post_form(&state, "/admin/library/read-password", "clear=yes").await;
    assert!(status.is_redirection(), "{status} {body}");

    let sent: Vec<_> = server
        .received_requests()
        .await
        .expect("recorded")
        .into_iter()
        .filter(|request| {
            request.method.as_str() == "PUT"
                && request.url.path() == km_api::routes::LIBRARY_READ_PASSWORD_PATH
        })
        .collect();
    assert_eq!(sent.len(), 2, "both changes reach the library");
    let bodies: Vec<km_api::library::PasswordRequest> = sent
        .iter()
        .map(|request| serde_json::from_slice(&request.body).expect("a password body"))
        .collect();
    assert_eq!(bodies[0].password.as_deref(), Some("family"));
    assert_eq!(bodies[1].password, None, "opening reading sends null");
    for request in &sent {
        assert_eq!(
            request
                .headers
                .get("authorization")
                .map(|value| value.to_str().expect("text")),
            Some(format!("Bearer {}", common::TOKEN).as_str()),
            "the change is admin, and went without the token"
        );
    }
}
