use std::collections::VecDeque;
use chrono::{DateTime, Local};

#[derive(Debug, Clone, PartialEq)]
pub enum WeaponClass {
    Ak47,
    Lr300,
    Mp5,
    M249,
    Sar,
    SemiPistol,
    Unknown(String),
    None,
}

impl WeaponClass {
    pub fn display_name(&self) -> &str {
        match self {
            WeaponClass::Ak47 => "AK-47",
            WeaponClass::Lr300 => "LR-300",
            WeaponClass::Mp5 => "MP5A4",
            WeaponClass::M249 => "M249",
            WeaponClass::Sar => "Semi-Auto Rifle",
            WeaponClass::SemiPistol => "Semi-Auto Pistol",
            WeaponClass::Unknown(s) => s.as_str(),
            WeaponClass::None => "None",
        }
    }

    pub fn is_automatic(&self) -> bool {
        matches!(self, WeaponClass::Ak47 | WeaponClass::Lr300 | WeaponClass::Mp5 | WeaponClass::M249)
    }

    // Reference recoil curves (x, y deltas per shot, normalized)
    pub fn recoil_pattern(&self) -> Vec<(f32, f32)> {
        match self {
            WeaponClass::Ak47 => vec![
                (0.0, -2.0), (0.3, -3.5), (-0.2, -4.0), (0.5, -3.8),
                (0.8, -3.2), (0.4, -2.9), (-0.3, -3.1), (0.6, -2.7),
                (0.9, -2.4), (0.3, -2.2), (-0.4, -2.5), (0.7, -2.1),
                (1.1, -1.9), (0.5, -1.7), (-0.2, -1.8), (0.8, -1.5),
                (1.2, -1.3), (0.6, -1.1), (-0.1, -1.2), (0.9, -1.0),
                (1.3, -0.9), (0.7, -0.8), (0.2, -0.9), (1.0, -0.7),
                (1.4, -0.6), (0.8, -0.5), (0.3, -0.6), (1.1, -0.4),
                (1.5, -0.3), (0.9, -0.2),
            ],
            WeaponClass::Lr300 => vec![
                (0.0, -1.5), (0.2, -2.8), (-0.1, -3.2), (0.3, -3.0),
                (0.5, -2.6), (0.2, -2.3), (-0.2, -2.5), (0.4, -2.1),
                (0.6, -1.9), (0.2, -1.7), (-0.3, -1.9), (0.5, -1.6),
                (0.8, -1.4), (0.3, -1.2), (-0.1, -1.3), (0.6, -1.0),
                (0.9, -0.9), (0.4, -0.7), (0.0, -0.8), (0.7, -0.6),
                (1.0, -0.5), (0.5, -0.4), (0.1, -0.5), (0.8, -0.3),
                (1.1, -0.2), (0.6, -0.1), (0.2, -0.2), (0.9, 0.0),
                (1.2, 0.1), (0.7, 0.2),
            ],
            WeaponClass::Mp5 => vec![
                (0.0, -1.0), (0.1, -1.8), (-0.1, -2.1), (0.2, -2.0),
                (0.3, -1.7), (0.1, -1.5), (-0.1, -1.6), (0.2, -1.4),
                (0.4, -1.2), (0.1, -1.1), (-0.2, -1.2), (0.3, -1.0),
                (0.5, -0.9), (0.2, -0.7), (0.0, -0.8), (0.4, -0.6),
                (0.6, -0.5), (0.3, -0.4), (0.0, -0.4), (0.5, -0.3),
                (0.7, -0.2), (0.4, -0.1), (0.1, -0.2), (0.6, 0.0),
                (0.8, 0.1), (0.5, 0.1), (0.2, 0.1), (0.7, 0.2),
                (0.9, 0.2), (0.6, 0.3),
            ],
            WeaponClass::M249 => vec![
                (0.0, -2.5), (0.4, -4.0), (-0.3, -4.5), (0.6, -4.2),
                (1.0, -3.8), (0.5, -3.4), (-0.4, -3.6), (0.7, -3.1),
                (1.1, -2.8), (0.4, -2.5), (-0.5, -2.8), (0.8, -2.4),
                (1.3, -2.1), (0.6, -1.9), (-0.3, -2.1), (0.9, -1.7),
                (1.4, -1.5), (0.7, -1.3), (-0.2, -1.4), (1.0, -1.1),
                (1.5, -1.0), (0.8, -0.8), (0.2, -0.9), (1.1, -0.7),
                (1.6, -0.6), (0.9, -0.4), (0.3, -0.5), (1.2, -0.3),
                (1.7, -0.2), (1.0, -0.1),
            ],
            _ => vec![],
        }
    }
}

#[derive(Debug, Clone)]
pub struct MouseSample {
    pub dx: f32,
    pub dy: f32,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone)]
