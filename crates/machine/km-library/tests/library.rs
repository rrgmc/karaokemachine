//! The library's own routes, its passwords, and its folders.
//!
//! **Nothing here binds anything but loopback, and nothing opens an mDNS daemon**: the routers are
//! driven in process, and the one test that binds asks for `127.0.0.1:0`.

use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use km_library::{Dirs, Library, Settings, default_bind, resolve_bind};
use km_testkit::Scratch;
use km_testkit::http::{self, Answer};
use serde_json::{Value, json};

fn loopback() -> SocketAddr {
    "127.0.0.1:0".parse().expect("a loopback address")
}

fn open(scratch: &Scratch) -> Library {
    Library::open(Dirs::at(scratch.join("library")), loopback()).expect("open a library")
}

fn admin_token(library: &Library) -> String {
    library
        .state()
        .auth()
        .issue()
        .expect("an admin token")
        .token
}

fn request(method: Method, uri: &str, token: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    match body {
        Some(body) => builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    }
    .expect("a request")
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

fn json_of(answer: &Answer) -> Value {
    serde_json::from_slice(&answer.body).expect("a JSON body")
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

#[test]
fn a_port_alone_keeps_every_interface_and_an_address_is_taken_whole() {
    assert_eq!(default_bind().port(), 8183);
    assert!(default_bind().ip().is_unspecified());
    assert_eq!(
        resolve_bind("8381", default_bind()).expect("a port"),
        "0.0.0.0:8381".parse::<SocketAddr>().expect("an address")
    );
    assert_eq!(
        resolve_bind("127.0.0.1:8381", default_bind()).expect("an address"),
        "127.0.0.1:8381".parse::<SocketAddr>().expect("an address")
    );
    assert!(resolve_bind("nowhere", default_bind()).is_err());
    assert!(resolve_bind("81830", default_bind()).is_err());
}

#[test]
fn the_first_start_generates_a_pin_and_a_restart_keeps_it() {
    let scratch = Scratch::new("library-pin");
    let pin = open(&scratch)
        .factory_pin()
        .expect("a PIN at the first start");
    let again = open(&scratch).factory_pin().expect("still the PIN");
    assert_eq!(pin, again, "a restart prints the same PIN");

    let settings =
        Settings::load(&Dirs::at(scratch.join("library")).settings_file()).expect("settings");
    assert!(settings.admin_password_hash.is_some());
    assert!(!settings.id.is_empty(), "an id at the first start");
}

#[tokio::test]
async fn the_admin_routes_need_the_pin_and_setting_a_password_retires_it() {
    let scratch = Scratch::new("library-admin");
    let library = open(&scratch);
    let app = library.router();
    let pin = library.factory_pin().expect("a PIN");

    let refused = http::send(
        app.clone(),
        request(Method::POST, "/api/v1/admin/packages/rescan", None, None),
    )
    .await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED);

    let login = http::send(
        app.clone(),
        request(
            Method::POST,
            "/api/v1/admin/login",
            None,
            Some(json!({ "password": pin })),
        ),
    )
    .await;
    assert_eq!(login.status, StatusCode::OK, "{}", login.text());
    let token = json_of(&login)["token"]
        .as_str()
        .expect("a token")
        .to_owned();

    let rescan = http::send(
        app.clone(),
        request(
            Method::POST,
            "/api/v1/admin/packages/rescan",
            Some(&token),
            None,
        ),
    )
    .await;
    assert_eq!(rescan.status, StatusCode::OK, "{}", rescan.text());

    let changed = http::send(
        app.clone(),
        request(
            Method::POST,
            "/api/v1/admin/password",
            Some(&token),
            Some(json!({ "password": "the owner's own" })),
        ),
    )
    .await;
    assert!(changed.status.is_success(), "{}", changed.text());
    assert_eq!(library.factory_pin(), None, "the PIN is retired");
    assert_eq!(open(&scratch).factory_pin(), None, "and stays retired");
}

#[tokio::test]
async fn a_read_password_closes_reading_and_leaves_discovery_and_the_logins_open() {
    let scratch = Scratch::new("library-read");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);

    let open_read = http::send(app.clone(), http::get("/api/v1/songs")).await;
    assert_eq!(open_read.status, StatusCode::OK, "reading is open at first");
    let no_password = http::send(
        app.clone(),
        request(
            Method::POST,
            "/library/v1/login",
            None,
            Some(json!({ "password": "x" })),
        ),
    )
    .await;
    assert_eq!(no_password.status, StatusCode::NOT_FOUND);

    let refused = http::send(
        app.clone(),
        request(
            Method::PUT,
            "/library/v1/admin/read-password",
            None,
            Some(json!({ "password": "family-room" })),
        ),
    )
    .await;
    assert_eq!(refused.status, StatusCode::UNAUTHORIZED, "admin only");

    let set = http::send(
        app.clone(),
        request(
            Method::PUT,
            "/library/v1/admin/read-password",
            Some(&admin),
            Some(json!({ "password": "family-room" })),
        ),
    )
    .await;
    assert_eq!(set.status, StatusCode::OK, "{}", set.text());
    assert!(library.read_protected());

    let closed = http::send(app.clone(), http::get("/api/v1/songs")).await;
    assert_eq!(closed.status, StatusCode::UNAUTHORIZED);
    let discover = http::send(app.clone(), http::get("/api/v1/discover")).await;
    assert_eq!(discover.status, StatusCode::OK, "discovery stays open");
    let as_admin = http::send(
        app.clone(),
        request(Method::GET, "/api/v1/songs", Some(&admin), None),
    )
    .await;
    assert_eq!(as_admin.status, StatusCode::OK, "an admin may read");

    let wrong = http::send(
        app.clone(),
        request(
            Method::POST,
            "/library/v1/login",
            None,
            Some(json!({ "password": "guess" })),
        ),
    )
    .await;
    assert_eq!(wrong.status, StatusCode::UNAUTHORIZED);
    let right = http::send(
        app.clone(),
        request(
            Method::POST,
            "/library/v1/login",
            None,
            Some(json!({ "password": "family-room" })),
        ),
    )
    .await;
    assert_eq!(right.status, StatusCode::OK, "{}", right.text());
    let token = json_of(&right)["token"]
        .as_str()
        .expect("a read token")
        .to_owned();
    let read = http::send(
        app.clone(),
        request(Method::GET, "/api/v1/songs", Some(&token), None),
    )
    .await;
    assert_eq!(read.status, StatusCode::OK);

    // Remembered across a restart.
    assert!(open(&scratch).read_protected());

    let cleared = http::send(
        app.clone(),
        request(
            Method::PUT,
            "/library/v1/admin/read-password",
            Some(&admin),
            Some(json!({ "password": null })),
        ),
    )
    .await;
    assert_eq!(cleared.status, StatusCode::OK);
    let reopened = http::send(app, http::get("/api/v1/songs")).await;
    assert_eq!(reopened.status, StatusCode::OK, "open again");
}

