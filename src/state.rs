use std::time::{Duration, Instant};

use crate::config::Config;

/// Duration of a single peek-in blink animation cycle (in seconds).
pub const BLINK_PEEK_DURATION: f64 = 1.85;
/// Duration of the perched mascot's deliberate blink cue (in seconds).
pub const BLINK_PERCHED_PULSE_DURATION: f64 = 1.05;

/// Events emitted by the scheduler on each tick for the UI layer to act upon.
#[derive(Debug, Default)]
pub struct TickEvents {
    pub start_blink: bool,
    pub end_blink: bool,
    pub start_look_away: bool,
    pub end_look_away: bool,
}

/// Core timing and reminder state machine. Pure Rust (no AppKit dependency) for easy testing.
pub struct SchedulerState {
    pub config: Config,
    pub paused: bool,
    pub pause_until: Option<Instant>,
    pub look_away_active: bool,
    pub look_away_started_at: Option<Instant>,
    pub look_away_elapsed_secs: f64,
    pub blink_active: bool,
    pub blink_started_at: Option<Instant>,
    pub blink_elapsed_secs: f64,
    pub blinks_shown: u64,
    pub breaks_completed: u64,
    pub last_idle_reset: bool,
    last_tick: Instant,
    /// Monotonic time since app launch for continuous idle breathing/clouds/stars.
    pub total_time: f64,
}

impl SchedulerState {
    pub fn new(config: Config, now: Instant) -> Self {
        Self {
            config,
            paused: false,
            pause_until: None,
            look_away_active: false,
            look_away_started_at: None,
            look_away_elapsed_secs: 0.0,
            blink_active: false,
            blink_started_at: None,
            blink_elapsed_secs: 0.0,
            blinks_shown: 0,
            breaks_completed: 0,
            last_idle_reset: false,
            last_tick: now,
            total_time: 0.0,
        }
    }

    pub fn is_paused(&self, now: Instant) -> bool {
        if self.paused {
            return true;
        }
        if let Some(until) = self.pause_until {
            return now < until;
        }
        false
    }

    pub fn toggle_pause(&mut self) {
        if self.paused || self.pause_until.is_some() {
            self.paused = false;
            self.pause_until = None;
        } else {
            self.paused = true;
            self.pause_until = None;
            self.blink_active = false;
            self.blink_started_at = None;
            self.look_away_active = false;
            self.look_away_started_at = None;
        }
    }

    pub fn pause_for(&mut self, duration: Duration, now: Instant) {
        self.paused = false;
        self.pause_until = Some(now + duration);
        self.blink_active = false;
        self.blink_started_at = None;
        self.look_away_active = false;
        self.look_away_started_at = None;
    }

    /// Seconds remaining until the next look-away break (None if disabled).
    pub fn look_away_remaining_secs(&self) -> Option<f64> {
        if self.config.look_away_interval_secs == 0 {
            return None;
        }
        let target = self.config.look_away_interval_secs as f64;
        Some((target - self.look_away_elapsed_secs).max(0.0))
    }

    /// Seconds remaining in the active look-away break.
    pub fn break_remaining_secs(&self, now: Instant) -> f64 {
        let Some(started) = self.look_away_started_at else {
            return 0.0;
        };
        let elapsed = now.saturating_duration_since(started).as_secs_f64();
        (self.config.look_away_duration_secs as f64 - elapsed).max(0.0)
    }

    /// Normalized progress `[0.0, 1.0]` of the active look-away break.
    pub fn break_progress(&self, now: Instant) -> f64 {
        let Some(started) = self.look_away_started_at else {
            return 0.0;
        };
        let dur = self.config.look_away_duration_secs.max(1) as f64;
        let elapsed = now.saturating_duration_since(started).as_secs_f64();
        (elapsed / dur).clamp(0.0, 1.0)
    }

    /// Normalized progress `[0.0, 1.0]` of the active blink animation.
    pub fn blink_progress(&self, now: Instant, duration: f64) -> f64 {
        let Some(started) = self.blink_started_at else {
            return 0.0;
        };
        let elapsed = now.saturating_duration_since(started).as_secs_f64();
        (elapsed / duration.max(0.1)).clamp(0.0, 1.0)
    }

    /// Manually trigger a blink preview immediately.
    pub fn trigger_blink(&mut self, now: Instant) {
        self.blink_active = true;
        self.blink_started_at = Some(now);
        self.blink_elapsed_secs = 0.0;
    }

    /// Manually trigger a look-away break immediately.
    pub fn trigger_look_away(&mut self, now: Instant) {
        self.look_away_active = true;
        self.look_away_started_at = Some(now);
        self.look_away_elapsed_secs = 0.0;
        self.blink_active = false;
        self.blink_started_at = None;
    }

    /// Skip the currently active look-away break and reset the timer.
    pub fn skip_look_away(&mut self) {
        self.look_away_active = false;
        self.look_away_started_at = None;
        self.look_away_elapsed_secs = 0.0;
        self.blink_elapsed_secs = 0.0;
    }

