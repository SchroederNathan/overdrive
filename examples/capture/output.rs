//! Both capture tools can replace an earlier soundtrack. Opening an alias
//! of the input script must never truncate the recording we are replaying.
use std::{fs, io};

pub fn audio(input: &str, output: &str) -> Result<fs::File, String> {
    let open = || -> io::Result<fs::File> {
        let file = fs::File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(output)?;
        #[cfg(unix)]
        let aliases_input = {
            use std::os::unix::fs::MetadataExt;
            let a = fs::metadata(input)?;
            let b = file.metadata()?;
            (a.dev(), a.ino()) == (b.dev(), b.ino())
        };
        #[cfg(not(unix))]
        let aliases_input = fs::canonicalize(input)? == fs::canonicalize(output)?;
        if aliases_input {
            return Err(io::Error::other("audio output is the input recording"));
        }
        if file.metadata()?.is_file() {
            file.set_len(0)?;
        }
        Ok(file)
    };
    open().map_err(|e| {
        format!("{output}: {e}. fix: choose a writable audio file separate from {input}")
    })
}

#[test]
fn audio_can_replace_a_previous_mix_but_never_its_input() {
    let dir = std::env::temp_dir().join(format!("overslop-output-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let script = dir.join("input");
    let mix = dir.join("mix");
    fs::write(&script, "0 lock granted").unwrap();
    let create = || audio(script.to_str().unwrap(), mix.to_str().unwrap());
    #[cfg(unix)]
    {
        fs::hard_link(&script, &mix).unwrap();
        assert!(create().is_err());
        fs::remove_file(&mix).unwrap();
        std::os::unix::fs::symlink(&script, &mix).unwrap();
        assert!(create().is_err());
        fs::remove_file(&mix).unwrap();
    }
    assert!(audio(
        script.to_str().unwrap(),
        dir.join("./input").to_str().unwrap()
    )
    .is_err());
    assert_eq!(fs::read(&script).unwrap(), b"0 lock granted");
    create().unwrap();
    fs::write(&mix, "old audio").unwrap();
    assert_eq!(create().unwrap().metadata().unwrap().len(), 0);
    fs::remove_dir_all(dir).unwrap();
}
