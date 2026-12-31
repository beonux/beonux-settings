//! Printers: those set up here, those near, and what waits to be printed.
//!
//! Everything is read from the answers of programs in plain English
//! (`LC_ALL=C`): `lpstat` for the print service, `avahi-browse` for the network
//! and `ipp-usb` for cables.

/// A printer that is set up.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Printer {
    /// Its name in commands.
    pub queue: String,
    /// Its name for people.
    pub name: String,
    /// Where it is reached.
    pub uri: String,
    /// Whether apps offer it first.
    pub first: bool,
    /// Whether it takes documents.
    pub on: bool,
    /// What the printer reports, such as `media-empty-error`.
    alerts: String,
}

/// A printer that can be added.
#[derive(Debug, Clone, PartialEq)]
pub struct Near {
    /// Its name.
    pub name: String,
    /// Where it stands, if it says so.
    pub place: String,
    /// Where it is reached.
    pub uri: String,
    /// Whether it is on a cable.
    pub cable: bool,
    /// Whether it prints without a program from its maker.
    pub ready: bool,
}

/// A document that waits.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    /// Its name in commands, such as `Office-12`.
    pub id: String,
    /// The printer it waits for, by its name in commands.
    pub queue: String,
}

/// What a printer near is to this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    /// It is not set up.
    New,
    /// It is set up.
    Here,
    /// It is set up, but its address has changed.
    Moved,
}

/// Read `lpstat -l -p`, `lpstat -v` and `lpstat -d`, one after another.
pub fn read(said: &str) -> Vec<Printer> {
    let mut all: Vec<Printer> = Vec::new();
    for line in said.lines() {
        if let Some(rest) = line.strip_prefix("printer ") {
            let queue = rest.split(' ').next().unwrap_or_default().to_owned();
            let on = !rest.contains(" disabled ");
            let name = queue.clone();
            all.push(Printer {
                queue,
                name,
                on,
                ..Printer::default()
            });
        } else if let Some(rest) = line.strip_prefix("device for ") {
            let found = rest.split_once(": ");
            let one = found.and_then(|(q, uri)| Some((one(&mut all, q)?, uri)));
            if let Some((printer, uri)) = one {
                uri.clone_into(&mut printer.uri);
            }
        } else if let Some(queue) = line.strip_prefix("system default destination: ") {
            if let Some(printer) = one(&mut all, queue) {
                printer.first = true;
            }
        } else if let Some(printer) = all.last_mut() {
            detail(printer, line.trim());
        }
    }
    all
}

fn one<'a>(all: &'a mut [Printer], queue: &str) -> Option<&'a mut Printer> {
    all.iter_mut().find(|printer| printer.queue == queue.trim())
}

fn detail(printer: &mut Printer, line: &str) {
    if let Some(name) = line.strip_prefix("Description: ") {
        name.clone_into(&mut printer.name);
    } else if let Some(alerts) = line.strip_prefix("Alerts: ") {
        alerts.clone_into(&mut printer.alerts);
    }
}

impl Printer {
    /// What is said below its name: a problem and what to do, or that all is well.
    pub fn about(&self) -> String {
        const PROBLEMS: [(&str, &str); 9] = [
            ("media-empty", "It is out of paper"),
            ("media-needed", "It is out of paper"),
            ("media-jam", "Paper is stuck in it"),
            ("door-open", "Its door is open"),
            ("cover-open", "Its cover is open"),
            ("toner-empty", "It is out of toner"),
            ("marker-supply-empty", "It is out of ink"),
            ("offline", "It does not answer. Check that it is on"),
            ("connecting-to-device", "Connecting to it"),
        ];
        let problem = PROBLEMS.iter().find(|(word, _)| self.alerts.contains(word));
        let said = match problem {
            Some((_, said)) => said,
            None if !self.on => "It is paused",
            None => "Ready",
        };
        let first = if self.first { "Used first. " } else { "" };
        format!("{first}{said}")
    }
}

/// Read `lpstat -o` and keep the documents of one person.
pub fn jobs(said: &str, person: &str) -> Vec<Job> {
    let job = |line: &str| {
        let mut words = line.split_whitespace();
        let (id, owner) = (words.next()?, words.next()?);
        let (queue, _) = id.rsplit_once('-').filter(|_| owner == person)?;
        Some(Job {
            id: id.to_owned(),
            queue: queue.to_owned(),
        })
    };
    said.lines().filter_map(job).collect()
}

