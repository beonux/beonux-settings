//! Programs that a person can add with one press. None of them is in Beonux.

/// Where a program comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The app store, under this name.
    Store(&'static str),
    /// A file of its maker: the name of the app, the address up to the processor, and the SHA-256 for
    /// Intel and AMD, and for ARM. Another file under the same address is refused.
    File(&'static str, &'static str, [&'static str; 2]),
}

/// One program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    /// What a person looks for, such as Documents.
    pub title: &'static str,
    /// The name that its maker gave it.
    pub name: &'static str,
    /// What a person does with it.
    pub about: &'static str,
    /// What it loads, in megabytes.
    pub megabytes: u32,
    /// Where it comes from.
    pub source: Source,
}

/// What a program is doing now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Not on this computer.
    Missing,
    /// On its way.
    Loading,
    /// The last try did not work.
    Failed,
    /// Ready to use.
    There,
}

const fn program(
    (title, name): (&'static str, &'static str),
    megabytes: u32,
    about: &'static str,
    source: Source,
) -> Program {
    Program {
        title,
        name,
        about,
        megabytes,
        source,
    }
}

/// How many of them are for the office. They stand first.
pub const OFFICE: usize = 4;

/// Every program, in the order shown.
pub const PROGRAMS: [Program; 5] = [
    program(
        ("Documents", "WordCraft"),
        115,
        "Letters and long texts, with WordCraft, an early version.",
        Source::File(
            "ai.storyteller.wordcraft",
            "https://github.com/storytold/wordcraft/releases/download/v0.22.0/wordcraft-0.22.0-linux-",
            [
                "4e072f5bf6b2c6400d768fd5d518ecf50b4479cb5ce1de77d3283d0014cbde89",
                "5399d59bfc628b45c12a948353c0a915b4710e8d2f714c3c6745f84c6aa04f47",
            ],
        ),
    ),
    program(
        ("Spreadsheets", "GridCraft"),
        45,
        "Tables and sums, with GridCraft, an early version.",
        Source::File(
            "ai.storyteller.gridcraft",
            "https://github.com/storytold/gridcraft/releases/download/v0.20.0/gridcraft-0.20.0-linux-",
            [
                "6228f93d8452f2d52fa341d05c85747ae16d5997c8328a1dd1d05dbdf028ff8c",
                "b17a12bc82a1f0d0d208ac40f4bc3d4f00c2982e429d58f954347eacda055e2e",
            ],
        ),
    ),
    program(
        ("Presentations", "DeckCraft"),
        90,
        "Slides to show, with DeckCraft, an early version.",
        Source::File(
            "ai.storyteller.deckcraft",
            "https://github.com/storytold/deckcraft/releases/download/v0.21.0/deckcraft-0.21.0-linux-",
            [
                "12c277b36a5a900fb13dcbdd4b6c2c4f5dc1388a53c429261e4876d61076e7b3",
                "1261cecd7f5afe3a085ae953d203bc4a52d31ebeb9e4687dbfc1314cdd907d0e",
            ],
        ),
    ),
    program(
        ("Edit PDFs", "PdfCraft"),
        112,
        "Change PDF files, with PdfCraft, an early version.",
        Source::File(
            "ai.storyteller.pdfcraft",
            "https://github.com/storytold/pdfcraft/releases/download/v0.23.2/pdfcraft-0.23.2-linux-",
            [
                "ca9def9327b0ea24760aec2af06dab297b278bc245cad43026eb4b2a476a6475",
                "88d4e8b44480738f242aeeaecc47e0235159599704b7d346697bba7171cf3906",
            ],
        ),
    ),
    program(
        ("Remote Desktop", "RustDesk"),
        38,
        "Use another computer from here, or let somebody use this one, with RustDesk. Its maker’s servers connect the two.",
        Source::Store("com.rustdesk.RustDesk"),
    ),
];

/// Load a file, compare it, and only then install it. Nothing of it stays behind, and what a power cut left goes at
/// the next one. Flatpak takes a name without the
/// ending for that of an app, and lets nobody but an administrator add the source of a file for everybody.
pub const FETCH: &str = r#"set -eu
mkdir -p "$HOME/.cache"
find "$HOME/.cache" -maxdepth 1 -name "beonux-more.*" -mtime +0 -delete || true
file=$(mktemp --suffix=.flatpak "$HOME/.cache/beonux-more.XXXXXX")
trap 'rm -f "$file"' EXIT
curl --fail --silent --show-error --location --proto =https --output "$file" "$1"
echo "$2  $file" | sha256sum --check --quiet -
flatpak install --user --noninteractive -y "$file""#;

/// Take an app away, and then the parts that it shared with others, if no other app needs them: they can be more
/// than 1 GB. While another app is on its way its parts are there before it, and would look unused. They stay until
/// the next time then, and also when Flatpak refuses: the app itself is gone.
pub const TAKE_APP_AWAY: &str = r#"flatpak uninstall --noninteractive -y "$1" || exit
systemctl --user --quiet is-active "beonux-more-*" || flatpak uninstall --unused --noninteractive -y || true"#;

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|&word| word.to_owned()).collect()
}

