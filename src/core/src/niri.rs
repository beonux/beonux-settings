//! Talk to niri over its own socket. Each request is one line of JSON.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use crate::json::{self, Value};
use crate::troubles::{step, step_after};

/// The request that lists the displays.
pub const OUTPUTS: &str = "\"Outputs\"";

/// The largest answer accepted. A list of displays is a few kilobytes.
const LIMIT: u64 = 4 << 20;

/// How long niri may take to answer.
const TIME: Duration = Duration::from_secs(3);

/// Send one request and return what niri answered.
pub fn ask(socket: &Path, request: &str) -> Result<Value, String> {
    let line = exchange(socket, request)
        .map_err(|e| format!("The window manager did not answer. {}", step_after(&e)))?;
    reply(&line)
}

fn exchange(socket: &Path, request: &str) -> std::io::Result<String> {
    let stream = UnixStream::connect(socket)?;
    let mut line = String::new();
    let limits = stream.set_read_timeout(Some(TIME));
    limits
        .and_then(|()| stream.set_write_timeout(Some(TIME)))
        .and_then(|()| writeln!(&stream, "{request}"))
        .and_then(|()| BufReader::new((&stream).take(LIMIT)).read_line(&mut line))
        .map(|_| line)
}

/// Take the answer out of `{"Ok": …}`, or the reason out of `{"Err": …}`.
fn reply(line: &str) -> Result<Value, String> {
    let value = json::parse(line)?;
    if let Some(reason) = value.get("Err").and_then(Value::text) {
        return Err(format!("The window manager refused it. {}", step(reason)));
    }
    let answer = value.get("Ok").cloned();
    answer.ok_or_else(|| "The window manager gave an answer without a result.".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    /// Answer one request with `answer` and return what was asked.
    fn serve(name: &str, answer: &'static str) -> (Result<Value, String>, String) {
        let path = std::env::temp_dir().join(format!("bx-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut asked = String::new();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            reader.read_line(&mut asked).unwrap();
            stream.write_all(answer.as_bytes()).unwrap();
            asked
        });
        let got = ask(&path, OUTPUTS);
        std::fs::remove_file(&path).unwrap();
        (got, server.join().unwrap())
    }

    #[test]
    fn asks_on_one_line_and_returns_the_result() {
        let (got, asked) = serve("ok", "{\"Ok\":{\"Outputs\":{}}}\n");
        assert_eq!(asked, "\"Outputs\"\n");
        assert!(got.unwrap().get("Outputs").is_some());
    }

    #[test]
    fn passes_on_the_reason_of_a_refusal() {
        assert_eq!(
            serve("no", "{\"Err\":\"no such mode\"}\n").0,
            Err("The window manager refused it. Try again. If it happens again, restart the computer.".into())
        );
        assert!(serve("odd", "{}\n").0.is_err());
        assert!(serve("empty", "").0.is_err());
    }

    #[test]
    fn says_so_when_niri_is_not_there() {
        let error = ask(Path::new("/nonexistent/niri"), OUTPUTS).unwrap_err();
        assert!(error.starts_with("The window manager did not answer"));
    }
}
