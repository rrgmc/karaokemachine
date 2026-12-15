//! Renders KaraokeMachine's `sm-ui` panels and widget primitives at mouse, touch, and TV scales.
//!
//! Writes one PNG per scale into `target/widgets` (or the folder given on the command line), so a
//! reviewer can inspect the `WindowMenu` and shared `sm-ui` widgets in KaraokeMachine's dark
//! scrimmed + amber theme without opening a window.
//!
//! Run with:
//!   cargo run -p km-display --example widgets -- [out-dir]

use std::path::PathBuf;

use image::RgbaImage;
use km_display::{
    BarHit, DisplayAction, FilterOption, Fonts, Offscreen, QueueFocus, QueuePanel, QueuePanelState,
    RequestRow, SongRow, SongsFilterKind, SongsFocus, SongsPanel, SongsPanelState, Theme,
    TransportBar, TransportBarState, WindowMenu, words,
};
use km_queue::queue::QueueEntry;
use km_songcode::SongCode;
use sdl3::pixels::Color;
use sdl3::render::FRect;
use sm_locale::Locale;
use sm_ui::{Direction, Mode, Scale, TextInput, Tooltip};

struct Preset {
    name: &'static str,
    width: u32,
    height: u32,
    scale: Scale,
    dpad_focus: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::env::args()
        .nth(1)
        .map_or_else(|| PathBuf::from("target/widgets"), PathBuf::from);
    std::fs::create_dir_all(&out_dir)?;

    let ttf = sdl3::ttf::init()?;
    let theme = Theme::default();
    let catalog = words::messages(Locale::English);

    let presets = [
        Preset {
            name: "01-mouse",
            width: 1280,
            height: 720,
            scale: Scale::mouse(1.0),
            dpad_focus: false,
        },
        Preset {
            name: "02-touch",
            width: 1280,
            height: 720,
            scale: Scale::touch(1.0),
            dpad_focus: false,
        },
        Preset {
            name: "03-tv",
            width: 1920,
            height: 1080,
            scale: Scale::tv(1.25),
            dpad_focus: true,
        },
    ];

    for preset in &presets {
        let fonts = Fonts::discover(&ttf, None, None, None, true, &theme, preset.height)?;
        let image = render_preset(preset, &fonts, &theme, catalog)?;
        let path = out_dir.join(format!("{}.png", preset.name));
        image.save(&path)?;
        println!("wrote {}", path.display());

        let queue_image = render_queue_preset(preset, &fonts, &theme, catalog)?;
        let queue_path = out_dir.join(format!("{}-queue.png", preset.name));
        queue_image.save(&queue_path)?;
        println!("wrote {}", queue_path.display());
    }

    Ok(())
}

