//! Restart rules for the AI server.
//!
//! Each crash inside the time window doubles the wait (base, 2×base, 4×base … up to `max_ms`).
//! More than `max_crashes` crashes inside the window → give up and tell Ali, instead of
//! restarting forever. Crashes older than the window are forgotten, so a long healthy run resets the wait.

use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestartPolicy {
    pub base_ms: u64,
    pub max_ms: u64,
    pub window_ms: u64,
    pub max_crashes: usize,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        // 1 s, 2 s, 4 s, 8 s, 16 s, then give up if 5 crashes happen within 10 minutes.
        RestartPolicy { base_ms: 1_000, max_ms: 30_000, window_ms: 600_000, max_crashes: 5 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    RestartAfter(u64),
    GiveUp,
}

#[derive(Clone, Debug)]
pub struct CrashGuard {
    policy: RestartPolicy,
    crashes: VecDeque<u64>,
}

impl CrashGuard {
    pub fn new(policy: RestartPolicy) -> Self {
        CrashGuard { policy, crashes: VecDeque::new() }
    }

    /// How many crashes are still inside the window at time `now_ms`.
    pub fn recent(&self) -> usize {
        self.crashes.len()
    }

    /// Record a crash at `now_ms` and decide what to do.
    pub fn on_crash(&mut self, now_ms: u64) -> Decision {
        // Forget crashes older than the window. saturating_sub: a clock that jumps backwards can't underflow.
        let window = self.policy.window_ms;
        self.crashes.retain(|&t| now_ms.saturating_sub(t) < window);
        self.crashes.push_back(now_ms);
        let n = self.crashes.len();
        if n > self.policy.max_crashes {
            return Decision::GiveUp;
        }
        // base × 2^(n-1), capped. checked_shl/saturating_mul: no overflow even for huge n.
        let factor = 1u64.checked_shl((n - 1).min(63) as u32).unwrap_or(u64::MAX);
        let delay = self.policy.base_ms.saturating_mul(factor).min(self.policy.max_ms);
        Decision::RestartAfter(delay)
    }
}
