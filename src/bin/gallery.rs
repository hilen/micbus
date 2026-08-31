use hilen::{
    App,
    refs::Own,
    ui::{Setup, Size, UIManager, View},
};
use micbus::{PatchBoard, STYLES};

#[derive(Default)]
struct GalleryApp;

impl App for GalleryApp {
    fn make_root_view(&self) -> Own<dyn View> {
        let mut board = PatchBoard::new();
        board.style = STYLES[0];
        board
    }

    fn before_launch(&self) {
        UIManager::override_scale(8);
    }

    fn initial_size(&self) -> Size {
        (3400, 2140).into()
    }
}

fn main() {
    GalleryApp::start();
}
