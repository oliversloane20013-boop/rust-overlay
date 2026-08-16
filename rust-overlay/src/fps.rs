use std::collections::VecDeque;
use std::time::Instant;

pub struct FpsTracker {
    frame_times: VecDeque<Instant>,
    window_size: usize,
}

impl FpsTracker {
    pub fn new(window_size: usize) -> Self {
        Self {
            frame_times: VecDeque::with_capacity(window_size + 1),
            window_size,
        }
    }

    pub fn tick(&mut self) -> f32 {
        let now = Instant::now();
        self.frame_times.push_back(now);
        while self.frame_times.len() > self.window_size {
            self.frame_times.pop_front();
        }
        self.fps()
    }

    pub fn fps(&self) -> f32 {
        if self.frame_times.len() < 2 {
            return 0.0;
        }
        let oldest = self.frame_times.front().unwrap();
        let newest = self.frame_times.back().unwrap();
        let elapsed = newest.duration_since(*oldest).as_secs_f32();
        if elapsed < 0.001 {
            return 0.0;
        }
        (self.frame_times.len() as f32 - 1.0) / elapsed
    }
}
