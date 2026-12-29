//! Which pictures the desktop can draw, and where a copy of another one goes.

use std::path::{Path, PathBuf};

/// What the desktop reads without any more packages.
const DRAWN: [&str; 6] = ["png", "jpg", "jpeg", "gif", "bmp", "svg"];

/// The pictures that come with Beonux: the name for people, and the names of the
/// files for the dark and the light look.
pub const OURS: [(&str, &str, &str); 5] = [
    ("Beonux", "beonux-dark.png", "beonux-light.png"),
    ("Balloon", "balloon-dark.jpg", "balloon-light.jpg"),
    ("Peak", "peak-dark.jpg", "peak-light.jpg"),
    ("Bay", "bay-dark.jpg", "bay-light.jpg"),
    ("Golden light", "gold-dark.jpg", "gold-light.jpg"),
];

/// Where they are.
const FOLDER: &str = "/usr/share/beonux/wallpapers";

/// The dark and the light picture with this number, with their folder.
pub fn pair(number: usize) -> Option<(String, String)> {
    let (_, dark, light) = OURS.get(number)?;
    Some((format!("{FOLDER}/{dark}"), format!("{FOLDER}/{light}")))
}

/// Which of ours this file is, in either look.
pub fn ours(file: &str) -> Option<usize> {
    let is = |(dark, light): (String, String)| file == dark || file == light;
    (0..OURS.len()).find(|number| pair(*number).is_some_and(is))
}

/// The copy that the desktop can draw, as PNG in this folder, or none when the
/// picture is good as it is. Two folders may hold a picture of the same name,
/// so the name of the folder is in it.
pub fn copy_of(picture: &Path, folder: &Path) -> Option<PathBuf> {
    let kind = picture.extension().unwrap_or_default().to_string_lossy();
    if DRAWN.contains(&kind.to_lowercase().as_str()) {
        return None;
    }
    let named =
        |part: Option<&std::ffi::OsStr>| part.unwrap_or_default().to_string_lossy().into_owned();
    let from = named(picture.parent().and_then(Path::file_name));
    let name = format!("{from} {}.png", named(picture.file_name()));
    Some(folder.join(name.trim_start()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_of_ours_is_known_in_both_looks() {
        for number in 0..OURS.len() {
            let (dark, light) = pair(number).unwrap();
            assert_ne!(dark, light);
            assert_eq!(ours(&dark), Some(number));
            assert_eq!(ours(&light), Some(number));
            assert_eq!(copy_of(Path::new(&dark), Path::new("/own")), None);
        }
        assert_eq!(pair(OURS.len()), None);
        // The same name in another folder is a picture of the person.
        assert_eq!(ours("/home/zoe/bay-dark.jpg"), None);
        assert_eq!(ours(""), None);
    }

    #[test]
    fn only_a_kind_that_the_desktop_cannot_draw_is_copied() {
        let copy = |picture: &str| copy_of(Path::new(picture), Path::new("/own"));
        for fine in ["/a/b.png", "/a/b.JPG", "/a/b.c.svg"] {
            assert_eq!(copy(fine), None, "{fine}");
        }
        let there = |name: &str| Some(Path::new("/own").join(name));
        assert_eq!(
            copy("/home/zoe/Downloads/sea.webp"),
            there("Downloads sea.webp.png")
        );
        assert_eq!(copy("/sea"), there("sea.png"));
    }
}
