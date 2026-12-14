//! Two-thumb recordings used by the capture example and the hostless run.
use game::handheld::Phase;
use overslop_mobile::play::Play;

type Contact = (u32, u64, Phase, [f32; 2]);

pub struct Track(std::iter::Peekable<std::vec::IntoIter<Contact>>);

impl Track {
    pub fn apply(&mut self, frame: u32, play: &mut Play) {
        while let Some((_, id, phase, xy)) = self.0.next_if(|event| event.0 == frame) {
            play.touch(id, phase, xy);
        }
    }
}

pub fn parse(text: &str, end: u32) -> Result<Track, String> {
    let mut contacts = Vec::new();
    for (index, row) in text.lines().enumerate() {
        let error = || {
            format!(
                "Row {}. fix: supply ordered frame, finger, phase, x and y",
                index + 1
            )
        };
        let fields: Vec<_> = row.split_whitespace().collect();
        let [frame, id, phase, x, y] = fields.as_slice() else {
            return Err(error());
        };
        let frame = frame.parse::<u32>().map_err(|_| error())?;
        let id = id.parse::<u64>().map_err(|_| error())?;
        let phase = match *phase {
            "down" => Phase::Down,
            "move" => Phase::Move,
            "up" => Phase::Up,
            "cancel" => Phase::Cancel,
            _ => return Err(error()),
        };
        let xy = [x, y].map(|n| n.parse::<f32>().unwrap_or(f32::NAN));
        if !xy.iter().all(|v| v.is_finite())
            || frame >= end
            || contacts.last().is_some_and(|&(at, _, _, _)| at > frame)
        {
            return Err(error());
        }
        contacts.push((frame, id, phase, xy));
    }
    Ok(Track(contacts.into_iter().peekable()))
}
