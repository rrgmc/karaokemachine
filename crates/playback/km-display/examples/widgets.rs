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
    BarHit, DisplayAction, Fonts, Offscreen, Theme, TransportBar, TransportBarState, WindowMenu,
    words,
};
use sdl3::pixels::Color;
use sdl3::render::FRect;
use sm_locale::Locale;
use sm_ui::{
    Align, Direction, Glyph, Kind, Layer, Mode, PopupItem, PopupPicker, Scale, ScrollView, Size,
    Style, TextInput, Tooltip,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DemoHit {
    Search,
    ClearSearch,
    FilterLang,
    FilterPkg,
    Row(usize),
}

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
                playing: true,
                position_ms: 92_000,
                duration_ms: 240_000,
                seeking: false,
                adjustable: true,
                transpose: 2,
                tempo_ratio: 1.0,
                melody: Some(true),
                queue_open: false,
                key_hints: s.mode == Mode::Mouse,
                locale: Locale::English,
            };
            let bar_probe = TransportBar::with_scale(w, h, bar_state, None, None, s);
            let bar_pointer = (!preset.dpad_focus).then(|| {
                let r = bar_probe.play_pause_rect();
                (r.x + r.w / 2.0, r.y + r.h / 2.0)
            });
            let bar_tip =
                (!preset.dpad_focus).then_some(BarHit::Command(DisplayAction::TogglePause));
            let bar = TransportBar::with_scale(w, h, bar_state, bar_pointer, bar_tip, s);
            let mut bar_layer = bar.layer(catalog, ui);
            if preset.dpad_focus {
                bar_layer.move_focus(Direction::Right);
                bar_layer.move_focus(Direction::Right);
            }

            // 3. Main panel card showcasing sm-ui widgets (search field, filters, scrollable list,
            //    and popup picker) above the TransportBar.
            let margin = s.pt(28.0);
            let card_top = menu.items().last().map_or(s.pt(90.0), |(_, r)| r.y + r.h) + s.pt(20.0);
            let card_bottom = bar.bounds().y - s.pt(16.0);
            let card_h = (card_bottom - card_top).max(s.pt(220.0));
            let card = FRect::new(margin, card_top, w - 2.0 * margin, card_h);
            let pad = s.pt(16.0);
            let gap = s.gap();
            let target = s.target();

            let mut panel: Layer<DemoHit> = Layer::new(s, ui);
            panel.fill(card, ui.panel, s.pt(12.0));
            panel.push(
                card,
                Kind::Outline {
                    color: ui.line,
                    radius: s.pt(12.0),
                },
                None,
            );

            // Header row: title + scale badge.
            let mode_name = match s.mode {
                Mode::Mouse => "Mouse scale",
                Mode::Touch => "Touch scale",
                Mode::Tv => "TV scale (D-pad focus)",
            };
            let header_y = card.y + pad;
            panel.label(
                FRect::new(card.x + pad, header_y, card.w - 2.0 * pad, target * 0.8),
                &format!("KaraokeMachine UI — {mode_name}"),
                Size::Large,
                ui.ink,
                Align::Left,
            );

            // Search row: TextField + two filter chips.
            let search_y = header_y + target * 0.8 + gap;
            let chip_w = s.pt(if s.is_tv() { 160.0 } else { 120.0 });
            let search_w = (card.w - 2.0 * pad - 2.0 * chip_w - 2.0 * gap).max(s.pt(160.0));
            let mut input = TextInput::new();
            input.insert("bohemian");
            input.activate();
            panel.text_field(
                FRect::new(card.x + pad, search_y, search_w, target),
                &input,
                "Search songs or artists...",
                Some(Glyph::Magnifier),
                Size::Small,
                DemoHit::Search,
                Some(DemoHit::ClearSearch),
            );
            let lang_rect = FRect::new(card.x + pad + search_w + gap, search_y, chip_w, target);
            panel.button(
                lang_rect,
                ("English", None),
                Style::Chip,
                true,
                DemoHit::FilterLang,
            );
            let pkg_rect = FRect::new(lang_rect.x + chip_w + gap, search_y, chip_w, target);
            panel.button(
                pkg_rect,
                ("All packs", None),
                Style::Chip,
                false,
                DemoHit::FilterPkg,
            );

            if preset.dpad_focus {
                panel.move_focus(Direction::Down);
            }
            panel.draw_cached(canvas, cache, &fonts.ui, None)?;

            // 4. ScrollView inside the panel card.
            let list_top = search_y + target + gap * 1.5;
            let list_h = (card.y + card.h - pad - list_top).max(target * 2.0);
            let list_rect = FRect::new(card.x + pad, list_top, card.w - 2.0 * pad, list_h);
            let row_h = target;
            let songs = [
                ("01042", "Bohemian Rhapsody — Queen", "5:55"),
                ("01108", "Don't Stop Me Now — Queen", "3:29"),
                ("02015", "Evidências — Chitãozinho & Xororó", "4:39"),
                ("03410", "Hotel California — Eagles", "6:30"),
                ("04220", "Garota de Ipanema — Tom Jobim", "3:12"),
                ("05001", "Sweet Caroline — Neil Diamond", "3:21"),
                ("06112", "Mr. Brightside — The Killers", "3:42"),
                ("07300", "Livin' on a Prayer — Bon Jovi", "4:09"),
            ];
            let total_h = songs.len() as f32 * (row_h + gap);
            let scroll = row_h * 0.5;

            let mut content: Layer<DemoHit> = Layer::new(s, ui);
            let content_w = list_rect.w - s.pt(18.0);
            for (i, (code, title, len)) in songs.iter().enumerate() {
                let ry = list_rect.y - scroll + i as f32 * (row_h + gap);
                let row = FRect::new(list_rect.x, ry, content_w, row_h);
                content.button(row, ("", None), Style::Plain, i == 1, DemoHit::Row(i));
                let code_w = s.pt(if s.is_tv() { 110.0 } else { 78.0 });
                let len_w = s.pt(if s.is_tv() { 90.0 } else { 64.0 });
                content.label(
                    FRect::new(row.x + s.pt(10.0), row.y, code_w, row.h),
                    code,
                    Size::Small,
                    ui.accent,
                    Align::Left,
                );
                content.label(
                    FRect::new(
                        row.x + s.pt(10.0) + code_w,
                        row.y,
                        (row.w - code_w - len_w - s.pt(20.0)).max(40.0),
                        row.h,
                    ),
                    title,
                    Size::Small,
                    ui.ink,
                    Align::Left,
                );
                content.label(
                    FRect::new(row.x + row.w - len_w - s.pt(10.0), row.y, len_w, row.h),
                    len,
                    Size::Tiny,
                    ui.dim,
                    Align::Right,
                );
            }
            let scroll_view = ScrollView::new(list_rect, content, total_h, scroll, None);
            scroll_view.draw_cached(canvas, cache, &fonts.ui, None, false)?;

            // 4. PopupPicker anchored to the language filter chip (right side of search row).
            let items = [
                PopupItem::option("All languages", 0usize),
                PopupItem::option("English", 1usize).checked(true),
                PopupItem::option("Português", 2usize),
                PopupItem::option("Español", 3usize),
                PopupItem::option("日本語", 4usize),
            ];
            let popup: PopupPicker<usize> = PopupPicker::new(
                &fonts.ui,
                s,
                ui,
                lang_rect,
                FRect::new(0.0, 0.0, w, h),
                &items,
                usize::MAX,
                0.0,
            );
            popup.draw_cached(canvas, cache, &fonts.ui, None)?;

            // 5. Draw the real TransportBar and its hover Tooltip along the bottom.
            bar_layer.draw_cached(canvas, cache, &fonts.ui, bar.pointer())?;
            if let Some(hit) = bar.tooltip_hit()
                && let Some(anchor) = bar.anchor_for(hit)
                && let Some((label, shortcut)) = bar.tooltip_for(hit, catalog)
            {
                let tooltip = Tooltip::new(
                    &fonts.ui,
                    s,
                    ui,
                    anchor,
                    FRect::new(0.0, 0.0, w, h),
                    &label,
                    shortcut,
                );
                tooltip.draw_cached(canvas, cache, &fonts.ui)?;
            }

            // Draw the WindowMenu on top of everything, just as `km-display::draw` does.
            menu_layer.draw_cached(canvas, cache, &fonts.ui, menu.pointer())?;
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
