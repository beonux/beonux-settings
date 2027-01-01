//! Programs that a person can add with one press. None of them is in Beonux.

/// Where a program comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The app store, under this name.
    Store(&'static str),
    /// A file of its maker: the name of the app, the address up to the processor, and the SHA-256 for
    /// Intel and AMD, and for ARM. Another file under the same address is refused.
    File(&'static str, &'static str, [&'static str; 2]),
    /// A command for the terminal, which mise keeps in the person's own folder.
    Command(&'static str),
}

/// One program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Program {
    /// Its name.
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
    name: &'static str,
    megabytes: u32,
    about: &'static str,
    source: Source,
) -> Program {
    Program {
        name,
        about,
        megabytes,
        source,
    }
}

/// Every program, in the order shown: apps with a window first.
pub const PROGRAMS: [Program; 10] = [
    program(
        "WordCraft",
        115,
        "Letters and long texts. An early version.",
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
        "GridCraft",
        45,
        "Tables and sums. An early version.",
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
        "DeckCraft",
        90,
        "Slides. An early version.",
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
        "PdfCraft",
        112,
        "Change PDF files. An early version.",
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
        "RustDesk",
        38,
        "Use another computer from here, or let somebody use this one. Its maker’s servers connect the two.",
        Source::Store("com.rustdesk.RustDesk"),
    ),
    program(
        "Zed",
        106,
        "Write code. Its parts take 2\u{a0}GB more.",
        Source::Store("dev.zed.Zed"),
    ),
    program(
        "Helix",
        17,
        "Write code in the terminal. In a new terminal, type hx.",
        Source::Command("helix"),
    ),
    program(
        "Nushell",
        100,
        "A shell that answers in tables. In a new terminal, type nu.",
        Source::Command("nushell"),
    ),
    program(
        "Zellij",
        37,
        "Several terminals in one window. In a new terminal, type zellij.",
        Source::Command("zellij"),
    ),
    program(
        "Atuin",
        21,
        "Find a command that you typed before. In a new terminal, press Ctrl+R.",
        Source::Command("atuin"),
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

/// `unuse` alone leaves the program on the disk, and its command with an error of mise.
const TAKE_AWAY: &str = r#"mise unuse --global "$1" && mise uninstall --all --yes "$1""#;

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|&word| word.to_owned()).collect()
}

impl Program {
    /// Its name for commands.
    pub fn id(&self) -> &'static str {
        match self.source {
            Source::Store(id) | Source::File(id, _, _) | Source::Command(id) => id,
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
            // Without the setting mise keeps the archive too, also when the program is gone.
            Source::Command(name) => words(&[
                "--setenv=MISE_DOWNLOAD_CACHE=0",
                "mise",
                "use",
                "--global",
                "--yes",
                name,
            ]),
        });
        all
    }

    /// The words for `sh` that take it away again.
    pub fn remove(&self) -> Vec<String> {
        let job = match self.source {
            Source::Command(_) => TAKE_AWAY,
            Source::Store(_) | Source::File(..) => TAKE_APP_AWAY,
        };
        words(&["-c", job, "sh", self.id()])
    }
}

/// What a person reads who takes an app away that still runs.
pub const STILL_RUNS: &str = "This app is still running. Close it, and its symbol in the bar if it has one. Then press Remove again.";

/// Whether this app runs, from `flatpak ps --columns=application:f`. Flatpak would only set the files of an open app
/// aside, more than 1 GB with the shared parts, and could not take it away the next time.
pub fn is_running(program: &Program, open: &str) -> bool {
    !matches!(program.source, Source::Command(_))
        && open.lines().any(|id| id.trim() == program.id())
}

/// What each program is doing: from `flatpak list`, `mise ls --global --installed`, and what `systemctl show`
/// says of every job, in the order of the programs.
pub fn states(apps: &str, commands: &str, jobs: &str) -> [State; 10] {
    let mut jobs = jobs.lines().filter(|line| !line.is_empty());
    PROGRAMS.map(|program| {
        let list = match program.source {
            Source::Command(_) => commands,
            _ => apps,
        };
        state(program.id(), list, jobs.next())
    })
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
        let (_, zed) = find("Zed");
        assert!(zed.install("x86_64").contains(&"--system".to_owned()));
        let (_, zellij) = find("Zellij");
        assert!(zellij.remove()[1].contains("mise uninstall --all"));
        let words = zellij.install("x86_64");
        assert_eq!(words[4..6], ["--setenv=MISE_DOWNLOAD_CACHE=0", "mise"]);
    }

    #[test]
    fn an_app_that_is_open_is_known_by_its_whole_name() {
        let (_, zed) = find("Zed");
        let (_, helix) = find("Helix");
        assert!(is_running(&zed, "org.example.App\ndev.zed.Zed\n"));
        assert!(!is_running(&zed, "dev.zed.Zed.Helper\n") && !is_running(&zed, ""));
        assert!(!is_running(&helix, "helix\n"), "no app of Flatpak");
        assert_ne!(
            crate::texts::Language::new("fr_FR.UTF-8").say(STILL_RUNS),
            STILL_RUNS
        );
    }

    #[test]
    fn a_program_shows_what_it_does_now() {
        let none = states("", "", "");
        assert_eq!(none, [State::Missing; 10]);
        let words = PROGRAMS.map(|program| match program.name {
            "Zed" => "active",
            "Helix" => "failed",
            _ => "inactive",
        });
        let jobs = words.join("\n\n");
        let now = states("dev.zed.Zed\tZed\n", "nushell  0.118.0\n", &jobs);
        let state = |name| now[find(name).0];
        assert_eq!(state("Zed"), State::Loading);
        assert_eq!(state("Helix"), State::Failed);
        assert_eq!(state("Nushell"), State::There);
        assert_eq!(state("Atuin"), State::Missing);
        let there = states("", "helix  25.07.1\n", &jobs);
        assert_eq!(there[find("Helix").0], State::There);
    }

    #[test]
    fn a_program_is_what_its_line_says() {
        let zed = find("Zed").1;
        let same = program(zed.name, zed.megabytes, zed.about, zed.source);
        assert_eq!((same.name, same.megabytes), ("Zed", zed.megabytes));
    }
}
