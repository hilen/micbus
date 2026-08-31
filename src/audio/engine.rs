use std::{
    cell::RefCell,
    collections::HashMap,
    sync::{Arc, atomic::Ordering},
};

use anyhow::{Context, Result, bail};
use cpal::{
    Device, Host, SampleFormat, Stream, SupportedStreamConfig,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use ringbuf::{
    HeapCons, HeapProd, HeapRb,
    traits::{Consumer, Producer, Split},
};

use crate::audio::{Channel, DROPPED_SAMPLES, OUT_PEAK, Routing, channel};

const BUFFER_SAMPLES: usize = 4096;

thread_local! {
    // cpal streams are not Send, the engine lives on the main thread
    static STREAMS: RefCell<Vec<Stream>> = const { RefCell::new(Vec::new()) };
}

fn is_virtual(name: &str) -> bool {
    name.contains("MicBus") || name.contains("BlackHole")
}

pub fn input_names() -> Vec<String> {
    let Ok(devices) = cpal::default_host().input_devices() else {
        return vec![];
    };
    devices
        .map(|device| device.to_string())
        .filter(|name| !is_virtual(name))
        .collect()
}

pub fn virtual_output_name() -> Option<String> {
    let devices: Vec<String> = cpal::default_host()
        .output_devices()
        .ok()?
        .map(|device| device.to_string())
        .collect();
    devices
        .iter()
        .find(|name| name.contains("MicBus"))
        .or_else(|| devices.iter().find(|name| name.contains("BlackHole")))
        .cloned()
}

pub fn stop() {
    STREAMS.with_borrow_mut(Vec::clear);
}

pub fn start(routing: &Routing) -> Result<()> {
    stop();
    DROPPED_SAMPLES.store(0, Ordering::Relaxed);
    let host = cpal::default_host();

    // every output device gets the list of inputs mixed into it,
    // the virtual device first so its callback owns the out peak
    let mut outputs: Vec<(Device, SupportedStreamConfig, Vec<String>, bool)> = vec![];

    let wired: Vec<String> = routing
        .inputs
        .iter()
        .filter(|route| route.wired)
        .map(|route| route.name.clone())
        .collect();
    if !wired.is_empty()
        && let Some(name) = virtual_output_name()
    {
        let (device, config) = find_output(&host, &name)?;
        outputs.push((device, config, wired, true));
    }

    let monitored: Vec<String> = routing
        .inputs
        .iter()
        .filter(|route| route.monitor)
        .map(|route| route.name.clone())
        .collect();
    if !monitored.is_empty()
        && let Some(device) = host.default_output_device()
    {
        let name = device.to_string();
        if !is_virtual(&name) {
            let config = device.default_output_config()?;
            if config.sample_format() != SampleFormat::F32 {
                bail!("output device {name} does not use f32 samples");
            }
            outputs.push((device, config, monitored, false));
        }
    }

    let mut inputs: HashMap<String, (Device, SupportedStreamConfig, Vec<HeapProd<f32>>)> =
        HashMap::new();
    for route in &routing.inputs {
        let (device, config) = find_input(&host, &route.name)?;
        inputs.insert(route.name.clone(), (device, config, vec![]));
    }

    let mut streams: Vec<Stream> = vec![];

    for (device, config, sources, track_peak) in &mut outputs {
        let out_rate = f64::from(config.sample_rate());
        let mut readers: Vec<(SrcReader, Arc<Channel>)> = vec![];
        for name in sources.iter() {
            let (_, in_config, prods) = inputs
                .get_mut(name)
                .with_context(|| format!("input {name} missing"))?;
            let (prod, cons) = HeapRb::<f32>::new(BUFFER_SAMPLES).split();
            prods.push(prod);
            readers.push((
                SrcReader::new(cons, f64::from(in_config.sample_rate()) / out_rate),
                channel(name),
            ));
        }
        streams.push(build_output(device, config, readers, *track_peak)?);
    }

    for (name, (device, config, prods)) in inputs {
        streams.push(build_input(&device, &config, prods, channel(&name))?);
    }

    STREAMS.with_borrow_mut(|current| *current = streams);
    Ok(())
}

fn find_input(host: &Host, name: &str) -> Result<(Device, SupportedStreamConfig)> {
    let device = host
        .input_devices()?
        .find(|device| device.to_string() == name)
        .with_context(|| format!("input device not found, {name}"))?;
    let config = device.default_input_config()?;
    if config.sample_format() != SampleFormat::F32 {
        bail!("input device {name} does not use f32 samples");
    }
    Ok((device, config))
}

fn find_output(host: &Host, name: &str) -> Result<(Device, SupportedStreamConfig)> {
    let device = host
        .output_devices()?
        .find(|device| device.to_string() == name)
        .with_context(|| format!("output device not found, {name}"))?;
    let config = device.default_output_config()?;
    if config.sample_format() != SampleFormat::F32 {
        bail!("output device {name} does not use f32 samples");
    }
    Ok((device, config))
}

fn build_input(
    device: &Device,
    config: &SupportedStreamConfig,
    mut prods: Vec<HeapProd<f32>>,
    input_channel: Arc<Channel>,
) -> Result<Stream> {
    let channels = usize::from(config.channels());
    let stream = device.build_input_stream(
        (*config).into(),
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            for frame in data.chunks(channels) {
                let mono = frame.iter().sum::<f32>() / channels as f32;
                // non-negative f32 bit patterns order like integers, so an
                // integer fetch_max tracks the float peak without a CAS loop
                input_channel
                    .peak
                    .fetch_max(mono.abs().to_bits(), Ordering::Relaxed);
                for prod in &mut prods {
                    if prod.try_push(mono).is_err() {
                        DROPPED_SAMPLES.fetch_add(1, Ordering::Relaxed);
                    }
                }
            }
        },
        stream_error,
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn build_output(
    device: &Device,
    config: &SupportedStreamConfig,
    mut readers: Vec<(SrcReader, Arc<Channel>)>,
    track_peak: bool,
) -> Result<Stream> {
    let channels = usize::from(config.channels());
    let stream = device.build_output_stream(
        (*config).into(),
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            for frame in data.chunks_mut(channels) {
                let mut sample = 0.0;
                for (reader, reader_channel) in &mut readers {
                    let gain = f32::from_bits(reader_channel.gain.load(Ordering::Relaxed));
                    sample += reader.read() * gain;
                }
                if track_peak {
                    OUT_PEAK.fetch_max(sample.abs().to_bits(), Ordering::Relaxed);
                }
                let sample = sample.clamp(-1.0, 1.0);
                for out in frame {
                    *out = sample;
                }
            }
        },
        stream_error,
        None,
    )?;
    stream.play()?;
    Ok(stream)
}

fn stream_error(err: cpal::Error) {
    eprintln!("audio stream error: {err}");
}

// pulls mono samples from one input ring buffer at the output rate,
// linear interpolation covers the rate difference between the devices
struct SrcReader {
    cons: HeapCons<f32>,
    step: f64,
    pos: f64,
    prev: f32,
    next: f32,
}

impl SrcReader {
    fn new(cons: HeapCons<f32>, step: f64) -> Self {
        Self {
            cons,
            step,
            // 2.0 primes prev and next with the first two samples,
            // so the first read returns the first input sample
            pos: 2.0,
            prev: 0.0,
            next: 0.0,
        }
    }

    fn read(&mut self) -> f32 {
        while self.pos >= 1.0 {
            self.pos -= 1.0;
            self.prev = self.next;
            // on underrun hold the last sample instead of jumping to zero
            self.next = self.cons.try_pop().unwrap_or(self.next);
        }
        let value = self.prev + (self.next - self.prev) * self.pos as f32;
        self.pos += self.step;
        value
    }
}

#[cfg(test)]
mod tests {
    use ringbuf::{
        HeapRb,
        traits::{Producer, Split},
    };

    use super::SrcReader;

    fn reader_with(samples: &[f32], step: f64) -> SrcReader {
        let (mut prod, cons) = HeapRb::<f32>::new(64).split();
        for sample in samples {
            prod.try_push(*sample).expect("test buffer too small");
        }
        SrcReader::new(cons, step)
    }

    #[test]
    fn equal_rates_pass_samples_through() {
        let mut reader = reader_with(&[0.1, 0.2, 0.3, 0.4], 1.0);
        assert_eq!(reader.read(), 0.1);
        assert_eq!(reader.read(), 0.2);
        assert_eq!(reader.read(), 0.3);
        assert_eq!(reader.read(), 0.4);
    }

    #[test]
    fn upsampling_interpolates_between_samples() {
        let mut reader = reader_with(&[0.0, 1.0], 0.5);
        assert_eq!(reader.read(), 0.0);
        assert_eq!(reader.read(), 0.5);
        assert_eq!(reader.read(), 1.0);
    }

    #[test]
    fn downsampling_skips_samples() {
        let mut reader = reader_with(&[0.1, 0.2, 0.3, 0.4], 2.0);
        assert_eq!(reader.read(), 0.1);
        assert_eq!(reader.read(), 0.3);
    }

    #[test]
    fn underrun_holds_the_last_sample() {
        let mut reader = reader_with(&[0.5], 1.0);
        assert_eq!(reader.read(), 0.5);
        assert_eq!(reader.read(), 0.5);
        assert_eq!(reader.read(), 0.5);
    }
}
