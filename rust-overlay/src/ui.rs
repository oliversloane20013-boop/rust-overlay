use egui::{
    Color32, Context, FontId, Frame, Margin, RichText, Rounding, Stroke, Vec2,
};
use egui_plot::{Line, Plot, PlotPoints};
use crate::state::{CrosshairStyle, CursorFlag, OverlayState, OverlayTab, WeaponClass};

// Design tokens
const BG_PANEL: Color32 = Color32::from_rgba_premultiplied(12, 13, 18, 230);
const BG_CARD: Color32 = Color32::from_rgba_premultiplied(18, 20, 28, 240);
const BG_CARD2: Color32 = Color32::from_rgba_premultiplied(22, 25, 35, 240);
const ACCENT: Color32 = Color32::from_rgb(0, 210, 120);
const ACCENT_DIM: Color32 = Color32::from_rgba_premultiplied(0, 210, 120, 60);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(220, 225, 235);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(110, 120, 140);
const WARN: Color32 = Color32::from_rgb(255, 180, 0);
const DANGER: Color32 = Color32::from_rgb(210, 50, 50);
const BORDER: Color32 = Color32::from_rgba_premultiplied(60, 70, 90, 180);

pub fn render(ctx: &Context, state: &mut OverlayState) {
    if !state.visible {
        render_hud_only(ctx, state);
        return;
    }

    apply_style(ctx);

    // Main panel
    egui::Window::new("##main")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_size([420.0, 560.0])
        .anchor(egui::Align2::LEFT_TOP, [20.0, 20.0])
        .frame(
            Frame::none()
                .fill(BG_PANEL)
                .rounding(Rounding::same(10.0))
                .stroke(Stroke::new(1.0, BORDER))
                .inner_margin(Margin::same(0.0)),
        )
        .show(ctx, |ui| {
            ui.set_min_size([420.0, 560.0].into());

            // Header
            render_header(ui, state);

            // Tab bar
            render_tabs(ui, state);

            egui::ScrollArea::vertical()
                .max_height(460.0)
                .show(ui, |ui| {
                    ui.add_space(8.0);
                    match state.tab {
                        OverlayTab::CursorCheck => render_cursor_tab(ui, state),
                        OverlayTab::RecoilAnalyzer => render_recoil_tab(ui, state),
                        OverlayTab::WeaponDetection => render_weapon_tab(ui, state),
                        OverlayTab::Settings => render_settings_tab(ui, state),
                    }
                    ui.add_space(12.0);
                });
        });

    // Always-on HUD elements
    render_hud_only(ctx, state);
}

fn render_hud_only(ctx: &Context, state: &OverlayState) {
    // Crosshair
    if state.crosshair_enabled {
        let screen = ctx.screen_rect();
        let cx = screen.center().x;
        let cy = screen.center().y;

        egui::Area::new(egui::Id::new("crosshair"))
            .fixed_pos([0.0, 0.0])
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                let painter = ui.painter();
                let center = egui::pos2(cx, cy);
                let s = state.crosshair_size;
                let c = state.crosshair_color;

                match state.crosshair_style {
                    CrosshairStyle::Cross => {
                        painter.line_segment(
                            [egui::pos2(cx - s, cy), egui::pos2(cx + s, cy)],
                            Stroke::new(1.5, c),
                        );
                        painter.line_segment(
                            [egui::pos2(cx, cy - s), egui::pos2(cx, cy + s)],
                            Stroke::new(1.5, c),
                        );
                        // Gap
                        painter.circle_filled(center, 2.0, BG_PANEL);
                    }
                    CrosshairStyle::Dot => {
                        painter.circle_filled(center, 2.5, c);
                    }
                    CrosshairStyle::Circle => {
                        painter.circle_stroke(center, s, Stroke::new(1.5, c));
                        painter.circle_filled(center, 1.5, c);
                    }
                    CrosshairStyle::TStyle => {
                        painter.line_segment(
                            [egui::pos2(cx - s, cy), egui::pos2(cx + s, cy)],
                            Stroke::new(1.5, c),
                        );
                        painter.line_segment(
                            [egui::pos2(cx, cy), egui::pos2(cx, cy + s)],
                            Stroke::new(1.5, c),
                        );
                    }
                }

                // FOV circle
                if state.fov_circle_enabled {
                    painter.circle_stroke(
                        center,
                        state.fov_radius,
                        Stroke::new(1.0, Color32::from_rgba_premultiplied(255, 255, 255, 60)),
                    );
                }
            });
    }

    // FPS counter (always visible)
    egui::Area::new(egui::Id::new("fps_hud"))
        .fixed_pos([20.0, 0.0])
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            let fps_color = if state.fps >= 60.0 {
                ACCENT
            } else if state.fps >= 30.0 {
                WARN
            } else {
                DANGER
            };
            ui.label(
                RichText::new(format!("{:.0} FPS", state.fps))
                    .color(fps_color)
                    .font(FontId::monospace(11.0)),
            );
        });
}

