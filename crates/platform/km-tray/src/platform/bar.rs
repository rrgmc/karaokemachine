//! The icon in the bar, on the two platforms that have a bar to put one in: Windows and macOS.

use std::sync::OnceLock;

use anyhow::Result;

use super::{
    Command, Item, Spec, Tray, command_for, id_of, items_for, label_of, left_click, tooltip,
};

/// What a [`Tray`] holds here: the icon, and what [`set_url`] needs to redraw the address.
pub(crate) struct Held {
    _icon: tray_icon::TrayIcon,
    /// The disabled item at the top of the menu, held so its text can be replaced.
    address: tray_icon::menu::MenuItem,
    /// The product's name, which the tooltip needs beside a new address.
    title: &'static str,
}

/// [`Tray::set_url`] here: the menu and the tooltip together.
pub(crate) fn set_url(held: &Held, url: &str) {
    held.address.set_text(url);
    held._icon.set_tooltip(Some(tooltip(held.title, url))).ok();
}

/// Puts the icon in the bar. Call it from inside a running event loop.
///
/// `on` is called on the platform's own event thread whenever somebody picks something, and both
/// shells forward it to their event loop rather than acting there — a menu handler is not a good
/// place to close a window from.
///
/// **A failure here is not fatal and callers must not treat it as one.** An icon that could not be
/// created is a blemish; a program that refuses to run over one is a bug. That is the same rule
/// `desktop.rs`'s `window_icon` already follows.
pub fn build(spec: Spec, on: impl Fn(Command) + Send + Sync + 'static) -> Result<Tray> {
    // Inside the function rather than at the top of the file, and `Arc` with them: a platform with
    // no icon bar compiles none of this, and an import it cannot use is a warning the workspace
    // treats as an error.
    use std::sync::Arc;

    use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let menu = Menu::new();
    // Filled in by the loop below, which appends exactly one `Item::Address`. `items_for` puts it
    // first and unconditionally, so this is never still `None` afterwards — and the `expect` says
    // so rather than a `Tray` with no address to move.
    let mut address = None;
    for item in items_for(&spec) {
        match item {
            // Disabled on purpose: it is the address, there to be read rather than clicked. The
            // thing to click for that is the first entry below the rule.
            Item::Address => {
                let item = MenuItem::new(&spec.url, false, None);
                menu.append(&item)?;
                address = Some(item);
            }
            Item::Separator => menu.append(&PredefinedMenuItem::separator())?,
            Item::Command(command) => menu.append(&MenuItem::with_id(
                id_of(command),
                label_of(command),
                true,
                None,
            ))?,
        }
    }

    // Shared by the click handler below and by whichever menu got there first. Both of the setters
    // in play are process-wide `OnceCell`s inside `muda` and `tray-icon`, so each can only take
    // effect once per process — which is why the menu one is `route_menu_events`' business and not
    // this function's.
    let on: Arc<dyn Fn(Command) + Send + Sync> = Arc::new(on);

    route_menu_events(Arc::clone(&on));

    // What a plain left click does, where the platform lets us say. Decided beside `items_for` so
    // that the two cannot come to disagree about what this menu holds.
    let clicked = left_click(&spec);
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            on(clicked);
        }
    }));

    let mut builder = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon_as_template(spec.icon_is_template)
        .with_tooltip(tooltip(spec.title, &spec.url));

    if let Some(icon) = super::os::icon(spec.icon_png, spec.icon_ordinal) {
        builder = builder.with_icon(icon);
    }

    // **Windows only, and the asymmetry follows each platform's convention.** There a left
    // click on a tray icon opens the thing and a right click opens its menu; on macOS a click on a
    // status item *is* how you open its menu, and taking that away would make the menu unreachable
    // for anybody who does not know to right-click a menu bar.
    #[cfg(windows)]
    {
        builder = builder.with_menu_on_left_click(false);
    }

    Ok(Tray {
        held: Held {
            _icon: builder.build()?,
            address: address.expect("items_for always starts with the address"),
            title: spec.title,
        },
    })
}

/// Where a picked menu item is sent, whichever menu it was picked from.
///
/// A `OnceLock` rather than a parameter threaded through both builders, because the thing it stands
/// in for — `muda`'s own handler slot — is process-wide too, and two ways of saying "once" that
/// could disagree would be worse than one that cannot.
static FORWARD: OnceLock<std::sync::Arc<dyn Fn(Command) + Send + Sync>> = OnceLock::new();

/// Points `muda`'s one handler at `on`, if nothing has pointed it anywhere yet.
///
/// **Called by [`build`] and by [`install_app_menu`], and the first of them wins.** Both hand over
/// the same thing — a forwarder onto the one event loop this process has — so *which* one wins does
/// not matter; that exactly one does is what matters. `MenuEvent::set_event_handler` writes a
/// `OnceCell` and *discards* the result, so a second handler is not an error, an override or a
/// second subscriber: it is silence.
///
/// **The handler deliberately captures nothing and looks the forwarder up instead.** That is what
/// stops the two `OnceCell`s being able to disagree: whichever call loses the race here also loses
/// it inside `muda`, and the handler that does get installed reads whichever won.
///
/// [`install_app_menu`]: super::install_app_menu
pub(crate) fn route_menu_events(on: std::sync::Arc<dyn Fn(Command) + Send + Sync>) {
    use tray_icon::menu::MenuEvent;

    let _ = FORWARD.set(on);
    MenuEvent::set_event_handler(Some(|event: MenuEvent| {
        // `None` is an ordinary answer: the handler is process-wide, so an id neither of this
        // program's two menus created can arrive, and the right thing to do with it is nothing.
        if let Some(command) = command_for(event.id.as_ref())
            && let Some(forward) = FORWARD.get()
        {
            forward(command);
        }
    }));
}
