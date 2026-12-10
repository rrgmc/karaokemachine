use super::{ControlInfo, OutputLevel, PcmKind, control_for, pcm_kind_from_proc};
use crate::audio::AudioError;
use crate::device;

use alsa::mixer::{MilliBel, Mixer, Selem, SelemChannelId, SelemId};

/// The card and PCM device an identifier addresses, as ALSA spells them.
///
/// `None` for anything that is not one of the kernel's own devices, which is every routing PCM
/// and plugin chain [`device::device_of`] already declines to treat as hardware.
fn addressed(id: &str) -> Option<(String, u32)> {
    let cards = device::cards();
    let (card, pcm) = device::device_of(id, cards.by_index())?;
    // `device_of` answers `host:CARD=<name>`, and a mixer wants the card alone.
    let card = card.split_once("CARD=")?.1.to_owned();
    Some((card, pcm.parse().ok()?))
}

/// What the driver says about this PCM, which is how a digital output is told from an analog one.
///
/// A card whose `/proc` entry cannot be read is treated as analog: the controls are then the
/// only evidence, and a card with no volume control answers `None` on its own.
fn kind_of(card: &str, pcm: u32) -> PcmKind {
    let cards = device::cards();
    let Some(index) = cards.index_of(card) else {
        return PcmKind::Analog;
    };
    let path = format!("/proc/asound/card{index}/pcm{pcm}p/info");
    std::fs::read_to_string(path).map_or(PcmKind::Analog, |info| pcm_kind_from_proc(&info))
}

/// Every playback control the card offers, in the order ALSA lists them.
fn controls(mixer: &Mixer) -> Vec<ControlInfo> {
    mixer
        .iter()
        .filter_map(|element| {
            let selem = Selem::new(element)?;
            // `get_id` hands back an owned id, and the name borrows from it, so it needs a name
            // of its own to outlive the statement.
            let id = selem.get_id();
            let name = id.get_name().ok()?.to_owned();
            Some(ControlInfo {
                name,
                has_volume: selem.has_playback_volume(),
            })
        })
        .collect()
}

fn open(card: &str) -> Result<Mixer, AudioError> {
    Mixer::new(&format!("hw:CARD={card}"), false)
        .map_err(|error| AudioError::Mixer(format!("could not open the mixer for {card}: {error}")))
}

/// The level of the named control, read back from the hardware.
fn level_of(mixer: &Mixer, name: &str) -> Result<Option<OutputLevel>, AudioError> {
    let Some(selem) = mixer.find_selem(&SelemId::new(name, 0)) else {
        return Ok(None);
    };
    let (raw_min, raw_max) = selem.get_playback_db_range();
    // `mono()` is `FrontLeft`, so one read covers a joined control and the left of a stereo
    // pair alike. A control whose two channels differ is reported by its left, which is what
    // every mixer that draws one slider does.
    let value = selem
        .get_playback_vol_db(SelemChannelId::mono())
        .map_err(|error| AudioError::Mixer(format!("could not read {name}: {error}")))?;
    // The dB range is continuous and the raw range is the number of positions in it, so the
    // step is the one divided by the other. ALSA reports no step of its own.
    let (raw_lo, raw_hi) = selem.get_playback_volume_range();
    let steps = (raw_hi - raw_lo).max(1) as f32;
    let db_min = raw_min.to_db();
    let db_max = raw_max.to_db();
    Ok(Some(OutputLevel {
        db: value.to_db(),
        db_min,
        db_max,
        step_db: ((db_max - db_min) / steps).abs(),
    }))
}

pub(super) fn read(id: &str) -> Result<Option<OutputLevel>, AudioError> {
    let Some((card, pcm)) = addressed(id) else {
        return Ok(None);
    };
    let mixer = open(&card)?;
    let controls = controls(&mixer);
    let Some(control) = control_for(&controls, kind_of(&card, pcm)) else {
        return Ok(None);
    };
    level_of(&mixer, &control.name)
}

pub(super) fn set(id: &str, db: f32) -> Result<Option<OutputLevel>, AudioError> {
    let Some((card, pcm)) = addressed(id) else {
        return Ok(None);
    };
    let mixer = open(&card)?;
    let controls = controls(&mixer);
    let Some(control) = control_for(&controls, kind_of(&card, pcm)) else {
        return Ok(None);
    };
    let name = control.name.clone();
    let Some(selem) = mixer.find_selem(&SelemId::new(&name, 0)) else {
        return Ok(None);
    };
    let (raw_min, raw_max) = selem.get_playback_db_range();
    let wanted = MilliBel::from_db(db).0.clamp(raw_min.0, raw_max.0);
    // **A request between two steps lands on the nearer one, and which one is not this code's
    // to choose.** ALSA takes a direction of −1, 0 or +1; the `alsa` crate's `Round` can spell
    // only 0 and 1, so `Floor` here is its name for 0 rather than a rounding this asked for.
    // What makes that harmless is the read-back below: the answer is what the hardware reports,
    // so no caller is told a level the card disagrees with.
    selem
        .set_playback_db_all(MilliBel(wanted), alsa::Round::Floor)
        .map_err(|error| AudioError::Mixer(format!("could not set {name}: {error}")))?;
    level_of(&mixer, &name)
}
