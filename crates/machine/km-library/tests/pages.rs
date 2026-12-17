//! The owner's page at the library's `/admin/`, and the summary its Library tab draws.
//!
//! **Nothing here binds anything, and nothing opens an mDNS daemon**: every router is driven in
//! process.

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use km_library::{Dirs, Library};
use km_testkit::Scratch;
use km_testkit::http::{self, Answer};
use serde_json::Value;

fn open(scratch: &Scratch) -> Library {
    Library::open(
        Dirs::at(scratch.join("library")),
        "127.0.0.1:0".parse().expect("a loopback address"),
    )
    .expect("open a library")
}

fn admin_token(library: &Library) -> String {
    library
        .state()
        .auth()
        .issue()
        .expect("an admin token")
        .token
}

/// A page request carrying the admin token in the cookie the owner's page reads.
fn page(method: Method, uri: &str, token: &str, form: Option<&str>) -> Request<Body> {
    let builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::COOKIE, format!("km_token={token}"));
    match form {
        Some(form) => builder
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(form.to_owned())),
        None => builder.body(Body::empty()),
    }
    .expect("a request")
}

fn bearer(uri: &str, token: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(Body::empty()).expect("a request")
}

async fn summary(app: &Router, token: &str) -> Value {
    let answer = http::send(
        app.clone(),
        bearer("/library/v1/admin/summary", Some(token)),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text());
    serde_json::from_slice(&answer.body).expect("a JSON body")
}

async fn upload(app: &Router, uri: &str, token: &str, file_name: &str, bytes: &[u8]) -> Answer {
    let (content_type, body) = http::multipart(&[("file", Some(file_name), bytes)]);
    http::send(
        app.clone(),
        Request::post(uri)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, content_type)
            .body(Body::from(body))
            .expect("a request"),
    )
    .await
}

/// A package of one song.
fn a_package(scratch: &Scratch) -> Vec<u8> {
    let path = scratch.join("vol.kmpkg");
    let mut builder = km_kmpkg::PackageBuilder::new(km_kmpkg::PackageMeta {
        id: km_kmpkg::EXAMPLE_ID.to_owned(),
        name: "Volume One".to_owned(),
        version: "1.0.0".to_owned(),
        publisher: None,
        created: None,
        volume: None,
    });
    builder
        .add(
            km_kmpkg::SongEntry {
                number: 1,
                kind: km_kmpkg::SongKind::Midi,
                title: "A Song".to_owned(),
                artist: None,
                language: Some("und".to_owned()),
                file: String::new(),
                duration_ms: 1_000,
                lyric_encoding: None,
                default_transpose: 0,
                lyrics_hidden: false,
                fixes: Vec::new(),
                melody: None,
                melody_abstained: None,
                suitability: None,
                lyric_preview: Vec::new(),
                tags: Vec::new(),
                loudness: None,
                content_hash: None,
                edited: Vec::new(),
            },
            km_song::testing::soft_karaoke(),
        )
        .expect("add the song");
    builder.write(&path).expect("write the package");
    std::fs::read(&path).expect("read the package back")
}

/// A wallpaper pack of one picture.
fn a_pack() -> Vec<u8> {
    use std::io::Write as _;
    let mut pack = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut pack);
        zip.start_file("one.png", zip::write::SimpleFileOptions::default())
            .expect("an entry");
        zip.write_all(b"not really a png").expect("write");
        zip.finish().expect("finish");
    }
    pack.into_inner()
}

