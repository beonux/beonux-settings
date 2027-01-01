//! What the shell does not keep as a plain setting of the Wallpaper page.

use beonux_settings_core::texts::say;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_settings_core::json::Value;
use beonux_settings_core::pictures::{self, Arrow};
use gtk::prelude::*;
use gtk::{gdk, gdk_pixbuf, gio, glib};

use crate::backend::Backend;
use crate::shell;
use crate::widgets::{pair, plain, Body};

/// Build the start of the page: the pictures.
pub fn build(backend: &Rc<Backend>, body: &Body) {
    let group = body.group("Picture", "What is behind your windows");
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .css_classes(["preview"])
        .overflow(gtk::Overflow::Hidden)
        .alternative_text("The picture behind your windows")
        .build();
    let frame = framed(&picture, LARGE);
    frame.set_margin_top(21);
    frame.set_margin_bottom(21);
    let row = gtk::ListBoxRow::builder().child(&frame);
    group.append(&row.activatable(false).focusable(false).build());
    let (tiles, buttons) = gallery();
    look_again(&picture, &buttons);
    follow(&picture, &buttons);
    for (number, button) in buttons.iter().enumerate() {
        let (to, shown) = (backend.clone(), picture.clone());
        button.connect_clicked(move |_| hang_pair(&to, &shown, number));
    }
    body.wide_row(&group, "Beonux pictures", &tiles);
    let other = plain("Choose");
    body.row(&group, "Your picture", &other);
    let to = backend.clone();
    other.connect_clicked(move |button| {
        let (to, picture, buttons) = (to.clone(), picture.clone(), buttons.clone());
        choose(&to.clone(), button, move |path| {
            hang(&to, path);
            look_again(&picture, &buttons);
        });
    });
    lock_screen(backend, body, &group);
}

/// Show the picture that hangs now, and mark its tile.
fn look_again(picture: &gtk::Picture, buttons: &[gtk::ToggleButton]) {
    let now = shell::call(&["wallpaper", "get"]);
    let now = now.trim();
    show(picture, now);
    let ours = pictures::ours(now);
    for (number, button) in buttons.iter().enumerate() {
        button.set_active(ours == Some(number));
    }
}

/// The picture also changes with the look, by itself and from other programs.
/// The shell writes each change to its file, so the page asks again when that
/// file changes. It watches only while a person can see the page.
fn follow(picture: &gtk::Picture, buttons: &[gtk::ToggleButton]) {
    let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
    let state = state.filter(|folder| folder.is_absolute());
    let state = state.unwrap_or_else(|| glib::home_dir().join(".local/state"));
    let file = state.join("dms/session.json");
    let watch: Rc<RefCell<Option<gio::FileMonitor>>> = Rc::default();
    let (held, buttons) = (watch.clone(), buttons.to_vec());
    picture.connect_map(move |picture| {
        let none = gio::FileMonitorFlags::WATCH_MOVES;
        let watching = gio::File::for_path(&file).monitor_file(none, gio::Cancellable::NONE);
        if let Ok(watching) = &watching {
            let (shown, buttons) = (picture.downgrade(), buttons.clone());
            watching.connect_changed(move |_, _, _, event| {
                if let Some(picture) = shown.upgrade().filter(|_| settled(event)) {
                    look_again(&picture, &buttons);
                }
            });
        }
        held.replace(watching.ok());
    });
    picture.connect_unmap(move |_| drop(watch.take()));
}

/// One change is told in several steps. The page asks once it is whole.
fn settled(event: gio::FileMonitorEvent) -> bool {
    use gio::FileMonitorEvent::{ChangesDoneHint, MovedIn, Renamed};
    matches!(event, ChangesDoneHint | MovedIn | Renamed)
}

/// The golden rectangles that the pictures lie on. The style knows their sizes, and has a smaller one of the
/// large rectangle for a small window.
const LARGE: &str = "large-frame";
const SMALL: &str = "small-frame";

/// The width that a picture is read for.
const WIDEST: i32 = 377;

/// The picture on a rectangle of this size, so its own size does not matter.
fn framed(picture: &gtk::Picture, class: &str) -> gtk::Overlay {
    let size = gtk::Box::builder().css_classes([class]).build();
    let frame = gtk::Overlay::builder().child(&size);
    let frame = frame.halign(gtk::Align::Center).build();
    frame.add_overlay(picture);
    frame
}

/// Show this file, read at twice the size of the frame: a photo in full takes 80 MB.
fn show(picture: &gtk::Picture, file: &str) {
    let read = gdk_pixbuf::Pixbuf::from_file_at_scale(file, 2 * WIDEST, -1, true);
    let texture = read.ok().map(|read| gtk::gdk::Texture::for_pixbuf(&read));
    picture.set_visible(texture.is_some());
    picture.set_paintable(texture.as_ref());
}

