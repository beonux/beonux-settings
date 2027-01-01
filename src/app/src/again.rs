//! A second start while the first program ends. For a moment the old one still holds the name of the
//! app and answers nobody, and GTK gives up then: no window would come.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::prelude::*;

/// Between two tries. The old program is gone after a few thousandths of a second.
const PAUSE: Duration = Duration::from_millis(50);
/// After so long the other program does not end: it hangs, and waiting does not help.
const LONGEST: Duration = Duration::from_secs(5);

/// Runs the app that `make` builds, and another one while the one before gives its name back.
/// Before that `look` sees to what was left to the one that ends.
/// The app itself ends with the code 1 only where it has a window of its own.
pub fn run(
    make: impl Fn() -> gtk::Application,
    go: impl Fn(&gtk::Application) -> glib::ExitCode,
    look: impl Fn(),
) -> glib::ExitCode {
    let begun = Instant::now();
    loop {
        let app = make();
        // Only the app that holds the name starts up. The others hand their words over and end.
        let is_first = Rc::new(Cell::new(false));
        let own = Rc::clone(&is_first);
        app.connect_startup(move |_| own.set(true));
        let code = go(&app);
        let is_lost = code == glib::ExitCode::FAILURE && !is_first.get();
        if !is_lost || begun.elapsed() > LONGEST {
            return code;
        }
        std::thread::sleep(PAUSE);
        look();
    }
}
