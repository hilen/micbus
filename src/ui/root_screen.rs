use hilen::{
    dispatch::{on_main, sleep, spawn},
    refs::Weak,
    ui::{Label, Setup, UIManager, ViewData, view},
};

use crate::{audio, driver, ui::PatchBoard};

#[view]
pub struct RootScreen {
    #[init]
    board: PatchBoard,
    status: Label,
}

impl Setup for RootScreen {
    fn setup(self: Weak<Self>) {
        UIManager::set_clear_color("#0D1322");

        self.status.set_text_size(12).set_text_color("#5A6B8C");
        self.status.place().b(10).lr(20).h(18);

        self.board.changed.sub(move || self.apply());

        self.apply();
        self.ensure_driver();
    }
}

impl RootScreen {
    fn apply(self: Weak<Self>) {
        match audio::start(&self.board.routing()) {
            Ok(()) => self.show_status(),
            Err(err) => {
                self.status.set_text(format!("Error, {err}"));
            }
        }
    }

    fn show_status(self: Weak<Self>) {
        let mut text = match audio::virtual_output_name() {
            Some(name) => {
                format!("Sending mix to {name}. Pick it as the microphone in the call app.")
            }
            None => "Virtual device not installed. Only monitoring works.".to_string(),
        };
        let dropped = audio::dropped_samples();
        if dropped > 0 {
            text.push_str(&format!(" Dropped {dropped} samples."));
        }
        self.status.set_text(text);
    }

    fn ensure_driver(self: Weak<Self>) {
        if audio::virtual_output_name().is_some() {
            return;
        }
        let Some(bundle) = driver::bundle_path() else {
            self.status
                .set_text("Virtual device missing and the driver bundle was not found.");
            return;
        };
        self.status.set_text(
            "Installing the MicBus virtual device, enter the admin password in the dialog.",
        );
        spawn(async move {
            let result = driver::install(&bundle);
            match result {
                Ok(()) => {
                    // coreaudiod restarts after the install, wait for the device
                    for _ in 0..20 {
                        sleep(0.5).await;
                        if audio::virtual_output_name().is_some() {
                            break;
                        }
                    }
                    on_main(move || {
                        if self.is_ok() {
                            self.apply();
                        }
                    });
                }
                Err(err) => on_main(move || {
                    if self.is_ok() {
                        self.status.set_text(format!("Error, {err}"));
                    }
                }),
            }
        });
    }
}
