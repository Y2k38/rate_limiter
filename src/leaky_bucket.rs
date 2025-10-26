use super::RateLimiter;
use std::sync::Mutex;
use std::time::Instant;

struct LeakyBucketState {
    current_level: f64,
    last_leak: Instant,
}

pub struct LeakyBucket {
    capacity: usize,
    leak_rate: f64,
    state: Mutex<LeakyBucketState>,
}

impl LeakyBucket {
    pub fn new(capacity: usize, leak_rate_per_sec: f64) -> Self {
        Self {
            capacity,
            leak_rate: leak_rate_per_sec,
            state: Mutex::new(LeakyBucketState {
                current_level: 0.0,
                last_leak: Instant::now(),
            }),
        }
    }

    // Test-only helper to advance perceived time without sleeping
    #[cfg(test)]
    pub fn advance_time_by(&self, dur: std::time::Duration) {
        let mut state = self.state.lock().expect("mutex poisoned");
        state.last_leak = Instant::now() - dur;
    }
}

impl RateLimiter for LeakyBucket {
    fn try_acquire(&self) -> bool {
        let mut state = self.state.lock().unwrap();
        let now = Instant::now();

        let elapsed = now.duration_since(state.last_leak);
        let leaked_amount = elapsed.as_secs_f64() * self.leak_rate;

        state.current_level = (state.current_level - leaked_amount).max(0.0);
        state.last_leak = now;

        if state.current_level + 1.0 <= self.capacity as f64 {
            state.current_level += 1.0;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_leaky_bucket_capacity() {
        let limiter = LeakyBucket::new(3, 1.0);

        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());

        assert!(!limiter.try_acquire());
    }

    #[test]
    fn test_leaky_bucket_leak() {
        let limiter = LeakyBucket::new(3, 2.0);

        for _ in 0..3 {
            assert!(limiter.try_acquire());
        }
        assert!(!limiter.try_acquire(), "Should overflow after full");

        // advance perceived time instead of sleeping
        limiter.advance_time_by(Duration::from_millis(1000));

        assert!(limiter.try_acquire(), "First leaked space");
        assert!(limiter.try_acquire(), "Second leaked space");
        assert!(!limiter.try_acquire(), "Should only have leaked 2 spaces");
    }
}
