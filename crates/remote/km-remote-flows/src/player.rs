//! The song that plays, and every control over it.

use km_api::Access;
use km_api::dto::SettingsPatchDto;
use km_api::machine::{MAX_TEMPO_RATIO, MAX_TRANSPOSE, MIN_TEMPO_RATIO};
use sm_locale::Locale;

use crate::Flows;
use crate::machine::{RemoteError, Transport};
use crate::model::PlayerView;
use crate::phone::Phone;
use crate::said::{Said, message_for, say};
use crate::words;

/// How far one press of a tempo button goes.
const TEMPO_STEP: f32 = 0.05;

/// Everything about the song that plays, with why a control is refused.
#[derive(Debug, Clone, PartialEq)]
pub struct NowCard {
    /// The state, with the formatting and the rules for each control.
    pub view: PlayerView,
    /// Why the key cannot change, as a sentence. A grayed button that says nothing reads as a fault
    /// in the remote.
    pub key_hint: Option<String>,
    /// Why the tempo cannot change.
    pub tempo_hint: Option<String>,
    /// Why there is no guide melody.
    pub melody_hint: Option<String>,
}

impl NowCard {
    /// The card for one state, in one language.
    #[must_use]
    pub fn of(view: PlayerView, locale: Locale) -> Self {
        let words = words::messages(locale);
        let hint = |refusal: Option<(&str, &'static str)>| {
            refusal.map(|(key, kind)| words.msg_with(key, &[("kind", kind.into())]).into_owned())
        };
        Self {
            key_hint: hint(view.key_refusal()),
            tempo_hint: hint(view.tempo_refusal()),
            melody_hint: hint(view.melody_refusal()),
            view,
        }
    }
}

/// A press on the player.
#[derive(Debug, Clone, Copy, PartialEq)]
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
        /// 0 to 100. `None` sends the volume the machine already has.
        percent: Option<f32>,
    },
}

impl Control {
    /// The level a press needs. A singer's knobs need less than the transport, which interrupts.
    #[must_use]
    pub fn needs(self) -> Access {
        match self {
            Control::KeyUp
            | Control::KeyDown
            | Control::KeyReset
            | Control::TempoUp
            | Control::TempoDown
            | Control::TempoReset
            | Control::Melody
            | Control::Volume { .. } => Access::Queue,
            Control::Play
            | Control::Pause
            | Control::Skip
            | Control::Restart
            | Control::Stop
            | Control::Demo => Access::Control,
        }
    }
}

/// What a press on the player answers with.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlAnswer {
    /// The state the machine really has now, read after the press.
    pub view: PlayerView,
    /// Why it did not happen, or what the state cannot show yet.
    pub said: Option<Said>,
}

impl Flows {
    /// What the machine says it is doing, or the placeholder for one that does not answer.
    ///
    /// A machine that cannot be reached is not a failure here. The offline app spends most of its
    /// life in exactly this state.
    pub async fn player(&self) -> PlayerView {
        if !self.machine.answering().await {
            return PlayerView::unreachable();
        }
        let connection = self.machine.connection();
        match self.machine.state().await {
            Ok(state) => PlayerView {
                state,
                online: connection.online,
                demo: connection.features.demo,
            },
            Err(_) => PlayerView::unreachable(),
        }
    }

    /// The song that plays, with why each refused control is refused.
    pub async fn now(&self, locale: Locale) -> NowCard {
        NowCard::of(self.player().await, locale)
    }

