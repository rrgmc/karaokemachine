//! Being found — over mDNS, and over HTTP for when mDNS is blocked.
//!
//! One payload, two ways out. The [`Discovery`] struct is what `GET /api/v1/discover` returns and
//! what the mDNS TXT records carry, so a phone that found the machine by browsing and a phone that
//! was handed the URL by QR code learn the same things about it.
//!
//! The HTTP endpoint is not a fallback bolted on afterwards, it is the primary one. mDNS is blocked
//! or unreliable on a great many home networks — guest VLANs, "client isolation" on cheap routers,
//! Windows firewall profiles — and a discovery mechanism that works most of the time is a support
//! burden. The QR code on the display is what actually gets a phone connected; mDNS is the nicety
//! that saves the scan when it works.
//!
//! **The mDNS half is `sm-discover`'s**, shared with the library server and with PianoMachine: the
//! advertiser, the browse, the watcher and its registry, and the [`known`] record with its
//! [`known::choose`]. What stays here is what makes it a karaoke machine's: the [`SERVICE`] it
//! advertises as, the [`Discovery`] payload, and the TXT records built from it. Every program in
//! this repository reaches `sm-discover` through this module, so [`SERVICE`] is written once.
//!
//! Deliberately not here: a UDP broadcast responder. `docs/ARCHITECTURE.md` records it as a
//! maybe-later, and adding a second homegrown protocol to work around the second one failing is how
//! this ends up with three.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

pub use sm_discover::{
    Advert, AdvertAction, AdvertError, MAX_NAME_BYTES, Service, Sighting, advert_action,
    advertisable_addresses, browse, display_name, known, new_instance_id, rank_of_address,
    sighting_url, tidy_name, watch,
};

use crate::connect::{ConnectInfo, ConnectProblem};

/// What a karaoke machine advertises itself as, and how a typed address without a port is read.
///
/// **Every call into `sm-discover` that touches the network takes this**, so the service type and
/// the `KM_NO_MDNS` switch are one constant rather than an argument each caller could get wrong.
pub const SERVICE: Service = Service {
    service_type: "_karaokemachine._tcp.local.",
    default_port: crate::connect::DEFAULT_PORT,
    fallback_name: APP,
    opt_out_var: Some(NO_MDNS_ENV_VAR),
};

/// The DNS-SD service type. [`SERVICE`]'s, under the name it had before `sm-discover`.
pub const SERVICE_TYPE: &str = SERVICE.service_type;

/// What a song library server advertises itself as. See `docs/decisions/library.md`.
///
/// **Defined here rather than in `km-library`**, because this module is the one that reaches
/// `sm-discover`, and the opt-out is the same `KM_NO_MDNS` a machine honours.
pub const LIBRARY_SERVICE: Service = Service {
    service_type: "_kmlibrary._tcp.local.",
    default_port: LIBRARY_DEFAULT_PORT,
    fallback_name: "km-library",
    opt_out_var: Some(NO_MDNS_ENV_VAR),
};

/// A library server's port, when none is given: the next after `km-song-sync`'s 8182, by `The ports
/// are adjacent, and the order is the order they arrived` in docs/decisions/api-and-network.md.
pub const LIBRARY_DEFAULT_PORT: u16 = 8183;

/// What a song library calls itself in a [`Discovery`], where a machine says [`APP`].
///
/// **How a client tells the two apart from an address alone.** A browse already knows, because the
/// two advertise under different service types; an address somebody typed has only `/discover` to
/// ask, and the payload is otherwise the machine's. A remote compares `app` against [`APP`] before
/// it treats anything as a machine, so a library handed to one is refused rather than sung on — the
/// same guarantee `The library advertises under a name of its own` gives the browse.
pub const LIBRARY_APP: &str = "km-library";

