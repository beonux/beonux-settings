//! The files of the window manager: what is read can be written, and what is written is read as the same.

use beonux_settings_core::kdl::{parse, render, Node};
use beonux_settings_core::{agents, corners, displays, input, shortcuts, windows};

/// Whatever the bytes are, a file is refused or keeps its meaning.
pub fn check(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    let (file, keys) = text.split_once('\0').unwrap_or((&text, "Super+H"));
    let Ok(nodes) = parse(file) else { return };
    same(&nodes);

    let mut keyboard = input::Input::default();
    keyboard.apply(&nodes);
    same(&keyboard.nodes());
    let mut look = windows::Windows::default();
    look.apply(&nodes);
    same(&look.nodes());
    let mut touched = corners::Corners::default();
    nodes.iter().for_each(|node| touched.apply(node));
    same(&[touched.node()]);

    let _ = agents::may_ask(&nodes);
    let _ = displays::save(&[], &nodes);
    for (_, shortcut) in shortcuts::listed(&nodes) {
        let _ = shortcuts::shown(&shortcut.keys);
        if let Ok(changed) = shortcuts::change(&nodes, &[], &shortcut.keys, keys) {
            same(&changed);
        }
    }
}

/// Our own files are read back as what was written.
fn same(nodes: &[Node]) {
    let written = render(nodes);
    assert_eq!(parse(&written).as_deref(), Ok(nodes), "{written}");
}