#[tokio::test]
async fn an_installed_package_is_served_whole_and_by_range() {
    let scratch = Scratch::new("library-range");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);
    let package = a_package(&scratch);

    let installed = upload(
        &app,
        "/api/v1/admin/packages/upload",
        &admin,
        "vol.kmpkg",
        &package,
    )
    .await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.text());

    let uri = format!("/library/v1/packages/{}", km_kmpkg::EXAMPLE_ID);
    let whole = http::send(app.clone(), http::get(&uri)).await;
    assert_eq!(whole.status, StatusCode::OK);
    assert_eq!(whole.body.as_ref(), package.as_slice());

    let part = http::send(
        app.clone(),
        Request::get(&uri)
            .header(header::RANGE, "bytes=0-9")
            .body(Body::empty())
            .expect("a request"),
    )
    .await;
    assert_eq!(part.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.body.as_ref(), &package[..10]);
    assert_eq!(
        part.header(header::CONTENT_RANGE),
        Some(format!("bytes 0-9/{}", package.len()).as_str())
    );

    let missing = http::send(
        app.clone(),
        http::get("/library/v1/packages/no-such-package"),
    )
    .await;
    assert_eq!(missing.status, StatusCode::NOT_FOUND);

    // A bundled package has no linked files to serve.
    let linked = http::send(app, http::get(&format!("{uri}/linked/song.mid"))).await;
    assert_eq!(linked.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_catalog_is_served_whole_for_a_machine_to_copy() {
    let scratch = Scratch::new("library-catalog");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);

    let empty = http::send(app.clone(), http::get("/library/v1/catalog")).await;
    assert_eq!(empty.status, StatusCode::OK);
    assert!(empty.body.is_empty(), "an empty catalog is no rows");

    let installed = upload(
        &app,
        "/api/v1/admin/packages/upload",
        &admin,
        "vol.kmpkg",
        &a_package(&scratch),
    )
    .await;
    assert_eq!(installed.status, StatusCode::OK, "{}", installed.text());

    let page = http::send(app.clone(), http::get("/library/v1/catalog?limit=10")).await;
    assert_eq!(page.status, StatusCode::OK);
    let version = library
        .state()
        .catalog()
        .catalog_version()
        .expect("a version");
    assert_eq!(
        page.header(km_api::library::CATALOG_VERSION_HEADER),
        Some(version.to_string().as_str())
    );
    let rows: Vec<km_api::library::CopiedSongDto> = page
        .text()
        .lines()
        .map(|line| serde_json::from_str(line).expect("a row"))
        .collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].title, "A Song");
    assert!(!rows[0].file.is_empty(), "the file a machine plays from");

    let after = http::send(
        app.clone(),
        http::get(&format!(
            "/library/v1/catalog?after={}",
            rows[0].number.number()
        )),
    )
    .await;
    assert!(after.body.is_empty(), "nothing after the last song");

    // A read password closes it with the rest of reading.
    let set = http::send(
        app.clone(),
        request(
            Method::PUT,
            "/library/v1/admin/read-password",
            Some(&admin),
            Some(json!({ "password": "family-room" })),
        ),
    )
    .await;
    assert_eq!(set.status, StatusCode::OK);
    let closed = http::send(app, http::get("/library/v1/catalog")).await;
    assert_eq!(closed.status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_wallpaper_pack_is_listed_for_mirroring_and_a_soundfont_is_refused() {
    use std::io::Write as _;
    let scratch = Scratch::new("library-wallpapers");
    let library = open(&scratch);
    let app = library.router();
    let admin = admin_token(&library);

    let empty = http::send(
        app.clone(),
        http::get("/library/v1/wallpapers/manifest.json"),
    )
    .await;
    assert_eq!(
        empty.status,
        StatusCode::OK,
        "an empty folder is an empty list"
    );
    assert_eq!(json_of(&empty)["files"], json!([]));

    let mut pack = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut pack);
        zip.start_file("one.png", zip::write::SimpleFileOptions::default())
            .expect("an entry");
        zip.write_all(b"not really a png").expect("write");
        zip.finish().expect("finish");
    }
    let pack = pack.into_inner();

    let added = upload(&app, "/api/v1/admin/wallpapers", &admin, "beach.zip", &pack).await;
    assert_eq!(added.status, StatusCode::OK, "{}", added.text());

    let manifest = http::send(
        app.clone(),
        http::get("/library/v1/wallpapers/manifest.json"),
    )
    .await;
    assert_eq!(manifest.status, StatusCode::OK);
    let manifest = json_of(&manifest);
    assert_eq!(manifest["files"][0]["name"], "beach.zip");
    assert_eq!(manifest["files"][0]["size"], pack.len());

    let file = http::send(
        app.clone(),
        http::get("/library/v1/wallpapers/files/beach.zip"),
    )
    .await;
    assert_eq!(file.status, StatusCode::OK);
    assert_eq!(file.body.as_ref(), pack.as_slice());

    let soundfont = upload(
        &app,
        "/api/v1/admin/soundfonts/upload",
        &admin,
        "bank.sf2",
        b"RIFF",
    )
    .await;
    assert!(
        soundfont.status.is_client_error(),
        "a library holds no SoundFonts: {}",
        soundfont.status
    );
}