/// How a host other than a machine is advertised: under its own [`Service`], with TXT records of
/// its own beside the [`Discovery`] ones.
///
/// `txt` is a function rather than a list because a record can change while the host runs — the
/// library's `auth` follows its read password — and the advertiser republishes when it does.
#[derive(Clone)]
pub struct HostAdvert {
    /// The service type and opt-out.
    pub service: &'static Service,
    /// The extra TXT records, read each time the advertiser looks.
    pub txt: std::sync::Arc<dyn Fn() -> Vec<(String, String)> + Send + Sync>,
}

impl std::fmt::Debug for HostAdvert {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HostAdvert")
            .field("service", &self.service.service_type)
            .finish_non_exhaustive()
    }
}

/// The payload's own version, so a future client can tell what it is looking at.
pub const PROTOCOL_VERSION: u32 = 1;

/// The API's base path, told to clients rather than assumed by them.
pub const API_BASE: &str = "/api/v1";

/// What this application calls itself in a [`Discovery`].
///
/// **A constant because it is now read as well as written.** It was a literal in one place while the
/// only thing that did anything with it was a test; `km_remote_core::find::Sweep` compares against
/// it, because a sweep meets whatever happens to be listening on port 8177 — a router's admin page,
/// a printer — and "the body parsed as JSON" is not the same claim as "this is a karaoke machine".
/// Two spellings of it could disagree, and the failure would be a remote that remembered a printer.
pub const APP: &str = "karaokemachine";

/// The environment variable that declines the multicast socket. [`SERVICE`]'s opt-out.
///
/// The same shape as `KM_LOG_FILE` and `KM_FRAME_STATS`: any value but `0` counts as yes, so
/// `KM_NO_MDNS=1` declines and `KM_NO_MDNS=0` is an explicit no. The `0` spelling is what lets one
/// command ask for mDNS where the variable is set for everything around it, which is a checkout
/// whose `.cargo/config.toml` sets it and a shell with no way to unset a variable for one process.
pub const NO_MDNS_ENV_VAR: &str = "KM_NO_MDNS";

/// Whether this process was told to open no mDNS daemon.
///
/// [`SERVICE`]'s answer, read once and held by `sm-discover`, so one run answers it the same way
/// throughout however often a rescan or the advertiser's timer asks.
#[must_use]
pub fn mdns_declined() -> bool {
    SERVICE.mdns_declined()
}

/// Turns a typed address into a machine's base URL: a bare host gets [`SERVICE`]'s port.
///
/// [`known::normalize`] with this application's port filled in. `km_remote_core::find` and
/// `km-admin` re-export this one, so the two cannot disagree about where a port goes.
#[must_use]
pub fn normalize(raw: &str) -> String {
    known::normalize(raw, SERVICE.default_port)
}

