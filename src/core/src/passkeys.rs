//! The passkeys of the person who is signed in, as beonux-passkey keeps them.
//!
//! The service knows the account from the connection. A request is one line, and so is
//! each answer, except for the list: a line with its length, then one line for each passkey.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

/// Where the service listens.
pub const SOCKET: &str = "/run/beonux-passkey/page.sock";

/// The security chip. The service starts only where it is.
pub const CHIP: &str = "/dev/tpmrm0";

/// How long the list may take.
const SOON: Duration = Duration::from_secs(5);

/// How long a person may take to answer. The service gives up after 60 seconds.
const PATIENCE: Duration = Duration::from_secs(90);

/// The most that is read of one answer.
const MOST: u64 = 4 << 20;

/// One passkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passkey {
    /// What the service calls it.
    pub id: String,
    /// When it was made, in seconds since 1970.
    pub made: i64,
    /// The website it signs in to.
    pub website: String,
    /// Whose account it is there. A website may leave it empty.
    pub account: String,
}

/// What the page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// The passkeys, the newest first.
    Kept(Vec<Passkey>),
    /// There are some of an earlier account. An administrator decides about them.
    Earlier,
    /// The service could not read them.
    Failed,
    /// The chip is there, but nobody listens.
    Silent,
    /// This computer has no security chip.
    NoChip,
}

/// Look at the passkeys once.
pub fn look(socket: &Path, chip: &Path) -> State {
    match send(socket, "list", SOON) {
        Ok(answer) => read(answer.take(MOST)).unwrap_or(State::Failed),
        Err(_) if chip.exists() => State::Silent,
        Err(_) => State::NoChip,
    }
}

/// What `change` says when there was nothing to erase.
pub const GONE: &str = "It was already gone.";

/// Ask for a change, and wait for the person's answer. The error is a sentence for them.
pub fn change(socket: &Path, request: &str) -> Result<(), String> {
    let mut said = String::new();
    let answer = send(socket, request, PATIENCE);
    let read = answer.and_then(|answer| answer.take(MOST).read_line(&mut said));
    let reason = match said.trim_end() {
        _ if read.is_err() => "The passkey service did not answer. Try again.",
        "removed" | "kept" | "erased" | "forgotten" => return Ok(()),
        "no" => "Nothing was changed.",
        "away" => "Only the person at the screen can do this.",
        "unknown" => GONE,
        "busy" => "Another question is on the screen. Answer it first.",
        _ => "The passkey service could not do it. Try again.",
    };
    Err(reason.to_owned())
}

fn send(
    socket: &Path,
    request: &str,
    patience: Duration,
) -> std::io::Result<BufReader<UnixStream>> {
    let stream = UnixStream::connect(socket)?;
    let limits = stream.set_read_timeout(Some(patience));
    let sent = limits
        .and_then(|()| stream.set_write_timeout(Some(SOON)))
        .and_then(|()| (&stream).write_all(format!("{request}\n").as_bytes()));
    sent.map(|()| BufReader::new(stream))
}

/// Read the first answer to `list`. Nothing comes back if it is not one.
fn read(mut answer: impl BufRead) -> Option<State> {
    let mut line = || {
        let mut text = String::new();
        answer.read_line(&mut text).ok()?;
        text.strip_suffix('\n').map(str::to_owned)
    };
    let first = line()?;
    if first == "earlier" {
        return Some(State::Earlier);
    }
    let count: usize = first.strip_prefix("passkeys ")?.parse().ok()?;
    // Each line is asked for in turn, so a wrong number reserves no memory.
    let mut kept = Vec::new();
    for _ in 0..count {
        kept.push(passkey(&line()?)?);
    }
    Some(State::Kept(kept))
}

