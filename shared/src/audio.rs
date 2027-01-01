use std::{f32::consts::PI, path::Path, sync::mpsc};

use anyhow::{Context, Result, bail};
use cpal::{
    FromSample, Sample, SampleFormat, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use tinyasr::SAMPLE_RATE;

/// Streaming low-pass resampler to the engine's 16 kHz.
pub struct Resampler {
    up: usize,
    down: usize,
    half: usize,
    taps: Vec<f32>,
    buf: Vec<f32>,
    phase: usize,
}

impl Resampler {
    pub fn new(rate: u32) -> Result<Self> {
        if !(8_000..=384_000).contains(&rate) {
            bail!("unsupported sample rate: {rate} Hz");
        }
        let g = gcd(rate, SAMPLE_RATE);
        let (up, down) = ((SAMPLE_RATE / g) as usize, (rate / g) as usize);
        let cutoff = (SAMPLE_RATE as f32 / rate as f32).min(1.0) * 0.94;
        let half = (16.0 / cutoff).ceil() as usize;
        let mut taps = Vec::with_capacity(up * (2 * half + 1));
        for phase in 0..up {
            let row = taps.len();
            for k in 0..=2 * half {
                let x = k as f32 - half as f32 - phase as f32 / up as f32;
                let window = 0.5 + 0.5 * (PI * x / (half + 1) as f32).cos();
                taps.push(sinc(x * cutoff) * window);
            }
            let sum: f32 = taps[row..].iter().sum();
            taps[row..].iter_mut().for_each(|t| *t /= sum);
        }
        Ok(Self { up, down, half, taps, buf: vec![0.0; half], phase: 0 })
    }

    pub fn push(&mut self, input: &[f32]) -> Vec<f32> {
        if self.up == self.down {
            return input.to_vec();
        }
        self.buf.extend_from_slice(input);
        let width = 2 * self.half + 1;
        let mut out = Vec::with_capacity(input.len() * self.up / self.down + 1);
        let mut start = 0;
        while start + width <= self.buf.len() {
            let row = &self.taps[self.phase * width..][..width];
            out.push(self.buf[start..][..width].iter().zip(row).map(|(a, b)| a * b).sum());
            self.phase += self.down;
            start += self.phase / self.up;
            self.phase %= self.up;
        }
        self.buf.drain(..start);
        out
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn sinc(x: f32) -> f32 {
    if x == 0.0 { 1.0 } else { (PI * x).sin() / (PI * x) }
}

fn downmix(samples: &[f32], channels: usize) -> Vec<f32> {
    samples.chunks(channels).map(|f| f.iter().sum::<f32>() / channels as f32).collect()
}

/// Reads a WAV file as 16 kHz mono.
pub fn read_wav(path: &Path) -> Result<Vec<f32>> {
    let mut reader = hound::WavReader::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let spec = reader.spec();
    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = 2f32.powi(spec.bits_per_sample as i32 - 1);
            reader.samples::<i32>().map(|s| s.map(|s| s as f32 / scale)).collect::<Result<_, _>>()?
        }
    };
    Ok(Resampler::new(spec.sample_rate)?.push(&downmix(&samples, spec.channels as usize)))
}

fn device_name(device: &cpal::Device) -> Option<String> {
    Some(device.description().ok()?.name().to_owned())
}

/// Names of the connected microphones.
pub fn microphones() -> Vec<String> {
    let Ok(devices) = cpal::default_host().input_devices() else { return Vec::new() };
    let mut names: Vec<_> = devices.filter_map(|d| device_name(&d)).collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// An open microphone; capture stops when it is dropped.
pub struct Mic {
    _stream: cpal::Stream,
    pub sample_rate: u32,
    /// Mono audio at `sample_rate`, or the error that ended capture.
    pub audio: mpsc::Receiver<Result<Vec<f32>>>,
}

impl Mic {
    /// Uses the default microphone if `name` is None or not connected.
    pub fn open(name: Option<&str>) -> Result<Self> {
        let host = cpal::default_host();
        let device = name
            .and_then(|name| host.input_devices().ok()?.find(|d| device_name(d).as_deref() == Some(name)))
            .or_else(|| host.default_input_device())
            .context("No microphone found. Connect one and try again.")?;
        let config = device.default_input_config().context("cannot read the microphone's format")?;
        let sample_rate = config.sample_rate();
        let (tx, audio) = mpsc::channel();
        let stream = match config.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, config.into(), tx),
            SampleFormat::I16 => build::<i16>(&device, config.into(), tx),
            SampleFormat::I32 => build::<i32>(&device, config.into(), tx),
            SampleFormat::U16 => build::<u16>(&device, config.into(), tx),
            other => bail!("unsupported microphone sample format: {other}"),
        }
        .context("Can't use the microphone. Check that microphone access is on.")?;
        stream.play().context("cannot start the microphone")?;
        Ok(Self { _stream: stream, sample_rate, audio })
    }

    /// Closes the microphone and returns what it had captured but nobody has read yet.
    pub fn stop(self) -> impl Iterator<Item = Vec<f32>> {
        let Self { _stream, audio, .. } = self;
        drop(_stream);
        audio.try_iter().flatten().collect::<Vec<_>>().into_iter()
    }
}

fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    tx: mpsc::Sender<Result<Vec<f32>>>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let errors = tx.clone();
    device.build_input_stream(
        config,
        move |data: &[T], _: &_| {
            let samples: Vec<f32> = data.iter().map(|&s| f32::from_sample(s)).collect();
            let _ = tx.send(Ok(downmix(&samples, channels)));
        },
        move |e: cpal::Error| match e.kind() {
            cpal::ErrorKind::Xrun | cpal::ErrorKind::RealtimeDenied => {}
            _ => {
                let _ = errors.send(Err(e.into()));
            }
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, rate: u32) -> Vec<f32> {
        (0..rate).map(|i| (2.0 * PI * hz * i as f32 / rate as f32).sin()).collect()
    }

    fn rms(x: &[f32]) -> f32 {
        let x = &x[500..x.len() - 500];
        (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn keeps_speech_and_rejects_aliases() {
        for rate in [44_100, 48_000] {
            let speech = Resampler::new(rate).unwrap().push(&tone(1_000.0, rate));
            assert!((speech.len() as i32 - 16_000).abs() < 40, "{rate}: {} samples", speech.len());
            assert!((rms(&speech) - 0.707).abs() < 0.01, "{rate}: rms {}", rms(&speech));
            let expected = tone(1_000.0, SAMPLE_RATE);
            for i in 500..15_500 {
                assert!((speech[i] - expected[i]).abs() < 0.01, "{rate}: sample {i} is shifted");
            }
            let alias = Resampler::new(rate).unwrap().push(&tone(10_000.0, rate));
            assert!(rms(&alias) < 0.003, "{rate}: alias rms {}", rms(&alias));
        }
    }

    #[test]
    fn chunk_size_does_not_change_the_result() {
        for rate in [8_000, 44_100, 48_000] {
            let input = tone(440.0, rate);
            let whole = Resampler::new(rate).unwrap().push(&input);
            let mut r = Resampler::new(rate).unwrap();
            let chunked: Vec<f32> = input.chunks(7).flat_map(|c| r.push(c)).collect();
            assert_eq!(whole, chunked);
        }
    }

    #[test]
    fn rejects_nonsense_rates() {
        assert!(Resampler::new(0).is_err());
    }
}