#[tokio::test]
async fn the_owners_page_is_served_behind_the_admin_password() {
    let scratch = Scratch::new("library-pages-guard");
    let library = open(&scratch);
    let app = library.router();

    for path in [
        "/admin",
        "/admin/songs",
        "/admin/library",
        "/admin/problems",
    ] {
        let refused = http::send(app.clone(), http::get(path)).await;
        assert!(
            refused.status.is_redirection(),
            "{path} without a token: {}",
            refused.status
        );
        assert_eq!(refused.location(), "/admin/login", "{path}");
    }
    let login = http::send(app.clone(), http::get("/admin/login")).await;
    assert_eq!(login.status, StatusCode::OK, "the login page is open");

    // The address a person types lands on the page.
    for (path, to) in [("/", "/admin"), ("/admin/", "/admin")] {
        let answer = http::send(app.clone(), http::get(path)).await;
        assert!(answer.status.is_redirection(), "{path}: {}", answer.status);
        assert_eq!(answer.location(), to, "{path}");
    }

    // The PIN signs the browser in, through the machine's own login.
    let pin = library.factory_pin().expect("a PIN");
    let signed_in = http::send(
        app.clone(),
        http::form("/admin/login", format!("password={pin}")),
    )
    .await;
    assert!(signed_in.status.is_redirection(), "{}", signed_in.text());
    assert!(
        signed_in
            .header(header::SET_COOKIE)
            .is_some_and(|cookie| cookie.starts_with("km_token=")),
        "a signed-in browser carries the token"
    );
}

#[tokio::test]
async fn a_read_password_does_not_close_the_owners_page() {
    let scratch = Scratch::new("library-pages-read");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);
    let set = http::send(
        app.clone(),
        Request::put("/library/v1/admin/read-password")
            .header(header::AUTHORIZATION, format!("Bearer {admin}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"password":"family-room"}"#))
            .expect("a request"),
    )
    .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());

    let login = http::send(app.clone(), http::get("/admin/login")).await;
    assert_eq!(login.status, StatusCode::OK, "the admin password guards it");
    let tab = http::send(
        app.clone(),
        page(Method::GET, "/admin/library", &admin, None),
    )
    .await;
    assert_eq!(tab.status, StatusCode::OK, "{}", tab.text());
}