fn render_header(ui: &mut egui::Ui, state: &OverlayState) {
    let elapsed = chrono::Local::now()
        .signed_duration_since(state.session_start)
        .num_seconds();
    let h = elapsed / 3600;
    let m = (elapsed % 3600) / 60;
    let s = elapsed % 60;

    Frame::none()
        .fill(BG_CARD)
        .rounding(Rounding {
            nw: 10.0, ne: 10.0, sw: 0.0, se: 0.0,
        })
        .inner_margin(Margin::symmetric(16.0, 10.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Logo / title
                ui.label(
                    RichText::new("◈  SENTINEL")
                        .font(FontId::proportional(15.0))
                        .color(ACCENT)
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Session timer
                    ui.label(
                        RichText::new(format!("{:02}:{:02}:{:02}", h, m, s))
                            .font(FontId::monospace(11.0))
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(8.0);
                    // Current weapon badge
                    let weapon_text = state.current_weapon.display_name();
                    let badge_color = if state.current_weapon == WeaponClass::None {
                        TEXT_SECONDARY
                    } else {
                        ACCENT
                    };
                    ui.label(
                        RichText::new(format!("⚙ {}", weapon_text))
                            .font(FontId::monospace(11.0))
                            .color(badge_color),
                    );
                });
            });
        });

    ui.separator();
}

fn render_tabs(ui: &mut egui::Ui, state: &mut OverlayState) {
    Frame::none()
        .fill(BG_CARD)
        .inner_margin(Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let tabs = [
                    (OverlayTab::CursorCheck, "CURSOR"),
                    (OverlayTab::RecoilAnalyzer, "RECOIL"),
                    (OverlayTab::WeaponDetection, "WEAPON"),
                    (OverlayTab::Settings, "CONFIG"),
                ];

                for (tab, label) in tabs {
                    let active = state.tab == tab;
                    let text = RichText::new(label)
                        .font(FontId::monospace(11.0))
                        .color(if active { ACCENT } else { TEXT_SECONDARY });

                    let btn = egui::Button::new(text)
                        .fill(if active { ACCENT_DIM } else { Color32::TRANSPARENT })
                        .rounding(Rounding::same(4.0))
                        .stroke(Stroke::new(
                            if active { 1.0 } else { 0.0 },
                            if active { ACCENT } else { Color32::TRANSPARENT },
                        ))
                        .min_size([88.0, 24.0].into());

                    if ui.add(btn).clicked() {
                        state.tab = tab;
                    }
                }
            });
        });
}

