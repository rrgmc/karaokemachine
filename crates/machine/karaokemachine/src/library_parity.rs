//! The machine and the song library answer the routes they share alike.
//!
//! **The two shared tests the library-server plan asks for**: one over the catalog routes and one
//! over the package and wallpaper routes, each sent to a machine's router and to a library's, with
//! the same package or pack, and asserted to answer the same. They hold to account the move that
//! gave both one implementation (`km_install::HostCatalog`, `km_api::routes::shared_router`): a
//! change to either that made the two drift fails here.
//!
//! Here rather than in `km-library` because `Machine` is private to this crate.

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use km_api::{AdminAuth, ApiConfig, ApiState, Events};
use km_testkit::Scratch;
use km_testkit::http::{self, Answer};
use serde_json::Value;

use crate::engine::Engine;
use crate::machine::Machine;
use crate::settings::{Paths, Settings};

const PASSWORD: &str = "parity-password";

/// One machine and one library, both empty, each with an admin token.
struct Both {
    _scratch: Scratch,
    machine: Router,
    machine_token: String,
    library: Router,
    library_token: String,
}

impl Both {
    fn new(name: &str) -> Self {
        let scratch = Scratch::new(&format!("library-parity-{name}"));
        let machine = Arc::new(
            Machine::new(
                Paths::rooted_at(scratch.join("machine")),
                Settings::default(),
                Engine::recording().0,
                Events::new(),
            )
            .expect("build a machine"),
        );
        let config = ApiConfig {
            admin_password_hash: Some(AdminAuth::hash_password(PASSWORD).expect("hash")),
            ..ApiConfig::default().on_ephemeral_port().without_mdns()
        };
        let state = ApiState::with_events(
            Arc::new(machine.catalog()),
            Arc::clone(&machine) as Arc<dyn km_api::Controller>,
            config,
            Events::new(),
        );
        let machine_token = state.auth().issue().expect("a machine token").token;

        let library = km_library::Library::open(
            km_library::Dirs::at(scratch.join("library")),
            "127.0.0.1:0".parse().expect("a loopback address"),
        )
        .expect("open a library");
        let library_token = library
            .state()
            .auth()
            .issue()
            .expect("a library token")
            .token;
        Self {
            machine: km_api::routes::router(state),
            machine_token,
            library: library.router(),
            library_token,
            _scratch: scratch,
        }
    }

    /// The same request to both, built twice because a body is consumed.
    async fn send(&self, request: impl Fn(&str) -> Request<Body>) -> (Answer, Answer) {
        let machine = http::send(self.machine.clone(), request(&self.machine_token)).await;
        let library = http::send(self.library.clone(), request(&self.library_token)).await;
        (machine, library)
    }

    /// A `GET` to both, as JSON, asserting the two statuses agree.
    async fn get(&self, uri: &str) -> (Value, Value) {
        let (machine, library) = self.send(|token| authorized(Method::GET, uri, token)).await;
        assert_eq!(
            machine.status,
            library.status,
            "GET {uri}: {}",
            library.text()
        );
        (json(&machine), json(&library))
    }

    /// Uploads one file to both through a multipart route.
    async fn upload(&self, uri: &str, file_name: &str, bytes: &[u8]) -> (Answer, Answer) {
        self.send(|token| {
            let (content_type, body) = http::multipart(&[("file", Some(file_name), bytes)]);
            Request::post(uri)
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, content_type)
                .body(Body::from(body))
                .expect("a request")
        })
        .await
    }
}

fn authorized(method: Method, uri: &str, token: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .expect("a request")
}

fn json(answer: &Answer) -> Value {
    serde_json::from_slice(&answer.body).unwrap_or(Value::String(answer.text()))
}

/// A package's listing without the one field that is a clock reading.
fn without_install_time(mut packages: Value) -> Value {
    if let Some(rows) = packages.get_mut("packages").and_then(Value::as_array_mut) {
        for row in rows {
            if let Some(row) = row.as_object_mut() {
                row.remove("installed_at");
            }
        }
    }
    packages
}