#[tokio::test]
async fn the_library_tab_says_what_the_library_is_and_nothing_of_a_machine() {
    let scratch = Scratch::new("library-pages-tab");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);
    let pin = library.factory_pin().expect("a PIN");

    let added = upload(
        &app,
        "/api/v1/admin/packages/upload",
        &admin,
        "vol.kmpkg",
        &a_package(&scratch),
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let pack = upload(
        &app,
        "/api/v1/admin/wallpapers",
        &admin,
        "beach.zip",
        &a_pack(),
    )
    .await;
    assert_eq!(pack.status, StatusCode::OK, "{}", pack.text());

    // `/admin/` lands on the Library tab.
    let home = http::send(app.clone(), page(Method::GET, "/admin", &admin, None)).await;
    assert_eq!(home.status, StatusCode::OK, "{}", home.text());
    let text = home.text();
    assert!(text.contains("Song library"), "the name: {text}");
    assert!(text.contains(&pin), "the PIN while it is the generated one");
    assert!(text.contains("Wallpaper packs"), "the counts");
    assert!(text.contains(r#"href="/admin/library""#), "the Library tab");
    assert!(
        text.contains(r#"href="/admin/problems""#),
        "the Problems tab"
    );
    for absent in [r#"href="/admin/sound""#, r#"href="/admin/machine""#] {
        assert!(!text.contains(absent), "a library has no {absent}");
    }

    // The machine's own tabs send a typed address to the Library tab.
    for path in ["/admin/sound", "/admin/machine"] {
        let answer = http::send(app.clone(), page(Method::GET, path, &admin, None)).await;
        assert!(answer.status.is_redirection(), "{path}: {}", answer.status);
        assert_eq!(answer.location(), "/admin/library", "{path}");
    }

    // Songs and Pictures list what the library holds, and Pictures has no screen to talk about.
    let songs = http::send(app.clone(), page(Method::GET, "/admin/songs", &admin, None)).await;
    assert!(songs.text().contains("Volume One"), "{}", songs.text());
    assert!(songs.text().contains("In this library"));
    let pictures = http::send(
        app.clone(),
        page(Method::GET, "/admin/pictures", &admin, None),
    )
    .await;
    assert!(pictures.text().contains("beach.zip"), "{}", pictures.text());
    assert!(
        !pictures.text().contains(r#"action="/admin/pictures/next""#),
        "a library shows no picture, so it has none to move on"
    );

    // Renaming goes to the running name and the settings file both.
    let renamed = http::send(
        app.clone(),
        page(
            Method::POST,
            "/admin/library/name",
            &admin,
            Some("name=Back+room"),
        ),
    )
    .await;
    assert!(renamed.status.is_redirection());
    assert!(renamed.location().starts_with("/admin/library?kind=good"));
    assert_eq!(library.state().machine_name(), "Back room");
    assert_eq!(library.host().settings().name, "Back room");

    // A password of the owner's own retires the PIN, and the tab stops showing it.
    let changed = http::send(
        app.clone(),
        page(
            Method::POST,
            "/admin/library/password",
            &admin,
            Some("password=the+owners+own"),
        ),
    )
    .await;
    assert!(changed.location().starts_with("/admin/library?kind=good"));
    assert_eq!(library.factory_pin(), None);
    let fresh = admin_token(&library);
    let after = http::send(
        app.clone(),
        page(Method::GET, "/admin/library", &fresh, None),
    )
    .await;
    assert!(
        !after.text().contains(&pin),
        "the PIN is gone with the password"
    );
}

#[tokio::test]
async fn the_summary_route_answers_an_admin_with_the_name_the_pin_and_the_counts() {
    let scratch = Scratch::new("library-pages-summary");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);

    let refused = http::send(app.clone(), bearer("/library/v1/admin/summary", None)).await;
    assert_eq!(
        refused.status,
        StatusCode::UNAUTHORIZED,
        "it carries the PIN"
    );

    let empty = summary(&app, &admin).await;
    assert_eq!(empty["name"], "Song library");
    assert_eq!(empty["id"], library.host().settings().id);
    assert_eq!(empty["factory_pin"], library.factory_pin().expect("a PIN"));
    assert_eq!(empty["packages"], 0);
    assert_eq!(empty["wallpaper_packs"], 0);

    let added = upload(
        &app,
        "/api/v1/admin/packages/upload",
        &admin,
        "vol.kmpkg",
        &a_package(&scratch),
    )
    .await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());
    let pack = upload(
        &app,
        "/api/v1/admin/wallpapers",
        &admin,
        "beach.zip",
        &a_pack(),
    )
    .await;
    assert_eq!(pack.status, StatusCode::OK, "{}", pack.text());

    let full = summary(&app, &admin).await;
    assert_eq!(full["packages"], 1);
    assert_eq!(full["songs"], 1);
    assert_eq!(full["wallpaper_packs"], 1);
    assert_eq!(full["problems"], 0);
    assert_eq!(full["read_password"], false);

    let parsed: km_api::dto::LibrarySummaryDto =
        serde_json::from_value(full).expect("km_api's own shape");
    assert!(parsed.factory_pin.is_some());
}

#[tokio::test]
async fn the_problems_tab_lists_a_broken_package_and_deletes_it() {
    let scratch = Scratch::new("library-pages-problems");
    let dirs = Dirs::at(scratch.join("library"));
    std::fs::create_dir_all(dirs.packages_dir()).expect("the packages folder");
    let broken = dirs.packages_dir().join("broken.kmpkg");
    std::fs::write(&broken, b"this is not a package").expect("a broken package");

    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);
    assert_eq!(summary(&app, &admin).await["problems"], 1);

    let tab = http::send(
        app.clone(),
        page(Method::GET, "/admin/problems", &admin, None),
    )
    .await;
    assert_eq!(tab.status, StatusCode::OK, "{}", tab.text());
    let text = tab.text();
    assert!(text.contains("broken.kmpkg"), "{text}");
    // The badge on every tab counts it.
    assert!(text.contains("badge-bad"), "{text}");

    let start = text.find("/admin/problems/").expect("a delete link") + "/admin/problems/".len();
    let id = text[start..].split('/').next().expect("an id").to_owned();
    let asked = http::send(
        app.clone(),
        page(
            Method::GET,
            &format!("/admin/problems/{id}/delete"),
            &admin,
            None,
        ),
    )
    .await;
    assert_eq!(
        asked.status,
        StatusCode::OK,
        "the question: {}",
        asked.text()
    );

    let deleted = http::send(
        app.clone(),
        page(
            Method::POST,
            &format!("/admin/problems/{id}/delete"),
            &admin,
            Some(""),
        ),
    )
    .await;
    assert!(deleted.status.is_redirection(), "{}", deleted.text());
    assert!(
        deleted.location().starts_with("/admin/problems?kind=good"),
        "{}",
        deleted.location()
    );
    assert!(!broken.exists(), "the file is gone");
    assert_eq!(summary(&app, &admin).await["problems"], 0);
}

/// The Library tab's *Start when I sign in* card draws what the system says, read and never set.
///
/// **Only read here**: a test must not change what starts when the person running it signs in, so
/// pressing the box is asserted in `km-admin-pages` against a stub, and the route's refusal in
/// `tests/library.rs`. What is asserted is that the window and the route agree.
#[tokio::test]
async fn the_library_tab_draws_starting_at_sign_in_as_the_system_says() {
    let scratch = Scratch::new("library-tab-autostart");
    let library = open(&scratch);
    let token = admin_token(&library);
    let app = library.router();
    let answer = http::send(
        app.clone(),
        page(Method::GET, "/admin/library", &token, None),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text());
    let text = answer.text();
    assert!(text.contains(r#"id="autostart""#), "{text}");

    let route = http::send(
        app,
        bearer(km_api::routes::LIBRARY_AUTOSTART_PATH, Some(&token)),
    )
    .await;
    assert_eq!(route.status, StatusCode::OK, "{}", route.text());
    let said: km_api::dto::AutostartDto =
        serde_json::from_slice(&route.body).expect("an autostart body");
    assert_eq!(
        text.contains(r#"action="/admin/library/autostart?at=autostart""#),
        said.available,
        "the box is drawn exactly where the system has a sign-in: {text}"
    );
}

/// The Library tab's read-password box sets the password the route sets, so a reader is turned
/// away until it signs in, and its Open reading button clears it again.
#[tokio::test]
async fn the_library_tab_sets_and_clears_the_read_password() {
    let scratch = Scratch::new("library-pages-read-box");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);

    let tab = http::send(
        app.clone(),
        page(Method::GET, "/admin/library", &admin, None),
    )
    .await;
    let text = tab.text();
    assert!(text.contains("Anyone on the network can read"), "{text}");
    assert!(
        text.contains(r#"action="/admin/library/read-password?at=read-password""#),
        "{text}"
    );

    let set = http::send(
        app.clone(),
        page(
            Method::POST,
            "/admin/library/read-password",
            &admin,
            Some("password=family-room"),
        ),
    )
    .await;
    assert!(
        set.location().starts_with("/admin/library?kind=good"),
        "{}",
        set.location()
    );
    assert!(library.read_protected(), "the box set it");
    assert!(
        library.host().settings().read_password_hash.is_some(),
        "and it was saved"
    );
    assert_eq!(summary(&app, &admin).await["read_password"], true);
    let catalog = http::send(app.clone(), http::get(km_api::library::CATALOG_PATH)).await;
    assert_eq!(
        catalog.status,
        StatusCode::UNAUTHORIZED,
        "a reader must sign in now"
    );
    let tab = http::send(
        app.clone(),
        page(Method::GET, "/admin/library", &admin, None),
    )
    .await;
    assert!(
        tab.text().contains("Reading requires a password"),
        "{}",
        tab.text()
    );

    let cleared = http::send(
        app.clone(),
        page(
            Method::POST,
            "/admin/library/read-password",
            &admin,
            Some("clear=yes"),
        ),
    )
    .await;
    assert!(cleared.location().starts_with("/admin/library?kind=good"));
    assert!(!library.read_protected(), "reading is open again");
    assert_eq!(library.host().settings().read_password_hash, None);
}
