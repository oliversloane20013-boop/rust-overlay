#![windows_subsystem = "windows"]

mod cursor_check;
mod fps;
mod overlay;
mod recoil;
mod state;
mod ui;
mod weapon_detect;

use std::sync::Arc;
use parking_lot::RwLock;
use state::OverlayState;

fn main() {
    let state = Arc::new(RwLock::new(OverlayState::default()));
    overlay::run(state);
}
