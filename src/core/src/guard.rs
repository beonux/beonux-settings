//! Put a display back when nobody keeps its new settings.
//!
//! A wrong display setting can leave a black screen, and then nobody can press
//! a button. So a second process holds the old settings. It puts them back
//! after 15 seconds, or at once when System Settings closes or stops working,
//! unless it is told to keep the new ones.

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::mpsc;
use std::time::Duration;

/// How long someone has to keep a change.
pub const SECONDS: u64 = 15;

/// The word that keeps the new settings.
const KEEP: &str = "keep";

/// The line that ends the list of old settings.
const READY: &str = "ready";

/// Tell the guard how to go back. Each request is one line.
pub fn arm(to: &mut impl Write, back: &[String]) -> std::io::Result<()> {
    for request in back {
        writeln!(to, "{request}")?;
    }
    writeln!(to, "{READY}")?;
    to.flush()
}

/// Tell the guard to keep the new settings.
pub fn keep(to: &mut impl Write) -> std::io::Result<()> {
    writeln!(to, "{KEEP}")?;
    to.flush()
}

/// Wait for a decision and return the requests that go back to the old settings.
///
/// The list is empty when the new settings are kept. It is also empty when the
/// old settings never arrived whole, because then nothing was changed yet.
pub fn wait(from: impl Read + Send + 'static, time: Duration) -> Vec<String> {
    let mut lines = BufReader::new(from).lines().map_while(Result::ok);
    let mut back = Vec::new();
    loop {
        match lines.next() {
            Some(line) if line == READY => break,
            Some(line) => back.push(line),
            None => return Vec::new(),
        }
    }
    let (send, answer) = mpsc::channel();
    std::thread::spawn(move || send.send(lines.next()));
    match answer.recv_timeout(time) {
        Ok(Some(word)) if word == KEEP => Vec::new(),
        _ => back,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    const LONG: Duration = Duration::from_secs(30);

    fn old() -> Vec<String> {
        vec!["one".to_owned(), "two".to_owned()]
    }

    #[test]
    fn new_displays_stay_when_the_person_keeps_them() {
        let mut pipe = Vec::new();
        arm(&mut pipe, &old()).unwrap();
        keep(&mut pipe).unwrap();
        assert!(wait(std::io::Cursor::new(pipe), LONG).is_empty());
    }

    #[test]
    fn goes_back_at_once_when_the_window_is_gone() {
        let mut pipe = Vec::new();
        arm(&mut pipe, &old()).unwrap();
        assert_eq!(wait(std::io::Cursor::new(pipe), LONG), old());
    }

    #[test]
    fn goes_back_when_time_is_up_with_the_window_still_open() {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        arm(&mut ours, &old()).unwrap();
        assert_eq!(wait(theirs, Duration::from_millis(50)), old());
    }

    #[test]
    fn any_other_word_does_not_keep() {
        let pipe = "one\ntwo\nready\nkeep it\n";
        assert_eq!(wait(pipe.as_bytes(), LONG), old());
    }

    #[test]
    fn does_nothing_when_the_old_settings_did_not_arrive_whole() {
        assert!(wait("one\ntw".as_bytes(), LONG).is_empty());
    }

    /// Somebody who listens to so many pieces and then hangs up.
    struct Ear(usize);

    impl Write for Ear {
        fn write(&mut self, piece: &[u8]) -> std::io::Result<usize> {
            let left = self
                .0
                .checked_sub(1)
                .ok_or(std::io::ErrorKind::BrokenPipe)?;
            self.0 = left;
            Ok(piece.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_guard_that_hangs_up_is_noticed_at_every_word() {
        let back = ["old".to_owned()];
        for pieces in 0..4 {
            assert!(arm(&mut Ear(pieces), &back).is_err(), "{pieces}");
        }
        assert!(arm(&mut Ear(4), &back).is_ok());
        assert!(keep(&mut Ear(0)).is_err() && keep(&mut Ear(2)).is_ok());
    }
}
