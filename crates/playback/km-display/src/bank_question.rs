//! The question whether to download the recommended sound bank, laid out into an [`sm_ui::Layer`].
//!
//! **Pure layout, like [`crate::menu`].** The caller hands in the words and a function that measures
//! them, so the tests need no font and no display. [`BankQuestion::layer`] draws the rectangles that
//! [`BankQuestion::hit`] tests.
//!
//! A card in the middle of the idle screen: a heading, what the bank is, its license, and two
//! buttons. See `An app asks before it downloads the recommended bank` in
//! `docs/decisions/distribution.md`.

use sdl3::render::FRect;
use sm_ui::{Align, Kind, Layer, Scale, Size, Style, Theme as UiTheme, inside};

use crate::input::Direction;

/// An answer to the question.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BankAnswer {
    /// Download the bank.
    #[default]
    Download,
    /// Keep the bank that came with the app.
    NotNow,
}

impl BankAnswer {
    /// The answer an arrow key moves to. The buttons stand side by side, *Download* first.
    #[must_use]
    pub fn moved(self, direction: Direction) -> Self {
        match direction {
            Direction::Left | Direction::Up => Self::Download,
            Direction::Right | Direction::Down => Self::NotNow,
        }
    }
}

/// What the question says, already in the machine's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankQuestionWords {
    /// The heading.
    pub heading: String,
    /// The question, with the bank's name and size.
    pub question: String,
    /// The bank's license.
    pub license: String,
    /// The button that downloads.
    pub download: String,
    /// The button that does not.
    pub not_now: String,
}

impl BankQuestionWords {
    /// The words for one bank, from this crate's catalog.
    #[must_use]
    pub fn new(words: &sm_locale::Catalog, bank: &str, megabytes: u64, license: &str) -> Self {
        Self {
            heading: words.msg(crate::words::BANK_QUESTION_HEADING).into_owned(),
            question: words
                .msg_with(
                    crate::words::BANK_QUESTION,
                    &[
                        ("bank", bank.into()),
                        ("size", i64::try_from(megabytes).unwrap_or(i64::MAX).into()),
                    ],
                )
                .into_owned(),
            license: words
                .msg_with(
                    crate::words::BANK_QUESTION_LICENSE,
                    &[("license", license.into())],
                )
                .into_owned(),
            download: words.msg(crate::words::BANK_QUESTION_DOWNLOAD).into_owned(),
            not_now: words.msg(crate::words::BANK_QUESTION_NOT_NOW).into_owned(),
        }
    }
}

/// The card's width in points, on a screen that has the room.
const CARD_WIDTH: f32 = 560.0;

/// How much larger the card is on a television, whose face is that much larger than the others.
const TV_GROWTH: f32 = 1.25;

/// One line of the card.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    text: String,
    rect: FRect,
    size: Size,
    dim: bool,
}

/// The question as it stands this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct BankQuestion {
    card: FRect,
    lines: Vec<Line>,
    buttons: [(BankAnswer, String, FRect); 2],
    selected: BankAnswer,
    pointer: Option<(f32, f32)>,
    scale: Scale,
}

impl BankQuestion {
    /// Lays the card out as [`BankQuestion::new`] does, measured with the face it is drawn in.
    pub fn with_text(
        size: (f32, f32),
        scale: Scale,
        words: &BankQuestionWords,
        selected: BankAnswer,
        pointer: Option<(f32, f32)>,
        text: &sm_text::Text,
    ) -> Self {
        Self::new(
            size,
            scale,
            words,
            selected,
            pointer,
            |size, words| match size {
                Size::Large => text.width(words),
                Size::Small => text.small().width(words),
                Size::Tiny => text.tiny().width(words),
            },
        )
    }

    /// Lays the card out in the middle of a screen of this size.
    ///
    /// `measure` is how wide a text is at a size, in pixels: the face [`BankQuestion::scale`] draws
    /// with. `selected` is the button the arrow keys are on.
    pub fn new(
        (width, height): (f32, f32),
        scale: Scale,
        words: &BankQuestionWords,
        selected: BankAnswer,
        pointer: Option<(f32, f32)>,
        measure: impl Fn(Size, &str) -> f32,
    ) -> Self {
        let pt = |points: f32| scale.pt(points) * if scale.is_tv() { TV_GROWTH } else { 1.0 };
        let pad = pt(20.0);
        let card_w = pt(CARD_WIDTH).min(width - 2.0 * scale.gap());
        let text_w = card_w - 2.0 * pad;

        let mut lines = Vec::new();
        let mut y = pad;
        for (text, size, row, dim) in [
            (&words.heading, Size::Large, 34.0, false),
            (&words.question, Size::Small, 26.0, false),
            (&words.license, Size::Tiny, 22.0, true),
        ] {
            for line in wrapped(text, text_w, |text| measure(size, text)) {
                let rect = FRect::new(pad, y, text_w, pt(row));
                y += rect.h;
                lines.push(Line {
                    text: line,
                    rect,
                    size,
                    dim,
                });
            }
            y += pt(6.0);
        }

        y += scale.gap();
        let gap = scale.pt(12.0);
        let button_w = (text_w - gap) / 2.0;
        let button_h = scale.target();
        let at = |column: f32| FRect::new(pad + column * (button_w + gap), y, button_w, button_h);
        let mut buttons = [
            (BankAnswer::Download, words.download.clone(), at(0.0)),
            (BankAnswer::NotNow, words.not_now.clone(), at(1.0)),
        ];
        let card_h = y + button_h + pad;

        let (left, top) = ((width - card_w) / 2.0, ((height - card_h) / 2.0).max(0.0));
        for rect in lines
            .iter_mut()
            .map(|line| &mut line.rect)
            .chain(buttons.iter_mut().map(|(_, _, rect)| rect))
        {
            rect.x += left;
            rect.y += top;
        }
        Self {
            card: FRect::new(left, top, card_w, card_h),
            lines,
            buttons,
            selected,
            pointer,
            scale,
        }
    }