    /// One press on the player.
    pub async fn control(&self, phone: &Phone, control: Control) -> ControlAnswer {
        let locale = phone.locale;
        let permitted = self.permit(phone, control.needs()).await;
        // The steppers are relative, "one semitone up from whatever it is", so the current state
        // has to be read before it can be changed. A machine that will not answer that cannot be
        // told to do anything either, so this stops here with the reason.
        let current = match self.machine.state().await {
            Ok(current) => current,
            Err(error) => {
                return ControlAnswer {
                    view: PlayerView::unreachable(),
                    said: Some(message_for(&error, locale)),
                };
            }
        };
        let settings = &current.settings;
        let result = match (permitted, control) {
            (Err(refused), _) => Err(refused),
            (Ok(()), Control::Play) => self.transport(Transport::Play).await,
            (Ok(()), Control::Pause) => self.transport(Transport::Pause).await,
            (Ok(()), Control::Skip) => self.transport(Transport::Skip).await,
            (Ok(()), Control::Restart) => self.transport(Transport::Restart).await,
            (Ok(()), Control::Stop) => self.transport(Transport::Stop).await,
            (Ok(()), Control::Demo) => self.machine.start_demo().await,
            (Ok(()), Control::KeyUp) => self.set_key(settings.transpose + 1).await,
            (Ok(()), Control::KeyDown) => self.set_key(settings.transpose - 1).await,
            (Ok(()), Control::KeyReset) => self.set_key(0).await,
            (Ok(()), Control::TempoUp) => self.set_tempo(settings.tempo_ratio + TEMPO_STEP).await,
            (Ok(()), Control::TempoDown) => self.set_tempo(settings.tempo_ratio - TEMPO_STEP).await,
            (Ok(()), Control::TempoReset) => self.set_tempo(1.0).await,
            (Ok(()), Control::Melody) => {
                self.set(SettingsPatchDto {
                    melody_enabled: Some(!settings.melody_enabled),
                    ..Default::default()
                })
                .await
            }
            (Ok(()), Control::Volume { percent }) => {
                let percent = percent.unwrap_or(settings.music_volume * 100.0);
                self.set(SettingsPatchDto {
                    music_volume: Some((percent / 100.0).clamp(0.0, 1.0)),
                    ..Default::default()
                })
                .await
            }
        };

        // Re-read rather than assume. A stepper that walked past what the machine accepts, or a
        // control the loaded song refuses, must leave the value that is really set on screen.
        let view = self.player().await;
        // **`Demo` is the one press whose success the state cannot show**, and the sentence is how
        // it says so. The machine sets a flag and its own thread starts the song a moment later, so
        // the state above was read while the deck was still empty.
        //
        // **`Skip` is the same press whenever the deck was empty.** A skip that succeeds with
        // nothing playing succeeded by starting a demo, which is the only thing it could have done.
        // The guard is the state read before the command.
        let said = match (result, control) {
            (Err(error), _) => Some(message_for(&error, locale)),
            (Ok(()), Control::Demo) => Some(Said::good(say(locale, "demo-starting"))),
            (Ok(()), Control::Skip) if current.now_playing.is_none() => {
                Some(Said::good(say(locale, "demo-starting")))
            }
            (Ok(()), _) => None,
        };
        ControlAnswer { view, said }
    }

    async fn transport(&self, command: Transport) -> Result<(), RemoteError> {
        self.machine.transport(command).await.map(|_| ())
    }

    /// Shifts the key, held inside what the machine accepts.
    async fn set_key(&self, semitones: i8) -> Result<(), RemoteError> {
        self.set(SettingsPatchDto {
            transpose: Some(semitones.clamp(-MAX_TRANSPOSE, MAX_TRANSPOSE)),
            ..Default::default()
        })
        .await
    }

    /// Changes the tempo, held inside what the machine accepts.
    ///
    /// A step past either end therefore sends the end again, where a wider clamp sends a value the
    /// machine refuses.
    async fn set_tempo(&self, ratio: f32) -> Result<(), RemoteError> {
        self.set(SettingsPatchDto {
            tempo_ratio: Some(ratio.clamp(MIN_TEMPO_RATIO, MAX_TEMPO_RATIO)),
            ..Default::default()
        })
        .await
    }

