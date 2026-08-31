use std::{collections::HashMap, sync::LazyLock};

use hilen::store::OnDisk;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct MicSettings {
    pub wired: bool,
    pub monitor: bool,
    pub gain: f32,
}

impl Default for MicSettings {
    fn default() -> Self {
        // wired by default, so a fresh install mixes every mic
        // into the virtual device without any setup
        Self {
            wired: true,
            monitor: false,
            gain: 1.0,
        }
    }
}

static MICS: LazyLock<OnDisk<HashMap<String, MicSettings>>> =
    LazyLock::new(|| OnDisk::new("mics.json"));

pub fn mic(name: &str) -> MicSettings {
    MICS.get()
        .and_then(|mics| mics.get(name).copied())
        .unwrap_or_default()
}

pub fn set_mic(name: &str, mic: MicSettings) {
    MICS.edit(|mics| {
        mics.insert(name.to_string(), mic);
    });
}
