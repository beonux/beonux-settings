//! Which pictures the desktop can draw, and where a copy of another one goes.

use std::path::{Path, PathBuf};

/// What the desktop reads without any more packages.
const DRAWN: [&str; 6] = ["png", "jpg", "jpeg", "gif", "bmp", "svg"];

/// The pictures that come with Beonux: the name for people, and the names of the
/// files for the dark and the light look.
pub const OURS: [(&str, &str, &str); 7] = [
    ("Beonux", "beonux-dark.png", "beonux-light.png"),
    ("Balloon", "balloon-dark.jpg", "balloon-light.jpg"),
    ("Peak", "peak-dark.jpg", "peak-light.jpg"),
    ("Peacock", "peacock-dark.jpg", "peacock-light.jpg"),
    ("Golden light", "gold-dark.jpg", "gold-light.jpg"),
    ("Boat", "boat-dark.jpg", "boat-light.jpg"),
    ("Jetty", "jetty-dark.jpg", "jetty-light.jpg"),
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

/// A key that goes from one tile to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    /// To the tile before.
    Left,
    /// To the tile after.
    Right,
    /// To the tile above.
    Up,
    /// To the tile below.
    Down,
}

/// The tile that an arrow leads to, with `across` tiles in a row and `count` in all. Nothing at an edge.
pub fn next(at: usize, arrow: Arrow, across: usize, count: usize) -> Option<usize> {
    let to = match arrow {
        Arrow::Left => at.checked_sub(1),
        Arrow::Right => at.checked_add(1),
        Arrow::Up => at.checked_sub(across),
        Arrow::Down => at.checked_add(across),
    };
    to.filter(|to| *to < count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_go_from_tile_to_tile_and_stop_at_the_edges() {
        // Five tiles: three above, two below.
        let to = |at, arrow| next(at, arrow, 3, 5);
        assert_eq!(to(0, Arrow::Right), Some(1));
        assert_eq!(to(2, Arrow::Right), Some(3));
        assert_eq!(to(4, Arrow::Right), None);
        assert_eq!(to(3, Arrow::Left), Some(2));
        assert_eq!(to(0, Arrow::Left), None);
        assert_eq!(to(1, Arrow::Down), Some(4));
        assert_eq!(to(2, Arrow::Down), None);
        assert_eq!(to(4, Arrow::Up), Some(1));
        assert_eq!(to(2, Arrow::Up), None);
    }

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
        assert_eq!(ours("/home/zoe/peacock-dark.jpg"), None);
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
