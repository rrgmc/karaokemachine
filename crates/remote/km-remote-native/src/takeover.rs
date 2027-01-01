//! What a native app takes over from the web-based remote that it replaces.
//!
//! The two have the same app ID and the same data folder. The favorites, the song list and the last
//! machine are therefore there already. What the web pages kept is in the cookies of the app's web
//! view, and a typed address is in the system's own settings. An app reads both with the system's
//! calls and hands them over in [`SessionConfig::web_remote`](crate::SessionConfig::web_remote).
//! What becomes of them is decided here.
//!
//! The decision is in `docs/decisions/remotes.md`, *A native remote takes over from the web-based one*.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use km_api::auth::DEFAULT_TOKEN_TTL;
use km_api::discover::known::{Known, Why};
use km_remote_core::find;
use km_remote_flows::escape::decode;
use km_remote_flows::phone::{PhoneSeats, is_word, tidy_singer};
use sm_locale::Locale;

use crate::preferences::{FILE, Stored, StoredAccess};

/// How long an access token is kept whose cookie does not say when it ends.
///
/// Android tells no such time. The cookie of an ended token is gone, so this one ends within the time
/// that a machine gives a token, and this is the usual one. The machine checks the token itself.
const ACCESS_LASTS: Duration = DEFAULT_TOKEN_TTL;

/// The longest token that is taken over. A machine's are about a hundred characters.
const MAX_TOKEN: usize = 512;

/// A cookie of the web-based remote, which its pages set for `127.0.0.1`.
#[derive(Clone, PartialEq, Eq, uniffi::Record)]
pub struct WebCookie {
    /// Its name, such as `km_singer`. One that is not known here is ignored.
    pub name: String,
    /// Its value as the web view holds it, still percent-escaped.
    pub value: String,
    /// When it ends, in seconds since 1970. None where the system does not tell.
    #[uniffi(default = None)]
    pub ends: Option<i64>,
}

/// By hand, because a value can be a secret.
impl fmt::Debug for WebCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebCookie")
            .field("name", &self.name)
            .field("ends", &self.ends)
            .finish_non_exhaustive()
    }
}

/// What the web-based remote left outside the data folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, uniffi::Record)]
pub struct WebRemote {
    /// The cookies of its web view for `127.0.0.1`.
    pub cookies: Vec<WebCookie>,
    /// The machine's address that somebody typed into it.
    #[uniffi(default = None)]
    pub machine: Option<String>,
}

/// Whether this folder is one that the web-based remote left and no native app has opened.
///
/// Ask it before [`Session::open`](crate::Session::open), and read the web view's cookies only when it
/// says yes. Reading them starts parts of the web view, which takes a moment, and a new phone has none.
#[uniffi::export]
pub fn web_remote_waits(data_folder: String) -> bool {
    let folder = Path::new(&data_folder);
    // A session writes its preferences when it opens, so a folder without them is another app's.
    let opened = folder.join(FILE).try_exists().unwrap_or(true);
    !opened && std::fs::read_dir(folder).is_ok_and(|mut files| files.next().is_some())
}

/// The preferences that these cookies make. `now` is in seconds since 1970.
///
/// **A value that makes no sense is left out**, and the others still count: anybody can edit a cookie.
/// The packages that somebody hid and the place in the song list are not taken over. A native app hides
/// no packages, and the place is worth two hours.
pub(crate) fn preferences(old: &WebRemote, now: u64) -> Stored {
    let cookie = |name: &str| {
        let cookie = old.cookies.iter().find(|cookie| cookie.name == name)?;
        if cookie.ends.is_some_and(|ends| seconds(ends) <= now) {
            return None;
        }
        let value = decode(cookie.value.trim());
        // A replacement character stands for bytes that are no text.
        let readable =
            !value.contains(|c: char| c.is_control() || c == char::REPLACEMENT_CHARACTER);
        readable.then_some((value, cookie.ends))
    };
    let value = |name: &str| cookie(name).map(|(value, _)| value);
    Stored {
        language: value("km_locale")
            .and_then(|tag| Locale::parse(&tag))
            .map(|locale| locale.tag().to_owned()),
        singer: value("km_singer").and_then(|name| tidy_singer(&name)),
        device: value("km_device").filter(|id| is_word(id)),
        seats: value("km_seats").and_then(|seats| PhoneSeats::parse(&seats).to_text()),
        extra_actions: value("km_extra").as_deref() == Some("1"),
        access: cookie("km_access")
            .filter(|(token, _)| is_token(token))
            .map(|(token, ends)| StoredAccess {
                token,
                until: ends.map_or_else(|| now.saturating_add(ACCESS_LASTS.as_secs()), seconds),
            }),
        ..Stored::default()
    }
}

/// Writes down the address that somebody typed, on a device that knows no machine.
///
/// **A machine that answered before wins over it.** That one is in the folder, with its identity, and it
/// is where this device was last. A record with an address alone is one that the search may replace.
pub(crate) fn keep_machine(old: &WebRemote, folder: &Path) {
    let typed = old.machine.as_deref().map(str::trim).unwrap_or_default();
    let is_address =
        !typed.is_empty() && !typed.contains(|c: char| c.is_whitespace() || c.is_control());
    if is_address && find::known(folder).is_none() {
        find::write_known(folder, &Known::at(find::normalize(typed), Why::AskedFor));
    }
}

