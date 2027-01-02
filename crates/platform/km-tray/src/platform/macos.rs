//! macOS: the application menu in the menu bar, and the tray's picture decoded from the mark.

use anyhow::Result;

use crate::{AppMenu, BarItem, Command, app_menu_items, edit_menu_items, id_of, menu_bar_label};

/// The menu bar, held by [`AppMenu`] for the life of the run.
pub(crate) type MenuHeld = tray_icon::menu::Menu;

/// Puts an application menu in the macOS menu bar.
///
/// **Unlike [`build`], this is called on the way *into* the loop rather than from inside it**, and
/// the difference is worth stating because the two look like they should match. The icon's timing is
/// `tray-icon`'s own requirement about status items and full-screen applications; a menu bar has no
/// such rule — `init_for_nsapp` needs only that an `NSApplication` exists, which `tao` has arranged
/// by the time `EventLoopBuilder::build` returns. Installing it before `run` is also what puts the
/// menu in the bar for the first frame the window is on screen, rather than a beat later.
///
/// `on` is called on the platform's own event thread, exactly as [`build`]'s is, and callers forward
/// rather than act there for the same reason.
///
/// **A failure here is not fatal and callers must not treat it as one**, on the same terms as
/// [`build`]: a program that refuses to serve over a menu it could not build is a bug. What is lost
/// is ⌘Q and the editing shortcuts; the window's close button, the icon in the bar and Ctrl-C are
/// all still there.
///
/// [`build`]: crate::build
pub fn install_app_menu(
    app_name: &str,
    on: impl Fn(Command) + Send + Sync + 'static,
) -> Result<AppMenu> {
    use std::sync::Arc;

    use tray_icon::menu::{Menu, Submenu};

    crate::bar::route_menu_events(Arc::new(on));

    let bar = Menu::new();

    // **The first submenu is the application menu, whatever it is called.** AppKit takes the name it
    // draws in bold from the bundle and ignores this title — but a `Submenu` has to be given one,
    // and the product's own name is the least surprising thing to find in a debugger.
    let app = Submenu::new(app_name, true);
    bar.append(&app)?;
    for item in app_menu_items() {
        append_bar_item(&app, item, app_name)?;
    }

    let edit = Submenu::new("Edit", true);
    bar.append(&edit)?;
    for item in edit_menu_items() {
        append_bar_item(&edit, item, app_name)?;
    }

    bar.init_for_nsapp();

    Ok(AppMenu { _menu: bar })
}

/// Puts one line into one submenu.
fn append_bar_item(into: &tray_icon::menu::Submenu, item: BarItem, app_name: &str) -> Result<()> {
    use tray_icon::menu::{MenuItem, PredefinedMenuItem};

    match item {
        BarItem::Separator => into.append(&PredefinedMenuItem::separator())?,
        // `None` throughout: each of these takes an optional title override, and the platform's own
        // wording — translated, and with the product's name already in it where AppKit puts one — is
        // better than anything that could be spelled here.
        BarItem::About => into.append(&PredefinedMenuItem::about(None, None))?,
        BarItem::Hide => into.append(&PredefinedMenuItem::hide(None))?,
        BarItem::HideOthers => into.append(&PredefinedMenuItem::hide_others(None))?,
        BarItem::ShowAll => into.append(&PredefinedMenuItem::show_all(None))?,
        BarItem::Undo => into.append(&PredefinedMenuItem::undo(None))?,
        BarItem::Redo => into.append(&PredefinedMenuItem::redo(None))?,
        BarItem::Cut => into.append(&PredefinedMenuItem::cut(None))?,
        BarItem::Copy => into.append(&PredefinedMenuItem::copy(None))?,
        BarItem::Paste => into.append(&PredefinedMenuItem::paste(None))?,
        BarItem::SelectAll => into.append(&PredefinedMenuItem::select_all(None))?,
        BarItem::Command(command) => into.append(&MenuItem::with_id(
            id_of(command),
            menu_bar_label(command, app_name),
            true,
            accelerator_for(command),
        ))?,
    }
    Ok(())
}

