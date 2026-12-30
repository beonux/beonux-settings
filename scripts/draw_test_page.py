"""Draw the page that the Test button of the Printers page sends: one sheet of A4.

Run `make test-page` after a change here. It needs fontTools, Brotli and Chrome, which writes the PDF.
Fonts and symbol come from beonux-fonts and beonux-icons. Lengths are millimetres, type sizes points.
"""
import argparse
import re
import subprocess
import tempfile
from pathlib import Path

from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

PHI = (1 + 5 ** .5) / 2
POINT = 25.4 / 72
GREY, RULE = "#5a5a5a", "#8a8a8a"
# The margin and the width inside it. Two columns share that width by the golden ratio.
MARGIN, WIDTH, GAP = 21, 168, 8
LEFT = (WIDTH - GAP) / PHI
RIGHT = WIDTH - GAP - LEFT
SECOND = MARGIN + LEFT + GAP
SMALL, HEAD, TITLE = 8, 13, 34
READING = SMALL * PHI ** .5

# D is Beonux Display, S Beonux Sans, C Beonux Sans Caption; the number is the weight.
CUTS = {f"D{weight}": ("display", {"wght": weight}) for weight in range(100, 1000, 100)}
CUTS |= {f"S{weight}": ("sans", {"wght": weight, "opsz": 14}) for weight in (400, 600)}
CUTS |= {f"C{weight}": ("sans-caption", {"wght": weight}) for weight in (400, 600)}

FACTS = (
    ("What it is", "A free Linux desktop for Intel and AMD computers."),
    ("Solid", "The system is read-only, and checked as it is read from the disk."),
    ("Updates", "If a new version does not start, the last good one comes back."),
    ("Private", "The firewall is on from the first start. Beonux AI answers on your computer."),
    ("Two looks", "Dusk is dark, Porcelain is light."),
    ("Letters", "Our own fonts, with titles shaped by the golden ratio."),
    ("Open", "Everyone may read the code, change it and share it."),
)
WEIGHTS = ("Ultralight", "Thin", "Light", "Regular", "Medium", "Semibold", "Bold", "Heavy", "Black")
LETTERS = (
    "ABCDEFGHIJKLMNOPQRSTUVWXYZ",
    "abcdefghijklmnopqrstuvwxyz",
    "0123456789  $ € £ ¥ ₹  &amp; @ # % ! ?",
    "àâäæçéèêëîïôöœùûü  ßñø  Ωλπ  Жды",
)
COLOURS = (("#00a0dc", "Cyan"), ("#dc0082", "Magenta"), ("#ffdc00", "Yellow"),
           ("#dc1e1e", "Red"), ("#1e963c", "Green"), ("#3c3cb4", "Blue"))
HINTS = (("Missing corner:", "check the paper size."), ("White stripes:", "the toner or ink is low."),
         ("Dark stripes or dots:", "clean the printer."), ("Grey on white paper:", "replace the drum."))


class Sheet:
    """The parts of the drawing, in SVG."""

    def __init__(self):
        """Start with an empty sheet."""
        self.parts = []

    def text(self, x, y, words, font="S400", size=SMALL, fill="#000", anchor="start"):
        """Write one line."""
        self.parts.append(f'<text x="{x:.3f}" y="{y:.3f}" font-family="{font}" font-size="{size * POINT:.4f}" '
                          f'fill="{fill}" text-anchor="{anchor}">{words}</text>')

    def line(self, x1, y1, x2, y2, width=.2, colour="#000"):
        """Draw a straight line."""
        self.parts.append(f'<line x1="{x1:.3f}" y1="{y1:.3f}" x2="{x2:.3f}" y2="{y2:.3f}" '
                          f'stroke="{colour}" stroke-width="{width}"/>')

    def box(self, x, y, width, height, fill, more=""):
        """Draw a rectangle."""
        self.parts.append(f'<rect x="{x:.3f}" y="{y:.3f}" width="{width:.3f}" height="{height:.3f}" '
                          f'fill="{fill}" {more}/>')

    def circle(self, x, y, radius, more):
        """Draw a circle."""
        self.parts.append(f'<circle cx="{x:.3f}" cy="{y:.3f}" r="{radius:.3f}" {more}/>')

    def heading(self, x, y, words, about=""):
        """Name a part of the page, with what it shows beside the name."""
        self.parts.append(f'<text x="{x:.3f}" y="{y:.3f}"><tspan font-family="S600" font-size="{HEAD * POINT:.4f}">'
                          f'{words}</tspan><tspan dx="2" font-family="C400" font-size="{SMALL * POINT:.4f}" '
                          f'fill="{GREY}">{about}</tspan></text>')