/// A token goes into a header of each request, which takes no other characters.
fn is_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_TOKEN
        && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn seconds(since_1970: i64) -> u64 {
    u64::try_from(since_1970).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use km_remote_flows::escape::encode;
    use km_testkit::Scratch;

    const NOW: u64 = 1_800_000_000;
    const TOKEN: &str = "v2.control.1800040000.0a1b2c3d.4e5f60718293a4b5";

    fn cookie(name: &str, value: &str) -> WebCookie {
        WebCookie {
            name: name.to_owned(),
            value: value.to_owned(),
            ends: None,
        }
    }

    fn left(cookies: impl IntoIterator<Item = (&'static str, &'static str)>) -> WebRemote {
        WebRemote {
            cookies: cookies
                .into_iter()
                .map(|(name, value)| cookie(name, value))
                .collect(),
            machine: None,
        }
    }

    #[test]
    fn everything_that_the_pages_kept_is_there() {
        let mut old = left([
            ("km_seats", "ab12.7.7-t0ken7.9-t0ken9"),
            ("km_device", "0123456789abcdef0123456789abcdef"),
            ("km_access", TOKEN),
            ("km_locale", "pt-BR"),
            ("km_extra", "1"),
        ]);
        let name = "Zé & Luísa; 100%";
        old.cookies.push(cookie("km_singer", &encode(name)));
        assert!(
            preferences(&old, NOW)
                == Stored {
                    language: Some("pt-BR".to_owned()),
                    singer: Some(name.to_owned()),
                    device: Some("0123456789abcdef0123456789abcdef".to_owned()),
                    seats: Some("ab12.7.7-t0ken7.9-t0ken9".to_owned()),
                    extra_actions: true,
                    access: Some(StoredAccess {
                        token: TOKEN.to_owned(),
                        until: NOW + 12 * 60 * 60,
                    }),
                    ..Stored::default()
                }
        );
    }

    #[test]
    fn a_value_that_makes_no_sense_is_left_out_and_the_others_count() {
        let mut old = left([
            ("km_seats", "?"),
            ("km_device", "not%20a%20word"),
            ("km_access", "two%20words"),
            ("km_locale", "xx"),
            ("km_extra", "yes"),
            ("km_singer", "%FF%FE"),
            ("km_hidden", "0123456789abcdef"),
            ("km_browse", "mode=artists"),
            ("km_future", "1"),
            ("", ""),
        ]);
        assert!(preferences(&old, NOW) == Stored::default());
        assert!(preferences(&WebRemote::default(), NOW) == Stored::default());

        old.cookies.retain(|cookie| cookie.name != "km_singer");
        old.cookies.push(cookie("km_singer", "Ana"));
        assert_eq!(preferences(&old, NOW).singer.as_deref(), Some("Ana"));
        old.cookies
            .push(cookie("km_access", &"a".repeat(MAX_TOKEN + 1)));
        assert!(preferences(&old, NOW).access.is_none());
    }

    #[test]
    fn a_token_ends_when_its_cookie_does() {
        let until = |ends| {
            let mut old = left([("km_access", TOKEN)]);
            old.cookies[0].ends = ends;
            preferences(&old, NOW).access.map(|access| access.until)
        };
        assert_eq!(until(Some(NOW as i64 + 60)), Some(NOW + 60));
        assert_eq!(until(Some(NOW as i64)), None, "it has ended");
        assert_eq!(until(Some(-1)), None);
        assert_eq!(until(None), Some(NOW + ACCESS_LASTS.as_secs()));
    }

    #[test]
    fn a_typed_address_counts_while_no_machine_is_known() {
        let folder = Scratch::new("takeover-address");
        let typed = |machine: &str| WebRemote {
            machine: Some(machine.to_owned()),
            ..WebRemote::default()
        };
        for nothing in ["", "  ", "the big one"] {
            keep_machine(&typed(nothing), folder.path());
            assert_eq!(find::known(folder.path()), None, "{nothing}");
        }
        keep_machine(&typed(" 192.168.1.5 "), folder.path());
        let known = find::known(folder.path()).expect("written down");
        assert_eq!(known.url, "http://192.168.1.5:8177");
        assert_eq!(known.id, None, "nobody has answered there");

        let met = Known::at("http://192.168.1.6:8177", Why::Adopted).answered(
            "0123456789abcdef",
            None,
            std::time::SystemTime::now(),
        );
        find::write_known(folder.path(), &met);
        keep_machine(&typed("192.168.1.5"), folder.path());
        assert_eq!(find::known(folder.path()), Some(met));
    }

    #[test]
    fn only_a_folder_that_no_native_app_opened_waits() {
        let folder = Scratch::new("takeover-waits");
        let waits = || web_remote_waits(folder.path().to_string_lossy().into_owned());
        assert!(!waits(), "nothing is in it");
        folder.write("favorites.sqlite", b"");
        assert!(waits());
        folder.write(FILE, b"{}");
        assert!(!waits());
        let missing = folder.path().join("nowhere");
        assert!(!web_remote_waits(missing.to_string_lossy().into_owned()));
    }

    #[test]
    fn a_secret_is_not_printed() {
        let printed = format!("{:?}", left([("km_access", TOKEN)]));
        assert!(
            printed.contains("km_access") && !printed.contains(TOKEN),
            "{printed}"
        );
    }
}