/// `HP\032LaserJet` becomes "HP LaserJet": three digits are one byte.
fn unescape(text: &str) -> String {
    let (mut out, mut rest) = (Vec::new(), text.as_bytes());
    while let Some((&first, after)) = rest.split_first() {
        let digits = after.get(..3).and_then(|d| std::str::from_utf8(d).ok());
        let byte = digits.and_then(|d| d.parse().ok());
        rest = match (first, byte) {
            (b'\\', Some(byte)) => {
                out.push(byte);
                &after[3..]
            }
            (b'\\', None) if !after.is_empty() => {
                out.push(after[0]);
                &after[1..]
            }
            _ => {
                out.push(first);
                after
            }
        };
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Read `avahi-browse --resolve --parsable --no-db-lookup` for `_ipps._tcp` and `_ipp._tcp`.
///
/// A printer that offers both is taken once, over the encrypted connection.
pub fn network(said: &str) -> Vec<Near> {
    let mut all: Vec<Near> = said.lines().filter_map(announced).collect();
    all.sort_by(|a, b| {
        (&a.name, !a.uri.starts_with("ipps")).cmp(&(&b.name, !b.uri.starts_with("ipps")))
    });
    all.dedup_by(|a, b| a.name == b.name);
    all
}

/// One of the details that a printer says of itself. Empty when it does not say it.
fn told<'a>(details: &'a str, key: &str) -> &'a str {
    let all = details.trim_matches('"').split("\" \"");
    let found = all
        .filter_map(|d| d.split_once('='))
        .find(|(k, _)| *k == key);
    found.map(|(_, value)| value).unwrap_or_default()
}

/// Where a printer listens, or the usual place. None when there are signs in it that no address should have.
fn path(said: &str) -> Option<&str> {
    let path = said.trim_start_matches('/');
    let safe = |c: char| c.is_ascii_alphanumeric() || "/._-".contains(c);
    let path = if path.is_empty() { "ipp/print" } else { path };
    path.chars().all(safe).then_some(path)
}

fn announced(line: &str) -> Option<Near> {
    let parts: Vec<_> = line.splitn(10, ';').collect();
    let &["=", _, "IPv4", name, kind, _, _, address, port, details] = parts.as_slice() else {
        return None;
    };
    let scheme = match kind {
        "_ipps._tcp" => "ipps",
        "_ipp._tcp" => "ipp",
        _ => return None,
    };
    let address: std::net::Ipv4Addr = address.parse().ok()?;
    let port: u16 = port.parse().ok()?;
    let path = path(told(details, "rp"))?;
    let formats = told(details, "pdl").to_lowercase();
    let own = ["image/urf", "image/pwg-raster", "application/pdf"];
    Some(Near {
        name: unescape(name),
        place: told(details, "note").to_owned(),
        uri: format!("{scheme}://{address}:{port}/{path}"),
        cable: false,
        ready: own.iter().any(|format| formats.contains(format)),
    })
}

/// Read `ipp-usb status`: the printers on a cable.
pub fn cable(said: &str) -> Vec<Near> {
    let printer = |line: &str| {
        let (before, model) = line.split_once('"')?;
        let port: u16 = before.split_whitespace().last()?.parse().ok()?;
        Some(Near {
            name: model.trim_end().trim_end_matches('"').to_owned(),
            place: String::new(),
            uri: format!("ipp://localhost:{port}/ipp/print"),
            cable: true,
            ready: true,
        })
    };
    said.lines().filter_map(printer).collect()
}

impl Near {
    /// Whether it is set up already.
    pub fn known(&self, printers: &[Printer]) -> Known {
        if printers.iter().any(|p| p.uri == self.uri) {
            return Known::Here;
        }
        let same = printers.iter().find(|p| p.name == self.name);
        match same {
            Some(_) => Known::Moved,
            None => Known::New,
        }
    }

    /// What is said below its name.
    pub fn about(&self, known: Known) -> String {
        let way = if self.cable {
            "On a USB cable"
        } else {
            "On your network"
        };
        let place = if self.place.is_empty() {
            String::new()
        } else {
            format!(", {}", self.place)
        };
        let more = match known {
            Known::Moved => ". Its address has changed",
            _ if !self.ready => {
                ". It only prints with a program from its maker, which Beonux cannot use"
            }
            _ => "",
        };
        format!("{way}{place}{more}")
    }
}

/// A name for commands. A printer of the same name keeps the one it has.
pub fn queue(name: &str, printers: &[Printer]) -> String {
    if let Some(printer) = printers.iter().find(|p| p.name == name) {
        return printer.queue.clone();
    }
    let plain = |c: char| if c.is_ascii_alphanumeric() { c } else { ' ' };
    let words: String = name.chars().map(plain).collect();
    let words: Vec<_> = words.split_whitespace().collect();
    let base: String = words.join("_").chars().take(100).collect();
    let base = if base.is_empty() {
        "Printer".to_owned()
    } else {
        base
    };
    let free = |queue: &String| {
        printers
            .iter()
            .all(|p| !p.queue.eq_ignore_ascii_case(queue))
    };
    let more = (2..).map(|n| format!("{base}_{n}"));
    std::iter::once(base.clone())
        .chain(more)
        .find(free)
        .unwrap_or(base)
}