def corners(sheet):
    """Mark the corners. One that is missing on paper shows a wrong paper size."""
    for x, across in ((5, 8), (205, -8)):
        for y, down in ((5, 8), (292, -8)):
            sheet.line(x - .15 * across / 8, y, x + across, y, .3)
            sheet.line(x, y, x, y + down, .3)


def title(sheet, symbol):
    """Set the symbol and the name of the page."""
    drawing = symbol.read_text(encoding="utf-8")
    left, top, _, height = map(float, re.search(r'viewBox="([^"]+)"', drawing)[1].split())
    shape, scale = re.search(r' d="([^"]+)"', drawing)[1], MARGIN / height
    sheet.parts.append(f'<path transform="translate({MARGIN - left * scale:.4f} {MARGIN - top * scale:.4f}) '
                       f'scale({scale:.5f})" fill="#000" d="{shape}"/>')
    x = MARGIN + MARGIN / PHI + GAP
    sheet.text(x, MARGIN + 8.9, "Beonux", "D700", TITLE)
    sheet.text(x, MARGIN + 21, "Printer Test Page", "D700", TITLE)
    sheet.text(MARGIN, MARGIN + 34, "Check your printer, and meet the system that sent this page.", size=HEAD)


def facts(sheet, y):
    """Say what Beonux is."""
    sheet.heading(MARGIN, y, "Beonux at a glance")
    for index, (name, words) in enumerate(FACTS):
        top = y + 3.5 + index * 6.5
        sheet.line(MARGIN, top, MARGIN + WIDTH, top, .1, RULE)
        sheet.text(MARGIN, top + 4.4, name, "C600", READING)
        sheet.text(MARGIN + WIDTH / PHI ** 3, top + 4.4, words, size=READING)
    end = y + 3.5 + len(FACTS) * 6.5
    sheet.line(MARGIN, end, MARGIN + WIDTH, end, .1, RULE)


def weights(sheet, y):
    """Show our x from the thinnest to the heaviest."""
    sheet.heading(MARGIN, y, "One x, nine weights", "Four arms that never touch")
    for index, name in enumerate(WEIGHTS):
        x = MARGIN + (index + .5) * WIDTH / len(WEIGHTS)
        sheet.text(x, y + 13, "x", f"D{(index + 1) * 100}", TITLE, anchor="middle")
        sheet.text(x, y + 18, name, "C400", SMALL, GREY, "middle")


def letters(sheet, y):
    """Show small letters, where a printer first gets it wrong."""
    sheet.heading(MARGIN, y, "Letters", "Sharp, even in the smallest line")
    for index, row in enumerate(LETTERS):
        sheet.text(MARGIN, y + 8 + index * 5, row, size=READING)
    sheet.text(MARGIN, y + 27, "The smallest line: can you still read every word of it?", "C400", 5)


def shapes(sheet, y):
    """Draw a circle and a square, which show paper that slips."""
    sheet.heading(SECOND, y, "Shapes", "Round and square")
    radius, stroke = 10.5, 'stroke="#000" stroke-width=".3"'
    x, middle, inner = SECOND + radius, y + 16, radius / PHI
    sheet.line(x - radius, middle, x + radius, middle, .1)
    sheet.line(x, middle - radius, x, middle + radius, .1)
    sheet.circle(x, middle, radius, f'fill="none" {stroke}')
    sheet.box(x - inner, middle - inner, 2 * inner, 2 * inner, "none", stroke)
    sheet.box(SECOND + RIGHT - 2 * radius, y + 5.5, 2 * radius, 2 * radius, "#000")
    sheet.circle(SECOND + RIGHT - radius, middle, inner, 'fill="#fff"')


