use std::collections::VecDeque;
use crate::state::{MouseSample, RecoilAnalysis, RecoilSample, WeaponClass};

const MIN_BURST_SHOTS: usize = 5;

/// Converts a stream of raw mouse samples captured during firing into
/// per-shot delta pairs. Assumes ~600rpm (AK rate) for shot segmentation
/// when no timing signal is available.
pub fn segment_burst(samples: &[&MouseSample], shots_hint: usize) -> Vec<(f32, f32)> {
    if samples.is_empty() || shots_hint == 0 {
        return vec![];
    }

    let chunk_size = (samples.len() / shots_hint).max(1);
    samples
        .chunks(chunk_size)
        .take(shots_hint)
        .map(|chunk| {
            let dx: f32 = chunk.iter().map(|s| s.dx).sum();
            let dy: f32 = chunk.iter().map(|s| s.dy).sum();
            (dx, dy)
        })
        .collect()
}

pub fn analyze_recoil(
    samples: &VecDeque<RecoilSample>,
    weapon: &WeaponClass,
) -> RecoilAnalysis {
    let reference = weapon.recoil_pattern();

    if samples.len() < MIN_BURST_SHOTS || reference.is_empty() {
        return RecoilAnalysis {
            weapon: weapon.clone(),
            shot_count: samples.len(),
            ..Default::default()
        };
    }

    let recorded: Vec<(f32, f32)> = samples.iter().map(|s| (s.dx, s.dy)).collect();
    let compare_len = recorded.len().min(reference.len());

    let mut dx_errors: Vec<f32> = Vec::with_capacity(compare_len);
    let mut dy_errors: Vec<f32> = Vec::with_capacity(compare_len);

    for i in 0..compare_len {
        let (rdx, rdy) = reference[i];
        let (pdx, pdy) = recorded[i];
        // Player compensates by moving mouse opposite to recoil direction
        // Good compensation: pdx ≈ -rdx, pdy ≈ -rdy
        dx_errors.push((pdx + rdx).abs());
        dy_errors.push((pdy + rdy).abs());
    }

    let avg_dx_error = dx_errors.iter().sum::<f32>() / dx_errors.len() as f32;
    let avg_dy_error = dy_errors.iter().sum::<f32>() / dy_errors.len() as f32;

    // Normalize against reference magnitude
    let ref_magnitude: f32 = reference[..compare_len]
        .iter()
        .map(|(x, y)| (x.powi(2) + y.powi(2)).sqrt())
        .sum::<f32>()
        / compare_len as f32;

    let total_error = (avg_dx_error + avg_dy_error) / 2.0;
    let pattern_match = if ref_magnitude > 0.001 {
        (1.0 - (total_error / ref_magnitude).min(1.0)).max(0.0)
    } else {
        0.0
    };

    // Consistency: variance of error across shots (lower = more consistent)
    let all_errors: Vec<f32> = dx_errors.iter().zip(dy_errors.iter()).map(|(x, y)| x + y).collect();
    let err_avg = all_errors.iter().sum::<f32>() / all_errors.len() as f32;
    let err_var = all_errors.iter().map(|e| (e - err_avg).powi(2)).sum::<f32>() / all_errors.len() as f32;
    let consistency = (1.0 - (err_var.sqrt() / (ref_magnitude + 0.001)).min(1.0)).max(0.0);

    let compensation_score = (pattern_match * 0.6 + consistency * 0.4) * 100.0;

    RecoilAnalysis {
        weapon: weapon.clone(),
        shot_count: recorded.len(),
        compensation_score: compensation_score.clamp(0.0, 100.0),
        pattern_match: pattern_match * 100.0,
        avg_dx_error,
        avg_dy_error,
        consistency: consistency * 100.0,
        recorded_pattern: recorded,
    }
}