#[tokio::test]
async fn the_library_binds_where_it_is_told() {
    let scratch = Scratch::new("library-bind");
    let library = open(&scratch);
    let listening = library.bind().await.expect("bind loopback");
    assert!(listening.local_addr.ip().is_loopback());
    assert_ne!(listening.local_addr.port(), 0);
}

/// **Only the refusal is driven here.** An admin's request reaches the operating system — the
/// current user's `Run` key, or `SMAppService` — and a test must not change what starts when the
/// person running it signs in. What the admin gets back is pinned in `autostart`'s own tests.
#[tokio::test]
async fn starting_at_sign_in_is_the_admins_to_see_and_change() {
    let scratch = Scratch::new("library-autostart");
    let library = open(&scratch);
    let app = library.router();

    let read = http::send(
        app.clone(),
        request(Method::GET, km_library::autostart::ROUTE, None, None),
    )
    .await;
    assert_eq!(read.status, StatusCode::UNAUTHORIZED, "{}", read.text());

    let change = http::send(
        app.clone(),
        request(
            Method::PUT,
            km_library::autostart::ROUTE,
            None,
            Some(json!({ "on": true })),
        ),
    )
    .await;
    assert_eq!(change.status, StatusCode::UNAUTHORIZED, "{}", change.text());
}

#[test]
fn the_first_start_remembers_that_it_asked_across_a_restart() {
    let scratch = Scratch::new("library-asked");
    let library = open(&scratch);
    assert!(!km_library::autostart::asked(&library));
    km_library::autostart::note_asked(&library).expect("write it down");
    drop(library);

    let reopened = open(&scratch);
    assert!(km_library::autostart::asked(&reopened));
    let settings = Settings::load(&Dirs::at(scratch.join("library")).settings_file())
        .expect("the settings file");
    assert!(settings.autostart_asked);
}