    /// Snooze the currently active look-away break by `snooze_secs`.
    pub fn snooze_look_away(&mut self, snooze_secs: u64) {
        self.look_away_active = false;
        self.look_away_started_at = None;
        let interval = self.config.look_away_interval_secs as f64;
        if interval > 0.0 {
            self.look_away_elapsed_secs = (interval - snooze_secs as f64).max(0.0);
        } else {
            self.look_away_elapsed_secs = 0.0;
        }
        self.blink_elapsed_secs = 0.0;
    }

    /// Advance the scheduler by elapsed wall time, accounting for system idle time.
    pub fn tick(&mut self, now: Instant, idle_secs: f64, blink_anim_duration: f64) -> TickEvents {
        let mut events = TickEvents::default();
        let raw_dt = now.saturating_duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        // Clamp huge jumps (e.g., Mac waking from sleep) so timers don't explode.
        let dt = raw_dt.min(2.0);
        self.total_time += dt;

        // Auto-resume timed pause if elapsed.
        if let Some(until) = self.pause_until {
            if now >= until {
                self.pause_until = None;
            }
        }

        // If look-away break is currently running, check for completion.
        if self.look_away_active {
            if let Some(started) = self.look_away_started_at {
                if now.saturating_duration_since(started).as_secs_f64()
                    >= self.config.look_away_duration_secs as f64
                {
                    self.look_away_active = false;
                    self.look_away_started_at = None;
                    self.look_away_elapsed_secs = 0.0;
                    self.blink_elapsed_secs = 0.0;
                    self.breaks_completed += 1;
                    events.end_look_away = true;
                }
            }
            return events;
        }

        // Advance active blink animation even if user just paused/completed so it ends smoothly.
        if self.blink_active {
            if let Some(started) = self.blink_started_at {
                if now.saturating_duration_since(started).as_secs_f64() >= blink_anim_duration {
                    self.blink_active = false;
                    self.blink_started_at = None;
                    events.end_blink = true;
                }
            }
        }

        if self.is_paused(now) {
            return events;
        }

        // If user is idle (walked away), gently reset the 20-min look-away clock.
        if self.config.idle_reset_secs > 0 && idle_secs >= self.config.idle_reset_secs as f64 {
            self.look_away_elapsed_secs = 0.0;
            self.blink_elapsed_secs = 0.0;
            self.last_idle_reset = true;
            return events;
        }
        self.last_idle_reset = false;

        // Check look-away timer (takes priority over blink cue).
        if self.config.look_away_interval_secs > 0 {
            self.look_away_elapsed_secs += dt;
            if self.look_away_elapsed_secs >= self.config.look_away_interval_secs as f64 {
                self.trigger_look_away(now);
                events.start_look_away = true;
                return events;
            }
        }

        // Check blink timer.
        if self.config.blink_interval_secs > 0 && !self.blink_active {
            self.blink_elapsed_secs += dt;
            if self.blink_elapsed_secs >= self.config.blink_interval_secs as f64 {
                self.blink_elapsed_secs = 0.0;
                self.blink_active = true;
                self.blink_started_at = Some(now);
                self.blinks_shown += 1;
                events.start_blink = true;
            }
        }

        events
    }

    pub fn format_pause_remaining(&self, now: Instant) -> Option<String> {
        if self.paused {
            return Some("Paused".to_string());
        }
        let until = self.pause_until?;
        if now >= until {
            return None;
        }
        let secs = until.saturating_duration_since(now).as_secs();
        Some(format!("Paused ({})", format_duration_short(secs)))
    }
}

pub fn format_duration_short(total_secs: u64) -> String {
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    if mins > 0 {
        format!("{mins}m {secs:02}s")
    } else {
        format!("{secs}s")
    }
}

/// Smooth easing utilities for animations.
pub fn ease_out_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

pub fn ease_in_cubic(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t.powi(3)
}

pub fn ease_in_out_sine(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    0.5 * (1.0 - (std::f64::consts::PI * t).cos())
}

/// Computes `(opacity, slide_offset_norm, blink_amount, wing_lift, tilt_rad)` for a
/// peek-in blink animation of normalized progress `p` in `0.0..=1.0`.
pub fn blink_peek_pose(p: f64) -> (f64, f64, f64, f64, f64) {
    let p = p.clamp(0.0, 1.0);

    // Slide & fade in during [0.0, 0.22], hold [0.22, 0.78], slide & fade out [0.78, 1.0].
    let (alpha, slide) = if p < 0.22 {
        let e = ease_out_cubic(p / 0.22);
        (e, 1.0 - e)
    } else if p > 0.78 {
        let e = ease_in_cubic((p - 0.78) / 0.22);
        (1.0 - e, e)
    } else {
        (1.0, 0.0)
    };

    // Deliberate full blink: close [0.28, 0.42], hold closed briefly [0.42, 0.56], open [0.56, 0.72].
    // Holding closed mimics the ophthalmologist-recommended "complete blink squeeze".
    let blink = if p < 0.28 {
        0.0
    } else if p < 0.42 {
        ease_in_out_sine((p - 0.28) / 0.14)
    } else if p < 0.56 {
        1.0
    } else if p < 0.72 {
        1.0 - ease_in_out_sine((p - 0.56) / 0.16)
    } else {
        0.0
    };

    // Cute wing/ear/tail flutter as the mascot peeks in and closes eyes.
    let wing = (p * std::f64::consts::PI).sin() * 0.25 + blink * 0.15;
    let tilt = (p * std::f64::consts::TAU).sin() * 0.045;

    (alpha, slide, blink, wing, tilt)
}