fn render_preset(
    preset: &Preset,
    fonts: &Fonts,
    theme: &Theme,
    catalog: &sm_locale::Catalog,
) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    let mut offscreen = Offscreen::new(preset.width, preset.height)?;
    let ui = theme.ui();
    let (w, h) = (preset.width as f32, preset.height as f32);
    let s = preset.scale;

    let mut draw_err: Option<sdl3::Error> = None;
    offscreen.paint(|canvas, cache| {
        let res = (|| -> Result<(), sdl3::Error> {
            // Stage background so scrimmed panels and borders read clearly.
            canvas.set_draw_color(Color::RGB(ui.stage.0, ui.stage.1, ui.stage.2));
            canvas.clear();

            // 1. WindowMenu at top center (open, hovering the second item on pointer presets).
            let probe = WindowMenu::with_scale(w, h, true, true, None, s);
            let menu_pointer = (!preset.dpad_focus).then(|| probe.items()[1].1.center());
            let menu = WindowMenu::with_scale(w, h, true, true, menu_pointer, s);
            let mut menu_layer = menu.layer(catalog, ui);
            if preset.dpad_focus {
                menu_layer.move_focus(Direction::Down);
                menu_layer.move_focus(Direction::Down);
            }

            // 2. Real TransportBar along the bottom at this preset's scale.
            let bar_state = TransportBarState {
                has_song: true,
                playing: true,
                position_ms: 92_000,
                duration_ms: 240_000,
                seeking: false,
                adjustable: true,
                transpose: 2,
                tempo_ratio: 1.0,
                melody: Some(true),
                queue_open: false,
                songs_open: true,
                show_songs: true,
                show_settings: true,
                settings_open: false,
                key_hints: s.mode == Mode::Mouse,
                locale: Locale::English,
                focus: preset.dpad_focus.then_some(1),
            };
            let bar_probe = TransportBar::with_scale(w, h, bar_state, None, None, s);
            let bar_pointer = (!preset.dpad_focus).then(|| {
                let r = bar_probe
                    .play_pause_rect()
                    .expect("play/pause while playing");
                (r.x + r.w / 2.0, r.y + r.h / 2.0)
            });
            let bar_tip =
                (!preset.dpad_focus).then_some(BarHit::Command(DisplayAction::TogglePause));
            let bar = TransportBar::with_scale(w, h, bar_state, bar_pointer, bar_tip, s);
            let bar_layer = bar.layer(catalog, ui);

            // 3. Real SongsPanel in its playing top band (stopping above `Theme::lyric_row_top`)
            //    with an open Language popup picker.
            let mut input = TextInput::new();
            input.insert("bohemian");
            input.activate();
            let songs_state = SongsPanelState {
                playing: true,
                input,
                rows: vec![
                    SongRow {
                        code: SongCode::new(1042),
                        title: "Bohemian Rhapsody".to_owned(),
                        artist: Some("Queen".to_owned()),
                        duration_ms: 355_000,
                        queued: true,
                    },
                    SongRow {
                        code: SongCode::new(1108),
                        title: "Don't Stop Me Now".to_owned(),
                        artist: Some("Queen".to_owned()),
                        duration_ms: 209_000,
                        queued: false,
                    },
                    SongRow {
                        code: SongCode::new(2015),
                        title: "Evidências".to_owned(),
                        artist: Some("Chitãozinho & Xororó".to_owned()),
                        duration_ms: 279_000,
                        queued: false,
                    },
                    SongRow {
                        code: SongCode::new(3410),
                        title: "Hotel California".to_owned(),
                        artist: Some("Eagles".to_owned()),
                        duration_ms: 390_000,
                        queued: false,
                    },
                    SongRow {
                        code: SongCode::new(4220),
                        title: "Garota de Ipanema".to_owned(),
                        artist: Some("Tom Jobim".to_owned()),
                        duration_ms: 192_000,
                        queued: false,
                    },
                ],
                loading: false,
                field_label: None,
                language_label: Some("English".to_owned()),
                initial_label: None,
                open_popup: Some(SongsFilterKind::Language),
                popup_options: vec![
                    FilterOption {
                        value: "en".to_owned(),
                        label: "English".to_owned(),
                        count: Some(1420),
                    },
                    FilterOption {
                        value: "pt".to_owned(),
                        label: "Português".to_owned(),
                        count: Some(860),
                    },
                    FilterOption {
                        value: "es".to_owned(),
                        label: "Español".to_owned(),
                        count: Some(210),
                    },
                ],
                popup_selected: Some("en".to_owned()),
                popup_scroll: 0.0,
                scroll: 0.0,
                dragging_thumb: false,
                letters: ["#", "A", "B", "C", "D", "E", "G"]
                    .into_iter()
                    .map(|ch| FilterOption {
                        value: ch.to_owned(),
                        label: if ch == "#" {
                            "0\u{2013}9".to_owned()
                        } else {
                            ch.to_owned()
                        },
                        count: None,
                    })
                    .collect(),
                active_initial: preset.dpad_focus.then_some('B'),
                rail_scroll: 0.0,
                focus: preset.dpad_focus.then_some(SongsFocus::Row(0)),
                flash: None,
            };
            let ui_text = fonts.ui_for(s);
            let songs_panel = SongsPanel::with_scale(w, h, songs_state, None, s);
            songs_panel.draw_cached(canvas, cache, ui_text, catalog, ui)?;

            // 4. Draw the real TransportBar and its hover Tooltip along the bottom.
            bar_layer.draw_cached(canvas, cache, ui_text, bar.pointer())?;
            if let Some(hit) = bar.tooltip_hit()
                && let Some(anchor) = bar.anchor_for(hit)
                && let Some((label, shortcut)) = bar.tooltip_for(hit, catalog)
            {
                let tooltip = Tooltip::new(
                    ui_text,
                    s,
                    ui,
                    anchor,
                    FRect::new(0.0, 0.0, w, h),
                    &label,
                    shortcut,
                );
                tooltip.draw_cached(canvas, cache, ui_text)?;
            }

            // Draw the WindowMenu on top of everything, just as `km-display::draw` does.
            menu_layer.draw_cached(canvas, cache, ui_text, menu.pointer())?;
            Ok(())
        })();
        if let Err(e) = res {
            draw_err = Some(e);
        }
    });
    if let Some(e) = draw_err {
        return Err(e.into());
    }
    Ok(offscreen.to_image()?)
}