fn render_cursor_tab(ui: &mut egui::Ui, state: &mut OverlayState) {
    let m = &state.cursor_metrics;

    ui.horizontal(|ui| {
        ui.add_space(12.0);

        // Status badge
        let flag_color = m.flag.color();
        let flag_label = m.flag.label();

        Frame::none()
            .fill(Color32::from_rgba_premultiplied(
                flag_color.r() / 6,
                flag_color.g() / 6,
                flag_color.b() / 6,
                200,
            ))
            .rounding(Rounding::same(6.0))
            .stroke(Stroke::new(1.0, flag_color))
            .inner_margin(Margin::symmetric(12.0, 6.0))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(flag_label)
                        .font(FontId::monospace(13.0))
                        .color(flag_color)
                        .strong(),
                );
            });

        ui.add_space(8.0);

        // Overall score
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(12.0, 6.0))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(format!("HUMAN SCORE  {:.1}", m.overall_score))
                        .font(FontId::monospace(12.0))
                        .color(TEXT_PRIMARY),
                );
            });
    });

    ui.add_space(10.0);

    // Metrics grid
    let metrics = [
        ("ENTROPY", m.entropy_score * 100.0, "movement randomness"),
        ("TRAJ NATURAL", (1.0 - m.trajectory_linearity) * 100.0, "path non-linearity"),
        ("SPEED VAR", m.speed_variance * 100.0, "velocity irregularity"),
        ("CLICK VAR", m.click_variance * 100.0, "click timing variance"),
        ("AVG SPEED", m.avg_speed * 1000.0, "px/sec"),
    ];

    for (label, value, hint) in metrics {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            Frame::none()
                .fill(BG_CARD2)
                .rounding(Rounding::same(5.0))
                .inner_margin(Margin::symmetric(10.0, 7.0))
                .show(ui, |ui| {
                    ui.set_min_width(392.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(label)
                                .font(FontId::monospace(11.0))
                                .color(TEXT_SECONDARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(hint)
                                    .font(FontId::monospace(10.0))
                                    .color(TEXT_SECONDARY),
                            );
                            ui.add_space(8.0);
                            let bar_color = score_color(value);
                            ui.label(
                                RichText::new(format!("{:.1}", value))
                                    .font(FontId::monospace(12.0))
                                    .color(bar_color),
                            );
                        });
                    });

                    // Progress bar
                    let bar_rect = ui.next_widget_position();
                    let bar_w = 392.0 - 20.0;
                    let bar_h = 2.0;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(bar_rect.x, bar_rect.y),
                            Vec2::new(bar_w, bar_h),
                        ),
                        Rounding::same(1.0),
                        BG_CARD,
                    );
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            egui::pos2(bar_rect.x, bar_rect.y),
                            Vec2::new(bar_w * (value / 100.0).clamp(0.0, 1.0), bar_h),
                        ),
                        Rounding::same(1.0),
                        score_color(value),
                    );
                    ui.add_space(2.0);
                });
        });
        ui.add_space(4.0);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        let btn_text = if state.cursor_check_active { "◼  STOP SAMPLING" } else { "▶  START SAMPLING" };
        let btn = egui::Button::new(
            RichText::new(btn_text)
                .font(FontId::monospace(11.0))
                .color(if state.cursor_check_active { DANGER } else { ACCENT }),
        )
        .fill(BG_CARD2)
        .rounding(Rounding::same(5.0))
        .min_size([200.0, 30.0].into());

        if ui.add(btn).clicked() {
            state.cursor_check_active = !state.cursor_check_active;
            if state.cursor_check_active {
                state.mouse_samples.clear();
                state.click_timestamps.clear();
            }
        }

        ui.add_space(8.0);
        ui.label(
            RichText::new(format!("{} samples", state.mouse_samples.len()))
                .font(FontId::monospace(10.0))
                .color(TEXT_SECONDARY),
        );
    });
}

fn render_recoil_tab(ui: &mut egui::Ui, state: &mut OverlayState) {
    let a = &state.recoil_analysis;

    // Score header
    ui.horizontal(|ui| {
        ui.add_space(12.0);

        let score_color = score_color(a.compensation_score);
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(180.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("COMPENSATION")
                            .font(FontId::monospace(10.0))
                            .color(TEXT_SECONDARY),
                    );
                    ui.label(
                        RichText::new(format!("{:.1}%", a.compensation_score))
                            .font(FontId::proportional(24.0))
                            .color(score_color)
                            .strong(),
                    );
                });
            });

        ui.add_space(8.0);

        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::symmetric(12.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(180.0);
                ui.vertical(|ui| {
                    stat_row(ui, "PATTERN MATCH", format!("{:.1}%", a.pattern_match));
                    stat_row(ui, "CONSISTENCY", format!("{:.1}%", a.consistency));
                    stat_row(ui, "SHOTS", format!("{}", a.shot_count));
                    stat_row(ui, "WEAPON", a.weapon.display_name().to_string());
                });
            });
    });

    ui.add_space(10.0);

    // Plot: recorded vs reference pattern
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(6.0))
            .inner_margin(Margin::same(8.0))
            .show(ui, |ui| {
                ui.set_min_width(392.0);
                ui.label(
                    RichText::new("RECOIL PATTERN  (recorded vs reference)")
                        .font(FontId::monospace(10.0))
                        .color(TEXT_SECONDARY),
                );
                ui.add_space(4.0);

                let reference = state.current_weapon.recoil_pattern();
                let recorded = a.recorded_pattern.clone();

                let ref_points: PlotPoints = PlotPoints::from_iter(
                    reference.iter().enumerate().map(|(i, (x, y))| [*x as f64 + i as f64 * 0.01, *y as f64]),
                );
                let rec_points: PlotPoints = PlotPoints::from_iter(
                    recorded.iter().enumerate().map(|(i, (x, y))| [*x as f64 + i as f64 * 0.01, *y as f64]),
                );

                Plot::new("recoil_plot")
                    .height(160.0)
                    .width(376.0)
                    .show_axes([false, false])
                    .show_grid([false, false])
                    .data_aspect(1.0)
                    .show(ui, |plot_ui| {
                        plot_ui.line(
                            Line::new(ref_points)
                                .color(Color32::from_rgba_premultiplied(0, 210, 120, 100))
                                .width(1.5)
                                .name("Reference"),
                        );
                        plot_ui.line(
                            Line::new(rec_points)
                                .color(Color32::from_rgba_premultiplied(255, 180, 0, 200))
                                .width(1.5)
                                .name("Your pattern"),
                        );
                    });
            });
    });

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        let btn_text = if state.recoil_recording { "◼  STOP RECORDING" } else { "▶  RECORD BURST" };
        let btn = egui::Button::new(
            RichText::new(btn_text)
                .font(FontId::monospace(11.0))
                .color(if state.recoil_recording { DANGER } else { ACCENT }),
        )
        .fill(BG_CARD2)
        .rounding(Rounding::same(5.0))
        .min_size([200.0, 30.0].into());

        if ui.add(btn).clicked() {
            if state.recoil_recording {
                state.recoil_recording = false;
                // Analysis is updated in the main loop when recording stops
            } else {
                state.recoil_recording = true;
                state.recoil_samples.clear();
            }
        }

        ui.add_space(8.0);
        if state.recoil_recording {
            ui.label(
                RichText::new("● LIVE")
                    .font(FontId::monospace(11.0))
                    .color(DANGER),
            );
        }
    });
}