    async fn set(&self, patch: SettingsPatchDto) -> Result<(), RemoteError> {
        self.machine.update_settings(&patch).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::codes;
    use crate::said::Tone;
    use crate::testing::{FakeMachine, Stage, song};

    fn playing() -> FakeMachine {
        FakeMachine::default().playing(&song(1001, "Tempo Perdido", None))
    }

    #[tokio::test]
    async fn a_stepper_counts_from_what_the_machine_has_and_stops_at_its_end() {
        let stage = Stage::with(playing());
        let phone = Phone::default();
        let answer = stage.flows.control(&phone, Control::KeyUp).await;
        assert_eq!(answer.view.transpose(), "+1");
        assert_eq!(answer.said, None);

        stage.machine.set_transpose(MAX_TRANSPOSE);
        let answer = stage.flows.control(&phone, Control::KeyUp).await;
        assert_eq!(answer.view.state.settings.transpose, MAX_TRANSPOSE);
        assert_eq!(answer.said, None, "the end again, and no refusal");

        let answer = stage.flows.control(&phone, Control::TempoDown).await;
        assert_eq!(answer.view.tempo_percent(), 95);
        let answer = stage.flows.control(&phone, Control::TempoReset).await;
        assert_eq!(answer.view.tempo_percent(), 100);
    }

    #[tokio::test]
    async fn the_volume_is_a_percentage() {
        let stage = Stage::with(playing());
        let volume = |percent| Control::Volume { percent };
        let phone = Phone::default();
        let answer = stage.flows.control(&phone, volume(Some(45.0))).await;
        assert_eq!(answer.view.volume_percent(), 45);
        let answer = stage.flows.control(&phone, volume(None)).await;
        assert_eq!(
            answer.view.volume_percent(),
            45,
            "nothing said changes nothing"
        );
        let answer = stage.flows.control(&phone, volume(Some(900.0))).await;
        assert_eq!(answer.view.volume_percent(), 100);
    }

    #[tokio::test]
    async fn a_phone_below_the_level_is_told_so_and_commands_nothing() {
        let stage = Stage::with(playing().room(Access::Queue));
        let phone = Phone::default();
        let answer = stage.flows.control(&phone, Control::Skip).await;
        assert_eq!(answer.said.map(|said| said.tone), Some(Tone::Bad));
        assert!(stage.machine.commands().is_empty());

        let answer = stage.flows.control(&phone, Control::Melody).await;
        assert_eq!(answer.said, None, "a singer's knob needs less");
        assert!(answer.view.melody_on());
    }

    #[tokio::test]
    async fn a_demo_says_that_it_is_starting() {
        let stage = Stage::with(FakeMachine::default());
        let phone = Phone::default();
        for control in [Control::Demo, Control::Skip] {
            let answer = stage.flows.control(&phone, control).await;
            assert_eq!(
                answer.said.map(|said| said.tone),
                Some(Tone::Good),
                "{control:?}"
            );
        }
        let stage = Stage::with(playing());
        let answer = stage.flows.control(&phone, Control::Skip).await;
        assert_eq!(answer.said, None, "an ordinary skip shows itself");
    }

    #[tokio::test]
    async fn a_machine_that_is_away_gives_the_idle_card_and_the_reason() {
        let stage = Stage::with(FakeMachine::away());
        assert!(!stage.flows.player().await.online);
        let machine = playing().refusing("state", RemoteError::Offline(codes::NOT_ANSWERING));
        let answer = Stage::with(machine)
            .flows
            .control(&Phone::default(), Control::Play)
            .await;
        assert_eq!(answer.view, PlayerView::unreachable());
        assert_eq!(answer.said.map(|said| said.tone), Some(Tone::Bad));
    }

    #[test]
    fn a_refused_control_says_why_for_the_kind_of_song() {
        let mut view = PlayerView::unreachable();
        let mut loaded = song(1001, "Tempo Perdido", None);
        loaded.kind = km_kmpkg::SongKind::Video;
        view.state.now_playing = Some(crate::testing::on_the_deck(&loaded));
        let card = NowCard::of(view, Locale::English);
        assert_eq!(
            card.key_hint.as_deref(),
            Some("Key change is not available for video songs.")
        );
        assert_eq!(
            card.melody_hint.as_deref(),
            Some("A video song has no guide melody.")
        );
        let idle = NowCard::of(PlayerView::unreachable(), Locale::English);
        assert_eq!(idle.key_hint, None, "an idle card has nothing to explain");
    }
}