/// The shortcut a command answers to in the application menu.
///
/// **`Modifiers::SUPER` is Command on macOS**, which the name does not say: `muda` maps `SUPER` to
/// `NSEventModifierFlagCommand` and normalizes `META` into it. `CMD_OR_CTRL` is that same constant
/// under a name that says what it is for.
fn accelerator_for(command: Command) -> Option<tray_icon::menu::accelerator::Accelerator> {
    use tray_icon::menu::accelerator::{Accelerator, CMD_OR_CTRL, Code};

    match command {
        Command::Quit => Some(Accelerator::new(Some(CMD_OR_CTRL), Code::KeyQ)),
        // None of these is in this menu. `Show` has no conventional shortcut, and ⌘O is the
        // open-a-document one rather than an open-a-browser one.
        Command::Show
        | Command::OpenInBrowser
        | Command::OpenTheRemote
        | Command::OpenTheWatchPage
        | Command::OpenTheSetupPage => None,
    }
}

/// The picture, decoded from the mark compiled into the shell.
///
/// macOS has nothing to read it back out of — `km-remote-web` ships there as a bare executable with
/// no bundle — so this is the one platform that pays for a decoder.
///
/// **A failure is a warning here and a debug line on Windows**, and what each platform does with
/// `None` is why. There a tray icon with no picture draws the platform's own, so the icon is in the
/// bar and holds its menu either way. Here a status item with no image and no title is a blank of
/// almost no width, which is what an icon that was never created also looks like.
pub(crate) fn icon(png: &[u8], _ordinal: u16) -> Option<tray_icon::Icon> {
    match decode(png) {
        Ok((rgba, width, height)) => match tray_icon::Icon::from_rgba(rgba, width, height) {
            Ok(icon) => Some(icon),
            Err(error) => {
                tracing::warn!(%error, "the mark would not become an icon, so the icon in the bar is blank");
                None
            }
        },
        Err(error) => {
            tracing::warn!(%error, "could not decode the mark, so the icon in the bar is blank");
            None
        }
    }
}

/// The mark as RGBA, as tall as the menu bar and as wide as its own shape asks.
///
/// Resized rather than taken at its stored size, because the marks are generated at power-of-two
/// sizes and the menu bar is 22 points — so on a Retina display the image wanted is 44 pixels, which
/// is not one of them. Downscaling 256 beats upscaling 32.
///
/// **The height is what is fixed, and the width follows from it.** A menu bar gives every item the
/// same height and as much width as it asks for, so height is the one dimension a mark has to match;
/// forcing both would scale the two axes by different amounts, which draws the mark stretched in one
/// of them. That costs nothing while every mark is square — the four tiles are — and it is exactly
/// what a mark that is not square needs, such as a pair of letters with the tile taken off.
///
/// Returned as `(rgba, width, height)`, because [`tray_icon::Icon::from_rgba`] needs both and a
/// caller that could pass one number twice is the caller this exists to stop.
pub(crate) fn decode(png: &[u8]) -> Result<(Vec<u8>, u32, u32)> {
    /// The macOS menu bar at 2×: 22 points.
    const MENU_BAR_ICON: u32 = 44;

    let decoded = image::load_from_memory_with_format(png, image::ImageFormat::Png)?.to_rgba8();
    let (width, height) = decoded.dimensions();
    // A mark with no height is not a mark; answering rather than dividing by it keeps this total.
    if height == 0 || width == 0 {
        anyhow::bail!("the mark has no pixels in it");
    }
    // Rounded, and at least one: a mark far wider than it is tall still has to come out with a
    // column in it.
    let wanted = ((width as f32 * MENU_BAR_ICON as f32 / height as f32).round() as u32).max(1);
    let resized = image::imageops::resize(
        &decoded,
        wanted,
        MENU_BAR_ICON,
        image::imageops::FilterType::Lanczos3,
    );
    Ok((resized.into_raw(), wanted, MENU_BAR_ICON))
}
