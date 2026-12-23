//! The computer's microphones, cameras and speakers, as entries of a menu.

use super::Desk;
use gpui::App;
use gpui_component::menu::{PopupMenu, PopupMenuItem};
use ows_calls::engine::DeviceKind;
use ows_ui::{Words, parts::menu_item};

/// Adds the devices of a kind to a menu, the system's choice first, with the one in use ticked. `chosen` is told the
/// engine's name of a device, or nothing for the system's choice.
pub fn list(
    menu: PopupMenu,
    kind: DeviceKind,
    now: Option<&str>,
    chosen: impl Fn(Option<String>, &mut App) + Clone + 'static,
    cx: &mut App,
) -> PopupMenu {
    let title = match kind {
        DeviceKind::Microphone => "meet.devices.microphone",
        DeviceKind::Speaker => "meet.devices.speaker",
        DeviceKind::Camera => "meet.devices.camera",
    };
    let menu = menu.item(PopupMenuItem::label(cx.text(title)));
    let desk = Desk::of(cx);
    let devices: Vec<_> = desk.read(cx).devices(kind).cloned().collect();
    if devices.is_empty() {
        let none = PopupMenuItem::new(cx.text("meet.device.missing"));
        return menu.item(none.disabled(true));
    }
    let system = (None, cx.text("meet.devices.system"));
    let named = devices.into_iter().map(|it| (Some(it.id), it.name.into()));
    [system]
        .into_iter()
        .chain(named)
        .fold(menu, |menu, (id, name)| {
            let chosen = chosen.clone();
            let tick = if id.as_deref() == now { "check" } else { "" };
            menu.item(
                menu_item(format!("device {name}"), tick, name)
                    .on_click(move |_, _, cx| chosen(id.clone(), cx)),
            )
        })
}
