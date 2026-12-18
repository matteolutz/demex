use std::time;

#[derive(Default)]
pub struct Profiler {
    start_times: Vec<(&'static str, time::Instant)>,
    end_time: Option<time::Instant>,
}

impl Profiler {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            start_times: Vec::with_capacity(capacity),
            end_time: None,
        }
    }

    pub fn reset(&mut self) {
        self.start_times.clear();
        self.end_time = None;
    }

    pub fn start(&mut self, name: &'static str) {
        self.start_times.push((name, time::Instant::now()));
    }

    pub fn end(&mut self) {
        self.end_time = Some(time::Instant::now());
    }
}

impl std::fmt::Display for Profiler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (idx, (step, start_time)) in self.start_times.iter().enumerate() {
            let end_time = if idx < self.start_times.len() - 1 {
                self.start_times[idx + 1].1
            } else {
                self.end_time.unwrap_or_else(|| time::Instant::now())
            };

            writeln!(f, "{}: {:?}", step, end_time - *start_time)?;
        }

        Ok(())
    }
}