fn render_weapon_tab(ui: &mut egui::Ui, state: &mut OverlayState) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(8.0))
            .inner_margin(Margin::symmetric(16.0, 12.0))
            .show(ui, |ui| {
                ui.set_min_width(392.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("CURRENT WEAPON")
                            .font(FontId::monospace(10.0))
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(4.0);

                    let (name, color) = match &state.current_weapon {
                        WeaponClass::None => ("—  NONE", TEXT_SECONDARY),
                        w => (w.display_name(), ACCENT),
                    };

                    ui.label(
                        RichText::new(name)
                            .font(FontId::proportional(20.0))
                            .color(color)
                            .strong(),
                    );

                    ui.add_space(4.0);
                    let auto_label = if state.current_weapon.is_automatic() {
                        "AUTO  ●"
                    } else {
                        "SEMI  ○"
                    };
                    ui.label(
                        RichText::new(auto_label)
                            .font(FontId::monospace(11.0))
                            .color(if state.current_weapon.is_automatic() { ACCENT } else { TEXT_SECONDARY }),
                    );
                });
            });
    });

    ui.add_space(12.0);

    // Weapon class list with fire mode info
    let weapons = [
        (WeaponClass::Ak47, "AK-47", "Automatic  30 rnd", true),
        (WeaponClass::Lr300, "LR-300", "Automatic  30 rnd", true),
        (WeaponClass::Mp5, "MP5A4", "Automatic  30 rnd", true),
        (WeaponClass::M249, "M249", "Automatic  100 rnd", true),
        (WeaponClass::Sar, "Semi-Auto Rifle", "Semi-auto  16 rnd", false),
        (WeaponClass::SemiPistol, "Semi-Auto Pistol", "Semi-auto  10 rnd", false),
    ];

    for (class, name, info, _is_auto) in weapons {
        let active = state.current_weapon == class;
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            Frame::none()
                .fill(if active { ACCENT_DIM } else { BG_CARD2 })
                .rounding(Rounding::same(5.0))
                .stroke(Stroke::new(if active { 1.0 } else { 0.0 }, ACCENT))
                .inner_margin(Margin::symmetric(10.0, 7.0))
                .show(ui, |ui| {
                    ui.set_min_width(392.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(name)
                                .font(FontId::monospace(12.0))
                                .color(if active { ACCENT } else { TEXT_PRIMARY }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(info)
                                    .font(FontId::monospace(10.0))
                                    .color(TEXT_SECONDARY),
                            );
                        });
                    });
                });
        });
        ui.add_space(3.0);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        let label = if state.weapon_scan_active { "AUTO-DETECT  ON" } else { "AUTO-DETECT  OFF" };
        let btn = egui::Button::new(
            RichText::new(label)
                .font(FontId::monospace(11.0))
                .color(if state.weapon_scan_active { ACCENT } else { TEXT_SECONDARY }),
        )
        .fill(BG_CARD2)
        .rounding(Rounding::same(5.0))
        .min_size([200.0, 28.0].into());

        if ui.add(btn).clicked() {
            state.weapon_scan_active = !state.weapon_scan_active;
        }
    });
}

