"""Every text of System Settings has a French one, and each setting that a page asks for is in the catalogue."""

import os
import re
import unittest
import zoneinfo
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TABLE = ROOT / "src/core/languages/fr.txt"
CORE = Path(os.environ.get("BEONUX_CORE", ROOT.parent / "beonux-core"))
# A text for people starts with a capital letter, a mark or a gap, and has a small letter or a space.
FOR_PEOPLE = re.compile(r"^(?:[A-Z“][^_/]*[a-z ]|\{\}[ ,.])")
# What programs say to each other, or a person never reads.
NOT_FOR_PEOPLE = re.compile(
    r"""^(?:(?:GET|HWResolution|Description|Alerts|Loader|Mod\+|Ctrl\+|Alt\+|Shift|Flipped|IPv4|Print$|
    Enable|Charge\w+Supported|Charge\w+Enabled|Preshared|Endpoint|Persistent|Allowed|MTU|Listen|Address=|Domains=|
    Super$|High$|Normal\(|Every\ setting\ has|English\ \(|Fran|Deutsch|Espa|
    NameHasOwner$|USER-MANUAL|ReadAll$|\w+_$|Hidden$|MemTotal|Monitor:|Window:|Print\ Screen$)
    |\{\}(?:%|\ \(\{\}\)$|\ (?:pt|ms|Hz|\{\}|×|no-portals$|is\ not\ in\ the\ catalogue)|,\ ?\{\}|\.\ (?:\{\})?$|\.new$|:\ \{\}\ has\ no))""",
    re.VERBOSE,
)

# The program puts these together from two texts.
AREAS = ("Africa", "America", "Antarctica", "Arctic", "Argentina", "Asia", "Atlantic", "Australia", "Europe", "Indian", "North Dakota", "Pacific")
COMPOSED = {
    "{} TB": "TB",
    "{} MB": "MB",
    "{}\u00a0MB": "MB",
    "{}, not connected": "not connected",
    "{}, ready to pair": "ready to pair",
    "{}, connected": "connected",
    "Left of {}": "Left of",
    "Right of {}": "Right of",
    "Above {}": "Above",
    "Below {}": "Below",
    "On a USB cable, {}": "On a USB cable",
    "On your network, {}": "On your network",
    # The parts of the world in the names of time zones.
    **{f"{{}}, {area}": "list-timezones" for area in AREAS},
    # The place that the weather of the desktop starts with, which gives its name.
    "London": "weatherPlace",
}

# The guard for tools is another program. Its reasons come in English, and a person reads them on our page.
OF_THE_GUARD = {
    "{}: a server may not see your whole home, the system's sockets or the guard's own files",
    "{}: there is no such program",
    "{}: No such file or directory (os error 2)",
    "{}: Permission denied (os error 13)",
    "the server has two tools called {}",
    "the server refuses {}",
    "the server's list of tools does not end",
    "the server does not answer",
}

# What beonux-update answers when it changes nothing. The page of the versions shows it.
OF_THE_UPDATE = {
    "A part of this version is missing ({}). Nothing was changed. Choose the version before in the start menu.",
    "Another update is at work. Nothing was changed here. Wait until it has ended.",
    "Another version would still start, so this one is not kept ({}).",
    "It is not known which version this computer started. Nothing was changed.",
    "No update was found. Nothing was changed.",
    "The search for an update did not work. Nothing was changed. Try again later.",
    "The signature of this update is not right. The update was not installed.",
    "The second signature of this update is not right. The update was not installed.",
    "The signatures of this update could not be fetched. The update was not installed. Try again later.",
    "The start file of this version is missing, so it cannot be kept.",
    "The update did not arrive whole, and was not installed. This version stays. Look whether the computer is online, and try again.",
    "The update is installed, but it cannot be tried at the next start. This version stays. Try again.",
    "The version before could not be chosen. This version stays. Choose the other one in the start menu when the computer starts.",
    "The version you use now is not kept yet, so there would be no way back. Keep it first. Nothing was changed.",
    "The way back to this version could not be made sure. The update was not installed.",
    "There is no older version on this computer. Nothing was changed.",
    "There is no room for the update. This version stays. Type sudo beonux-upgrade clean in a terminal, and try again.",
    "This version could not be kept. Restart the computer, and try again.",
}


def places():
    """The places of the time zones, which the table has under a heading of their own."""
    _, _, rest = TABLE.read_text(encoding="utf-8").partition("# The places of the time zones")
    return {line.split(" = ", 1)[0] for line in rest.split("\n\n", 1)[0].splitlines()[1:]}