impl Program {
    /// Its name for commands.
    pub fn id(&self) -> &'static str {
        match self.source {
            Source::Store(id) | Source::File(id, _, _) => id,
        }
    }

    /// The job that loads it. It goes on when the window closes.
    pub fn job(&self) -> String {
        format!("beonux-more-{}.service", self.name.to_lowercase())
    }

    /// The words for `systemd-run` that install it on a computer with this processor. An app from the store is for
    /// everybody: once a person has a file's app of their own, Flatpak asks which of the two stores is meant.
    pub fn install(&self, processor: &str) -> Vec<String> {
        let mut all = words(&["--user", "--quiet", "--unit", &self.job()]);
        all.extend(match self.source {
            Source::Store(id) => words(&[
                "flatpak",
                "install",
                "--system",
                "--noninteractive",
                "-y",
                "flathub",
                id,
            ]),
            Source::File(_, address, sums) => {
                let sum = sums[usize::from(processor == "aarch64")];
                let address = format!("{address}{processor}.flatpak");
                words(&["sh", "-c", FETCH, "sh", &address, sum])
            }
        });
        all
    }

    /// The words for `sh` that take it away again.
    pub fn remove(&self) -> Vec<String> {
        words(&["-c", TAKE_APP_AWAY, "sh", self.id()])
    }
}

/// What a person reads who takes an app away that still runs.
pub const STILL_RUNS: &str = "This app is still running. Close it, and its symbol in the bar if it has one. Then press Remove again.";

/// Whether this app runs, from `flatpak ps --columns=application:f`. Flatpak would only set the files of an open app
/// aside, more than 1 GB with the shared parts, and could not take it away the next time.
pub fn is_running(program: &Program, open: &str) -> bool {
    open.lines().any(|id| id.trim() == program.id())
}

/// What each program is doing: from `flatpak list`, and what `systemctl show`
/// says of every job, in the order of the programs.
pub fn states(apps: &str, jobs: &str) -> [State; 5] {
    let mut jobs = jobs.lines().filter(|line| !line.is_empty());
    PROGRAMS.map(|program| state(program.id(), apps, jobs.next()))
}

/// What one program is doing, from the list that it would stand in and from its job.
fn state(id: &str, list: &str, job: Option<&str>) -> State {
    let there = |line: &str| line.split_whitespace().next() == Some(id);
    // While a job runs, a part of the program may be there already.
    match job {
        Some("active" | "activating" | "deactivating") => State::Loading,
        _ if list.lines().any(there) => State::There,
        Some("failed") => State::Failed,
        _ => State::Missing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(name: &str) -> (usize, Program) {
        let mut all = PROGRAMS.into_iter().enumerate();
        all.find(|(_, program)| program.name == name).unwrap()
    }

    #[test]
    fn a_file_is_the_one_for_the_processor() {
        let (_, grid) = find("GridCraft");
        for (processor, sum) in [("x86_64", "6228f93d"), ("aarch64", "b17a12bc")] {
            let words = grid.install(processor);
            let (address, given) = (&words[words.len() - 2], &words[words.len() - 1]);
            assert!(address.ends_with(&format!("linux-{processor}.flatpak")));
            assert!(given.starts_with(sum) && given.len() == 64);
        }
    }

    #[test]
    fn every_program_can_come_and_go() {
        for program in PROGRAMS {
            let words = program.install("x86_64");
            assert_eq!(words[3], program.job());
            assert!(words.iter().any(|w| w.contains(program.id())) || words[4] == "sh");
            assert_eq!(program.remove().last().unwrap(), program.id());
            assert!(program.megabytes > 0);
        }
    }

    #[test]
    fn the_store_is_the_one_for_everybody() {
        let (_, desk) = find("RustDesk");
        assert!(desk.install("x86_64").contains(&"--system".to_owned()));
    }

    #[test]
    fn an_app_that_is_open_is_known_by_its_whole_name() {
        let (_, desk) = find("RustDesk");
        assert!(is_running(
            &desk,
            "org.example.App\ncom.rustdesk.RustDesk\n"
        ));
        assert!(!is_running(&desk, "com.rustdesk.RustDesk.Helper\n") && !is_running(&desk, ""));
        assert_ne!(
            crate::texts::Language::new("fr_FR.UTF-8").say(STILL_RUNS),
            STILL_RUNS
        );
    }

    #[test]
    fn a_program_shows_what_it_does_now() {
        assert_eq!(states("", ""), [State::Missing; 5]);
        let words = PROGRAMS.map(|program| match program.name {
            "WordCraft" => "active",
            "GridCraft" => "failed",
            _ => "inactive",
        });
        let jobs = words.join("\n\n");
        let apps = "ai.storyteller.wordcraft\tWordCraft\ncom.rustdesk.RustDesk\tRustDesk\n";
        let now = states(apps, &jobs);
        let state = |name| now[find(name).0];
        assert_eq!(state("WordCraft"), State::Loading);
        assert_eq!(state("GridCraft"), State::Failed);
        assert_eq!(state("RustDesk"), State::There);
        assert_eq!(state("DeckCraft"), State::Missing);
        let there = states("ai.storyteller.gridcraft\tGridCraft\n", &jobs);
        assert_eq!(there[find("GridCraft").0], State::There);
    }

    #[test]
    fn a_program_is_named_after_what_a_person_wants_to_do() {
        for (place, it) in PROGRAMS.into_iter().enumerate() {
            let same = program((it.title, it.name), it.megabytes, it.about, it.source);
            assert_eq!(same, it);
            assert_ne!(it.title, it.name);
            assert!(it.about.contains(it.name), "its maker is named too");
            assert_eq!(place < OFFICE, it.name.ends_with("Craft"));
        }
    }
}