    /// Builds the [`Layer`] that draws the card.
    #[must_use]
    pub fn layer(&self, theme: UiTheme) -> Layer<BankAnswer> {
        let mut layer = Layer::new(self.scale, theme);
        let radius = self.scale.pt(12.0);
        layer.push(
            self.card,
            Kind::Fill {
                color: theme.panel,
                radius,
            },
            None,
        );
        layer.push(
            self.card,
            Kind::Outline {
                color: theme.line,
                radius,
            },
            None,
        );
        for line in &self.lines {
            layer.push(
                line.rect,
                Kind::Label {
                    text: line.text.clone(),
                    size: line.size,
                    color: if line.dim { theme.dim } else { theme.ink },
                    align: Align::Left,
                },
                None,
            );
        }
        for (answer, label, rect) in &self.buttons {
            layer.button(
                *rect,
                (label, None),
                Style::Chip,
                *answer == self.selected,
                *answer,
            );
        }
        layer
    }

    /// What a press at this point answers. Outside the card is *Not now*, and on the card beside
    /// the buttons is no answer.
    #[must_use]
    pub fn hit(&self, x: f32, y: f32) -> Option<BankAnswer> {
        if !inside(self.card, x, y) {
            return Some(BankAnswer::NotNow);
        }
        self.buttons
            .iter()
            .find(|(_, _, rect)| inside(*rect, x, y))
            .map(|(answer, _, _)| *answer)
    }

    /// Where the pointer is, which is drawn as the hover.
    #[must_use]
    pub fn pointer(&self) -> Option<(f32, f32)> {
        self.pointer
    }

    /// The scale the card was laid out at.
    #[must_use]
    pub fn scale(&self) -> Scale {
        self.scale
    }
}

/// `text` in lines no wider than `width`, broken between words. A word wider than that stands alone.
fn wrapped(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if measure(&format!("{line} {word}")) <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Eight pixels a letter, whatever the size.
    fn measure(_: Size, text: &str) -> f32 {
        text.chars().count() as f32 * 8.0
    }

    fn words() -> BankQuestionWords {
        BankQuestionWords::new(
            crate::words::messages(sm_locale::Locale::default()),
            "A bank",
            238,
            "a license with quite a few words in it, so that the line has to break at least once",
        )
    }

    fn question(size: (f32, f32), scale: Scale) -> BankQuestion {
        BankQuestion::new(size, scale, &words(), BankAnswer::default(), None, measure)
    }

    /// A phone, a television and a small window each get the whole card on the screen.
    #[test]
    fn the_card_and_its_buttons_fit_every_screen() {
        for (size, scale) in [
            ((2424.0, 1080.0), Scale::touch(2.75)),
            ((1920.0, 1080.0), Scale::tv(1.5)),
            ((800.0, 600.0), Scale::mouse(1.0)),
        ] {
            let question = question(size, scale);
            let card = question.card;
            assert!(card.x >= 0.0 && card.y >= 0.0, "{size:?}: {card:?}");
            assert!(card.x + card.w <= size.0, "{size:?}: {card:?}");
            assert!(card.y + card.h <= size.1, "{size:?}: {card:?}");
            for (answer, _, rect) in &question.buttons {
                assert!(
                    inside(card, rect.x, rect.y)
                        && inside(card, rect.x + rect.w - 1.0, rect.y + rect.h - 1.0),
                    "{size:?}: {answer:?} is off the card"
                );
            }
        }
    }

    #[test]
    fn a_press_answers_with_its_button_and_outside_is_not_now() {
        let question = question((1280.0, 720.0), Scale::touch(1.0));
        for (answer, _, rect) in question.buttons.clone() {
            assert_eq!(
                question.hit(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0),
                Some(answer)
            );
        }
        assert_eq!(question.hit(1.0, 1.0), Some(BankAnswer::NotNow));
        let line = question.lines[0].rect;
        assert_eq!(question.hit(line.x + 1.0, line.y + 1.0), None, "the words");
    }

    #[test]
    fn the_arrows_move_between_the_two_answers() {
        use BankAnswer::{Download, NotNow};
        assert_eq!(BankAnswer::default(), Download);
        for direction in [Direction::Right, Direction::Down] {
            assert_eq!(Download.moved(direction), NotNow);
            assert_eq!(NotNow.moved(direction), NotNow);
        }
        for direction in [Direction::Left, Direction::Up] {
            assert_eq!(NotNow.moved(direction), Download);
        }
    }

    #[test]
    fn every_word_is_kept_when_a_line_breaks() {
        let lines = wrapped("one two three four", 64.0, |text| {
            measure(Size::Small, text)
        });
        assert_eq!(lines, ["one two", "three", "four"]);
        assert_eq!(wrapped("", 64.0, |_| 0.0), Vec::<String>::new());
    }

    /// The size and the bank's name are in the question, in both languages.
    #[test]
    fn the_question_names_the_bank_and_its_size() {
        for locale in sm_locale::Locale::ALL {
            let words =
                BankQuestionWords::new(crate::words::messages(*locale), "A bank", 238, "a license");
            assert!(words.question.contains("A bank"), "{}", words.question);
            assert!(words.question.contains("238"), "{}", words.question);
            assert!(words.license.contains("a license"), "{}", words.license);
        }
    }
}
