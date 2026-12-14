//! Render a scripted touch take to raw RGBA at 60 Hz. Each contact row is
//! "frame finger down|move|up|cancel x y" in the 900-point landscape layout.
//! The screen and audio come from the same Play instance as the native apps.
#![forbid(unsafe_code)]

mod recording;

use game::preferences::Preferences;
use overslop_mobile::{display::Display, play::Play};
use std::io::{self, BufWriter, Write};

const USAGE: &str = "fix: pass WIDTH HEIGHT EDGE BOTTOM ENTRY FIRST END STEP TOUCHES OUTPUT.f32";

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [w, h, edge, bottom, entry, first, end, step, input, audio] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let number = |n: &String| n.parse::<u32>().map_err(|_| USAGE);
    let size = [number(w)?, number(h)?];
    let (first, end, step) = (number(first)?, number(end)?, number(step)?);
    if size.contains(&0) || first >= end || step == 0 || input == audio {
        return Err(USAGE.into());
    }
    let width = size[0] as f32 * 900. / size[1] as f32;
    let edge = number(edge)? as f32;
    let text = std::fs::read_to_string(input)
        .map_err(|e| format!("{e}. fix: supply a readable touch file"))?;
    let mut contacts = recording::parse(&text, end)?;
    let mut screen = Display::headless(size)?;
    let mut play = Play::new(
        number(entry)?,
        size,
        Preferences {
            music: 0,
            detail: 2,
            ..Default::default()
        },
    )?;
    play.resize(
        size,
        [width, 900.],
        [edge, 0., edge, number(bottom)? as f32],
    )?;
    let mut pcm = BufWriter::new(
        std::fs::File::create(audio)
            .map_err(|e| format!("{e}. fix: choose a writable stereo output file"))?,
    );
    let mut rgba = io::stdout().lock();
    let error = |e| format!("{e}. fix: check disk space and the video pipe");
    for frame in 0..end {
        contacts.apply(frame, &mut play);
        let stereo = play.tick()?;
        if stereo.is_empty() {
            return Err("Title held. fix: start the take with a tap on Play".into());
        }
        if frame < first {
            continue;
        }
        for sample in stereo {
            pcm.write_all(&sample.to_le_bytes()).map_err(error)?;
        }
        if (frame - first) % step == 0 {
            let state = play.state();
            eprintln!("{frame}  tick {}  {:.2} {:.2} {:.2}  yaw {:.3} pitch {:.3}  HP {} kit {}/{} shots {} round {} kills {}",
                state.time, state.body.x,state.body.y,state.body.z,state.yaw,state.pitch,
                state.health,state.weapon,state.power,state.shots,state.wave,state.kills);
            rgba.write_all(&screen.read(play.frame()?)?)
                .map_err(error)?;
        }
    }
    pcm.flush().map_err(error)?;
    rgba.flush().map_err(error)
}
