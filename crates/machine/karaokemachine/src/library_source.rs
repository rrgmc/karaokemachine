//! Choosing where the machine takes its songs from, on the owner's page: its own folders, or one
//! song library.
//!
//! The decisions are in `docs/decisions/library.md`: `A machine takes its songs from its own folders
//! or from one library, never both`, `Switching takes effect when the machine starts again`, `The
//! owner gives a machine a library's read password on its owner's page` and `The library advertises
//! under a name of its own`.
//!
//! **Nothing is written unless the library is used.** A choice asks the library's `/discover` first:
//! it has to be a song library, and one found on the network has to answer with the id it was
//! offered under. Then reading is tried, with the token a choice kept before if there is one. A
//! library that wants its read password and was given none is refused with that said, so the page
//! can ask. A password is spent at once on `POST /library/v1/login`, and only the token is kept, in
//! `library/<id>/token`. Only then is `library.source` written, with the address it answered on.
//!
//! **The choice is for the next start.** The running machine keeps the mode it started with, because
//! a song number means a different song in each mode. [`Machine::choose_library_source`] writes the
//! settings and nothing else.

use std::sync::Arc;
use std::time::Duration;

use km_admin_pages::machine::{
    AdminError, ChoiceRefused, Chosen, FoundLibrary, LibraryChoice, SongSource, Source, Sources,
};
use km_api::discover::Discovery;
use km_api::library::{LOGIN_PATH, ReadToken, WALLPAPERS_MANIFEST_PATH};

use crate::library_copy::{address_of, base_url};
use crate::machine::Machine;
use crate::settings::{LibrarySource, Mode};

/// How long to wait for a library to accept a connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);

/// How long to wait for its answer once connected.
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(10);

/// How long the page for choosing a library browses the network.
const LOOK_FOR: Duration = Duration::from_secs(3);

/// The libraries on the network, or `None` when this machine does not look.
pub(crate) type Look = Box<dyn Fn() -> Option<Vec<FoundLibrary>> + Send + Sync>;

/// The owner's page's answer to *where do the songs come from*, for this machine.
pub(crate) struct SourceCard {
    machine: Arc<Machine>,
    look: Arc<Look>,
}

impl SourceCard {
    /// The card for `machine`, looking on the network by `_kmlibrary._tcp`.
    pub(crate) fn new(machine: Arc<Machine>) -> Self {
        Self::looking_with(machine, Box::new(look_on_the_network))
    }

    /// The same, finding libraries with `look`. A test hands in what it found.
    pub(crate) fn looking_with(machine: Arc<Machine>, look: Look) -> Self {
        Self {
            machine,
            look: Arc::new(look),
        }
    }
}

/// Browses `_kmlibrary._tcp`, once for each library id. `None` when `KM_NO_MDNS` declines.
fn look_on_the_network() -> Option<Vec<FoundLibrary>> {
    if km_api::LIBRARY_SERVICE.mdns_declined() {
        return None;
    }
    let mut found: Vec<FoundLibrary> = Vec::new();
    for sighting in km_api::discover::browse(&km_api::LIBRARY_SERVICE, LOOK_FOR) {
        let Some(id) = sighting.id else { continue };
        if found.iter().any(|library| library.id == id) {
            continue;
        }
        found.push(FoundLibrary {
            id,
            name: sighting.name,
            url: sighting.url,
        });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.url.cmp(&b.url)));
    Some(found)
}

/// What this run uses, and what the settings say the next start will.
pub(crate) fn sources_of(machine: &Machine) -> Sources {
    let running = match machine.mode() {
        Mode::Local => Source::Local,
        Mode::Library { id, .. } => Source::Library {
            id: id.clone(),
            address: None,
        },
    };
    let settings = machine.library_settings();
    let next = match settings.source {
        LibrarySource::Local => Source::Local,
        LibrarySource::Library(id) => Source::Library {
            id,
            address: settings.address,
        },
    };
    // The running library's address is the settings' while they still name it, so the two compare
    // equal when nothing is waiting.
    let running = match (running, &next) {
        (
            Source::Library { id, .. },
            Source::Library {
                id: next_id,
                address,
            },
        ) if &id == next_id => Source::Library {
            id,
            address: address.clone(),
        },
        (running, _) => running,
    };
    Sources { running, next }
}

