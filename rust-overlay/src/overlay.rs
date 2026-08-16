use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;

use eframe::{egui, NativeOptions};
use egui::ViewportBuilder;

use crate::state::{MouseSample, OverlayState, RecoilSample};
use crate::fps::FpsTracker;
use crate::{cursor_check, recoil, ui, weapon_detect};

#[cfg(windows)]
use winapi::{
    shared::minwindef::FALSE,
    um::winuser::{
        GetAsyncKeyState, GetCursorPos, VK_F5, VK_F6, VK_INSERT, VK_LBUTTON,
    },
};

pub fn run(state: Arc<RwLock<OverlayState>>) {
    let options = NativeOptions {
        viewport: ViewportBuilder::default()
            .with_transparent(true)
            .with_always_on_top()
            .with_decorations(false)
            .with_mouse_passthrough(true)
            .with_inner_size([1.0, 1.0]) // Eframe renders via egui Areas; actual size is dynamic
            .with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "sentinel-overlay",
        options,
        Box::new(|_cc| Box::new(OverlayApp::new(state))),
    )
    .expect("failed to launch overlay window");
}

struct OverlayApp {
    state: Arc<RwLock<OverlayState>>,
    fps_tracker: FpsTracker,
    last_weapon_scan: Instant,
    last_cursor_sample: Instant,
    last_analysis: Instant,
    last_mouse_pos: (i32, i32),
    last_sample_time: u64,

    // Key state tracking (avoid repeated triggers)
    insert_was_down: bool,
    f5_was_down: bool,
    f6_was_down: bool,
    lbutton_was_down: bool,
}

impl OverlayApp {
    fn new(state: Arc<RwLock<OverlayState>>) -> Self {
        Self {
            state,
            fps_tracker: FpsTracker::new(120),
            last_weapon_scan: Instant::now(),
            last_cursor_sample: Instant::now(),
            last_analysis: Instant::now(),
            last_mouse_pos: (0, 0),
            last_sample_time: 0,
            insert_was_down: false,
            f5_was_down: false,
            f6_was_down: false,
            lbutton_was_down: false,
        }
    }

    fn elapsed_ms() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    #[cfg(windows)]
    fn key_down(vk: i32) -> bool {
        unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
    }

    #[cfg(not(windows))]
    fn key_down(_vk: i32) -> bool {
        false
    }

    #[cfg(windows)]
    fn mouse_pos() -> (i32, i32) {
        unsafe {
            let mut pt = winapi::shared::windef::POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            (pt.x, pt.y)
        }
    }

    #[cfg(not(windows))]
    fn mouse_pos() -> (i32, i32) {
        (0, 0)
    }

    fn poll_input(&mut self) {
        let now_ms = Self::elapsed_ms();

        // INSERT — toggle overlay visibility
        #[cfg(windows)]
        let insert_down = Self::key_down(VK_INSERT);
        #[cfg(not(windows))]
        let insert_down = false;

        if insert_down && !self.insert_was_down {
            self.state.write().visible ^= true;
        }
        self.insert_was_down = insert_down;

        // F5 — toggle cursor check
        #[cfg(windows)]
        let f5_down = Self::key_down(VK_F5);
        #[cfg(not(windows))]
        let f5_down = false;

        if f5_down && !self.f5_was_down {
            let mut s = self.state.write();
            s.cursor_check_active ^= true;
            if s.cursor_check_active {
                s.mouse_samples.clear();
                s.click_timestamps.clear();
            }
        }
        self.f5_was_down = f5_down;

        // F6 (hold) — record recoil burst
        #[cfg(windows)]
        let f6_down = Self::key_down(VK_F6);
        #[cfg(not(windows))]
        let f6_down = false;

        {
            let mut s = self.state.write();
            if f6_down && !self.f6_was_down {
                s.recoil_recording = true;
                s.recoil_samples.clear();
            } else if !f6_down && self.f6_was_down && s.recoil_recording {
                // Key released — finalize analysis
                s.recoil_recording = false;
                let weapon = s.current_weapon.clone();
                let samples = s.recoil_samples.clone();
                s.recoil_analysis = recoil::analyze_recoil(&samples, &weapon);
            }
        }
        self.f6_was_down = f6_down;

        // Left click timestamps for cursor check
        #[cfg(windows)]
        let lbutton_down = Self::key_down(VK_LBUTTON);
        #[cfg(not(windows))]
        let lbutton_down = false;

        if lbutton_down && !self.lbutton_was_down {
            let mut s = self.state.write();
            if s.cursor_check_active {
                if s.click_timestamps.len() >= 500 {
                    s.click_timestamps.pop_front();
                }
                s.click_timestamps.push_back(now_ms);
            }
        }
        self.lbutton_was_down = lbutton_down;

        // Mouse movement sampling
        if self.last_cursor_sample.elapsed() >= Duration::from_millis(1) {
            let (mx, my) = Self::mouse_pos();
            let dx = (mx - self.last_mouse_pos.0) as f32;
            let dy = (my - self.last_mouse_pos.1) as f32;
            let dt = now_ms.saturating_sub(self.last_sample_time);

            if (dx.abs() > 0.0 || dy.abs() > 0.0) && dt > 0 {
                let sample = MouseSample { dx, dy, timestamp_ms: now_ms };

                let mut s = self.state.write();
                if s.cursor_check_active {
                    if s.mouse_samples.len() >= 2000 {
                        s.mouse_samples.pop_front();
                    }
                    s.mouse_samples.push_back(sample.clone());
                }

                if s.recoil_recording {
                    let shot_index = s.recoil_samples.len();
                    if s.recoil_samples.len() < 500 {
                        s.recoil_samples.push_back(RecoilSample {
                            dx,
                            dy,
                            shot_index,
                            timestamp_ms: now_ms,
                        });
                    }
                }
            }

            self.last_mouse_pos = (mx, my);
            self.last_sample_time = now_ms;
            self.last_cursor_sample = Instant::now();
        }
    }

    fn poll_weapon(&mut self) {
        if self.last_weapon_scan.elapsed() >= Duration::from_millis(500) {
            let scan_active = self.state.read().weapon_scan_active;
            if scan_active {
                let weapon = weapon_detect::scan_weapon();
                self.state.write().current_weapon = weapon;
            }
            self.last_weapon_scan = Instant::now();
        }
    }

    fn poll_analysis(&mut self) {
        if self.last_analysis.elapsed() >= Duration::from_millis(250) {
            let (active, samples_len) = {
                let s = self.state.read();
                (s.cursor_check_active, s.mouse_samples.len())
            };

            if active && samples_len >= 50 {
                let (samples, clicks) = {
                    let s = self.state.read();
                    (s.mouse_samples.clone(), s.click_timestamps.clone())
                };
                let metrics = cursor_check::analyze(&samples, &clicks);
                self.state.write().cursor_metrics = metrics;
            }

            self.last_analysis = Instant::now();
        }
    }
}

impl eframe::App for OverlayApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0] // fully transparent background
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_input();
        self.poll_weapon();
        self.poll_analysis();

        // FPS
        let fps = self.fps_tracker.tick();
        self.state.write().fps = fps;

        // Render
        let mut s = self.state.write();
        ui::render(ctx, &mut s);

        // Request continuous repaint (overlay must be always-live)
        ctx.request_repaint_after(Duration::from_millis(4)); // ~250fps ceiling
    }
}
