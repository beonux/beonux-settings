//! What the shell does not keep as a plain setting of the Wallpaper page.

use beonux_settings_core::texts::say;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_settings_core::json::Value;
use beonux_settings_core::pictures;
use gtk::prelude::*;
use gtk::{gio, glib};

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
    // The picture lies on a golden rectangle, so its own size does not matter.
    let frame = gtk::Overlay::builder()
        .child(
            &gtk::Box::builder()
                .width_request(377)
                .height_request(233)
                .build(),
        )
        .halign(gtk::Align::Center)
        .margin_top(21)
        .margin_bottom(21)
        .build();
    frame.add_overlay(&picture);
    let row = gtk::ListBoxRow::builder().child(&frame);
    group.append(&row.activatable(false).focusable(false).build());
    let now = shell::call(&["wallpaper", "get"]);
    let now = now.trim();
    picture.set_visible(now.starts_with('/'));
    picture.set_filename(Some(now));
    let (ours, other) = (plain("Beonux picture"), plain("Choose"));
    body.row(&group, "Your picture", &pair(&ours, &other));
    let (to, shown) = (backend.clone(), picture.clone());
    ours.connect_clicked(move |_| {
        let light = shell::call(&["settings", "values", "appearance"]).contains("light");
        let look = if light { "light" } else { "dark" };
        hang(
            &to,
            &shown,
            &format!("/usr/share/beonux/wallpapers/beonux-{look}.png"),
        );
    });
    let to = backend.clone();
    other.connect_clicked(move |button| {
        let (to, picture) = (to.clone(), picture.clone());
        choose(&to.clone(), button, move |path| hang(&to, &picture, path));
    });
    lock_screen(backend, body, &group);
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

fn hang(backend: &Rc<Backend>, picture: &gtk::Picture, path: &str) {
    let said = shell::call(&["wallpaper", "set", path]);
    let done = said.starts_with("SUCCESS");
    if done {
        picture.set_filename(Some(path));
        picture.set_visible(true);
    }
    let reason = "The desktop did not accept this picture.";
    backend.tell(done.then_some(()).ok_or_else(|| reason.to_owned()));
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