/// The words for `lpadmin` that set a printer up. It says itself what it can do.
pub fn add(queue: &str, name: &str, place: &str, uri: &str) -> Vec<String> {
    let words = [
        "-p",
        queue,
        "-D",
        name,
        "-L",
        place,
        "-v",
        uri,
        "-E",
        "-m",
        "everywhere",
    ];
    words.map(str::to_owned).to_vec()
}

/// Letters have visible steps below this many dots to an inch.
const SHARP: u32 = 600;

/// The words for `lpadmin` that make letters sharp. None if they are, or if the printer cannot do better.
///
/// `said` is what the print service knows about the printer, its PPD file. "Normal" is only 300 dots to an inch
/// on some printers. "High" costs time and ink, so it is taken for those alone.
pub fn sharpen(queue: &str, said: &str) -> Option<[String; 4]> {
    let (normal, high) = (dots(said, "Normal")?, dots(said, "High")?);
    (normal < SHARP && high > normal)
        .then(|| ["-p", queue, "-o", "cupsPrintQuality=High"].map(str::to_owned))
}

/// How many dots to an inch a quality has, the fewer of the two directions.
fn dots(said: &str, quality: &str) -> Option<u32> {
    let start = format!("*cupsPrintQuality {quality}: ");
    let line = said.lines().find_map(|line| line.strip_prefix(&start))?;
    let (_, size) = line.split_once("HWResolution[")?;
    let (size, _) = size.split_once(']')?;
    size.split(' ').filter_map(|dots| dots.parse().ok()).min()
}

/// Where a printer with this address may be reached, the encrypted way first.
pub fn at(address: &str) -> Result<[String; 2], String> {
    let address = address.trim();
    let fits = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    let starts = address.starts_with(|c: char| c.is_ascii_alphanumeric());
    if !starts || address.len() > 253 || !address.chars().all(fits) {
        return Err(
            "Type an address such as 192.168.1.40, or the name of the printer on your network."
                .to_owned(),
        );
    }
    Ok(["ipps", "ipp"].map(|scheme| format!("{scheme}://{address}/ipp/print")))
}

