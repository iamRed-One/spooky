use std::{
    env,
    io::{self, Write},
    path::Path,
    sync::mpsc::RecvTimeoutError,
    thread,
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use tinyasr::{DEFAULT_BEAM, Event, Models, Options, SAMPLE_RATE, Session, Transcription};
use tinyasr_voice::{
    Transcript,
    audio::{self, Mic, Resampler},
    models,
};

const USAGE: &str = "usage:
  tav langs               list language codes
  tav get <lang>          download a language model
  tav file <lang> <wav>   transcribe a WAV file
  tav mic <lang>          dictate until Enter is pressed";

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["langs"] => println!("{}", models::languages().join(" ")),
        ["get", lang] => drop(load(lang)?),
        ["file", lang, wav] => file(lang, Path::new(wav))?,
        ["mic", lang] => mic(lang)?,
        _ => bail!("{USAGE}"),
    }
    Ok(())
}

fn load(lang: &str) -> Result<Models> {
    let mut shown = None;
    let models = models::load(lang, &models::default_dir()?, |done, total| {
        let percent = done * 100 / total;
        if shown.replace(percent) != Some(percent) {
            eprint!("\rdownloading {percent}%");
        }
    })?;
    if shown.is_some() {
        eprintln!();
    }
    Ok(models)
}

fn file(lang: &str, wav: &Path) -> Result<()> {
    let audio = audio::read_wav(wav)?;
    let models = load(lang)?;
    let started = Instant::now();
    let mut job = Transcription::new(&models, lang, DEFAULT_BEAM).map_err(anyhow::Error::msg)?;
    job.push(&audio);
    job.finish();
    let mut text = Transcript::default();
    text.apply(job.map(Event::Commit));
    println!("{}", text.committed());
    let (spent, length) = (started.elapsed().as_secs_f32(), audio.len() as f32 / SAMPLE_RATE as f32);
    eprintln!("{length:.1}s of audio in {spent:.2}s ({:.1}x real time)", length / spent);
    Ok(())
}

fn mic(lang: &str) -> Result<()> {
    let models = load(lang)?;
    let mut session = Session::new(&models, lang, Options::default()).map_err(anyhow::Error::msg)?;
    let mut text = Transcript::default();
    let mic = Mic::open(None)?;
    let mut resampler = Resampler::new(mic.sample_rate)?;
    let enter = thread::spawn(|| io::stdin().read_line(&mut String::new()));
    eprintln!("listening; press Enter to stop");
    let mut failure = None;
    while !enter.is_finished() {
        match mic.audio.recv_timeout(Duration::from_millis(50)) {
            Ok(Ok(chunk)) => text.apply(session.push(&resampler.push(&chunk))),
            Ok(Err(e)) => {
                failure = Some(e);
                break;
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break,
        }
        eprint!("\r\x1b[2K{} {}", text.committed(), text.partial());
        io::stderr().flush()?;
    }
    let released = Instant::now();
    for chunk in mic.stop() {
        text.apply(session.push(&resampler.push(&chunk)));
    }
    text.apply(session.finish());
    eprintln!("\nfinal text {} ms after stop", released.elapsed().as_millis());
    println!("{}", text.committed());
    failure.map_or(Ok(()), Err)
}
