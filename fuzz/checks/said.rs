//! What other programs, printers on the network and files of the system say.

use beonux_settings_core::{
    agents, apps, attributions, battery, computer, input, layouts, people, printers, share, shell,
    versions,
};

/// Whatever the bytes are, there is something to show or nothing.
pub fn check(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    let (one, other) = text.split_once('\0').unwrap_or((&text, &text));
    system(one, other);
    printer(one, other);
    let layouts = layouts::read(one);
    let _ = layouts::renamed(layouts.clone(), bytes);
    let _ = layouts::at_sign_in(other, &layouts);
    let _ = layouts::names_file(one);
    let mut keyboard = input::Input::default().keyboard;
    keyboard.system(one);
}

/// Files of the system, and answers of its commands.
fn system(one: &str, other: &str) {
    for person in people::read(one, other) {
        let _ = people::can_go(&people::read(one, other), &person.name);
    }
    let _ = (
        people::refusal(one),
        versions::reason(one),
        people::fits(one, other, one),
    );
    let _ = (
        computer::value(one, other),
        computer::version(one),
        computer::processor(one),
    );
    let _ = (
        computer::amount(computer::memory(one)),
        computer::memory_size(computer::memory(one)),
    );
    let _ = (
        computer::zone(one),
        computer::languages(one),
        computer::space(one),
    );
    let _ = (
        battery::health(one, other),
        battery::address(one),
        shell::accepted(one),
    );
    let _ = (
        apps::read(one),
        apps::online(one),
        agents::did(one),
        share::choices(one),
    );
    for part in attributions::read(one) {
        let _ = part.about();
    }
    let _ = attributions::find(&attributions::read(one), other, one).len();
}

/// Printers. Anybody on the network can call themselves one.
fn printer(one: &str, other: &str) {
    let here = printers::read(one);
    let _ = (
        printers::jobs(one, other),
        printers::refusal(one),
        printers::sharpen(one, other),
    );
    here.iter().for_each(|printer| drop(printer.about()));
    for near in printers::network(other)
        .iter()
        .chain(&printers::cable(other))
    {
        let _ = near.about(near.known(&here));
        assert!(near.uri.starts_with("ipp"), "{near:?}");
        assert!(!near.uri.contains(char::is_whitespace), "{near:?}");
        let queue = printers::queue(&near.name, &[]);
        assert!(
            !queue.is_empty() && queue.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
            "{queue:?}"
        );
        assert_eq!(
            printers::add(&queue, &near.name, &near.place, &near.uri).len(),
            11
        );
    }
    if let Ok(addresses) = printers::at(one) {
        assert!(
            addresses
                .iter()
                .all(|address| !address.contains(char::is_whitespace)),
            "{addresses:?}"
        );
    }
}
