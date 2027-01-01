use std::{
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const REPO_URL: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve";
const REVISION: &str = "0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239";
/// `name size sha256` per line, at `REVISION`.
const INDEX: &str = include_str!("models.txt");
const VAD: &str = "silero_vad.onnx.gz";
const ATTEMPTS: u32 = 5;

#[derive(Clone, Copy, Debug)]
struct Entry {
    name: &'static str,
    size: usize,
    sha256: &'static str,
}

fn entries() -> impl Iterator<Item = Entry> {
    INDEX.lines().filter_map(|line| {
        let mut parts = line.split(' ');
        Some(Entry { name: parts.next()?, size: parts.next()?.parse().ok()?, sha256: parts.next()? })
    })
}

fn entry(name: &str) -> Result<Entry> {
    entries().find(|e| e.name == name).with_context(|| format!("{name} is not in the model index"))
}

fn langs_of(name: &'static str) -> impl Iterator<Item = &'static str> {
    name.strip_suffix(".tzf.gz").into_iter().flat_map(|codes| codes.split('-'))
}

/// Language codes that have a model.
pub fn languages() -> Vec<&'static str> {
    let mut langs: Vec<_> = entries().flat_map(|e| langs_of(e.name)).collect();
    langs.sort_unstable();
    langs.dedup();
    langs
}

fn model_for(lang: &str) -> Result<Entry> {
    // several models include English; this is the one upstream benchmarks it with
    if lang == "en" {
        return entry("en-ru-uk.tzf.gz");
    }
    entries()
        .filter(|e| langs_of(e.name).any(|l| l == lang))
        .min_by_key(|e| langs_of(e.name).count())
        .with_context(|| format!("no model for \"{lang}\"; available: {}", languages().join(", ")))
}

/// Per-user folder for downloaded models.
pub fn default_dir() -> Result<PathBuf> {
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| Path::new(&h).join(".local/share")))
        .context("neither LOCALAPPDATA nor HOME is set")?;
    Ok(base.join("spooky").join("models"))
}

/// Bytes to download for `lang`; 0 if there is no such language.
pub fn download_size(lang: &str) -> usize {
    model_for(lang).map_or(0, |e| e.size)
}

pub fn is_installed(lang: &str, dir: &Path) -> bool {
    [model_for(lang), entry(VAD)].into_iter().all(|e| e.is_ok_and(|e| installed_path(e, dir).exists()))
}

/// Makes sure the files for `lang` are in `dir`. `progress` gets (bytes done, bytes total).
pub fn download(lang: &str, dir: &Path, mut progress: impl FnMut(usize, usize)) -> Result<()> {
    fetch(entry(VAD)?, dir, &mut |_, _| {})?;
    fetch(model_for(lang)?, dir, &mut progress)?;
    Ok(())
}

/// Loads the model for `lang`, downloading it to `dir` first if needed.
pub fn load(lang: &str, dir: &Path, progress: impl FnMut(usize, usize)) -> Result<tinyasr::Models> {
    download(lang, dir, progress)?;
    let (asr, vad) = (installed_path(model_for(lang)?, dir), installed_path(entry(VAD)?, dir));
    let mut models = tinyasr::Models::load_file(&asr, &vad).map_err(anyhow::Error::msg)?;
    models.set_threads(thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 4)));
    Ok(models)
}

fn installed_path(e: Entry, dir: &Path) -> PathBuf {
    dir.join(REVISION).join(e.name.trim_end_matches(".gz"))
}

fn fetch(e: Entry, dir: &Path, progress: &mut dyn FnMut(usize, usize)) -> Result<()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    let path = installed_path(e, dir);
    if path.exists() {
        return Ok(());
    }
    let dir = dir.join(REVISION);
    fs::create_dir_all(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
    install(&download_file(e, progress)?, e.sha256, &path)
}

fn download_file(e: Entry, progress: &mut dyn FnMut(usize, usize)) -> Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(e.size);
    let mut attempt = 1;
    let mut had = 0;
    while let Err(err) = download_rest(e, &mut buf, progress) {
        if buf.len() > had {
            attempt = 1;
        }
        had = buf.len();
        if attempt == ATTEMPTS {
            return Err(err).with_context(|| format!("downloading {} failed", e.name));
        }
        thread::sleep(Duration::from_secs(1 << attempt));
        attempt += 1;
    }
    Ok(buf)
}

fn download_rest(e: Entry, buf: &mut Vec<u8>, progress: &mut dyn FnMut(usize, usize)) -> Result<()> {
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    let response = ureq::get(format!("{REPO_URL}/{REVISION}/models/{}", e.name))
        .config()
        .tls_config(tls)
        .timeout_connect(Some(Duration::from_secs(20)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .header("Range", format!("bytes={}-", buf.len()))
        .call()?;
    if response.status() != 206 {
        buf.clear();
    }
    let mut body = response.into_body().into_reader();
    let mut chunk = [0; 64 * 1024];
    while buf.len() < e.size {
        let n = body.read(&mut chunk)?;
        if n == 0 {
            bail!("connection closed after {} of {} bytes", buf.len(), e.size);
        }
        buf.extend_from_slice(&chunk[..n]);
        progress(buf.len(), e.size);
    }
    Ok(())
}

/// Verifies and unpacks; `path` only ever appears complete.
fn install(gz: &[u8], sha256: &str, path: &Path) -> Result<()> {
    if hex_sha256(gz) != sha256 {
        bail!("the download for {} does not match its checksum; nothing was installed", path.display());
    }
    let part = path.with_extension(format!("{}.part", std::process::id()));
    let mut file = fs::File::create(&part).with_context(|| format!("cannot write {}", part.display()))?;
    let written = io::copy(&mut flate2::read::GzDecoder::new(gz), &mut file).and_then(|_| file.sync_all());
    drop(file);
    let done = written.and_then(|()| fs::rename(&part, path));
    if done.is_err() {
        let _ = fs::remove_file(&part);
    }
    done.with_context(|| format!("cannot install {}", path.display()))
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    #[test]
    fn index_is_well_formed() {
        assert_eq!(entries().count(), INDEX.lines().count());
        assert!(entries().all(|e| e.sha256.len() == 64 && e.name.ends_with(".gz") && e.size > 0));
        entry(VAD).unwrap();
    }

    #[test]
    fn picks_a_model_per_language() {
        assert_eq!(model_for("en").unwrap().name, "en-ru-uk.tzf.gz");
        assert_eq!(model_for("bn").unwrap().name, "bn.tzf.gz");
        assert_eq!(model_for("de").unwrap().name, "fr-de.tzf.gz");
        assert!(model_for("xx").unwrap_err().to_string().contains("available"));
        for lang in languages() {
            model_for(lang).unwrap();
        }
    }

    #[test]
    fn installs_only_complete_verified_files() {
        let dir = env::temp_dir().join(format!("tav-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model");
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(b"model bytes").unwrap();
        let gz = gz.finish().unwrap();
        let cut = &gz[..gz.len() - 6];

        assert!(install(&gz, &hex_sha256(b"other"), &path).is_err());
        assert!(install(cut, &hex_sha256(cut), &path).is_err());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "a failed install left a file behind");

        install(&gz, &hex_sha256(&gz), &path).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"model bytes");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(&dir).unwrap();
    }
}
