//! Pack the Blender exports, PCM cues and score without changing their source formats.
//! Coordinates are stored as bits, including signed zeros. Keep axis deltas,
//! triangle patterns and paint runs separate so HTTP Brotli sees their repeats.
#![forbid(unsafe_code)]
use std::{collections::HashMap, env, fs, hash::Hash, path::PathBuf};

#[path = "src/audio/cues.rs"]
mod cues;
#[path = "art/crosswind/shade.rs"]
mod shade;

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=art/crosswind/shade.rs");
    println!("cargo:rerun-if-changed=assets/crosswind.bin");
    let harbor = fs::read("assets/crosswind.bin")
        .expect("missing harbor; fix: run python3 art/crosswind/bake.py");
    fs::write(out.join("crosswind-shade"), shade::build(&harbor)).unwrap();
    let mut bank = Vec::new();
    for name in cues::names() {
        let path = format!("sound/{name}.wav");
        println!("cargo:rerun-if-changed={path}");
        let wav = fs::read(&path)
            .unwrap_or_else(|e| panic!("{path}: {e}; fix: restore the generated sound effect"));
        cue(&mut bank, &path, &wav);
    }
    fs::write(out.join("cues"), bank).unwrap();

    // Notes and their placement records are all little-endian 16-bit words.
    // Pack them together so the build needn't parse the arrangement.
    println!("cargo:rerun-if-changed=sound/score.bin");
    let score = fs::read("sound/score.bin")
        .unwrap_or_else(|e| panic!("sound/score.bin: {e}; fix: uv run sound/score.py"));
    let (words, tail) = score.as_chunks::<2>();
    assert!(
        tail.is_empty(),
        "truncated score; fix: uv run sound/score.py"
    );
    let mut packed = Vec::with_capacity(score.len());
    pack_words(&mut packed, words);
    fs::write(out.join("score"), packed).unwrap();

    for (name, sources) in [
        (
            "field",
            &[
                "frontier",
                "basin",
                "wards",
                "passages",
                "skyline",
                "sanctum",
                "exchange",
                "freight",
                "trail",
                "updraft",
                "headgates",
                "sluices",
                "borough",
                "strand",
                "mains",
            ][..],
        ),
        ("loadouts", &["arsenal"][..]),
        ("couriers", &["couriers", "racers"][..]),
    ] {
        let mut archive = Vec::new();
        for source in sources {
            let path = format!("assets/{source}.bin");
            println!("cargo:rerun-if-changed={path}");
            let bytes = fs::read(&path)
                .unwrap_or_else(|e| panic!("{path}: {e}; fix: restore the Blender export"));
            let mut data = bytes.as_slice();
            while !data.is_empty() {
                assert!(
                    data.len() >= 8,
                    "truncated {path}; fix: bake {source} again"
                );
                let n = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
                let m = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
                assert!(
                    n <= 65536 && data.len() >= 8 + n * 16 + m * 10,
                    "invalid mesh size in {path}; fix: bake {source} again with u16 indices"
                );
                archive.extend_from_slice(&data[..8]);
                let (vertices, rest) = data[8..].split_at(n * 16);
                let (triangles, rest) = rest.split_at(m * 10);
                block(&mut archive, vertices, points);
                block(&mut archive, triangles, faces);
                data = rest;
            }
        }
        fs::write(out.join(name), archive).unwrap();
    }
}

fn cue(out: &mut Vec<u8>, path: &str, wav: &[u8]) {
    assert!(
        wav.len() > 44
            && wav.starts_with(b"RIFF")
            && &wav[8..16] == b"WAVEfmt "
            && wav[20..22] == 1_u16.to_le_bytes()
            && wav[22..24] == 1_u16.to_le_bytes()
            && matches!(
                u32::from_le_bytes(wav[24..28].try_into().unwrap()),
                12_000 | 48_000
            )
            && wav[34..36] == 16_u16.to_le_bytes()
            && &wav[36..40] == b"data"
            && wav[40..44] == ((wav.len() - 44) as u32).to_le_bytes()
            && wav.len().is_multiple_of(2),
        "unsupported {path}; fix: regenerate as a canonical 12 or 48 kHz mono 16-bit PCM WAV"
    );
    let frames = wav[44..].as_chunks::<2>().0;
    out.extend_from_slice(&wav[24..28]);
    out.extend((frames.len() as u32).to_le_bytes());
    pack_words(out, frames);
}

