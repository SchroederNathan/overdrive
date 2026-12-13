# /// script
# requires-python = ">=3.11"
# dependencies = ["pillow==13.0.0", "resvg-py==0.5.0"]
# ///
"""Build site and mobile icons from the two layers of OVERSLOP's O."""

from handheld import ROOT, raster

svg = (ROOT / "web/icon.svg").read_text()
ios = ROOT / "mobile/ios/Assets.xcassets"
android = ROOT / "mobile/android/app/src/main/res/drawable-nodpi"
full = raster(svg, 1024)
assert full.getchannel("A").getextrema() == (255, 255)
full.convert("RGB").save(ios / "AppIcon.appiconset/AppIcon.png", optimize=True)
raster(svg, 180).convert("RGB").save(ROOT / "web/apple-touch-icon.png", optimize=True)
raster(svg, 192).save(ROOT / "favicon.ico", sizes=[(i, i) for i in (16, 32, 48, 64)])

# Android's adaptive launcher reserves the outside 18 dp for mask animation.
# Size the O to sit inside its circular safe area, including the cyan keyline.
foreground = svg[:svg.index('<g id="field"')] + svg[svg.index('<g id="badge"'):]
raster(foreground, 336).save(ios / "Badge.imageset/badge.png", optimize=True)
foreground = foreground.replace("rotate(-5", "translate(22.4 22.4) scale(.65) rotate(-5")
background = svg[:svg.index('<g id="badge"')] + "</svg>"
raster(foreground, 432).save(android / "mark.png", optimize=True)
raster(background, 432).convert("RGB").save(android / "field.png", optimize=True)