pub struct CursorMetrics {
    pub entropy_score: f32,       // 0.0 = perfectly linear (sus), 1.0 = chaotic (human)
    pub click_variance: f32,      // variance in click timing intervals
    pub trajectory_linearity: f32,// 0.0 = straight line (sus), 1.0 = natural curve
    pub avg_speed: f32,           // pixels/ms
    pub speed_variance: f32,      // variance in speed (low = sus)
    pub overall_score: f32,       // composite 0-100, higher = more human
    pub flag: CursorFlag,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CursorFlag {
    Clean,
    Suspicious,
    Flagged,
    Insufficient,
}

impl CursorFlag {
    pub fn label(&self) -> &str {
        match self {
            CursorFlag::Clean => "CLEAN",
            CursorFlag::Suspicious => "SUSPICIOUS",
            CursorFlag::Flagged => "FLAGGED",
            CursorFlag::Insufficient => "SAMPLING...",
        }
    }
    pub fn color(&self) -> egui::Color32 {
        match self {
            CursorFlag::Clean => egui::Color32::from_rgb(0, 210, 120),
            CursorFlag::Suspicious => egui::Color32::from_rgb(255, 180, 0),
            CursorFlag::Flagged => egui::Color32::from_rgb(220, 50, 50),
            CursorFlag::Insufficient => egui::Color32::from_rgb(120, 120, 140),
        }
    }
}

impl Default for CursorMetrics {
    fn default() -> Self {
        Self {
            entropy_score: 0.0,
            click_variance: 0.0,
            trajectory_linearity: 0.0,
            avg_speed: 0.0,
            speed_variance: 0.0,
            overall_score: 0.0,
            flag: CursorFlag::Insufficient,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RecoilSample {
    pub dx: f32,
    pub dy: f32,
    pub shot_index: usize,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone)]
pub struct RecoilAnalysis {
    pub weapon: WeaponClass,
    pub shot_count: usize,
    pub compensation_score: f32,   // 0-100
    pub pattern_match: f32,        // how closely player's pull matches reference
    pub avg_dx_error: f32,
    pub avg_dy_error: f32,
    pub consistency: f32,          // variance in compensation between bursts
    pub recorded_pattern: Vec<(f32, f32)>,
}

impl Default for RecoilAnalysis {
    fn default() -> Self {
        Self {
            weapon: WeaponClass::None,
            shot_count: 0,
            compensation_score: 0.0,
            pattern_match: 0.0,
            avg_dx_error: 0.0,
            avg_dy_error: 0.0,
            consistency: 0.0,
            recorded_pattern: vec![],
        }
    }
}

#[derive(Debug)]
pub struct OverlayState {
    // UI
    pub visible: bool,
    pub tab: OverlayTab,
    pub session_start: DateTime<Local>,

    // Weapon
    pub current_weapon: WeaponClass,
    pub weapon_scan_active: bool,
    pub last_weapon_scan_ms: u64,

    // Cursor check
    pub mouse_samples: VecDeque<MouseSample>,
    pub click_timestamps: VecDeque<u64>,
    pub cursor_metrics: CursorMetrics,
    pub cursor_check_active: bool,

    // Recoil
    pub recoil_samples: VecDeque<RecoilSample>,
    pub recoil_analysis: RecoilAnalysis,
    pub recoil_recording: bool,
    pub recoil_burst_count: usize,

    // FPS
    pub fps: f32,
    pub frame_times: VecDeque<f32>,

    // Settings
    pub crosshair_enabled: bool,
    pub crosshair_size: f32,
    pub crosshair_color: egui::Color32,
    pub crosshair_style: CrosshairStyle,
    pub fov_circle_enabled: bool,
    pub fov_radius: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OverlayTab {
    CursorCheck,
    RecoilAnalyzer,
    WeaponDetection,
    Settings,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CrosshairStyle {
    Cross,
    Dot,
    Circle,
    TStyle,
}

impl Default for OverlayState {
    fn default() -> Self {
        Self {
            visible: true,
            tab: OverlayTab::CursorCheck,
            session_start: Local::now(),

            current_weapon: WeaponClass::None,
            weapon_scan_active: true,
            last_weapon_scan_ms: 0,

            mouse_samples: VecDeque::with_capacity(2000),
            click_timestamps: VecDeque::with_capacity(500),
            cursor_metrics: CursorMetrics::default(),
            cursor_check_active: false,

            recoil_samples: VecDeque::with_capacity(500),
            recoil_analysis: RecoilAnalysis::default(),
            recoil_recording: false,
            recoil_burst_count: 0,

            fps: 0.0,
            frame_times: VecDeque::with_capacity(120),

            crosshair_enabled: true,
            crosshair_size: 8.0,
            crosshair_color: egui::Color32::from_rgb(0, 255, 140),
            crosshair_style: CrosshairStyle::Cross,
            fov_circle_enabled: false,
            fov_radius: 80.0,
        }
    }
}
