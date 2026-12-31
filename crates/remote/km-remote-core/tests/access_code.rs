//! A code typed on the Setup tab lasts as long as the browser keeps it.
//!
//! The pages and the machine each hold half of this. The browser keeps the token in a cookie, and the
//! client sends one to the machine with every command. So both run here, over HTTP: this crate's own
//! server, and `km-api`'s double of a machine.
//!
//! Both bind an ephemeral loopback port, by `No test binds a non-loopback address`.
//!
//! A build without the pages has no server and no cookie, and `km-remote-native` holds the same for it.

#![cfg(feature = "pages")]

use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use km_api::testing::TestMachine;
use km_api::{Access, ApiConfig, ApiState};
use km_remote_core::{Bound, Config, Server, Stop, find::NoLocator};
use km_testkit::Scratch;

const CODE: &str = "a-control-code";

/// A machine whose room may only look, and whose code opens the controls.
async fn a_machine() -> (String, tokio::task::JoinHandle<()>) {
    let settings = ApiConfig::default()
        .without_mdns()
        .on_ephemeral_port()
        .with_password("an-admin-password")
        .and_then(|settings| settings.with_codes("a-queue-code", CODE))
        .expect("hashes")
        .with_room_access(Access::View);
    let state = ApiState::from_machine(TestMachine::with_catalog(5).shared(), settings);
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("a loopback port");
    let url = format!("http://{}", listener.local_addr().expect("an address"));
    let serving = tokio::spawn(async move {
        let app = km_api::routes::router(state).into_make_service_with_connect_info::<SocketAddr>();
        let _ = axum::serve(listener, app).await;
    });
    (url, serving)
}

/// The remote, from its start to its end.
struct Remote {
    url: String,
    stop: Stop,
    serving: tokio::task::JoinHandle<anyhow::Result<()>>,
}

impl Remote {
    async fn start(folder: &Scratch, machine: &str) -> Self {
        let config = Config::new(folder.path())
            .with_bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))
            .with_locator(Arc::new(NoLocator))
            .with_machine(Some(machine.to_owned()));
        let bound = Bound::bind(&config).await.expect("bind");
        let url = bound.url().trim_end_matches('/').to_owned();
        let server = Server::open(bound, config).await.expect("open");
        let stop = Stop::default();
        let serving = tokio::spawn(server.serve(stop.clone().asked()));
        Self { url, stop, serving }
    }

    async fn end(self) {
        self.stop.ask();
        self.serving.await.expect("joined").expect("served");
    }

    /// The level that a browser holding this cookie is shown.
    async fn level(&self, cookie: &str) -> String {
        let request = reqwest::Client::new().get(format!("{}/access", self.url));
        let answer = request.header("cookie", cookie).send().await;
        answer.expect("answers").text().await.expect("a word")
    }

    async fn post(&self, path: &str, cookie: &str, body: &str) -> reqwest::Response {
        reqwest::Client::new()
            .post(format!("{}{path}", self.url))
            .header("cookie", cookie)
            .header("HX-Request", "true")
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body.to_owned())
            .send()
            .await
            .expect("answers")
    }

    /// Whether the machine took a command from a browser holding this cookie.
    async fn obeys(&self, cookie: &str) -> bool {
        let answer = self.post("/control/volume", cookie, "value=40").await;
        assert!(answer.status().is_success(), "{}", answer.status());
        let said = answer.text().await.expect("a page");
        !said.contains("toast-bad")
    }

    /// Types a code, and answers with the cookie that the browser then keeps.
    async fn enter(&self, code: &str, cookie: &str) -> String {
        let answer = self.post("/access", cookie, &format!("code={code}")).await;
        let set = answer.headers().get("set-cookie").expect("a cookie");
        let set = set.to_str().expect("text");
        set.split(';').next().expect("a value").to_owned()
    }
}

#[tokio::test]
async fn a_code_lasts_beyond_a_restart_for_commands_too() {
    let folder = Scratch::new("access-restart");
    let (machine, machine_serving) = a_machine().await;

    let remote = Remote::start(&folder, &machine).await;
    assert_eq!(remote.level("").await, "view");
    assert!(!remote.obeys("").await, "the room may only look");
    let cookie = remote.enter(CODE, "").await;
    assert_eq!(remote.level(&cookie).await, "control");
    assert!(remote.obeys(&cookie).await);
    remote.end().await;

    let remote = Remote::start(&folder, &machine).await;
    assert_eq!(remote.level(&cookie).await, "control");
    assert!(
        remote.obeys(&cookie).await,
        "the page offers what the machine refuses"
    );
    remote.end().await;
    machine_serving.abort();
}

#[tokio::test]
async fn an_empty_code_takes_the_level_back_at_once() {
    let folder = Scratch::new("access-forget");
    let (machine, machine_serving) = a_machine().await;

    let remote = Remote::start(&folder, &machine).await;
    let cookie = remote.enter(CODE, "").await;
    assert!(remote.obeys(&cookie).await);
    remote.enter("", &cookie).await;
    assert_eq!(remote.level("").await, "view");
    assert!(!remote.obeys("").await);
    remote.end().await;
    machine_serving.abort();
}

/// A machine that does not know a token gives nothing for it, and the client does not keep it.
#[tokio::test]
async fn a_token_of_another_machine_is_not_kept() {
    let folder = Scratch::new("access-stranger");
    let (machine, machine_serving) = a_machine().await;

    let remote = Remote::start(&folder, &machine).await;
    assert_eq!(remote.level("km_access=not-this-machines").await, "view");
    assert_eq!(remote.level("").await, "view");
    let cookie = remote.enter(CODE, "").await;
    assert_eq!(remote.level(&cookie).await, "control");
    assert!(remote.obeys(&cookie).await);
    remote.end().await;
    machine_serving.abort();
}