fn pack_words(out: &mut Vec<u8>, frames: &[[u8; 2]]) {
    // Third differences of smooth audio are small. Zigzag maps both signs
    // close to zero, making the high byte plane mostly zero for Brotli.
    let start = out.len();
    out.resize(start + frames.len() * 2, 0);
    let (lo, hi) = out[start..].split_at_mut(frames.len());
    let mut history = [0_i16; 3];
    for (i, &frame) in frames.iter().enumerate() {
        let mut delta = i16::from_le_bytes(frame);
        for previous in &mut history {
            let value = delta;
            delta = value.wrapping_sub(*previous);
            *previous = value;
        }
        [lo[i], hi[i]] = (delta.wrapping_shl(1) ^ (delta >> 15)).to_le_bytes();
    }
}

fn block(out: &mut Vec<u8>, data: &[u8], encode: fn(&mut Vec<u8>, &[u8])) {
    let start = out.len();
    out.extend([0; 4]);
    encode(out, data);
    let len = (out.len() - start - 4) as u32;
    out[start..start + 4].copy_from_slice(&len.to_le_bytes());
}

// First use defines each slot. Hash table iteration order never reaches a file.
fn table<T: Copy + Hash + Eq>(values: impl Iterator<Item = T>) -> (Vec<T>, Vec<u16>) {
    let mut lookup = HashMap::new();
    let mut table = Vec::new();
    let codes = values
        .map(|value| {
            *lookup.entry(value).or_insert_with(|| {
                let index = u16::try_from(table.len())
                    .expect("mesh has too many unique entries; fix: split the mesh before baking");
                table.push(value);
                index
            })
        })
        .collect();
    (table, codes)
}

fn points(out: &mut Vec<u8>, points: &[u8]) {
    for k in [0, 4, 8] {
        let (mut values, codes) = table(
            points
                .chunks_exact(16)
                .map(|p| u32::from_le_bytes(p[k..k + 4].try_into().unwrap())),
        );
        out.extend((values.len() as u32).to_le_bytes());
        let mut prev = 0;
        for v in &mut values {
            let bits = *v;
            *v = bits.wrapping_sub(prev);
            prev = bits;
        }
        for i in 0..4 {
            out.extend(values.iter().map(|v| v.to_le_bytes()[i]));
        }
        let mut prev = 0;
        for code in codes {
            out.extend(code.wrapping_sub(prev).to_le_bytes());
            prev = code;
        }
    }
    for i in 12..16 {
        out.extend(points.chunks_exact(16).map(|p| p[i]));
    }
}

fn faces(out: &mut Vec<u8>, faces: &[u8]) {
    let mut previous = 0;
    let (patterns, codes) = table(faces.chunks_exact(10).map(|f| {
        let [a, b, c] = [0, 2, 4].map(|i| u16::from_le_bytes([f[i], f[i + 1]]));
        let delta = [
            a.wrapping_sub(previous),
            b.wrapping_sub(a),
            c.wrapping_sub(a),
        ];
        previous = a;
        delta
    }));
    let narrow = patterns.len() <= 256;
    out.extend((patterns.len() as u32).to_le_bytes());
    for triple in patterns {
        out.extend(triple.into_iter().flat_map(u16::to_le_bytes));
    }
    for code in codes {
        if narrow {
            out.push(code as u8);
        } else {
            out.extend(code.to_le_bytes());
        }
    }
    // Paint and joint IDs change much less often than the face pattern.
    let mut rows = faces.chunks_exact(10).peekable();
    while let Some(f) = rows.next() {
        let mut run = 1u16;
        while run < u16::MAX && rows.next_if(|next| f[6..] == next[6..]).is_some() {
            run += 1;
        }
        out.extend(run.to_le_bytes());
        out.extend(&f[6..]);
    }
}