/// Computes `blink_amount` for a single deliberate blink on the perched mascot.
pub fn perched_blink_amount(p: f64) -> f64 {
    let p = p.clamp(0.0, 1.0);
    if p < 0.28 {
        ease_in_out_sine(p / 0.28)
    } else if p < 0.58 {
        1.0
    } else {
        1.0 - ease_in_out_sine((p - 0.58) / 0.42)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blink_and_look_away_trigger_on_schedule() {
        let now = Instant::now();
        let cfg = Config {
            blink_interval_secs: 5,
            look_away_interval_secs: 12,
            look_away_duration_secs: 20,
            idle_reset_secs: 120,
            ..Config::default()
        };
        let mut s = SchedulerState::new(cfg, now);

        // Advance 5 seconds in 1s steps -> blink fires.
        let mut blinked = false;
        for i in 1..=6 {
            let ev = s.tick(now + Duration::from_secs(i), 0.0, BLINK_PEEK_DURATION);
            if ev.start_blink {
                blinked = true;
            }
        }
        assert!(blinked);
        assert_eq!(s.blinks_shown, 1);

        // Advance past 12s -> look-away starts.
        let mut started_break = false;
        for i in 7..=14 {
            let ev = s.tick(now + Duration::from_secs(i), 0.0, BLINK_PEEK_DURATION);
            if ev.start_look_away {
                started_break = true;
            }
        }
        assert!(started_break);
        assert!(s.look_away_active);

        // Advance 20s -> break completes.
        let ev = s.tick(now + Duration::from_secs(34), 0.0, BLINK_PEEK_DURATION);
        assert!(ev.end_look_away);
        assert!(!s.look_away_active);
        assert_eq!(s.breaks_completed, 1);
    }

    #[test]
    fn idle_resets_look_away_timer() {
        let now = Instant::now();
        let cfg = Config {
            look_away_interval_secs: 600,
            idle_reset_secs: 120,
            ..Config::default()
        };
        let mut s = SchedulerState::new(cfg, now);
        s.look_away_elapsed_secs = 550.0;

        let ev = s.tick(now + Duration::from_secs(1), 150.0, BLINK_PEEK_DURATION);
        assert!(!ev.start_look_away);
        assert_eq!(s.look_away_elapsed_secs, 0.0);
        assert!(s.last_idle_reset);
    }

    #[test]
    fn snooze_sets_remaining_time() {
        let now = Instant::now();
        let cfg = Config {
            look_away_interval_secs: 1200,
            ..Config::default()
        };
        let mut s = SchedulerState::new(cfg, now);
        s.trigger_look_away(now);
        s.snooze_look_away(300);
        assert!(!s.look_away_active);
        assert!((s.look_away_remaining_secs().unwrap() - 300.0).abs() < 1e-6);
    }

    #[test]
    fn toggle_pause_clears_active_blink_and_break() {
        let now = Instant::now();
        let mut s = SchedulerState::new(Config::default(), now);
        s.trigger_blink(now);
        assert!(s.blink_active);
        s.toggle_pause();
        assert!(s.paused);
        assert!(!s.blink_active);
        assert!(s.blink_started_at.is_none());

        s.toggle_pause();
        assert!(!s.paused);
        s.trigger_look_away(now);
        assert!(s.look_away_active);
        s.toggle_pause();
        assert!(s.paused);
        assert!(!s.look_away_active);
        assert!(s.look_away_started_at.is_none());
    }

    #[test]
    fn pause_for_clears_active_break_and_prevents_completion() {
        let now = Instant::now();
        let cfg = Config {
            look_away_duration_secs: 20,
            ..Config::default()
        };
        let mut s = SchedulerState::new(cfg, now);
        s.trigger_look_away(now);
        assert!(s.look_away_active);

        s.pause_for(Duration::from_secs(30 * 60), now);
        assert!(s.is_paused(now));
        assert!(!s.look_away_active);
        assert!(s.look_away_started_at.is_none());
        assert!(!s.blink_active);

        let ev = s.tick(now + Duration::from_secs(25), 0.0, BLINK_PEEK_DURATION);
        assert!(!ev.end_look_away);
        assert_eq!(s.breaks_completed, 0);
    }

    #[test]
    fn peek_pose_hits_full_blink() {
        let (a0, _, b0, _, _) = blink_peek_pose(0.0);
        let (am, _, bm, _, _) = blink_peek_pose(0.5);
        let (a1, _, b1, _, _) = blink_peek_pose(1.0);
        assert!(a0 < 0.01 && a1 < 0.01);
        assert!((am - 1.0).abs() < 1e-6);
        assert!(b0 < 0.01 && b1 < 0.01 && (bm - 1.0).abs() < 1e-6);
    }
}
