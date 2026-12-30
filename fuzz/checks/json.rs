//! Answers of the window manager, the desktop and a website: read, or refused with a reason.

use beonux_settings_core::json::{parse, quote, Value};
use beonux_settings_core::{apps, bluetooth, computer, displays, network, places, service, shell};

/// Whatever the bytes are, an answer is refused or can be used.
pub fn check(bytes: &[u8]) {
    let text = String::from_utf8_lossy(bytes);
    assert_eq!(parse(&quote(&text)), Ok(Value::Text(text.to_string())));
    let request = service::request(
        &text,
        &[
            (&text, service::Detail::Text(&text)),
            ("on", service::Detail::Switch(true)),
        ],
    );
    assert!(
        parse(&request).is_ok() && !request.contains('\n'),
        "one line is one request: {request}"
    );

    let _ = service::answer(&text);
    let _ = apps::plugins(&text);
    let _ = shell::accepted(&text);
    let _ = shell::values(&text);
    for place in places::read(&text).unwrap_or_default() {
        assert!(place.latitude.abs() <= 90.0 && place.longitude.abs() <= 180.0);
        assert!(!place.request().is_empty());
    }
    let Ok(value) = parse(&text) else { return };
    let _ = shell::plain(&value);
    let _ = computer::updates(&value);
    bluetooth::read(&value)
        .known
        .iter()
        .for_each(|device| drop(device.about()));
    let networks = network::read(&value);
    for network in &networks.near {
        let _ = (network.about(), network.asks());
    }
    if let Ok(all) = displays::read(&value) {
        for which in 0..all.len() {
            let _ = displays::places(&all, which);
            for request in displays::requests(&all, which) {
                assert!(parse(&request).is_ok(), "{request}");
            }
        }
        let _ = displays::save(&all, &[]);
    }
}
