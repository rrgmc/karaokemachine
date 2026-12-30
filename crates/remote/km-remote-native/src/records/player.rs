use km_remote_flows::model::PlayerView;
use km_remote_flows::player;
use km_remote_flows::said::say;
use sm_locale::Locale;

use super::{Said, millis};

/// The song that plays.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Playing {
    /// Its title.
    pub title: String,
    /// Who made it famous.
    pub artist: Option<String>,
    /// Who sings it.
    pub singer: Option<String>,
    /// Whether the machine chose it by itself, on an idle evening.
    pub demo: bool,
}

/// How far the song is.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Position {
    /// The time played, such as `1:23`.
    pub elapsed: String,
    /// The song's length, or `--:--` where the machine does not know it.
    pub total: String,
    /// The time played, for a bar.
    pub elapsed_ms: i32,
    /// The song's length, or 0 where the machine does not know it.
    pub total_ms: i32,
}

impl Position {
    pub(crate) fn of(view: &PlayerView) -> Self {
        Self {
            elapsed: view.elapsed(),
            total: view.total(),
            elapsed_ms: millis(view.state.position_ms),
            total_ms: millis(view.now().map_or(0, |now| now.duration_ms)),
        }
    }
}

/// The player card: the song, its controls, and why a control is refused.
///
/// **A control that the song refuses is drawn and disabled, with its hint.** A gray button that says
/// nothing reads as a fault in the remote.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NowCard {
    /// The song, or `None` on an idle machine.
    pub playing: Option<Playing>,
    /// The title, or the sentence that stands in its place on an idle machine.
    pub heading: String,
    /// How far the song is.
    pub position: Position,
    /// Whether it plays, which is what the play button shows.
    pub is_playing: bool,
    /// Whether the machine answers.
    pub online: bool,
    /// Whether the machine answers while its player does not, so that nothing plays.
    pub player_away: bool,
    /// Whether this machine has demo songs, and so a button for one.
    pub offers_demo: bool,
    /// Whether that button does anything now.
    pub can_start_demo: bool,
    /// The key against the song's own, such as `+2`.
    pub key: String,
    /// Whether the key can change.
    pub can_change_key: bool,
    /// Why the key cannot change.
    pub key_hint: Option<String>,
    /// The tempo against the song's own, in percent.
    pub tempo_percent: i32,
    /// Whether the tempo can change.
    pub can_change_tempo: bool,
    /// Why the tempo cannot change.
    pub tempo_hint: Option<String>,
    /// Whether the guide melody sounds.
    pub melody_on: bool,
    /// Whether the song has a guide melody to switch.
    pub can_switch_melody: bool,
    /// Why there is no guide melody.
    pub melody_hint: Option<String>,
    /// The music's volume, 0 to 100.
    pub volume_percent: i32,
}

impl NowCard {
    pub(crate) fn of(view: PlayerView, locale: Locale) -> Self {
        let card = player::NowCard::of(view, locale);
        let view = &card.view;
        Self {
            playing: view.now().map(|now| Playing {
                title: now.title.clone(),
                artist: now.artist.clone(),
                singer: now.singer.clone(),
                demo: view.is_demo(),
            }),
            heading: view
                .song_title()
                .map_or_else(|| say(locale, view.title_key()), str::to_owned),
            position: Position::of(view),
            is_playing: view.is_playing(),
            online: view.online,
            player_away: view.player_away(),
            offers_demo: view.demo,
            can_start_demo: view.can_start_demo(),
            key: view.transpose(),
            can_change_key: view.can_transpose(),
            key_hint: card.key_hint.clone(),
            tempo_percent: view.tempo_percent(),
            can_change_tempo: view.can_tempo(),
            tempo_hint: card.tempo_hint.clone(),
            melody_on: view.melody_on(),
            can_switch_melody: view.can_melody(),
            melody_hint: card.melody_hint.clone(),
            volume_percent: view.volume_percent(),
        }
    }
}

/// A press on the player.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Enum)]
pub enum Control {
    /// Play, or go on after a pause.
    Play,
    /// Pause.
    Pause,
    /// End this song and start the next one.
    Skip,
    /// Start this song again.
    Restart,
    /// Stop.
    Stop,
    /// Start a demo song on an idle machine.
    Demo,
    /// One semitone up.
    KeyUp,
    /// One semitone down.
    KeyDown,
    /// The song's own key.
    KeyReset,
    /// A little faster.
    TempoUp,
    /// A little slower.
    TempoDown,
    /// The song's own tempo.
    TempoReset,
    /// The guide melody, on or off.
    Melody,
    /// The music's volume.
    Volume {
        /// 0 to 100.
        percent: i32,
    },
}

impl From<Control> for player::Control {
    fn from(control: Control) -> Self {
        match control {
            Control::Play => Self::Play,
            Control::Pause => Self::Pause,
            Control::Skip => Self::Skip,
            Control::Restart => Self::Restart,
            Control::Stop => Self::Stop,
            Control::Demo => Self::Demo,
            Control::KeyUp => Self::KeyUp,
            Control::KeyDown => Self::KeyDown,
            Control::KeyReset => Self::KeyReset,
            Control::TempoUp => Self::TempoUp,
            Control::TempoDown => Self::TempoDown,
            Control::TempoReset => Self::TempoReset,
            Control::Melody => Self::Melody,
            Control::Volume { percent } => Self::Volume {
                percent: Some(percent as f32),
            },
        }
    }
}

/// What a press on the player answers with.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ControlAnswer {
    /// The state the machine really has, read after the press.
    pub now: NowCard,
    /// Why it did not happen, or what the card cannot show yet.
    pub said: Option<Said>,
}

impl ControlAnswer {
    pub(crate) fn of(answer: player::ControlAnswer, locale: Locale) -> Self {
        Self {
            now: NowCard::of(answer.view, locale),
            said: answer.said.map(Into::into),
        }
    }
}
