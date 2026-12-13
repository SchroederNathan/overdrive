//! Run the phone controls on a real Exact3 session and save selected RGBA frames.
//! Arguments are the output directory, pixel width and pixel height.
use game::handheld::Phase;
use overslop_mobile::{display::Display, play::Play};
use std::path::Path;

fn main() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [dir, w, h] = args.as_slice() else {
        return Err("fix: pass a directory, width and height".into());
    };
    let size = [w, h].map(|n| n.parse::<u32>().unwrap_or(0));
    if size.contains(&0) {
        return Err("fix: supply positive width and height".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut surface = Display::headless(size)?;
    let mut play = Play::new(0, size, Default::default())?;
    let width = size[0] as f32 * 900. / size[1] as f32;
    let cx = width * 0.5;
    let edge = if width > 1800. { 110. } else { 0. };
    let bottom = if edge > 0. { 38. } else { 0. };
    play.resize(size, [width, 900.], [edge, 0., edge, bottom])?;
    let right = width - edge;
    let mut previous = Vec::new();
    let mut shot = |play: &mut Play, name: &str| -> Result<(), String> {
        let rgba = surface.read(play.frame()?)?;
        let (pixels, trailing) = rgba.as_chunks::<4>();
        assert!(trailing.is_empty());
        assert_eq!(pixels.len(), size[0] as usize * size[1] as usize);
        assert!(pixels.iter().any(|[r, _, b, _]| r.abs_diff(*b) > 52));
        assert!(rgba != previous, "{name} retained the previous screen");
        let path = Path::new(dir).join(format!("{name}.rgba"));
        std::fs::write(path, &rgba).map_err(|e| e.to_string())?;
        previous = rgba;
        eprintln!("{name} @ {} HP {}", play.state().time, play.state().health);
        Ok(())
    };
    let tap = |play: &mut Play, x, y| -> Result<(), String> {
        play.touch(0, Phase::Down, [x, y]);
        play.touch(0, Phase::Up, [x, y]);
        play.tick()?;
        Ok(())
    };
    assert!(play.tick()?.is_empty());
    assert_eq!(play.state().time, 0);
    shot(&mut play, "cover")?;
    tap(&mut play, cx, 640.)?;
    shot(&mut play, "play")?;
    tap(&mut play, edge + 151., 141.)?;
    assert!(play.state().choosing);
    shot(&mut play, "build")?;
    tap(&mut play, cx, 180.)?;
    assert_eq!(play.state().shop.tab, 1);
    shot(&mut play, "arsenal")?;
    tap(&mut play, cx + 340., 180.)?;
    assert_eq!(play.state().shop.tab, 2);
    shot(&mut play, "powers")?;
    play.back();
    play.tick()?;
    tap(&mut play, right - 291., 80.)?;
    assert!(play.state().paused);
    shot(&mut play, "pause")?;
    tap(&mut play, cx, 661.)?;
    shot(&mut play, "settings")?;
    tap(&mut play, cx + 312., 790.)?;
    tap(&mut play, right - 113., 100.)?;
    assert!(play.state().map);
    shot(&mut play, "map")?;
    tap(&mut play, cx, 360.)?;
    let mut loud = 0.;
    for i in 1..=1300 {
        let stereo = play.tick()?;
        assert_eq!(stereo.len(), 1600);
        loud = f32::max(
            loud,
            stereo.iter().copied().map(f32::abs).fold(0., f32::max),
        );
        if i == 125 {
            shot(&mut play, "dodge")?;
        }
        if play.state().health == 0 && play.state().hurt >= 155 {
            break;
        }
    }
    assert_eq!(play.state().health, 0);
    assert!(loud > 0.08);
    shot(&mut play, "ending")?;
    tap(&mut play, cx, 648.)?;
    assert_eq!(play.state().health, 100);
    play.touch(1, Phase::Down, [edge + 194., 511.]);
    play.touch(1, Phase::Move, [edge + 214., 390.]);
    play.touch(2, Phase::Down, [right - 228., 509.]);
    for _ in 0..16 {
        play.tick()?;
    }
    assert!(play.state().shots > 1);
    shot(&mut play, "firing")?;
    Ok(())
}