/// A package of one song, with words.
fn a_package(id: &str) -> Vec<u8> {
    let scratch = Scratch::new(&format!("library-parity-package-{id}"));
    let path = scratch.join("vol.kmpkg");
    let mut builder = km_kmpkg::PackageBuilder::new(km_kmpkg::PackageMeta {
        id: id.to_owned(),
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
                artist: Some("A Singer".to_owned()),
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

/// A wallpaper pack of two pictures and one file that is not a picture.
fn a_pack() -> Vec<u8> {
    use std::io::Write as _;
    let mut bytes = std::io::Cursor::new(Vec::new());
    {
        let mut zip = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default();
        for (name, body) in [
            ("one.png", &b"not really a png"[..]),
            ("two.jpg", b"not really a jpeg"),
            ("readme.txt", b"words"),
        ] {
            zip.start_file(name, options).expect("start an entry");
            zip.write_all(body).expect("write an entry");
        }
        zip.finish().expect("finish the pack");
    }
    bytes.into_inner()
}

/// The catalog routes, after one package is installed in each.
#[tokio::test]
async fn the_catalog_routes_answer_alike_on_a_machine_and_a_library() {
    let both = Both::new("catalog");
    let (machine, library) = both
        .upload(
            "/api/v1/admin/packages/upload",
            "vol.kmpkg",
            &a_package(km_kmpkg::EXAMPLE_ID),
        )
        .await;
    assert_eq!(machine.status, StatusCode::OK, "{}", machine.text());
    assert_eq!(library.status, StatusCode::OK, "{}", library.text());
    assert_eq!(json(&machine), json(&library), "the install report");

    let (machine, library) = both.get("/api/v1/songs").await;
    assert_eq!(machine, library, "the song list");
    let number = machine["songs"][0]["number"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| {
            machine["songs"][0]["number"]
                .as_u64()
                .map(|n| n.to_string())
        })
        .expect("one song, with a number");

    for uri in [
        "/api/v1/songs?q=song".to_owned(),
        "/api/v1/songs?q=nothing-matches-this".to_owned(),
        format!("/api/v1/songs/{number}"),
        format!("/api/v1/songs/{number}/lyrics"),
        "/api/v1/songs/99999999".to_owned(),
    ] {
        let (machine, library) = both.get(&uri).await;
        assert_eq!(machine, library, "GET {uri}");
    }

    let (machine, library) = both
        .send(|token| authorized(Method::GET, "/api/v1/songs/export", token))
        .await;
    assert_eq!(machine.status, library.status, "the export");
    assert_eq!(machine.body, library.body, "the export");
}

/// The package and wallpaper routes: install, list, bank, rescan and remove, and a pack's upload,
/// listing and removal.
#[tokio::test]
async fn the_package_and_wallpaper_routes_answer_alike_on_a_machine_and_a_library() {
    let both = Both::new("packages");
    let id = km_kmpkg::EXAMPLE_ID;

    let (machine, library) = both
        .upload("/api/v1/admin/packages/upload", "vol.kmpkg", &a_package(id))
        .await;
    assert_eq!(machine.status, library.status, "{}", library.text());
    assert_eq!(json(&machine), json(&library), "the install report");

    let (machine, library) = both.get("/api/v1/packages").await;
    assert_eq!(
        without_install_time(machine),
        without_install_time(library),
        "the package list"
    );

    let (machine, library) = both
        .send(|token| {
            Request::put(format!("/api/v1/admin/packages/{id}/bank"))
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"bank":42}"#))
                .expect("a request")
        })
        .await;
    assert_eq!(machine.status, library.status, "{}", library.text());
    assert_eq!(json(&machine), json(&library), "moving the bank");

    let (machine, library) = both
        .send(|token| authorized(Method::POST, "/api/v1/admin/packages/rescan", token))
        .await;
    assert_eq!(machine.status, library.status, "{}", library.text());
    assert_eq!(json(&machine), json(&library), "the rescan");

    let (machine, library) = both
        .send(|token| {
            authorized(
                Method::DELETE,
                &format!("/api/v1/admin/packages/{id}"),
                token,
            )
        })
        .await;
    assert_eq!(machine.status, library.status, "{}", library.text());
    assert_eq!(json(&machine), json(&library), "the removal");
    let (machine, library) = both.get("/api/v1/packages").await;
    assert_eq!(machine, library, "the list after the removal");

    // A wallpaper pack. The upload's sentence is not compared: a machine says the pictures are now
    // showing, and a library shows nothing.
    let (machine, library) = both
        .upload("/api/v1/admin/wallpapers", "beach.zip", &a_pack())
        .await;
    assert_eq!(machine.status, StatusCode::OK, "{}", machine.text());
    assert_eq!(library.status, StatusCode::OK, "{}", library.text());

    // The files, and not the cycle: which picture is on screen, and how many the display has
    // loaded, are a machine's alone.
    let (machine, library) = both.get("/api/v1/wallpapers").await;
    assert_eq!(machine["pictures"], library["pictures"], "the packs");
    let pack = machine["pictures"][0]["id"]
        .as_str()
        .expect("one pack, with an id")
        .to_owned();

    let (machine, library) = both
        .send(|token| {
            authorized(
                Method::DELETE,
                &format!("/api/v1/admin/wallpapers/{pack}"),
                token,
            )
        })
        .await;
    assert_eq!(machine.status, library.status, "{}", library.text());
    assert_eq!(
        json(&machine)["pictures"],
        json(&library)["pictures"],
        "the packs left after removing one"
    );

    let (machine, library) = both
        .send(|token| {
            authorized(
                Method::DELETE,
                "/api/v1/admin/wallpapers/no-such-pack",
                token,
            )
        })
        .await;
    assert_eq!(machine.status, library.status, "{}", library.text());
    assert_eq!(
        json(&machine),
        json(&library),
        "removing a pack that is not there"
    );
}
