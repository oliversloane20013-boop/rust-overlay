use std::collections::VecDeque;
use crate::state::{CursorFlag, CursorMetrics, MouseSample};

const MIN_SAMPLES: usize = 200;
const SAMPLE_WINDOW: usize = 1000;

pub fn analyze(
    samples: &VecDeque<MouseSample>,
    click_timestamps: &VecDeque<u64>,
) -> CursorMetrics {
    if samples.len() < MIN_SAMPLES {
        return CursorMetrics {
            flag: CursorFlag::Insufficient,
            ..Default::default()
        };
    }

    let window: Vec<&MouseSample> = samples.iter().rev().take(SAMPLE_WINDOW).collect();

    let entropy = compute_movement_entropy(&window);
    let trajectory = compute_trajectory_linearity(&window);
    let (avg_speed, speed_var) = compute_speed_stats(&window);
    let click_var = compute_click_variance(click_timestamps);

    // Composite score — weighted
    // High entropy = good (human). High trajectory linearity = bad (bot).
    // High speed variance = good (human).
    let entropy_weight = 0.30;
    let traj_weight = 0.25;
    let speed_var_weight = 0.25;
    let click_var_weight = 0.20;

    let traj_score = 1.0 - trajectory; // invert: low linearity = human
    let overall = (entropy * entropy_weight
        + traj_score * traj_weight
        + speed_var.min(1.0) * speed_var_weight
        + click_var.min(1.0) * click_var_weight)
        * 100.0;

    let flag = match overall as u32 {
        0..=35 => CursorFlag::Flagged,
        36..=58 => CursorFlag::Suspicious,
        _ => CursorFlag::Clean,
    };

    CursorMetrics {
        entropy_score: entropy,
        click_variance: click_var,
        trajectory_linearity: trajectory,
        avg_speed,
        speed_variance: speed_var,
        overall_score: overall.clamp(0.0, 100.0),
        flag,
    }
}

fn compute_movement_entropy(samples: &[&MouseSample]) -> f32 {
    if samples.len() < 2 {
        return 0.0;
    }

    // Bucket angle changes into 16 bins, measure entropy of distribution
    let mut angle_bins = [0u32; 16];
    let mut total = 0u32;

    for w in samples.windows(2) {
        let dx = w[1].dx - w[0].dx;
        let dy = w[1].dy - w[0].dy;
        if dx.abs() < 0.01 && dy.abs() < 0.01 {
            continue;
        }
        let angle = dy.atan2(dx); // -PI..PI
        let normalized = (angle + std::f32::consts::PI) / (2.0 * std::f32::consts::PI);
        let bin = (normalized * 16.0) as usize;
        let bin = bin.min(15);
        angle_bins[bin] += 1;
        total += 1;
    }

    if total == 0 {
        return 0.0;
    }

    // Shannon entropy, normalized to [0, 1]
    let max_entropy = (16.0f32).log2();
    let mut entropy = 0.0f32;
    for &count in &angle_bins {
        if count > 0 {
            let p = count as f32 / total as f32;
            entropy -= p * p.log2();
        }
    }

    (entropy / max_entropy).clamp(0.0, 1.0)
}

fn compute_trajectory_linearity(samples: &[&MouseSample]) -> f32 {
    // Split into 50-sample segments, measure straightness of each
    // Returns 0 (not linear/human) to 1 (perfectly linear/bot)
    if samples.len() < 10 {
        return 0.0;
    }

    let chunk_size = 50;
    let mut linearity_scores: Vec<f32> = Vec::new();

    for chunk in samples.chunks(chunk_size) {
        if chunk.len() < 5 {
            continue;
        }

        // Accumulate positions
        let mut pos_x = 0.0f32;
        let mut pos_y = 0.0f32;
        let mut positions: Vec<(f32, f32)> = vec![(0.0, 0.0)];
        for s in chunk {
            pos_x += s.dx;
            pos_y += s.dy;
            positions.push((pos_x, pos_y));
        }

        let start = positions[0];
        let end = *positions.last().unwrap();
        let total_disp = ((end.0 - start.0).powi(2) + (end.1 - start.1).powi(2)).sqrt();

        if total_disp < 1.0 {
            continue;
        }

        // Path length
        let path_len: f32 = positions
            .windows(2)
            .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
            .sum();

        // Linearity = displacement / path length (1.0 = perfectly straight)
        let linearity = (total_disp / path_len).clamp(0.0, 1.0);
        linearity_scores.push(linearity);
    }

    if linearity_scores.is_empty() {
        return 0.0;
    }

    linearity_scores.iter().sum::<f32>() / linearity_scores.len() as f32
}

fn compute_speed_stats(samples: &[&MouseSample]) -> (f32, f32) {
    if samples.len() < 2 {
        return (0.0, 0.0);
    }

    let speeds: Vec<f32> = samples
        .windows(2)
        .filter_map(|w| {
            let dt = w[1].timestamp_ms.saturating_sub(w[0].timestamp_ms);
            if dt == 0 {
                return None;
            }
            let dist = (w[1].dx.powi(2) + w[1].dy.powi(2)).sqrt();
            Some(dist / dt as f32)
        })
        .collect();

    if speeds.is_empty() {
        return (0.0, 0.0);
    }

    let avg = speeds.iter().sum::<f32>() / speeds.len() as f32;
    let variance = speeds.iter().map(|s| (s - avg).powi(2)).sum::<f32>() / speeds.len() as f32;
    let std_dev = variance.sqrt();

    // Normalize speed variance: bots have very low std_dev relative to avg
    let cv = if avg > 0.001 { std_dev / avg } else { 0.0 };

    (avg, cv.clamp(0.0, 2.0) / 2.0)
}

fn compute_click_variance(timestamps: &VecDeque<u64>) -> f32 {
    if timestamps.len() < 5 {
        return 0.5; // neutral when insufficient
    }

    let intervals: Vec<f32> = timestamps
        .iter()
        .collect::<Vec<_>>()
        .windows(2)
        .map(|w| (w[1].saturating_sub(*w[0])) as f32)
        .collect();

    if intervals.is_empty() {
        return 0.5;
    }

    let avg = intervals.iter().sum::<f32>() / intervals.len() as f32;
    let variance =
        intervals.iter().map(|i| (i - avg).powi(2)).sum::<f32>() / intervals.len() as f32;
    let std_dev = variance.sqrt();

    // High variance = human (irregular clicking)
    // Normalize: typical human click interval ~200-800ms, std_dev ~50-200ms
    let cv = if avg > 1.0 { std_dev / avg } else { 0.0 };
    cv.clamp(0.0, 1.5) / 1.5
}