fn render_settings_tab(ui: &mut egui::Ui, state: &mut OverlayState) {
    section_header(ui, "CROSSHAIR");

    ui.horizontal(|ui| {
        ui.add_space(12.0);
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(392.0);
                ui.checkbox(
                    &mut state.crosshair_enabled,
                    RichText::new("Enabled").color(TEXT_PRIMARY).font(FontId::monospace(11.0)),
                );

                ui.add_space(6.0);

                // Style selector
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Style  ").font(FontId::monospace(11.0)).color(TEXT_SECONDARY));
                    for (style, label) in [
                        (CrosshairStyle::Cross, "CROSS"),
                        (CrosshairStyle::Dot, "DOT"),
                        (CrosshairStyle::Circle, "CIRCLE"),
                        (CrosshairStyle::TStyle, "T"),
                    ] {
                        let active = state.crosshair_style == style;
                        if ui.add(
                            egui::Button::new(
                                RichText::new(label)
                                    .font(FontId::monospace(10.0))
                                    .color(if active { ACCENT } else { TEXT_SECONDARY }),
                            )
                            .fill(if active { ACCENT_DIM } else { Color32::TRANSPARENT })
                            .rounding(Rounding::same(3.0))
                            .min_size([50.0, 20.0].into()),
                        ).clicked() {
                            state.crosshair_style = style;
                        }
                    }
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Size  ").font(FontId::monospace(11.0)).color(TEXT_SECONDARY));
                    ui.add(egui::Slider::new(&mut state.crosshair_size, 2.0..=30.0).show_value(true));
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Color  ").font(FontId::monospace(11.0)).color(TEXT_SECONDARY));
                    egui::color_picker::color_edit_button_srgba(
                        ui,
                        &mut state.crosshair_color,
                        egui::color_picker::Alpha::Opaque,
                    );
                });
            });
    });

    ui.add_space(10.0);
    section_header(ui, "FOV INDICATOR");

    ui.horizontal(|ui| {
        ui.add_space(12.0);
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(392.0);
                ui.checkbox(
                    &mut state.fov_circle_enabled,
                    RichText::new("Show FOV circle").color(TEXT_PRIMARY).font(FontId::monospace(11.0)),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Radius  ").font(FontId::monospace(11.0)).color(TEXT_SECONDARY));
                    ui.add(egui::Slider::new(&mut state.fov_radius, 20.0..=300.0).show_value(true));
                });
            });
    });

    ui.add_space(10.0);
    section_header(ui, "KEYBINDS");
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        Frame::none()
            .fill(BG_CARD2)
            .rounding(Rounding::same(5.0))
            .inner_margin(Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.set_min_width(392.0);
                stat_row(ui, "Toggle overlay", "INSERT".to_string());
                stat_row(ui, "Start/stop cursor check", "F5".to_string());
                stat_row(ui, "Record recoil burst", "F6 (hold)".to_string());
            });
    });
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn section_header(ui: &mut egui::Ui, label: &str) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new(label)
                .font(FontId::monospace(10.0))
                .color(ACCENT),
        );
        ui.add(egui::Separator::default().horizontal().spacing(4.0));
    });
    ui.add_space(4.0);
}

fn stat_row(ui: &mut egui::Ui, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).font(FontId::monospace(11.0)).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value).font(FontId::monospace(11.0)).color(TEXT_PRIMARY));
        });
    });
}

fn score_color(score: f32) -> Color32 {
    if score >= 70.0 {
        ACCENT
    } else if score >= 40.0 {
        WARN
    } else {
        DANGER
    }
}

fn apply_style(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals.window_rounding = Rounding::same(10.0);
    style.visuals.panel_fill = BG_PANEL;
    style.visuals.widgets.inactive.bg_fill = BG_CARD2;
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgba_premultiplied(35, 40, 55, 240);
    style.visuals.widgets.active.bg_fill = ACCENT_DIM;
    style.visuals.selection.bg_fill = ACCENT_DIM;
    style.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    style.spacing.item_spacing = Vec2::new(6.0, 4.0);
    ctx.set_style(style);
}
