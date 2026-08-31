use anyhow::{Result, bail};

use crate::audio::Routing;

pub fn input_names() -> Vec<String> {
    vec![]
}

pub fn virtual_output_name() -> Option<String> {
    None
}

pub fn stop() {}

pub fn start(routing: &Routing) -> Result<()> {
    bail!(
        "audio routing works only on macOS, requested {} inputs",
        routing.inputs.len()
    )
}