/// What this machine is and how to talk to it.
///
/// Public and unauthenticated, always — see the ACL's override rules. It says nothing a QR code on
/// the screen does not already say, and a client that cannot ask this cannot connect at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Discovery {
    /// Payload version.
    pub v: u32,
    /// This machine's instance id — stable across restarts once `km-app` persists it, so a remote
    /// can recognize the machine it talked to yesterday.
    pub id: String,
    /// What to call the machine on a list — "Living Room".
    pub name: String,
    /// The application, so a stray client that stumbled onto the port knows what it found.
    ///
    /// This and the two below are `Cow` rather than `&'static str`, which is what they were and what
    /// they still are on the sending side — every one is built from `Cow::Borrowed` around a
    /// compile-time constant, so nothing allocates to *answer* a discovery request. The reason is
    /// the receiving side: a struct holding a `&'static str` can only be deserialized from input
    /// that is itself `'static`, so `serde_json::from_str` over a response body somebody just read
    /// off a socket does not compile. It is a bound on the derived impl and not a runtime cost, so
    /// it fails at the call site with a lifetime error that says nothing about the real cause.
    /// `km-remote-web` reads this type, so it has to be readable.
    pub app: Cow<'static, str>,
    /// The build's version.
    pub version: Cow<'static, str>,
    /// Where the API lives.
    pub api: Cow<'static, str>,
    /// Whether this machine is still on the password it generated for itself.
    pub factory_password: bool,
    /// The port.
    pub port: u16,
    /// Reachable URLs, best first.
    pub urls: Vec<String>,
    /// Whether a remote can actually connect.
    pub reachable: bool,
    /// Why not, when it cannot.
    pub problem: Option<ConnectProblem>,
    /// How many songs are catalogd, when the catalog could be asked.
    ///
    /// A remote can show "4,812 songs" before anybody logs in, which is the difference between a
    /// machine that looks alive and one that looks broken.
    pub song_count: Option<usize>,
    /// How many times the catalog has changed, when it could be asked.
    ///
    /// For a client that keeps its own copy: this route is always public and always cheap, so
    /// "should I re-download a hundred thousand songs?" is answerable in one request that transfers
    /// nothing. Meaningless against a different machine, which is why `id` is right beside it — a
    /// mirror stores the pair.
    pub catalog_version: Option<u64>,
    /// Whether this machine will take a song sent to `POST /debug/play-upload`.
    ///
    /// **Here so that a curation tool can ask before it sends, and that is not a convenience.** The
    /// answer is off in a shipped configuration, so refusing without this means refusing *after* the
    /// upload — and a client streaming a video does not reliably get the reply at all, because a
    /// server that answers mid-request and closes leaves the sending half looking like a connection
    /// that dropped. The most useful refusal on this surface would then read as "the machine is not
    /// answering", which is both wrong and unactionable. One cheap question up front instead.
    pub debug_enabled: bool,
    /// Which optional parts of this API the server has.
    ///
    /// **For a server that is not this machine.** Something else may serve `/api/v1` in front of a
    /// different player, and have no demo song, no song book or no web page of its own. A remote
    /// leaves out a control whose flag is `false` rather than offer it and be refused. This machine
    /// has all of them, and a body without the object reads as all of them, so an older machine
    /// changes nothing.
    #[serde(default)]
    pub features: Features,
}

/// The optional parts of the API a server has. Every flag defaults to `true`.
///
/// Only what a remote has a control for is here. A flag nothing reads would be a promise nobody
/// checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Features {
    /// `POST /demo/start` plays a song of the server's own choosing.
    pub demo: bool,
    /// `GET /songs/book.pdf` answers with a song book.
    pub song_book: bool,
    /// The server's own address serves a page to control it from a browser.
    pub web_control: bool,
}

impl Default for Features {
    fn default() -> Self {
        Self {
            demo: true,
            song_book: true,
            web_control: true,
        }
    }
}

