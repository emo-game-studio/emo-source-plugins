use emo_source::{CATALOG, Config, Engine, Event};
use serde_json::{Value, json};
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;

#[cfg(target_os = "linux")]
mod watch;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn save(path: &Path, engine: &Engine) -> Result<()> {
    let directory = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(directory)?;
    serde_json::to_writer(tmp.as_file_mut(), &engine.profiles)?;
    tmp.as_file_mut().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
fn stream(g: &mut Engine, profiles: Option<&Path>) -> Result<()> {
    if let Some(path) = profiles {
        match File::open(path) {
            Ok(f) => g.profiles = serde_json::from_reader(BufReader::new(f))?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
    }
    let mut input = io::stdin().lock();
    let mut output = io::BufWriter::new(io::stdout().lock());
    let mut line = Vec::new();
    loop {
        line.clear();
        let n = (&mut input)
            .take(1024 * 1024 + 1)
            .read_until(b'\n', &mut line)?;
        if n == 0 {
            break;
        }
        if n > 1024 * 1024 {
            return Err("event exceeds 1 MiB".into());
        }
        match serde_json::from_slice::<Event>(&line) {
            Ok(e) => match g.handle(&e) {
                Ok(actions) => {
                    if let Some(path) = profiles.filter(|_| g.dirty) {
                        save(path, g)?;
                        g.dirty = false;
                    }
                    #[derive(serde::Serialize)]
                    struct Reply {
                        seq: i64,
                        actions: Vec<emo_source::Action>,
                    }
                    serde_json::to_writer(
                        &mut output,
                        &Reply {
                            seq: e.seq,
                            actions,
                        },
                    )?;
                }
                Err(error) => {
                    serde_json::to_writer(&mut output, &json!({"seq":e.seq,"error":error}))?
                }
            },
            Err(error) => {
                let seq = serde_json::from_slice::<Value>(&line)
                    .ok()
                    .and_then(|v| v.get("Seq").or(v.get("seq")).and_then(Value::as_i64))
                    .unwrap_or(0);
                serde_json::to_writer(&mut output, &json!({"seq":seq,"error":error.to_string()}))?;
            }
        }
        output.write_all(b"\n")?;
        output.flush()?;
    }
    Ok(())
}
fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().ok_or("expected catalog, run, or watch-bots")?;
    if cmd == "catalog" {
        println!("{}", serde_json::to_string(CATALOG)?);
        return Ok(());
    }
    let mut cfg = Config::default();
    let mut profiles = None;
    while let Some(arg) = args.next() {
        let (key, inline) = arg
            .split_once('=')
            .map_or((arg.as_str(), None), |(a, b)| (a, Some(b)));
        let v = if let Some(v) = inline {
            v.to_owned()
        } else {
            args.next().ok_or("missing option value")?
        };
        match key.trim_start_matches('-') {
            "config" => cfg = serde_json::from_reader(BufReader::new(File::open(v)?))?,
            "profiles" => profiles = Some(v),
            _ => return Err(format!("unknown flag {key}").into()),
        }
    }
    let mut g = Engine::new(cfg)?;
    match cmd.as_str() {
        "run" => stream(&mut g, profiles.as_deref().map(Path::new)),
        #[cfg(target_os = "linux")]
        "watch-bots" => watch::run(&mut g),
        #[cfg(not(target_os = "linux"))]
        "watch-bots" => Err("watch-bots requires Linux abstract Unix sockets".into()),
        _ => Err("unknown command".into()),
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