def texts(path):
    """The texts between quotes in a Rust file, without its tests and comments, and with {} for each gap."""
    # A module of tests in this file, and not one that is in another file.
    source = re.split(r"#\[cfg\(test\)\]\n(?:pub )?mod \w+ \{", path.read_text(encoding="utf-8"), maxsplit=1)[0]
    source = re.sub(r"^\s*//.*$", "", source, flags=re.MULTILINE).replace("'\"'", "' '")
    source = re.sub(r'\.get\("\w+"\)', "", source)  # the name of a field in an answer
    for found in re.finditer(r'"((?:[^"\\]|\\.)*)"', source, re.DOTALL):
        text = re.sub(r"\\\n\s*", "", found[1])
        text = re.sub(r"\\u\{(\w+)\}", lambda sign: chr(int(sign[1], 16)), text)
        yield re.sub(r"\{[^{}]*\}", "{}", text)


def sources():
    """The files that hold texts. The readers and writers of files speak to programs."""
    files = [*(ROOT / "src/app/src").rglob("*.rs"), *(ROOT / "src/core/src").rglob("*.rs"), *(ROOT / "src/share/src").glob("*.rs"), *(ROOT / "src/helper/src").glob("*.rs")]
    return sorted(file for file in files if file.name not in {"entries.rs", "kdl.rs", "json.rs", "texts.rs", "style.rs", "tests.rs", "hits.rs"})


def titles():
    """What the shortcuts of a new account are called on their page."""
    keys = (CORE / "mkosi.extra/usr/share/beonux/niri/config.kdl").read_text(encoding="utf-8")
    return set(re.findall(r'hotkey-overlay-title="([^"]+)"', keys))


def table():
    """English and French."""
    lines = TABLE.read_text(encoding="utf-8").splitlines()
    return dict(line.split(" = ", 1) for line in lines if line and not line.startswith("#"))


def has_gap_for(text, known):
    """Whether the table has the form of this one, as "{} minutes" is of "5 minutes", or its first half."""
    if text in COMPOSED.values() or text.removesuffix(". ") in known:
        return True
    forms = (re.escape(english).replace(r"\{\}", ".+") for english in known if "{}" in english)
    return any(re.fullmatch(form, text) for form in forms)


class TextTests(unittest.TestCase):
    """What a person reads."""

    def test_every_text_has_a_french_one(self):
        """A new English text without one fails here."""
        known = table()
        missing = {
            text
            for file in sources()
            for text in texts(file)
            if FOR_PEOPLE.match(text) and not NOT_FOR_PEOPLE.match(text) and text not in known and not has_gap_for(text, known)
        }
        nameless = {title for title in titles() if title not in known and not has_gap_for(title, known)}
        self.assertEqual(sorted(missing | nameless), [])

    def test_the_table_holds_nothing_that_is_gone(self):
        """A text that the program no longer has."""
        files = [*sources(), *(ROOT / "src/core/src/cards").glob("*.rs")]
        said = "\n".join([*(text for file in files for text in texts(file)), *titles()])
        gone = [
            english
            for english in table().keys() - OF_THE_GUARD - OF_THE_UPDATE - places()
            if COMPOSED.get(english, english) not in said and not re.search(re.escape(english).replace(r"\{\}", ".+"), said)
        ]
        self.assertEqual(gone, [])

    def test_a_place_with_a_french_name_is_a_time_zone(self):
        """A name with a mistake would never be found."""
        zones = {zone.replace("_", " ").rsplit("/", 1)[-1] for zone in zoneinfo.available_timezones()}
        if not zones:
            self.skipTest("this computer has no list of time zones")
        self.assertGreater(len(places()), 90)
        self.assertEqual(sorted(places() - zones), [])

    def test_what_other_programs_answer_has_a_french_one(self):
        """Their sentences are not in this source, so nothing else would miss them."""
        self.assertEqual(sorted((OF_THE_GUARD | OF_THE_UPDATE) - table().keys()), [])

    def test_a_row_of_a_page_is_in_the_catalogue(self):
        """The page leaves out a row that is not, and nobody would see that it is missing."""
        files = [ROOT / "src/core/src/settings.rs", *(ROOT / "src/core/src/cards").glob("*.rs")]
        known = {text for file in files for text in texts(file)}
        rows = {
            title
            for file in (ROOT / "src/app/src").rglob("*.rs")
            for title in re.findall(r'\.row\(\s*&?\w+,\s*"([^"]+)"', file.read_text(encoding="utf-8"))
        }
        self.assertGreater(len(rows), 30)
        self.assertEqual(sorted(rows - known), [])


if __name__ == "__main__":
    unittest.main()