/// The lock screen shows the picture of the desktop, or one of its own.
fn lock_screen(backend: &Rc<Backend>, body: &Body, group: &gtk::ListBox) {
    let (same, other) = (plain("Same picture"), plain("Choose"));
    body.row(group, "Lock screen picture", &pair(&same, &other));
    let to = backend.clone();
    same.connect_clicked(move |_| to.tell(shell::set("lockScreenWallpaperPath", "")));
    let to = backend.clone();
    other.connect_clicked(move |button| {
        let to = to.clone();
        choose(&to.clone(), button, move |path| {
            to.tell(shell::set("lockScreenWallpaperPath", path));
        });
    });
}

/// Build the end of the page: the folder whose pictures take turns.
pub fn folder(backend: &Rc<Backend>, body: &Body) {
    let now = shell::values("pictureFolder");
    let now = now.get("pictureFolder").and_then(Value::text);
    let name = |path: &str| {
        let last = path.rsplit('/').next().unwrap_or_default();
        if last.is_empty() { "Choose" } else { last }.to_owned()
    };
    let button = plain(&name(now.unwrap_or_default()));
    let group = body.group("", "");
    body.row(&group, "Pictures that take turns", &button);
    let to = backend.clone();
    button.connect_clicked(move |button| {
        let dialog = gtk::FileDialog::builder().title(say("Choose a folder of pictures"));
        let window = button.root().and_downcast::<gtk::Window>();
        let (to, button) = (to.clone(), button.clone());
        let chosen = move |file: Result<gio::File, glib::Error>| {
            if let Some(path) = file.ok().and_then(|file| file.path()) {
                let path = path.to_string_lossy();
                let done = shell::set("pictureFolder", &path);
                if done.is_ok() {
                    button.set_label(&say(&name(&path)));
                }
                to.tell(done);
            }
        };
        let dialog = dialog.modal(true).build();
        dialog.select_folder(window.as_ref(), gio::Cancellable::NONE, chosen);
    });
}

/// Small copies of our pictures, in the order of `pictures::OURS`. The files themselves
/// have 20 million points each, too many to open all of them for a small tile.
const PREVIEWS: [&[u8]; pictures::OURS.len()] = [
    include_bytes!("previews/beonux.jpg"),
    include_bytes!("previews/balloon.jpg"),
    include_bytes!("previews/peak.jpg"),
    include_bytes!("previews/peacock.jpg"),
    include_bytes!("previews/gold.jpg"),
    include_bytes!("previews/boat.jpg"),
    include_bytes!("previews/jetty.jpg"),
];

/// A tile for each of our pictures.
fn gallery() -> (gtk::FlowBox, Vec<gtk::ToggleButton>) {
    let tiles = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .accessible_role(gtk::AccessibleRole::RadioGroup)
        .min_children_per_line(1)
        .max_children_per_line(5)
        .column_spacing(8)
        .row_spacing(8)
        .build();
    let mut buttons: Vec<gtk::ToggleButton> = Vec::new();
    for (number, ((name, ..), small)) in pictures::OURS.iter().zip(PREVIEWS).enumerate() {
        let button = tile(name, small);
        button.set_group(buttons.first());
        tiles.insert(&button, -1);
        // The button takes the keyboard, not the place that it stands in.
        if let Some(place) = tiles.child_at_index(number as i32) {
            place.set_focusable(false);
        }
        buttons.push(button);
    }
    by_arrows(&tiles, &buttons);
    (tiles, buttons)
}

/// How far down a tile stands in the gallery.
fn top(tile: &gtk::ToggleButton) -> f32 {
    let gallery = tile.ancestor(gtk::FlowBox::static_type());
    let place = gallery.and_then(|gallery| tile.compute_bounds(&gallery));
    place.map_or(0.0, |place| place.y())
}

/// Which way a key goes, if it is an arrow.
fn arrow(key: gdk::Key) -> Option<Arrow> {
    match key {
        gdk::Key::Left => Some(Arrow::Left),
        gdk::Key::Right => Some(Arrow::Right),
        gdk::Key::Up => Some(Arrow::Up),
        gdk::Key::Down => Some(Arrow::Down),
        _ => None,
    }
}

/// Let the arrows go from tile to tile. Space or Enter takes the picture, as the whole desktop changes with it.
fn by_arrows(tiles: &gtk::FlowBox, buttons: &[gtk::ToggleButton]) {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let buttons: Vec<_> = buttons.iter().map(|b| b.downgrade()).collect();
    keys.connect_key_pressed(move |_, key, _, _| {
        let Some(arrow) = arrow(key) else {
            return glib::Propagation::Proceed;
        };
        let buttons: Vec<_> = buttons.iter().filter_map(|b| b.upgrade()).collect();
        let Some(at) = buttons.iter().position(|b| b.has_focus()) else {
            return glib::Propagation::Proceed;
        };
        let first = buttons.iter().map(top).next();
        let across = buttons.iter().filter(|b| Some(top(b)) == first).count();
        // At an edge the keyboard stays where it is.
        if let Some(to) = pictures::next(at, arrow, across, buttons.len()) {
            buttons[to].grab_focus();
        }
        glib::Propagation::Stop
    });
    tiles.add_controller(keys);
}