/// Asks the library at `choice.address`, signs in when it wants that, and makes it the source the
/// next start uses. Blocking: it waits on the network.
pub(crate) fn choose_now(
    machine: &Machine,
    choice: &LibraryChoice,
) -> Result<Chosen, ChoiceRefused> {
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(RESPONSE_TIMEOUT))
        .build()
        .new_agent();
    let base = base_url(choice.address.trim());

    let discovery = discover(&agent, &base).ok_or(ChoiceRefused::Unreachable)?;
    if !discovery.is_library() {
        return Err(ChoiceRefused::NotALibrary);
    }
    if choice
        .id
        .as_deref()
        .is_some_and(|offered| offered != discovery.id)
    {
        return Err(ChoiceRefused::NotTheOneOffered);
    }
    let id = discovery.id.clone();
    let name = discovery.name.clone();
    let Some(files) = km_dirs::library_files(&machine.paths().data_dir, &id) else {
        return Err(ChoiceRefused::Failed(format!(
            "the library's id, {id}, is not one this machine can keep files for"
        )));
    };

    match &choice.password {
        Some(password) => sign_in(&agent, &base, password, &files, &id, &name)?,
        None => {
            if !may_read(&agent, &base, &files)? {
                return Err(ChoiceRefused::NeedsPassword { id, name });
            }
        }
    }

    machine.choose_library_source(LibrarySource::Library(id.clone()), Some(address_of(&base)));
    tracing::info!(library = %id, address = %address_of(&base), "after a restart, songs will come from the song library");
    Ok(Chosen { id, name })
}

/// `GET /api/v1/discover` at `base`.
fn discover(agent: &ureq::Agent, base: &str) -> Option<Discovery> {
    let mut response = agent.get(format!("{base}/api/v1/discover")).call().ok()?;
    if response.status() != 200 {
        return None;
    }
    let body = response.body_mut().read_to_string().ok()?;
    serde_json::from_str(&body).ok()
}

/// Whether the library lets this machine read, with the token kept for it if there is one.
///
/// The wallpaper manifest is asked because it is small and behind the read password like the
/// catalog.
fn may_read(
    agent: &ureq::Agent,
    base: &str,
    files: &km_dirs::LibraryFiles,
) -> Result<bool, ChoiceRefused> {
    let mut request = agent.get(format!("{base}{WALLPAPERS_MANIFEST_PATH}"));
    if let Some(token) = std::fs::read_to_string(&files.token)
        .ok()
        .map(|token| token.trim().to_owned())
        .filter(|token| !token.is_empty())
    {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    let response = request.call().map_err(|_| ChoiceRefused::Unreachable)?;
    match response.status().as_u16() {
        200 => Ok(true),
        401 => Ok(false),
        status => Err(ChoiceRefused::Failed(format!(
            "the library answered {status} when asked for its songs"
        ))),
    }
}

/// Spends the read password on a token and keeps the token. The password is kept nowhere.
fn sign_in(
    agent: &ureq::Agent,
    base: &str,
    password: &str,
    files: &km_dirs::LibraryFiles,
    id: &str,
    name: &str,
) -> Result<(), ChoiceRefused> {
    let body = serde_json::json!({ "password": password }).to_string();
    let mut response = agent
        .post(format!("{base}{LOGIN_PATH}"))
        .header("content-type", "application/json")
        .send(&body)
        .map_err(|_| ChoiceRefused::Unreachable)?;
    match response.status().as_u16() {
        200 => {
            let token = response
                .body_mut()
                .read_to_string()
                .ok()
                .and_then(|body| serde_json::from_str::<ReadToken>(&body).ok())
                .ok_or_else(|| {
                    ChoiceRefused::Failed(
                        "the library's sign-in answered something unreadable".to_owned(),
                    )
                })?;
            std::fs::create_dir_all(&files.root)
                .and_then(|()| km_api::files::replace(&files.token, token.token.as_bytes()))
                .map_err(|error| {
                    ChoiceRefused::Failed(format!(
                        "the library's read token could not be kept: {error}"
                    ))
                })?;
            tracing::info!(library = %id, "signed in to the song library");
            Ok(())
        }
        // No read password at all: reading is open, and there is nothing to keep.
        404 => Ok(()),
        401 => Err(ChoiceRefused::WrongPassword {
            id: id.to_owned(),
            name: name.to_owned(),
        }),
        429 => Err(ChoiceRefused::Failed(
            "too many tries; wait a minute and try again".to_owned(),
        )),
        status => Err(ChoiceRefused::Failed(format!(
            "the library's sign-in answered {status}"
        ))),
    }
}

#[async_trait::async_trait]
impl SongSource for SourceCard {
    async fn sources(&self) -> Result<Sources, AdminError> {
        Ok(sources_of(&self.machine))
    }

    async fn look(&self) -> Option<Vec<FoundLibrary>> {
        let look = Arc::clone(&self.look);
        tokio::task::spawn_blocking(move || look())
            .await
            .ok()
            .flatten()
    }

    async fn choose(&self, choice: LibraryChoice) -> Result<Chosen, ChoiceRefused> {
        let machine = Arc::clone(&self.machine);
        tokio::task::spawn_blocking(move || choose_now(&machine, &choice))
            .await
            .map_err(|error| ChoiceRefused::Failed(error.to_string()))?
    }

    async fn use_own_songs(&self) -> Result<(), AdminError> {
        self.machine
            .choose_library_source(LibrarySource::Local, None);
        tracing::info!("after a restart, songs will come from this machine's own folders");
        Ok(())
    }
}

#[cfg(test)]
mod tests;