def tones(sheet, y):
    """Show eleven greys and six colours."""
    sheet.heading(MARGIN, y, "Greys", "Each step is darker than the last")
    width = LEFT / 11
    for index in range(11):
        level = round(255 * (1 - index / 10))
        sheet.box(MARGIN + index * width, y + 4, width, 8, f"rgb({level},{level},{level})")
        sheet.text(MARGIN + (index + .5) * width, y + 16, index * 10, "C400", anchor="middle")
    sheet.box(MARGIN, y + 4, LEFT, 8, "none", 'stroke="#000" stroke-width=".1"')
    sheet.heading(SECOND, y, "Colours", "Grey if you print in black")
    width = RIGHT / len(COLOURS)
    for index, (colour, name) in enumerate(COLOURS):
        sheet.box(SECOND + index * width, y + 4, width, 8, colour)
        sheet.text(SECOND + (index + .5) * width, y + 15.6, name, "C400", 5, anchor="middle")


def lines(sheet, y):
    """Draw lines of six widths, and say what a fault on the paper means."""
    sheet.heading(MARGIN, y, "Lines", "Straight, without gaps")
    for index, width in enumerate((.1, .2, .3, .5, .8, 1.3)):
        at = y + 6.6 + index * 3.6
        sheet.line(MARGIN + 13, at, MARGIN + LEFT, at, width)
        sheet.text(MARGIN, at + 1, f"{width} mm", "C400")
    sheet.heading(SECOND, y, "Look for", "If something is wrong")
    for index, (sign, cure) in enumerate(HINTS):
        sheet.text(SECOND, y + 7.6 + index * 5.4, f'<tspan font-family="C600">{sign}</tspan> {cure}', "C400")


def ruler(sheet, y):
    """Draw ten centimetres to measure."""
    sheet.line(MARGIN, y, MARGIN + 100, y)
    for at in range(101):
        whole, half = at % 10 == 0, at % 5 == 0
        sheet.line(MARGIN + at, y, MARGIN + at, y - (5 if whole else 3 if half else 2), .2 if whole else .1)
        if whole:
            sheet.text(MARGIN + at, y + 4, at // 10, "C400", anchor="middle")
    sheet.text(SECOND, y - 1.5, "10 cm at full size", "C600")
    sheet.text(SECOND, y + 2.5, "Shorter: the page was made smaller to fit", "C400", fill=GREY)


def draw(symbol):
    """Return the whole page as SVG."""
    sheet = Sheet()
    corners(sheet)
    title(sheet, symbol)
    facts(sheet, 68)
    weights(sheet, 130)
    letters(sheet, 161)
    shapes(sheet, 161)
    tones(sheet, 201)
    lines(sheet, 228)
    ruler(sheet, 266)
    sheet.text(MARGIN, 278, "Made by Sebastien Rousseau and Beonux contributors", "C400", fill=GREY)
    sheet.text(MARGIN + WIDTH, 278, "beonux.com", "C600", anchor="end")
    return f'<svg viewBox="0 0 210 297">{"".join(sheet.parts)}</svg>'


def write(fonts, symbol, output, chrome):
    """Cut the fonts, set the page and let Chrome write it as a PDF."""
    with tempfile.TemporaryDirectory() as folder:
        faces = ""
        for name, (file, axes) in CUTS.items():
            font = instantiateVariableFont(TTFont(fonts / f"beonux-{file}.woff2"), axes)
            font.flavor = None
            font.save(f"{folder}/{name}.ttf")
            faces += f'@font-face{{font-family:"{name}";src:url({name}.ttf)}}'
        page = Path(folder, "page.html")
        # A little less than the 297 mm of the paper, or Chrome adds an empty second page.
        page.write_text('<!doctype html><html lang="en"><meta charset="utf-8"><title>Beonux Printer Test Page</title>'
                        f"<style>{faces}@page{{size:210mm 297mm;margin:0}}html,body{{margin:0}}"
                        "svg{display:block;width:210mm;height:296.9mm}</style>" + draw(symbol) + "</html>",
                        encoding="utf-8")
        subprocess.run([chrome, "--headless=new", f"--user-data-dir={folder}/chrome", "--no-pdf-header-footer",
                        f"--print-to-pdf={output.resolve()}", page.as_uri()],
                       capture_output=True, timeout=60, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fonts", type=Path, help="the folder fonts/web of beonux-fonts")
    parser.add_argument("symbol", type=Path, help="beonux-symbol-black.svg of beonux-icons")
    parser.add_argument("output", type=Path)
    parser.add_argument("--chrome", default="google-chrome-stable")
    args = parser.parse_args()
    write(args.fonts, args.symbol, args.output, args.chrome)
