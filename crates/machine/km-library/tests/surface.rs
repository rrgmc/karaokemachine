//! What a tool managing a library over the network may count on: the library says it is one, its
//! summary is where `km_api` says it is, and it can be renamed through the machine's own route.
//!
//! `km-admin` lives in a second cargo workspace and cannot take this crate, so it names these from
//! `km_api` and tests against a stub; these are the tests that hold `km_api`'s names to the library
//! that actually serves them.
//!
//! **Nothing here binds a socket or opens an mDNS daemon**: the router is driven in process.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use km_library::{Dirs, Library};
use km_testkit::Scratch;
use km_testkit::http;
use serde_json::{Value, json};

fn open(scratch: &Scratch) -> Library {
    Library::open(
        Dirs::at(scratch.join("library")),
        "127.0.0.1:0".parse().expect("a loopback address"),
    )
    .expect("open a library")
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

/// `/discover` names the library, which is how an address somebody typed is told apart from a
/// machine's.
#[tokio::test]
async fn a_library_says_it_is_a_library() {
    let scratch = Scratch::new("library-says");
    let library = open(&scratch);
    let answer = http::send(
        library.router(),
        request(Method::GET, "/api/v1/discover", None, None),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK);
    let discovery: km_api::Discovery = serde_json::from_slice(&answer.body).expect("a discovery");
    assert!(discovery.is_library(), "app was {}", discovery.app);
}

/// The summary is at `km_api::routes::LIBRARY_SUMMARY_PATH`, and only for an admin.
#[tokio::test]
async fn the_summary_is_where_km_api_says_and_needs_the_admin_password() {
    let scratch = Scratch::new("library-summary-path");
    let library = open(&scratch);
    let refused = http::send(
        library.router(),
        request(
            Method::GET,
            km_api::routes::LIBRARY_SUMMARY_PATH,
            None,
            None,
        ),
    )
    .await;
    assert_eq!(
        refused.status,
        StatusCode::UNAUTHORIZED,
        "{}",
        refused.text()
    );

    let token = library.state().auth().issue().expect("a token").token;
    let answer = http::send(
        library.router(),
        request(
            Method::GET,
            km_api::routes::LIBRARY_SUMMARY_PATH,
            Some(&token),
            None,
        ),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text());
    let summary: km_api::dto::LibrarySummaryDto =
        serde_json::from_slice(&answer.body).expect("a summary");
    assert_eq!(summary.id, library.state().discovery().id);
}

/// Renaming goes through the machine's route, and moves both the running name and the file.
///
/// **The route a tool has**, where the library's own page calls the controller in process.
#[tokio::test]
async fn a_library_is_renamed_through_the_machines_route() {
    let scratch = Scratch::new("library-rename");
    let library = open(&scratch);
    let token = library.state().auth().issue().expect("a token").token;
    let answer = http::send(
        library.router(),
        request(
            Method::PUT,
            "/api/v1/admin/machine/name",
            Some(&token),
            Some(json!({ "name": "Upstairs" })),
        ),
    )
    .await;
    assert_eq!(answer.status, StatusCode::OK, "{}", answer.text());
    assert_eq!(library.state().machine_name(), "Upstairs");
    assert_eq!(library.host().lock_settings().name, "Upstairs");
}