/// A small picture with its name below it.
fn tile(name: &str, small: &'static [u8]) -> gtk::ToggleButton {
    let texture = gtk::gdk::Texture::from_bytes(&glib::Bytes::from_static(small)).ok();
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .css_classes(["small"])
        .overflow(gtk::Overflow::Hidden)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    picture.set_paintable(texture.as_ref());
    let both = gtk::Box::new(gtk::Orientation::Vertical, 5);
    both.append(&framed(&picture, SMALL));
    let named = crate::widgets::words_label(name);
    named.set_xalign(0.5);
    both.append(&named);
    let button = gtk::ToggleButton::builder()
        .child(&both)
        .css_classes(["picture"])
        .halign(gtk::Align::Center)
        .accessible_role(gtk::AccessibleRole::Radio)
        .build();
    button.update_property(&[gtk::accessible::Property::Label(&say(name))]);
    button
}

/// Take one of our pictures for both looks, and show the one of the look in use.
fn hang_pair(backend: &Rc<Backend>, picture: &gtk::Picture, number: usize) {
    let Some((dark, light)) = pictures::pair(number) else {
        return;
    };
    let said = shell::call(&["wallpaper", "setPair", &dark, &light]);
    let done = said.starts_with("SUCCESS");
    if done {
        show(picture, shell::call(&["wallpaper", "get"]).trim());
    }
    backend.tell(done.then_some(()).ok_or_else(|| REFUSED.to_owned()));
}

const REFUSED: &str = "The desktop did not accept this picture.";

fn hang(backend: &Rc<Backend>, path: &str) {
    let said = shell::call(&["wallpaper", "set", path]);
    let done = said.starts_with("SUCCESS");
    backend.tell(done.then_some(()).ok_or_else(|| REFUSED.to_owned()));
}

fn choose(backend: &Rc<Backend>, button: &gtk::Button, then: impl FnOnce(&str) + 'static) {
    let pictures = gtk::FileFilter::new();
    pictures.set_name(Some("Pictures"));
    pictures.add_mime_type("image/*");
    let dialog = gtk::FileDialog::builder().title(say("Choose a picture"));
    let dialog = dialog.modal(true).default_filter(&pictures).build();
    let (to, window) = (backend.clone(), button.root().and_downcast::<gtk::Window>());
    dialog.open(window.as_ref(), gio::Cancellable::NONE, move |file| {
        // Closing the window without a choice is an answer too.
        if let Some(path) = file.ok().and_then(|file| file.path()) {
            match drawn(&path, &glib::user_data_dir().join("beonux/pictures")) {
                Ok(path) => then(&path.to_string_lossy()),
                Err(why) => to.tell(Err(why)),
            }
        }
    });
}

/// The picture itself, or a copy of it that the desktop can draw. Most pictures
/// on the web are WebP, which the desktop cannot read and this program can.
fn drawn(picture: &Path, folder: &Path) -> Result<PathBuf, String> {
    let Some(copy) = pictures::copy_of(picture, folder) else {
        return Ok(picture.to_owned());
    };
    let whole = gtk::gdk::Texture::from_filename(picture);
    let whole = whole.map_err(|_| "This is not a picture that Beonux can show.")?;
    let kept = std::fs::create_dir_all(folder).and_then(|()| {
        let done = whole.save_to_png(&copy);
        done.map_err(std::io::Error::other)
    });
    kept.map_err(|_| "There is no room for a copy of this picture.")?;
    Ok(copy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_kind_of_picture_is_copied() {
        let folder = std::env::temp_dir().join(format!("beonux-pictures-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let own = folder.join("own");
        let red = glib::Bytes::from_static(&[200, 0, 0, 255]);
        let red = gtk::gdk::MemoryTexture::new(1, 1, gtk::gdk::MemoryFormat::R8g8b8a8, &red, 4);
        let tiff = folder.join("sea.tiff");
        red.save_to_tiff(&tiff).unwrap();
        let copy = drawn(&tiff, &own).unwrap();
        assert!(std::fs::read(&copy).unwrap().starts_with(b"\x89PNG"));
        assert_eq!(drawn(&copy, &own), Ok(copy));
        std::fs::write(folder.join("no.webp"), "text").unwrap();
        assert!(drawn(&folder.join("no.webp"), &own).is_err());
        assert!(drawn(&tiff, &tiff).is_err(), "a file is no folder");
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