fn passkey(line: &str) -> Option<Passkey> {
    let parts: Vec<&str> = line.split('\t').collect();
    let [id, made, website, account, shown] = parts[..] else {
        return None;
    };
    let small = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
    if id.len() != 64 || !id.bytes().all(small) || website.is_empty() {
        return None;
    }
    let account = if account.is_empty() { shown } else { account };
    Some(Passkey {
        id: id.to_owned(),
        made: made.parse().ok()?,
        website: website.to_owned(),
        account: account.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::thread::JoinHandle;

    fn line(id: &str, rest: &str) -> String {
        format!("{}\t{rest}\n", id.repeat(64))
    }

    /// A service that gives one answer, and says what it was asked.
    fn service(name: &str, answer: Vec<u8>) -> (PathBuf, JoinHandle<String>) {
        let path = std::env::temp_dir().join(format!("bx-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let listener = UnixListener::bind(&path).unwrap();
        let asked = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut said = String::new();
            BufReader::new(&stream).read_line(&mut said).unwrap();
            (&stream).write_all(&answer).unwrap();
            said
        });
        (path, asked)
    }

    #[test]
    fn a_list_is_read_as_it_is_written() {
        let text = [
            "passkeys 2\n",
            &line("a", "1798545812\texample.org\tada\tAda Lovelace"),
            &line("0", "5\tshop.example\t\tAda"),
        ];
        let (path, asked) = service("list", text.concat().into());
        let seen = look(&path, Path::new("/"));
        let kept = [
            ("a", 1_798_545_812, "example.org", "ada"),
            ("0", 5, "shop.example", "Ada"),
        ];
        let kept = kept.map(|(id, made, website, account)| Passkey {
            id: id.repeat(64),
            made,
            website: website.to_owned(),
            account: account.to_owned(),
        });
        assert_eq!(seen, State::Kept(kept.to_vec()));
        assert_eq!(asked.join().unwrap(), "list\n");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn other_answers_are_told_apart() {
        assert_eq!(read(&b"earlier\n"[..]), Some(State::Earlier));
        assert_eq!(read(&b"passkeys 0\n"[..]), Some(State::Kept(Vec::new())));
        let (path, asked) = service("failed", b"failed\n".to_vec());
        assert_eq!(look(&path, Path::new("/")), State::Failed);
        asked.join().unwrap();
        // The file of the socket stays when a service ends: nobody listens behind it. A program that another test
        // starts right now holds the socket until it runs, so this may take a moment.
        let silent = (0..200).any(|_| {
            std::thread::sleep(Duration::from_millis(5));
            look(&path, Path::new("/")) == State::Silent
        });
        assert!(silent);
        assert_eq!(look(&path, Path::new("/nothing/here")), State::NoChip);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_broken_list_is_no_list() {
        let good = line("a", "5\tw.org\tada\tAda");
        for text in [
            String::new(),
            "passkeys 1".to_owned(),
            "passkeys -1\n".to_owned(),
            "passkeys x\n".to_owned(),
            "keys 1\n".to_owned(),
            format!("passkeys 18446744073709551615\n{good}"),
            format!("passkeys 1\n{}", good.trim_end()),
            format!("passkeys 1\n{}", line("A", "5\tw.org\tada\tAda")),
            format!("passkeys 1\n{}", line("aa", "5\tw.org\tada\tAda")),
            format!("passkeys 1\n{}", line("a", "5\t\tada\tAda")),
            format!("passkeys 1\n{}", line("a", "soon\tw.org\tada\tAda")),
            format!("passkeys 1\n{}", line("a", "5\tw.org\tada")),
        ] {
            assert_eq!(read(text.as_bytes()), None, "{text:?}");
        }
        assert_eq!(read(&b"passkeys 1\n\xff\n"[..]), None);
    }

    #[test]
    fn every_answer_to_a_change_is_a_sentence() {
        let said = |answer: &str| {
            let (path, asked) = service("change", answer.as_bytes().to_vec());
            let done = change(&path, "keep earlier");
            assert_eq!(asked.join().unwrap(), "keep earlier\n");
            std::fs::remove_file(path).unwrap();
            done
        };
        for good in ["removed\n", "kept\n", "erased\n", "forgotten\n"] {
            assert_eq!(said(good), Ok(()));
        }
        let mut reasons = Vec::new();
        for bad in ["no\n", "away\n", "unknown\n", "busy\n", "failed\n"] {
            reasons.push(said(bad).unwrap_err());
        }
        reasons.push(change(Path::new("/nothing/here"), "keep earlier").unwrap_err());
        let count = reasons.len();
        reasons.sort();
        reasons.dedup();
        assert_eq!(reasons.len(), count);
        // A service that hangs up has not done it.
        assert_eq!(said(""), said("failed\n"));
    }
}
