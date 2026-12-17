//! Sliding-window rate limiting for actions and shell commands.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    max_actions: usize,
    max_shell: usize,
    window: Duration,
    actions: VecDeque<Instant>,
    shells: VecDeque<Instant>,
}

impl RateLimiter {
    pub fn new(actions_per_minute: u32, max_shell_commands_per_minute: u32) -> Self {
        Self {
            max_actions: actions_per_minute as usize,
            max_shell: max_shell_commands_per_minute as usize,
            window: Duration::from_secs(60),
            actions: VecDeque::new(),
            shells: VecDeque::new(),
        }
    }

    pub fn check(&mut self, is_shell: bool) -> bool {
        self.check_at(Instant::now(), is_shell)
    }

    fn prune(&mut self, now: Instant) {
        let cutoff = now.checked_sub(self.window);
        let in_window = |t: &Instant| match cutoff {
            Some(c) => *t > c,
            None => true,
        };
        while self.actions.front().is_some_and(|t| !in_window(t)) {
            self.actions.pop_front();
        }
        while self.shells.front().is_some_and(|t| !in_window(t)) {
            self.shells.pop_front();
        }
    }

    pub(crate) fn check_at(&mut self, now: Instant, is_shell: bool) -> bool {
        self.prune(now);
        if self.actions.len() >= self.max_actions {
            return false;
        }
        if is_shell && self.shells.len() >= self.max_shell {
            return false;
        }
        self.actions.push_back(now);
        if is_shell {
            self.shells.push_back(now);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_actions() {
        let mut limiter = RateLimiter::new(2, 10);
        let now = Instant::now();
        assert!(limiter.check_at(now, false));
        assert!(limiter.check_at(now, false));
        assert!(!limiter.check_at(now, false));
        // After the window passes, capacity returns.
        assert!(limiter.check_at(now + Duration::from_secs(61), false));
    }

    #[test]
    fn limits_shell_separately() {
        let mut limiter = RateLimiter::new(10, 1);
        let now = Instant::now();
        assert!(limiter.check_at(now, false));
        assert!(limiter.check_at(now, true));
        assert!(!limiter.check_at(now, true));
        assert!(limiter.check_at(now, false));
    }
}
