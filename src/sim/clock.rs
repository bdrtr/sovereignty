/// Steps per second.
pub const HZ: u32 = 20;
/// One step, seconds.
pub const DT: f32 = 1.0 / HZ as f32;
/// Most steps run in one frame. After a stalled frame the rest is dropped — the game slows down
/// for a moment instead of spiralling into ever longer frames.
pub const MAX_STEPS_PER_FRAME: u32 = 5;

/// One step in nanoseconds: the accumulator counts whole nanoseconds, so no rounding error builds
/// up however long a match runs (0.05 has no exact `f32`, and an `f32` sum of frame times loses a
/// step every few seconds).
const DT_NANOS: u64 = 1_000_000_000 / HZ as u64;

/// Splits frame time into fixed steps (a resource).
#[derive(Clone, Debug, Default)]
pub struct SimClock {
    accumulator_nanos: u64,
    /// Steps run so far, which is also the number of the next one.
    pub step: u64,
}

impl SimClock {
    /// How many steps this frame runs; takes them out of the accumulator.
    pub fn take_steps(&mut self, frame_dt: f32) -> u32 {
        self.accumulator_nanos += (f64::from(frame_dt.max(0.0)) * 1e9).round() as u64;
        let due = self.accumulator_nanos / DT_NANOS;
        let steps = due.min(u64::from(MAX_STEPS_PER_FRAME)) as u32;
        self.accumulator_nanos -= u64::from(steps) * DT_NANOS;
        if due > u64::from(MAX_STEPS_PER_FRAME) {
            let dropped = self.accumulator_nanos - self.accumulator_nanos % DT_NANOS;
            tracing::warn!(
                step = self.step,
                dropped_s = dropped as f64 / 1e9,
                frame_dt,
                "simulation fell behind; backlog dropped"
            );
            self.accumulator_nanos -= dropped;
        }
        steps
    }

    /// How far the present is between the last step and the next, `0..1`: the draw's blend.
    pub fn alpha(&self) -> f32 {
        (self.accumulator_nanos as f64 / DT_NANOS as f64) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_second_of_frames_is_twenty_steps() {
        let mut clock = SimClock::default();
        let steps: u32 = (0..60).map(|_| clock.take_steps(1.0 / 60.0)).sum();
        assert_eq!(steps, 20);
        assert!((0.0..1.0).contains(&clock.alpha()));
    }

    #[test]
    fn an_hour_of_frames_loses_no_step() {
        let mut clock = SimClock::default();
        let steps: u64 = (0..60 * 3600)
            .map(|_| u64::from(clock.take_steps(1.0 / 60.0)))
            .sum();
        assert_eq!(steps, 20 * 3600);
    }

    #[test]
    fn a_stalled_frame_is_capped() {
        let mut clock = SimClock::default();
        assert_eq!(clock.take_steps(2.0), MAX_STEPS_PER_FRAME);
        assert_eq!(clock.take_steps(0.0), 0, "the backlog was dropped");
        assert!(clock.alpha() < 1.0);
    }
}
