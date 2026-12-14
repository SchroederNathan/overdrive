"""Make a capture-only copy of the renderer, with no film code in the app.

All changes apply to files under target/relay/studio. The original capture
example handles held events, ticks, music-free sound and RGBA frame output.
"""

import shutil
import subprocess
from pathlib import Path

root = Path.cwd()
w = root / "target/relay/studio"
(w / "examples").mkdir(parents=True, exist_ok=True)
for name in ("engine", "assets", "sound"):
    dest = w / name
    if not dest.exists():
        dest.symlink_to(root / name)
for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "build.rs"):
    shutil.copy2(name, w / name)
shutil.copytree("src", w / "src", dirs_exist_ok=True)


def edit(name, pairs, suffix=""):
    p = w / name
    assert not p.is_symlink()
    src = p.read_text()
    for before, after in pairs:
        if src.count(before) != 1:
            raise SystemExit(
                f"Shot preparation changed in {name}. fix: check the director edit at {before}"
            )
        src = src.replace(before, after)
    p.write_text(src + suffix)


edit(
    "src/render.rs",
    [
        (
            "self.plan(scene.pixels, scene.scale);",
            "director(&mut self.state); self.plan(scene.pixels, scene.scale);",
        ),
        (
            "if !self.opening && (s.health > 0 || s.hurt < 36) {",
            'if std::env::var_os("CAMERA").is_none() && !self.opening && (s.health > 0 || s.hurt < 36) {',
        ),
        (
            "batches.push(art.screen.clone());",
            'if std::env::var_os("CAMERA").is_none() { batches.push(art.screen.clone()); }',
        ),
        (
            "append(batches, &art.overlay, items.len(), end);",
            'if std::env::var_os("SHOW_HUD").is_some() { append(batches, &art.overlay, items.len(), end); }',
        ),
    ],
    Path(__file__).with_name("camera.rs").read_text(),
)
edit(
    "src/audio.rs",
    [
        (
            "for (name, gain) in score::parts(s) {",
            "for (name, gain) in score::parts(s).into_iter().take(0) {",
        )
    ],
)
edit("src/effects.wgsl", [("if sight<feather {", "if false {")])
shutil.copy2("examples/capture.rs", w / "examples/director.rs")
shutil.copytree("examples/capture", w / "examples/capture", dirs_exist_ok=True)
edit(
    "examples/director.rs",
    [
        (
            "    for frame in 0..count {",
            """    let skip = std::env::var("FIRST").ok().and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    for frame in 0..count {
        std::env::set_var("FILM_FRAME",frame.saturating_sub(skip).to_string());""",
        ),
        (
            "        let Shown::Done(Some(rgba)) = world.draw",
            """        if frame < skip { continue; }
        let Shown::Done(Some(rgba)) = world.draw""",
        ),
    ],
)
subprocess.run(
    [
        "cargo",
        "build",
        "--release",
        "--locked",
        "--manifest-path",
        w / "Cargo.toml",
        "--example",
        "director",
        "--target-dir",
        root / "target",
    ],
    check=True,
)
