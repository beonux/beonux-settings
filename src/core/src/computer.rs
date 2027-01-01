//! What this computer is, from the files and commands of the system.

use crate::json::Value;

/// The value of a line `NAME=value`, without quotes.
pub fn value(text: &str, name: &str) -> Option<String> {
    let of = |line: &str| {
        line.strip_prefix(name)?
            .strip_prefix('=')
            .map(str::to_owned)
    };
    let found = text.lines().find_map(of)?;
    Some(found.trim().trim_matches('"').to_owned())
}

/// The version as people read it, such as "0.0.1 (Prodigy)".
pub fn version(release: &str) -> String {
    let get = |name| value(release, name).filter(|v| !v.is_empty());
    let number = get("IMAGE_VERSION").or_else(|| get("VERSION_ID"));
    let number = number.unwrap_or_else(|| "Not known".to_owned());
    match get("VERSION_CODENAME") {
        Some(name) => format!("{number} ({})", capitals(&name)),
        None => number,
    }
}

/// `daft-punk` becomes "Daft Punk".
fn capitals(name: &str) -> String {
    let word = |word: &str| {
        let mut letters = word.chars();
        let first = letters.next().map(|c| c.to_uppercase().to_string());
        first.unwrap_or_default() + letters.as_str()
    };
    name.split('-').map(word).collect::<Vec<_>>().join(" ")
}

/// The name of the processor, from `/proc/cpuinfo`.
pub fn processor(info: &str) -> String {
    let of = |line: &str| {
        line.split_once(':')
            .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
    };
    let found = info.lines().filter_map(of).find(|(k, _)| k == "model name");
    found.map_or_else(|| "Not known".to_owned(), |(_, name)| name)
}

/// The memory in bytes, from `/proc/meminfo`.
pub fn memory(info: &str) -> u64 {
    let line = info.lines().find_map(|l| l.strip_prefix("MemTotal:"));
    let number = line.and_then(|l| l.split_whitespace().next()?.parse::<u64>().ok());
    number.unwrap_or(0).saturating_mul(1024)
}

/// An amount as people read it: "512 GB" counts in thousands, as on the box of a disk.
pub fn amount(bytes: u64) -> String {
    let units = [("TB", 1e12), ("GB", 1e9), ("MB", 1e6)];
    let found = units.iter().find(|(_, size)| bytes as f64 >= *size);
    let (unit, size) = found.unwrap_or(&("MB", 1e6));
    let number = bytes as f64 / size;
    if number < 10.0 {
        format!("{number:.1} {unit}")
    } else {
        format!("{number:.0} {unit}")
    }
}

/// Memory is sold in powers of two, and the system keeps a little of it: 15.5 is a computer with 16.
pub fn memory_size(bytes: u64) -> String {
    let whole = bytes as f64 / (1u64 << 30) as f64;
    let step = if whole > 8.0 { 4.0 } else { 1.0 };
    format!("{:.0} GB", (whole / step).ceil() * step)
}

/// A name for this computer that every network accepts.
pub fn host_name(text: &str) -> Result<String, String> {
    let name = text.trim();
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '-';
    let edge = name.starts_with('-') || name.ends_with('-');
    if name.is_empty() || name.len() > 63 || edge || !name.chars().all(fits) {
        return Err("Use letters, digits and hyphens for the name, and no spaces.".to_owned());
    }
    Ok(name.to_owned())
}

/// `Europe/London` as people read it: "London, Europe". The smallest place comes first.
pub fn zone(name: &str) -> String {
    let name = name.replace('_', " ");
    let parts: Vec<_> = name.rsplit('/').collect();
    parts.join(", ")
}

/// The languages this system can show, each with its code. Others would need a file that is not there.
pub fn languages(installed: &str) -> Vec<(String, &'static str)> {
    const NAMES: [(&str, &str); 6] = [
        ("en_GB", "English (United Kingdom)"),
        ("en_US", "English (United States)"),
        ("fr_FR", "Français"),
        ("de_DE", "Deutsch"),
        ("es_ES", "Español"),
        ("ja_JP", "日本語"),
    ];
    let named = |code: &str| {
        let found = NAMES.iter().find(|(id, _)| code.starts_with(id))?;
        Some((code.to_owned(), found.1))
    };
    let utf8 = installed.lines().map(str::trim);
    let utf8 = utf8.filter(|l| l.to_lowercase().replace('-', "").ends_with(".utf8"));
    utf8.filter_map(named).collect()
}

/// Whether this is the code of a language, such as `fr_FR.UTF-8`, and nothing else.
///
/// # Errors
///
/// When it is another word.
pub fn language_code(text: &str) -> Result<&str, String> {
    let (name, set) = text.split_once('.').unwrap_or((text, "UTF-8"));
    let known = !languages(&[name, set].join(".")).is_empty() && name.len() == 5;
    if known && matches!(set, "UTF-8" | "utf8") {
        return Ok(text);
    }
    Err("This language is not on this computer.".to_owned())
}

/// The size of a disk and what is free, from `df -B1 --output=size,avail`.
pub fn space(text: &str) -> Option<(u64, u64)> {
    let mut numbers = text.lines().last()?.split_whitespace();
    let mut next = || numbers.next()?.parse().ok();
    Some((next()?, next()?))
}

