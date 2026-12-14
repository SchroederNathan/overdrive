# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow==13.0.0", "resvg-py==0.5.0"]
# ///
"""The mobile masthead and the eight thumb glyphs, in button order."""

import io
from pathlib import Path

import resvg_py
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]


def raster(svg, width):
    png = resvg_py.svg_to_bytes(svg_string=svg, width=width, skip_system_fonts=True)
    return Image.open(io.BytesIO(png)).convert("RGBA")


def logo(width):
    page = (ROOT / "web/index.html").read_text()
    start = page.index('<svg id="logo"')
    svg = page[start : page.index("</svg>", start) + 6].replace(
        '<svg id="logo"', '<svg xmlns="http://www.w3.org/2000/svg"'
    )
    return raster(svg, width)


def glyphs():
    # Fire, climb, dodge, slide, tether, cast, switch and punch. Broad cut-outs
    # retain each silhouette when the button is only thirty points wide.
    yield """<circle cx="50" cy="50" r="32" fill="none" stroke="white" stroke-width="7"/>
        <circle cx="50" cy="50" r="9"/>
        <path d="M45 4H55V28H45ZM45 72H55V96H45ZM4 45H28V55H4ZM72 45H96V55H72Z"/>"""
    yield """<path d="M8 55L50 13 92 55V76L50 34 8 76ZM29 80L50 59 71 80V96L50 76 29 96Z"/>"""
    yield """<path d="M12 17H33L61 50 33 83H12L39 50ZM49 17H69L96 50 69 83H49L76 50ZM4 45H26L30 50 26 55H4Z"/>"""
    yield """<circle cx="72" cy="19" r="10"/><path d="M13 84H91L84 91H7ZM82 64L57 38 69 31 93 62ZM16 62L40 46 60 57 65 47 54 35 39 33 21 49H7L33 22 54 25 71 48 67 66 47 54 20 73H5Z"/>"""
    yield """<path d="M9 86L53 42 61 50 19 93ZM42 36L61 17 90 9 84 38 65 56 62 44 77 29 76 23 70 22 55 38ZM44 59L58 72H76L91 58 86 46 72 60H60L52 52Z"/>"""
    yield """<path d="M55 3L13 56H42L35 96 88 35H57L70 3Z"/>"""
    yield """<path d="M12 23H61V9L95 30 61 52V37H6ZM88 77H39V91L5 70 39 48V63H94Z"/>"""

    yield """<g transform="rotate(19 50 50)">
        <path d="M17 77H75V93H17ZM15 72L7 57V31Q7 23 15 23H23V49H28V15Q28 9 35 9H43V46H48V11H56Q64 11 64 19V44H69V21H77Q85 21 85 29V42H66Q53 42 53 54V59L42 72Z"/>
        <path d="M50 72L58 62V55Q58 48 66 48H91V56L75 72Z"/>
        </g>"""


if __name__ == "__main__":
    sheet = Image.new("RGBA", (1024, 352))
    sheet.paste(logo(1018), (3, 2))
    for i, body in enumerate(glyphs()):
        svg = f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" fill="white">{body}</svg>'
        sheet.paste(raster(svg, 120), (i * 128 + 4, 228))
    (ROOT / "assets/handheld.rgba").write_bytes(sheet.tobytes())
