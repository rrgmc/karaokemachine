//! The native remote's colors, in one table.
//!
//! **A color is named by what it is for.** `action` means *this can be pressed* and is blue. `now`
//! means *this is happening now* and is amber. The light set is the web remote's stylesheet, and the
//! dark set is built from the television's theme. The tests hold each value to the place it comes
//! from, and hold every pair in `PAIRS` to its contrast.

/// A color as `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u32);

/// One named color, with its value on a light and on a dark screen.
#[derive(Debug)]
pub struct Color {
    /// The name in both apps, in `camelCase`.
    pub name: &'static str,
    /// What it is for. It becomes the comment in the Kotlin file.
    pub purpose: &'static str,
    /// The value in the light set.
    pub light: Rgb,
    /// Where `light` comes from: a variable or a rule in `app.css`. Empty for a value of its own.
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests compare it"))]
    pub css: &'static str,
    /// The value in the dark set.
    pub dark: Rgb,
    /// Where `dark` comes from: a field of `km-display`'s `Theme`. Empty for a value of its own.
    #[cfg_attr(not(test), expect(dead_code, reason = "the tests compare it"))]
    pub television: &'static str,
}

const fn color(
    name: &'static str,
    (light, css): (u32, &'static str),
    (dark, television): (u32, &'static str),
    purpose: &'static str,
) -> Color {
    Color {
        name,
        purpose,
        light: Rgb(light),
        css,
        dark: Rgb(dark),
        television,
    }
}

/// Every color.
#[rustfmt::skip]
pub const COLORS: &[Color] = &[
    // The grounds. The dark ones rise from the television's ground, and each step is lighter.
    color("screen", (0xFFFFFF, "--bg"), (0x0A0C14, "background"), "The ground of a screen."),
    color("surface", (0xF1F4F9, "--surface"), (0x171C2A, ""), "A plain button, a field, a badge or a tile on the ground."),
    color("surfacePressed", (0xDDE4EE, "--surface-press"), (0x232A3B, ""), "`surface` while it is pressed."),
    color("raised", (0xFFFFFF, "--surface-raised"), (0x1B2131, ""), "What stands above the screen: a sheet, a menu, a banner."),
    color("divider", (0xE1E6EE, "--line"), (0x2C344A, ""), "A line between rows, and the empty part of a bar or slider. It never carries meaning alone."),

    color("text", (0x12151C, "--text"), (0xECEFF4, "text"), "Words."),
    color("textDim", (0x5B6577, "--text-dim"), (0x8A92A4, "text_dim"), "Words of less weight, and the mark on a plain button."),

    // Blue: this can be pressed.
    color("action", (0x0B6EA8, "--accent"), (0x5FD3FF, "accent"), "This can be pressed: the fill of the main button, the selected tab, a slider."),
    color("actionPressed", (0x084F7A, "--accent-press"), (0x9CE4FF, ""), "`action` as a fill, while it is pressed."),
    color("onAction", (0xFFFFFF, "--accent-ink"), (0x04202E, ""), "Words and marks on `action`."),
    color("actionSoft", (0xE1F0F9, "--accent-soft"), (0x10313F, ""), "The tint behind every other button."),
    color("actionSoftPressed", (0xC3E0F2, "--accent-soft-press"), (0x1A4658, ""), "`actionSoft` while it is pressed."),
    color("actionText", (0x08588A, "--accent-text"), (0x5FD3FF, "accent"), "Words that can be pressed, and what stands on `actionSoft`."),

    // Amber: this is happening now. `now` is a shade darker than `--amber`, which misses 4.5:1 on
    // the pressed tint. `nowMark` is darker than `--amber-fill`, which is 2.1:1 on white: the web
    // page keeps that bright shade for its star and its bar, and here a mark has to reach 3:1.
    color("now", (0x835A00, ""), (0xFFC107, "lyric_sung"), "This is happening now, in words: who sings, a switch that is on, a warning."),
    color("nowMark", (0xB47500, ""), (0xFFC107, "lyric_sung"), "The same as a shape: the star, a folder, the part of the song that has played."),
    color("nowSoft", (0xFFF4D8, "--amber-soft"), (0x33280A, ""), "The tint behind a switch that is on, and the band above the favorites."),
    color("nowSoftPressed", (0xFBE3A6, "--amber-soft-press"), (0x4A3A0E, ""), "`nowSoft` while it is pressed."),
    color("nowFill", (0xF0A500, "--amber-fill"), (0xFFC107, "lyric_sung"), "A bright amber fill, always with `onNowFill` on it. As a mark on its own, use `nowMark`."),
    color("onNowFill", (0x241800, ""), (0x241800, ""), "Words and marks on `nowFill`."),

    color("alert", (0xB3261E, "--alert"), (0xFF6E6E, "alert"), "A fault, or an action that removes something."),
    color("onAlert", (0xFFFFFF, ""), (0x2B0707, ""), "Words and marks on `alert` as a fill."),
    color("alertSoft", (0xFDECEB, "--alert-soft"), (0x3D191C, ""), "The tint behind a button that removes something, and behind the offline banner."),
    color("alertSoftPressed", (0xF8D2CF, "--alert-soft-press"), (0x532326, ""), "`alertSoft` while it is pressed."),

    color("good", (0x1D7A52, "--good"), (0x57E79A, "accent_alt"), "It worked, or the machine answers."),
    color("goodSoft", (0xE2F4EA, "--good-soft"), (0x12351F, ""), "The tint behind a badge that says so."),

    // A singer keeps one color everywhere, chosen by `singer_colour` in km-remote-pages. None is
    // near the blue or the amber above. The dark ones are the light ones' hues, made lighter.
    color("singer0", (0x2B4FB8, ".singer-c0"), (0x9AA8FF, ""), "A singer's name, the first of eight."),
    color("singer1", (0xA3337A, ".singer-c1"), (0xF78FD0, ""), "A singer's name, the second."),
    color("singer2", (0x1D7A52, ".singer-c2"), (0x57E79A, "accent_alt"), "A singer's name, the third."),
    color("singer3", (0xB0451B, ".singer-c3"), (0xFF9A6B, ""), "A singer's name, the fourth."),
    color("singer4", (0x6B3FB0, ".singer-c4"), (0xC79BFF, ""), "A singer's name, the fifth."),
    color("singer5", (0x00788A, ".singer-c5"), (0x3FCFC4, ""), "A singer's name, the sixth."),
    color("singer6", (0x7A6A00, ".singer-c6"), (0xCFD56A, ""), "A singer's name, the seventh."),
    color("singer7", (0xB02A4A, ".singer-c7"), (0xFF8DA3, ""), "A singer's name, the eighth."),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The least contrast of words with what is behind them.
    const TEXT: f64 = 4.5;
    /// The least contrast of a mark or a control with what is beside it.
    const MARK: f64 = 3.0;

    const GROUNDS: &[&str] = &["screen", "surface", "raised"];

    /// Which color stands on which, and how much contrast that needs. **A new use of a color is a new
    /// name here**, and that is what the contrast test reads.
    const PAIRS: &[(&str, f64, &[&str])] = &[
        (
            "text",
            TEXT,
            &[
                "screen",
                "surface",
                "surfacePressed",
                "raised",
                "nowSoft",
                "alertSoft",
            ],
        ),
        (
            "textDim",
            TEXT,
            &["screen", "surface", "surfacePressed", "raised", "nowSoft"],
        ),
        (
            "action",
            MARK,
            &[
                "screen",
                "surface",
                "raised",
                "divider",
                "actionSoft",
                "nowSoft",
            ],
        ),
        ("onAction", TEXT, &["action", "actionPressed"]),
        (
            "actionText",
            TEXT,
            &[
                "screen",
                "surface",
                "raised",
                "actionSoft",
                "actionSoftPressed",
            ],
        ),
        (
            "now",
            TEXT,
            &["screen", "surface", "raised", "nowSoft", "nowSoftPressed"],
        ),
        (
            "nowMark",
            MARK,
            &[
                "screen",
                "surface",
                "raised",
                "divider",
                "nowSoft",
                "nowSoftPressed",
            ],
        ),
        ("onNowFill", TEXT, &["nowFill"]),
        (
            "alert",
            TEXT,
            &[
                "screen",
                "surface",
                "raised",
                "alertSoft",
                "alertSoftPressed",
            ],
        ),
        ("onAlert", TEXT, &["alert"]),
        ("good", TEXT, &["screen", "surface", "raised", "goodSoft"]),
        ("singer0", TEXT, GROUNDS),
        ("singer1", TEXT, GROUNDS),
        ("singer2", TEXT, GROUNDS),
        ("singer3", TEXT, GROUNDS),
        ("singer4", TEXT, GROUNDS),
        ("singer5", TEXT, GROUNDS),
        ("singer6", TEXT, GROUNDS),
        ("singer7", TEXT, GROUNDS),
    ];

    fn named(name: &str) -> &'static Color {
        COLORS
            .iter()
            .find(|color| color.name == name)
            .unwrap_or_else(|| panic!("no color is called {name}"))
    }

    /// WCAG's relative luminance, from 0 for black to 1 for white.
    fn luminance(Rgb(value): Rgb) -> f64 {
        let [_, red, green, blue] = value.to_be_bytes().map(|part| {
            let part = f64::from(part) / 255.0;
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * red + 0.7152 * green + 0.0722 * blue
    }

    fn contrast(one: Rgb, other: Rgb) -> f64 {
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn contrast_is_the_published_measure() {
        assert!((contrast(Rgb(0x000000), Rgb(0xFFFFFF)) - 21.0).abs() < 0.001);
        assert!((contrast(Rgb(0x777777), Rgb(0xFFFFFF)) - 4.478).abs() < 0.001);
    }

    #[test]
    fn every_pair_can_be_read_in_both_sets() {
        let mut faults = Vec::new();
        for (front, least, grounds) in PAIRS {
            for ground in *grounds {
                let (front, ground) = (named(front), named(ground));
                for (set, contrast) in [
                    ("light", contrast(front.light, ground.light)),
                    ("dark", contrast(front.dark, ground.dark)),
                ] {
                    if contrast < *least {
                        faults.push(format!(
                            "{set}: {} on {} is {contrast:.2}:1, and needs {least}:1",
                            front.name, ground.name
                        ));
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }

    /// A color that no pair names is one whose contrast nobody checked. `divider` is in the pairs
    /// only as a ground, because it never carries meaning alone.
    #[test]
    fn every_color_is_in_a_pair_and_has_a_name_of_its_own() {
        for (index, color) in COLORS.iter().enumerate() {
            let used = PAIRS
                .iter()
                .any(|(front, _, grounds)| *front == color.name || grounds.contains(&color.name));
            assert!(used, "{} is in no pair", color.name);
            assert!(
                COLORS[..index].iter().all(|other| other.name != color.name),
                "{} is there twice",
                color.name
            );
        }
    }

    /// The six digits after the first `start` in `text`.
    fn hex_after(text: &str, start: &str) -> Option<Rgb> {
        let (_, after) = text.split_once(start)?;
        u32::from_str_radix(after.get(..6)?, 16).ok().map(Rgb)
    }

    #[test]
    fn the_light_set_is_the_stylesheets() {
        let css = crate::source(crate::STYLES).unwrap();
        for color in COLORS.iter().filter(|color| !color.css.is_empty()) {
            let start = if color.css.starts_with('.') {
                format!("\n{} {{ color: #", color.css)
            } else {
                // The first one is `:root`'s. The favorites bar sets some of them again.
                format!("\n  {}: #", color.css)
            };
            assert_eq!(
                hex_after(&css, &start),
                Some(color.light),
                "{} is not `{}` in app.css",
                color.name,
                color.css
            );
        }
    }

    #[test]
    fn the_dark_set_is_built_from_the_televisions() {
        let theme = crate::source(crate::TELEVISION).unwrap();
        for color in COLORS.iter().filter(|color| !color.television.is_empty()) {
            let start = format!("\n            {}: Color::RGB(", color.television);
            let value = theme.split_once(&start).and_then(|(_, after)| {
                let digits: String = after.split(')').next()?.split(", 0x").collect();
                u32::from_str_radix(digits.strip_prefix("0x")?, 16).ok()
            });
            assert_eq!(
                value.map(Rgb),
                Some(color.dark),
                "{} is not `{}` in km-display's theme",
                color.name,
                color.television
            );
        }
    }
}
