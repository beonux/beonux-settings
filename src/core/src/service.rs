//! The service of the desktop, which knows networks and Bluetooth.
//!
//! It listens on a socket of this session. One line of JSON is asked and one is
//! answered, after a line in which the service says what it can do.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::json::{self, quote, Value};
use crate::troubles;

/// The longest answer read. The list of a busy place is far below it.
const MOST: u64 = 4 * 1024 * 1024;

/// The reason when the service has no such part, because the computer has nothing for it.
pub const MISSING: &str = "This computer has nothing that can do this.";

/// What goes with a request.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Detail<'a> {
    /// A text, such as the name of a network.
    Text(&'a str),
    /// On or off.
    Switch(bool),
}

/// Write a request.
pub fn request(method: &str, details: &[(&str, Detail)]) -> String {
    let write = |(name, detail): &(&str, Detail)| {
        let value = match detail {
            Detail::Text(text) => quote(text),
            Detail::Switch(on) => on.to_string(),
        };
        format!("{}:{value}", quote(name))
    };
    let details: Vec<_> = details.iter().map(write).collect();
    let method = quote(method);
    let details = details.join(",");
    format!("{{\"id\":1,\"method\":{method},\"params\":{{{details}}}}}")
}

/// Read an answer. The error is the reason the service gives.
pub fn answer(line: &str) -> Result<Value, String> {
    let Ok(answer) = json::parse(line.trim()) else {
        return Err("The desktop gave an answer that cannot be read.".to_owned());
    };
    match answer.get("error").and_then(Value::text) {
        Some(reason) if reason.ends_with("not initialized") => Err(MISSING.to_owned()),
        Some(reason) => Err(troubles::told(reason)),
        None => Ok(answer.get("result").cloned().unwrap_or(Value::Null)),
    }
}

/// Find the socket: the one of this session if it is named, else the one in the folder of the session.
pub fn socket(named: Option<PathBuf>, folder: &Path) -> Option<PathBuf> {
    if named.as_ref().is_some_and(|path| path.exists()) {
        return named;
    }
    let entries = std::fs::read_dir(folder).ok()?.flatten();
    let paths = entries.map(|entry| entry.path());
    let mut found: Vec<_> = paths
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(is_ours)
        })
        .collect();
    found.sort();
    found.pop()
}

/// Whether a file with this name is a socket of the desktop.
fn is_ours(name: &str) -> bool {
    ["dms", "danklinux"].iter().any(|id| {
        let rest = name.strip_prefix(id).and_then(|r| r.strip_suffix(".sock"));
        rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    })
}

/// Ask the service, and wait for its answer no longer than this for each step.
pub fn ask(socket: &Path, request: &str, patience: Duration) -> Result<Value, String> {
    let silent = |_| "The desktop did not answer.".to_owned();
    let stream = UnixStream::connect(socket).map_err(silent)?;
    let mut lines = BufReader::new(&stream).take(MOST);
    let (mut greeting, mut line) = (String::new(), String::new());
    let limits = stream.set_read_timeout(Some(patience));
    limits
        .and_then(|()| stream.set_write_timeout(Some(patience)))
        .and_then(|()| lines.read_line(&mut greeting))
        .and_then(|_| writeln!(&stream, "{request}"))
        .and_then(|()| lines.read_line(&mut line))
        .map_err(silent)?;
    if line.is_empty() {
        return Err("The desktop did not answer.".to_owned());
    }
    answer(&line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    #[test]
    fn a_request_cannot_be_broken_by_a_name() {
        let details = [
            ("ssid", Detail::Text("a\"},{\\ é")),
            ("autoconnect", Detail::Switch(true)),
        ];
        let read = json::parse(&request("network.wifi.connect", &details)).unwrap();
        assert_eq!(
            read.get("method").and_then(Value::text),
            Some("network.wifi.connect")
        );
        let with = read.get("params").unwrap();
        assert_eq!(with.get("ssid").and_then(Value::text), Some("a\"},{\\ é"));
        assert_eq!(with.get("autoconnect"), Some(&Value::Bool(true)));
    }

    #[test]
    fn an_answer_is_a_result_or_a_reason() {
        let got = answer("{\"id\":1,\"result\":{\"powered\":true}}\n").unwrap();
        assert_eq!(got.get("powered"), Some(&Value::Bool(true)));
        assert_eq!(answer("{\"id\":1}"), Ok(Value::Null));
        assert_eq!(
            answer("{\"id\":1,\"error\":\"no WiFi device\"}"),
            Err(
                "This did not work. Try again. If it happens again, restart the computer."
                    .to_owned()
            )
        );
        assert!(answer("Hello").is_err());
        let gone = "{\"id\":1,\"error\":\"bluetooth manager not initialized\"}";
        assert_eq!(answer(gone), Err(MISSING.to_owned()));
    }

    #[test]
    fn the_socket_is_found_and_asked_after_its_greeting() {
        let folder = std::env::temp_dir().join(format!("beonux-service-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("danklinux-7.sock");
        assert_eq!(socket(None, &folder), None);
        let listener = UnixListener::bind(&path).unwrap();
        std::fs::write(folder.join("dmsx.sock"), "").unwrap();
        assert_eq!(
            socket(Some(folder.join("gone.sock")), &folder),
            Some(path.clone())
        );
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"{\"apiVersion\":42}\n").unwrap();
            let mut asked = String::new();
            let mut lines = BufReader::new(stream.try_clone().unwrap());
            lines.read_line(&mut asked).unwrap();
            stream
                .write_all(b"{\"id\":1,\"result\":\"yes\"}\n")
                .unwrap();
            asked
        });
        let words = request("bluetooth.getState", &[]);
        let got = ask(&path, &words, Duration::from_secs(5));
        assert_eq!(got, Ok(Value::Text("yes".to_owned())));
        assert_eq!(server.join().unwrap().trim(), words);
        std::fs::remove_dir_all(&folder).unwrap();
        assert!(ask(&path, &words, Duration::from_secs(1)).is_err());
    }

    #[test]
    fn a_desktop_that_says_nothing_is_not_waited_for() {
        let folder = std::env::temp_dir().join(format!("beonux-silent-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("dms.sock");
        let listener = UnixListener::bind(&path).unwrap();
        assert_eq!(
            socket(Some(path.clone()), Path::new("/none")),
            Some(path.clone())
        );
        assert_eq!(socket(None, &folder.join("none")), None);
        let silent = Err("The desktop did not answer.".to_owned());
        // Nobody takes the call.
        assert_eq!(ask(&path, "{}", Duration::from_millis(50)), silent);
        // Somebody does, and hangs up after the greeting.
        let server = std::thread::spawn(move || {
            let _unanswered = listener.accept().unwrap();
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"{}\n").unwrap();
            let mut asked = String::new();
            BufReader::new(&stream).read_line(&mut asked).unwrap();
        });
        assert_eq!(ask(&path, "{}", Duration::from_secs(5)), silent);
        server.join().unwrap();
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
