use std::{
    collections::HashMap,
    sync::{
        Arc, LazyLock, Mutex,
        atomic::{AtomicU32, AtomicU64, Ordering},
    },
};

#[cfg(target_os = "macos")]
mod engine;
#[cfg(target_os = "macos")]
pub use engine::*;

#[cfg(not(target_os = "macos"))]
mod stub;
#[cfg(not(target_os = "macos"))]
pub use stub::*;

pub struct InputRoute {
    pub name: String,
    pub wired: bool,
    pub monitor: bool,
}

pub struct Routing {
    pub inputs: Vec<InputRoute>,
}

pub(crate) struct Channel {
    pub gain: AtomicU32,
    pub peak: AtomicU32,
}

static CHANNELS: LazyLock<Mutex<HashMap<String, Arc<Channel>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) static OUT_PEAK: AtomicU32 = AtomicU32::new(0);
pub(crate) static DROPPED_SAMPLES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn channel(name: &str) -> Arc<Channel> {
    CHANNELS
        .lock()
        .unwrap()
        .entry(name.to_string())
        .or_insert_with(|| {
            Arc::new(Channel {
                gain: AtomicU32::new(1.0f32.to_bits()),
                peak: AtomicU32::new(0),
            })
        })
        .clone()
}

pub fn set_gain(name: &str, gain: f32) {
    channel(name).gain.store(gain.to_bits(), Ordering::Relaxed);
}

/// Latest input peak since the last call, resets on read.
pub fn peak(name: &str) -> f32 {
    f32::from_bits(channel(name).peak.swap(0, Ordering::Relaxed))
}

/// Latest mix peak on the virtual device since the last call, resets on read.
pub fn out_peak() -> f32 {
    f32::from_bits(OUT_PEAK.swap(0, Ordering::Relaxed))
}

pub fn dropped_samples() -> u64 {
    DROPPED_SAMPLES.load(Ordering::Relaxed)
}
