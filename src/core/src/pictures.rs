//! Which pictures the desktop can draw, and where a copy of another one goes.

use std::path::{Path, PathBuf};

/// What the desktop reads without any more packages.
const DRAWN: [&str; 6] = ["png", "jpg", "jpeg", "gif", "bmp", "svg"];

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