impl Discovery {
    /// Builds the payload from a resolved address.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        connect: &ConnectInfo,
        song_count: Option<usize>,
    ) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            id: id.into(),
            name: name.into(),
            app: Cow::Borrowed(APP),
            version: Cow::Borrowed(env!("CARGO_PKG_VERSION")),
            api: Cow::Borrowed(API_BASE),
            factory_password: connect.factory_password,
            port: connect.port,
            urls: connect.urls.clone(),
            reachable: connect.reachable,
            problem: connect.problem.clone(),
            song_count,
            catalog_version: None,
            debug_enabled: false,
            features: Features::default(),
        }
    }

    /// Records whether this machine will take an uploaded song.
    ///
    /// A builder step for the same reason [`with_catalog_version`](Self::with_catalog_version)
    /// is: it is answering a different question from the rest of the payload, and it comes from the
    /// controller rather than from a resolved address.
    #[must_use]
    pub fn with_debugging(mut self, enabled: bool) -> Self {
        self.debug_enabled = enabled;
        self
    }

    /// Records whether this machine has a password, from the live source rather than a snapshot.
    ///
    /// **[`new`](Self::new) takes it from the [`ConnectInfo`] it is given, and that is no longer
    /// good enough.** A `ConnectInfo` is built when the address is resolved and refreshed when the
    /// address changes; a password can now be *set while the machine runs*, through
    /// `POST /admin/password`, and setting one does not move an address. So the snapshot could say
    /// `none` about a machine whose routes were answering 401, for the rest of that process's life.
    ///
    /// This is a builder step rather than a sixth argument for the reason
    /// [`with_catalog_version`](Self::with_catalog_version) is: it answers a different question
    /// from the rest of the payload, which describes *how to reach* the machine.
    pub fn with_factory_password(mut self, factory_password: bool) -> Self {
        self.factory_password = factory_password;
        self
    }

    /// Records how many times the catalog has changed.
    ///
    /// A builder step rather than a sixth argument to [`new`](Self::new), because it is answering a
    /// different question from everything else here — the rest of this payload describes *how to
    /// reach* the machine, and this describes what is in it. Absent means "could not ask", which is
    /// what a mirror should treat as "re-read to be sure" rather than as "nothing has changed".
    pub fn with_catalog_version(mut self, version: Option<u64>) -> Self {
        self.catalog_version = version;
        self
    }

    /// Says which application is answering, where it is not a machine.
    ///
    /// [`LIBRARY_APP`] for a song library; a machine never calls this and stays [`APP`].
    #[must_use]
    pub fn with_app(mut self, app: &'static str) -> Self {
        self.app = Cow::Borrowed(app);
        self
    }

    /// Whether what answered is a song library rather than a machine.
    ///
    /// The one question a tool that manages both asks of an address somebody typed. See
    /// [`LIBRARY_APP`].
    #[must_use]
    pub fn is_library(&self) -> bool {
        self.app == LIBRARY_APP
    }

    /// The mDNS TXT records.
    ///
    /// Kept small on purpose. A TXT record set that grows past a few hundred bytes stops fitting in
    /// one packet, and everything a client actually needs beyond this it can fetch from
    /// `/api/v1/discover` the moment it has an address. So: enough to identify and to decide
    /// whether to bother, not the whole payload.
    ///
    /// **`url` is the exception to that, and it is here because it is the one thing a browsing
    /// client cannot work out for itself.** The address to use is chosen by
    /// [`crate::connect::rank`], which demotes virtual adapters *by interface name* — and a name is
    /// exactly what does not survive the trip: an A record is a bare address. A client is left with
    /// [`crate::connect::rank_of_address`], which cannot tell a VirtualBox host-only `192.168.56.1`
    /// from the Wi-Fi card next to it. Worse, `mdns-sd` sends only the addresses on the subnet of
    /// the interface a packet leaves by, so the addresses arrive one per announcement and the first
    /// to land is not the best one. The machine already knows the answer. It should say it rather
    /// than leave every client to re-derive it from evidence that no longer carries the deciding
    /// fact.
    ///
    /// Absent on a machine with nothing reachable, which is the same thing `urls` being empty says.
    pub fn txt_records(&self) -> Vec<(String, String)> {
        // **`factory_password` is deliberately not here, and the asymmetry is the point.** In
        // `GET /discover` it answers a question a client deliberately asked, which is what lets an
        // owner's own tools nag them into changing it. In a TXT record it would be an unsolicited
        // broadcast to the whole segment announcing *this machine is still unclaimed*. Same bit,
        // very different reach.
        //
        // There is no `auth` record either: every machine has a password, so the bit would be a
        // constant in every advertisement on the network and carry no information at all.
        let mut records = vec![
            ("v".to_owned(), self.v.to_string()),
            ("id".to_owned(), self.id.clone()),
            ("name".to_owned(), self.name.clone()),
            ("api".to_owned(), self.api.clone().into_owned()),
        ];
        if let Some(url) = self.urls.first() {
            records.push(("url".to_owned(), url.clone()));
        }
        records
    }
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};

    use super::*;
    use crate::connect::{Candidate, DEFAULT_PORT, resolve_from};

    fn reachable_info() -> ConnectInfo {
        resolve_from(
            SocketAddr::from((Ipv4Addr::UNSPECIFIED, DEFAULT_PORT)),
            &[
                Candidate::new(Ipv4Addr::new(192, 168, 1, 42), "Wi-Fi"),
                Candidate::new(Ipv4Addr::new(10, 0, 0, 7), "Ethernet"),
            ],
            false,
        )
    }

    #[test]
    fn the_payload_names_the_app_and_its_api() {
        let discovery = Discovery::new("abc123", "Living Room", &reachable_info(), Some(4812));
        let json = serde_json::to_value(&discovery).expect("serialize");
        assert_eq!(json["app"], "karaokemachine");
        assert_eq!(json["api"], "/api/v1");
        assert_eq!(json["v"], 1);
        assert_eq!(json["factory_password"], false);
        assert_eq!(json["song_count"], 4812);
        assert_eq!(json["urls"][0], "http://192.168.1.42:8177");
        assert_eq!(json["reachable"], true);
    }

    /// Pins the `Cow` on `app`, `version` and `api`.
    ///
    /// This reads a body the way a client actually gets one — off a socket, into a `String` whose
    /// lifetime is the function it was read in. With `&'static str` fields the derived impl demands
    /// `'de: 'static` and this does not *compile*, which is a failure no runtime test can catch and
    /// whose error message names a lifetime rather than the field that caused it. So the test is the
    /// call, and the assertion is almost incidental.
    #[test]
    fn a_client_can_parse_a_discovery_body_it_just_read_off_a_socket() {
        let discovery = Discovery::new("abc123", "Living Room", &reachable_info(), Some(4812));
        let body: String = serde_json::to_string(&discovery).expect("serialize");
        let parsed: Discovery = serde_json::from_str(&body).expect("parse");
        assert_eq!(parsed, discovery);
    }

    /// This machine says it has every optional feature, and a server that says nothing about them
    /// is read the same way, so an older machine loses no control on a newer remote.
    #[test]
    fn a_missing_feature_reads_as_present() {
        let discovery = Discovery::new("abc123", "Living Room", &reachable_info(), Some(4812));
        let mut json = serde_json::to_value(&discovery).expect("serialize");
        assert_eq!(json["features"]["demo"], true);
        assert_eq!(json["features"]["song_book"], true);
        assert_eq!(json["features"]["web_control"], true);

        json.as_object_mut().expect("object").remove("features");
        let parsed: Discovery = serde_json::from_value(json.clone()).expect("parse");
        assert_eq!(parsed.features, Features::default());

        json["features"] = serde_json::json!({ "demo": false });
        let parsed: Discovery = serde_json::from_value(json).expect("parse");
        assert_eq!(
            parsed.features,
            Features {
                demo: false,
                song_book: true,
                web_control: true,
            }
        );
    }

    #[test]
    fn an_unreachable_machine_still_answers_and_says_why() {
        let info = resolve_from(
            SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT)),
            &[],
            false,
        );
        let discovery = Discovery::new("abc123", "Living Room", &info, None);
        let json = serde_json::to_value(&discovery).expect("serialize");
        assert_eq!(json["reachable"], false);
        assert_eq!(json["problem"]["kind"], "loopback_only");
        assert!(json["song_count"].is_null());
    }

    #[test]
    fn txt_records_stay_small_enough_for_one_packet() {
        let discovery = Discovery::new("abc123", "Living Room", &reachable_info(), Some(4812));
        let records = discovery.txt_records();
        let keys: Vec<&str> = records.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(keys, ["v", "id", "name", "api", "url"]);
        let total: usize = records
            .iter()
            .map(|(key, value)| key.len() + value.len() + 2)
            .sum();
        assert!(total < 400, "TXT records grew to {total} bytes");
    }

    /// The record this whole change exists for: the machine states the address *it* chose.
    #[test]
    fn the_advert_names_the_address_the_machine_chose() {
        let discovery = Discovery::new("abc123", "Living Room", &reachable_info(), None);
        let url = discovery
            .txt_records()
            .into_iter()
            .find(|(key, _)| key == "url")
            .expect("url is present");
        // Not `10.0.0.7`, which is the other address it advertises and which a client ranking on
        // numbers alone would have had no way to reject had the Wi-Fi been on a later range.
        assert_eq!(url.1, "http://192.168.1.42:8177");
        assert_eq!(url.1, discovery.urls[0]);
    }

    #[test]
    fn a_machine_with_nothing_reachable_advertises_no_url() {
        let info = resolve_from(
            SocketAddr::from((Ipv4Addr::UNSPECIFIED, DEFAULT_PORT)),
            &[],
            false,
        );
        let discovery = Discovery::new("abc123", "Living Room", &info, None);
        assert!(!discovery.txt_records().iter().any(|(key, _)| key == "url"));
    }

    /// **The one bit that must not be broadcast.** `/discover` answers a question a client asked;
    /// a TXT record is shouted at the whole segment, and "this machine is still unclaimed" is not a
    /// thing to shout. A regression here would be silent and would look like a feature.
    #[test]
    fn a_factory_password_is_reported_over_http_and_never_advertised() {
        let mut info = reachable_info();
        info.factory_password = true;
        let discovery = Discovery::new("abc123", "Living Room", &info, None);

        let json = serde_json::to_value(&discovery).expect("serialize");
        assert_eq!(json["factory_password"], true);

        let records = discovery.txt_records();
        assert!(
            !records
                .iter()
                .any(|(key, _)| key == "factory_password" || key == "auth"),
            "the factory-password flag must not reach the mDNS advertisement: {records:?}"
        );
        // And nothing else leaked it in a value, either.
        assert!(
            !records.iter().any(|(_, value)| value.contains("password")),
            "no TXT value may mention a password: {records:?}"
        );
    }

    /// A name at the advertisable limit still leaves the whole record set in one packet.
    ///
    /// `sm-discover` holds the cut itself; the payload is this crate's, so the second limit the cut
    /// serves is checked here.
    #[test]
    fn the_longest_name_still_fits_the_records_in_one_packet() {
        let tidied = tidy_name(&"ê".repeat(100)).expect("usable");
        assert!(tidied.len() <= MAX_NAME_BYTES);
        let discovery = Discovery::new("abc123", &tidied, &reachable_info(), Some(4812));
        let bytes: usize = discovery
            .txt_records()
            .iter()
            .map(|(key, value)| key.len() + value.len() + 2)
            .sum();
        assert!(bytes < 400, "{bytes} bytes of TXT records");
    }

    #[test]
    fn a_loopback_only_machine_advertises_nothing() {
        let info = resolve_from(
            SocketAddr::from((Ipv4Addr::LOCALHOST, DEFAULT_PORT)),
            &[],
            false,
        );
        assert!(advertisable_addresses(&info.urls).is_empty());
        let discovery = Discovery::new("abc", "Living Room", &info, None);
        // ...and refusing is better than registering a service pointing at 127.0.0.1, which every
        // phone that found it would fail to reach. Refused before a socket is opened, so this test
        // opens none.
        assert!(matches!(
            Advert::start(
                &SERVICE,
                &discovery.name,
                &discovery.id,
                &discovery.txt_records(),
                &[],
                DEFAULT_PORT,
            ),
            Err(AdvertError::NoAddress)
        ));
    }

    #[test]
    fn the_service_is_the_one_the_plan_names() {
        assert_eq!(SERVICE_TYPE, "_karaokemachine._tcp.local.");
        assert_eq!(SERVICE.default_port, 8177);
        assert_eq!(SERVICE.fallback_name, "karaokemachine");
        assert_eq!(SERVICE.opt_out_var, Some("KM_NO_MDNS"));
    }
}
