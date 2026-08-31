use hilen::{
    App, Window,
    filesystem::Paths,
    refs::Own,
    store::OnDisk,
    ui::{Setup, Size, UIManager, View},
};

use crate::ui::RootScreen;

#[derive(Default)]
pub struct MicBusApp;

impl App for MicBusApp {
    fn make_root_view(&self) -> Own<dyn View> {
        RootScreen::new()
    }

    fn before_launch(&self) {
        let dir = Paths::storage();
        std::fs::create_dir_all(&dir).expect("Failed to create storage dir");
        OnDisk::<()>::set_root_path(dir);
        UIManager::override_scale(3);
    }

    fn after_launch(&self) {
        Window::set_title("MicBus");
    }

    fn initial_size(&self) -> Size {
        (1900, 1750).into()
    }
}
