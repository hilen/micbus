#![allow(incomplete_features)]
#![feature(specialization)]
#![feature(arbitrary_self_types)]

mod app;
mod audio;
mod driver;
mod settings;
mod ui;

pub use app::MicBusApp;
pub use ui::{PatchBoard, STYLES};

#[cfg(ios)]
hilen::register_app!(MicBusApp);
