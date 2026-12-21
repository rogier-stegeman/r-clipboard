use gtk::{gdk, glib, prelude::*, ApplicationWindow};
use std::{cell::Cell, os::fd::AsRawFd, rc::Rc};
use x11rb::{
    connection::Connection,
    protocol::{
        xinput::{self, ConnectionExt},
        Event,
    },
};

pub fn setup(window: &ApplicationWindow) {
    let listener = Rc::new(Cell::new(None::<glib::Source>));
    let on_unmap = listener.clone();
    window.connect_unmap(move |_| {
        if let Some(source) = on_unmap.take() {
            source.destroy();
        }
    });
    window.connect_map(move |window| {
        // A focus request before GTK has mapped the window can be ignored.
        window.present_with_time(0);
        let Some(surface) = window.window() else {
            return;
        };
        if surface.is::<gdkx11::X11Window>() {
            match watch_outside_clicks(window, surface) {
                Ok(id) => listener.set(glib::MainContext::default().find_source_by_id(&id)),
                Err(err) => eprintln!("Outside click detection unavailable: {err}"),
            }
        }
    });
}

// The desktop and some X11 windows accept clicks without taking focus.
// Observe button presses without grabbing the pointer or consuming the click.
fn watch_outside_clicks(
    window: &ApplicationWindow,
    surface: gdk::Window,
) -> Result<glib::SourceId, Box<dyn std::error::Error>> {
    let pointer = surface
        .display()
        .default_seat()
        .and_then(|seat| seat.pointer())
        .ok_or("No pointer device")?;
    let (connection, screen) = x11rb::connect(None)?;
    let root = connection.setup().roots[screen].root;
    connection.xinput_xi_query_version(2, 1)?.reply()?;
    connection
        .xinput_xi_select_events(
            root,
            &[xinput::EventMask {
                deviceid: xinput::Device::ALL_MASTER.into(),
                mask: vec![xinput::XIEventMask::RAW_BUTTON_PRESS],
            }],
        )?
        .check()?;

    let window = window.downgrade();
    let fd = connection.stream().as_raw_fd();
    let on_input = move |_, condition| {
        if condition != glib::IOCondition::IN {
            return glib::ControlFlow::Break;
        }
        loop {
            let press = match connection.poll_for_event() {
                Ok(Some(Event::XinputRawButtonPress(press))) => press,
                Ok(Some(_)) => continue,
                Ok(None) => return glib::ControlFlow::Continue,
                Err(_) => return glib::ControlFlow::Break,
            };
            // Buttons 4–7 are wheel events. Scrolling outside should not dismiss.
            if !matches!(press.detail, 1..=3) {
                continue;
            }
            let (_, x, y, _) = surface.device_position(&pointer);
            if !(0..surface.width()).contains(&x) || !(0..surface.height()).contains(&y) {
                if let Some(window) = window.upgrade() {
                    window.hide();
                }
                return glib::ControlFlow::Break;
            }
        }
    };
    Ok(glib::source::unix_fd_add_local(
        fd,
        glib::IOCondition::IN,
        on_input,
    ))
}