fn render_queue_preset(
    preset: &Preset,
    fonts: &Fonts,
    theme: &Theme,
    catalog: &sm_locale::Catalog,
) -> Result<RgbaImage, Box<dyn std::error::Error>> {
    let mut offscreen = Offscreen::new(preset.width, preset.height)?;
    let ui = theme.ui();
    let (w, h) = (preset.width as f32, preset.height as f32);
    let s = preset.scale;

    let mut draw_err: Option<sdl3::Error> = None;
    offscreen.paint(|canvas, cache| {
        let res = (|| -> Result<(), sdl3::Error> {
            canvas.set_draw_color(Color::RGB(ui.stage.0, ui.stage.1, ui.stage.2));
            canvas.clear();

            let queue_state = QueuePanelState {
                playing: true,
                remaining_ms: 92_000,
                queue: vec![
                    QueueEntry {
                        id: 1,
                        number: SongCode::new(1042),
                        title: "Bohemian Rhapsody".to_owned(),
                        artist: Some("Queen".to_owned()),
                        singer: Some("Ana".to_owned()),
                        duration_ms: 355_000,
                        seat: Some(1),
                    },
                    QueueEntry {
                        id: 2,
                        number: SongCode::new(2015),
                        title: "Evidências".to_owned(),
                        artist: Some("Chitãozinho & Xororó".to_owned()),
                        singer: Some("Bruno".to_owned()),
                        duration_ms: 279_000,
                        seat: Some(2),
                    },
                    QueueEntry {
                        id: 3,
                        number: SongCode::new(3410),
                        title: "Hotel California".to_owned(),
                        artist: Some("Eagles".to_owned()),
                        singer: None,
                        duration_ms: 390_000,
                        seat: None,
                    },
                ],
                accepting_requests: true,
                requests: vec![RequestRow {
                    id: 99,
                    title: "Garota de Ipanema".to_owned(),
                    artist: Some("Tom Jobim".to_owned()),
                    singer: Some("Clara".to_owned()),
                }],
                scroll: 0.0,
                dragging_thumb: false,
                focus: preset
                    .dpad_focus
                    .then_some(QueueFocus::QueueRow { row: 0, col: 0 }),
            };
            let ui_text = fonts.ui_for(s);
            let panel = QueuePanel::with_scale(w, h, queue_state, None, s);
            panel.draw_cached(canvas, cache, ui_text, catalog, ui)?;

            let bar_state = TransportBarState {
                has_song: true,
                playing: true,
                position_ms: 92_000,
                duration_ms: 240_000,
                seeking: false,
                adjustable: true,
                transpose: 0,
                tempo_ratio: 1.0,
                melody: Some(true),
                queue_open: true,
                songs_open: false,
                show_songs: true,
                show_settings: true,
                settings_open: false,
                key_hints: s.mode == Mode::Mouse,
                locale: Locale::English,
                focus: None,
            };
            let bar = TransportBar::with_scale(w, h, bar_state, None, None, s);
            bar.layer(catalog, ui)
                .draw_cached(canvas, cache, ui_text, None)?;
            Ok(())
        })();
        if let Err(e) = res {
            draw_err = Some(e);
        }
    });
    if let Some(e) = draw_err {
        return Err(e.into());
    }
    Ok(offscreen.to_image()?)
}