/// Say why the print service refused, from what `lpadmin` wrote.
pub fn refusal(said: &str) -> String {
    let said = said.to_lowercase();
    let known = [
        (
            "forbidden",
            "Only an administrator of this computer can change its printers.",
        ),
        (
            "unauthorized",
            "Only an administrator of this computer can change its printers.",
        ),
        (
            "unable to connect to server",
            "The print service did not answer. Restart the computer and try again.",
        ),
    ];
    let found = known.iter().find(|(word, _)| said.contains(word));
    let other =
        "The printer did not answer. Check that it is on and on the same network, and try again.";
    found.map_or(other, |(_, reason)| reason).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LPSTAT: &str = "printer HP_LaserJet is idle.  enabled since Sun Dec 27 16:25:49 2026\n\
        \tForm mounted:\n\tDescription: HP LaserJet 200 (Study)\n\tAlerts: none\n\tLocation: Study\n\
        printer Den disabled since Sun Dec 27 16:25:49 2026 -\n\tPaused\n\tDescription: Den\n\tAlerts: paused\n\
        printer Attic now printing Attic-3.  enabled since Sun\n\tDescription: Attic\n\tAlerts: media-empty-error\n\
        device for HP_LaserJet: ipps://10.77.0.2:631/ipp/print\ndevice for Den: ipp://10.0.0.9:631/ipp/print\n\
        system default destination: HP_LaserJet\n";
    const FOUND: &str = "+;vprt;IPv4;HP\\032LaserJet\\032200\\032\\040Study\\041;_ipps._tcp;local\n\
        =;vprt;IPv4;HP\\032LaserJet\\032200\\032\\040Study\\041;_ipp._tcp;local;o.local;10.77.0.2;631;\"note=Study\" \"pdl=image/pwg-raster,image/urf\" \"rp=ipp/print\"\n\
        =;vprt;IPv4;HP\\032LaserJet\\032200\\032\\040Study\\041;_ipps._tcp;local;o.local;10.77.0.2;631;\"note=Study\" \"pdl=image/pwg-raster,image/urf\" \"rp=ipp/print\"\n\
        =;vprt;IPv4;Old\\032One;_ipp._tcp;local;p.local;10.77.0.3;631;\"pdl=application/postscript\" \"rp=printers/old\"\n\
        =;vprt;IPv4;Bad;_ipp._tcp;local;p.local;10.77.0.4;631;\"rp=a b?c\"\n\
        =;vprt;IPv4;Worse;_ipp._tcp;local;p.local;-o evil;631;\"rp=ipp/print\"\n";

    #[test]
    fn printers_say_their_name_and_what_is_wrong() {
        let all = read(LPSTAT);
        let said: Vec<_> = all.iter().map(|p| (p.name.as_str(), p.about())).collect();
        assert_eq!(
            said[0],
            ("HP LaserJet 200 (Study)", "Used first. Ready".to_owned())
        );
        assert_eq!(said[1], ("Den", "It is paused".to_owned()));
        assert_eq!(said[2], ("Attic", "It is out of paper".to_owned()));
        assert_eq!(all[0].uri, "ipps://10.77.0.2:631/ipp/print");
        assert!(read("lpstat: No destinations added.\n").is_empty());
    }

    #[test]
    fn a_printer_near_is_shown_once_and_encrypted() {
        let near = network(FOUND);
        let said: Vec<_> = near.iter().map(|n| (n.name.as_str(), n.ready)).collect();
        assert_eq!(
            said,
            [("HP LaserJet 200 (Study)", true), ("Old One", false)]
        );
        assert_eq!(near[0].uri, "ipps://10.77.0.2:631/ipp/print");
        assert_eq!(near[0].about(Known::New), "On your network, Study");
        assert!(near[1].about(Known::New).contains("from its maker"));
    }

    #[test]
    fn a_printer_with_a_new_address_is_the_same_printer() {
        let printers = read(LPSTAT);
        let mut near = network(FOUND).remove(0);
        assert_eq!(near.known(&printers), Known::Here);
        near.uri = "ipps://10.77.0.8:631/ipp/print".to_owned();
        assert_eq!(near.known(&printers), Known::Moved);
        assert_eq!(queue(&near.name, &printers), "HP_LaserJet");
        near.name = "Other".to_owned();
        assert_eq!(near.known(&printers), Known::New);
    }

    #[test]
    fn a_name_for_commands_is_plain_and_free() {
        let printers = read(LPSTAT);
        assert_eq!(queue("Brother (Büro) #2", &[]), "Brother_B_ro_2");
        assert_eq!(queue("den", &printers), "den_2");
        assert_eq!(queue("打印机", &[]), "Printer");
        assert!(queue("-x -o raw", &[]).starts_with('x'));
    }

    #[test]
    fn cables_and_addresses_are_read() {
        let said = "ipp-usb daemon: running\nipp-usb devices:\n Num  Device              Vndr:Prod  Port  Model\n   1. Bus 001 Device 003  03f0:1234  60000 \"HP OfficeJet\"\n      status: OK\n   2. Bus 001 Device 004  04a9:1234  -     \"Canon\"\n";
        let all = cable(said);
        assert_eq!(all.len(), 1);
        assert_eq!(
            (all[0].name.as_str(), all[0].uri.as_str()),
            ("HP OfficeJet", "ipp://localhost:60000/ipp/print")
        );
        assert_eq!(
            at(" 192.168.1.40 ").unwrap()[1],
            "ipp://192.168.1.40/ipp/print"
        );
        for wrong in ["", "-x", "a b", "a/b", "http://a"] {
            assert!(at(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn letters_are_sharp_and_ink_is_not_wasted() {
        let ppd = |normal, high| {
            format!(
                "*DefaultcupsPrintQuality: Normal\n\
                *cupsPrintQuality Normal: \"<</HWResolution[{normal}]>>setpagedevice\"\n\
                *cupsPrintQuality High: \"<</HWResolution[{high}]>>setpagedevice\"\n\
                *cupsPrintQuality High *ColorModel Gray\n"
            )
        };
        let words = sharpen("Den", &ppd("300 300", "1200 1200")).unwrap();
        assert_eq!(words, ["-p", "Den", "-o", "cupsPrintQuality=High"]);
        assert!(sharpen("Den", &ppd("600 300", "600 600")).is_some());
        for (normal, high) in [("600 600", "1200 1200"), ("300 300", "300 300")] {
            assert_eq!(sharpen("Den", &ppd(normal, high)), None);
        }
        assert_eq!(sharpen("Den", "HTTP/1.0 404 Not Found\n"), None);
    }

    #[test]
    fn only_your_own_documents_are_listed() {
        let said = "HP_LaserJet-1  nobody  1024 Sun\nHP-Laser-12  ada  1024 Sun\n";
        let all = jobs(said, "ada");
        assert_eq!(
            all,
            [Job {
                id: "HP-Laser-12".into(),
                queue: "HP-Laser".into()
            }]
        );
        assert!(refusal("lpadmin: Forbidden").contains("administrator"));
    }
}