/// What the service of the desktop says about updates, and whether one can be installed.
pub fn updates(state: &Value) -> (String, bool) {
    if let Some(said) = busy(state).or_else(|| failure(state)) {
        return (said.to_owned(), false);
    }
    let count = state.get("count").and_then(Value::number).unwrap_or(0.0);
    if count == 1.0 {
        ("1 update is ready.".to_owned(), true)
    } else if count > 1.0 {
        (format!("{count} updates are ready."), true)
    } else {
        (without_updates(state).to_owned(), false)
    }
}

/// What the service does at this moment, if it does something.
fn busy(state: &Value) -> Option<&'static str> {
    match state.get("phase").and_then(Value::text) {
        Some("refreshing") => Some("Looking for updates…"),
        Some("upgrading") => Some("Installing an update…"),
        _ => None,
    }
}

/// Why the service does not know whether there are updates.
fn failure(state: &Value) -> Option<&'static str> {
    let error = state.get("error").filter(|e| **e != Value::Null)?;
    let offline = error.get("code").and_then(Value::text) == Some("offline");
    Some(if offline {
        "Connect to the internet to look for updates."
    } else {
        "Updates could not be checked. Try again later."
    })
}

/// What is said when there is nothing to install.
fn without_updates(state: &Value) -> &'static str {
    let looked = state.get("lastSuccessUnix").and_then(Value::number);
    // Before the first release there is nothing that this computer could be behind.
    if state.get("noRelease") == Some(&Value::Bool(true)) {
        "No updates yet"
    } else if looked.is_some() {
        "This computer is up to date."
    } else {
        "Not checked yet"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texts::Language;

    #[test]
    fn the_version_has_its_number_and_its_band() {
        let release = "NAME=\"Beonux\"\nIMAGE_VERSION=0.0.1\nVERSION_CODENAME=daft-punk\n";
        assert_eq!(version(release), "0.0.1 (Daft Punk)");
        assert_eq!(version("VERSION_ID=\"3\""), "3");
        assert_eq!(version(""), "Not known");
    }

    #[test]
    fn sizes_are_the_ones_on_the_box() {
        assert_eq!(amount(512_110_190_592), "512 GB");
        assert_eq!(amount(1_000_204_886_016), "1.0 TB");
        assert_eq!(memory("MemTotal:       16261532 kB\n"), 16_261_532 * 1024);
        assert_eq!(memory_size(16_261_532 * 1024), "16 GB");
        assert_eq!(memory_size(3_989_504 * 1024), "4 GB");
        let info = "processor\t: 0\nmodel name\t: AMD Ryzen 9\n";
        assert_eq!(processor(info), "AMD Ryzen 9");
    }

    #[test]
    fn a_name_works_on_every_network() {
        assert_eq!(host_name(" beonux-pc "), Ok("beonux-pc".to_owned()));
        for name in ["", "my pc", "-a", "a-", "é", &"a".repeat(64)] {
            assert!(host_name(name).is_err(), "{name}");
        }
    }

    #[test]
    fn places_and_languages_have_readable_names() {
        assert_eq!(zone("Europe/London"), "London, Europe");
        assert_eq!(
            zone("America/Argentina/Buenos_Aires"),
            "Buenos Aires, Argentina, America"
        );
        assert_eq!(zone("UTC"), "UTC");
        let french = Language::new("fr_FR.UTF-8");
        assert_eq!(french.say(&zone("Europe/London")), "Londres, Europe");
        assert_eq!(french.say(&zone("Asia/Tokyo")), "Tokyo, Asie");
        assert_eq!(
            french.say(&zone("America/Argentina/Buenos_Aires")),
            "Buenos Aires, Argentine, Amérique"
        );
        let installed = "C.UTF-8\nen_GB.UTF-8\nfr_FR.utf8\nxx_XX.UTF-8\nde_DE\n";
        let codes: Vec<_> = languages(installed)
            .into_iter()
            .map(|(code, _)| code)
            .collect();
        assert_eq!(codes, ["en_GB.UTF-8", "fr_FR.utf8"]);
        for code in ["fr_FR.utf8", "en_GB.UTF-8", "de_DE"] {
            assert_eq!(language_code(code), Ok(code));
        }
        for code in [
            "",
            "xx_XX.UTF-8",
            "fr_FRA.UTF-8",
            "fr_FR.x.UTF-8",
            "fr_FR\nLC_ALL=x.utf8",
        ] {
            assert!(language_code(code).is_err(), "{code}");
        }
    }

    #[test]
    fn an_update_is_said_as_it_is() {
        let said = |text: &str| updates(&crate::json::parse(text).unwrap());
        assert_eq!(said("{}").0, "Not checked yet");
        let none = r#"{"phase":"idle","count":0,"lastSuccessUnix":5,"noRelease":true}"#;
        assert_eq!(said(none), ("No updates yet".to_owned(), false));
        assert_eq!(
            said(r#"{"phase":"idle","count":0,"lastSuccessUnix":5}"#).0,
            "This computer is up to date."
        );
        assert_eq!(
            said(r#"{"phase":"idle","count":2}"#),
            ("2 updates are ready.".to_owned(), true)
        );
        assert!(said(r#"{"phase":"error","error":{"code":"offline"}}"#)
            .0
            .contains("internet"));
        assert!(said(r#"{"phase":"refreshing","count":2}"#)
            .0
            .contains("Looking"));
        assert_eq!(space("  1B-blocks  Avail\n1000 400\n"), Some((1000, 400)));
        assert_eq!(space("nothing"), None);
    }
}
