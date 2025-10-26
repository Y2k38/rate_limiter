use super::RateLimiter;
use std::sync::Mutex;
use std::time::Instant;

struct TokenBucketState {
    tokens: f64,
    last_refill: Instant,
}

pub struct TokenBucket {
    capacity: usize,
    refill_rate: f64,
    state: Mutex<TokenBucketState>,
}

impl TokenBucket {
    pub fn new(capacity: usize, refill_rate_per_sec: f64) -> Self {
        Self {
            capacity,
            refill_rate: refill_rate_per_sec,
            state: Mutex::new(TokenBucketState {
                tokens: capacity as f64,
                last_refill: Instant::now(),
            }),
        }
    }

    // Test-only helper to advance perceived time without sleeping
    #[cfg(test)]
    pub fn advance_time_by(&self, dur: std::time::Duration) {
        let mut state = self.state.lock().expect("mutex poisoned");
        state.last_refill = Instant::now() - dur;
    }
}

impl RateLimiter for TokenBucket {
    fn try_acquire(&self) -> bool {
        let mut state = self.state.lock().unwrap();

        let now = Instant::now();
        let elapsed = now.duration_since(state.last_refill);
        let new_tokens = elapsed.as_secs_f64() * self.refill_rate;

        state.tokens = (state.tokens + new_tokens).min(self.capacity as f64);
        state.last_refill = now;

        if state.tokens >= 1.0 {
            state.tokens -= 1.0;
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
    fn test_token_bucket_initial_capacity() {
        let limiter = TokenBucket::new(5, 1.0);

        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());

        assert!(!limiter.try_acquire());
    }

    #[test]
    fn test_token_bucket_refill() {
        let limiter = TokenBucket::new(5, 2.0);

        for _ in 0..5 {
            assert!(limiter.try_acquire());
        }
        assert!(!limiter.try_acquire(), "Should fail after exhaustion");

        // advance perceived time instead of sleeping
        limiter.advance_time_by(Duration::from_secs(1));

        assert!(limiter.try_acquire(), "First refilled token");
        assert!(limiter.try_acquire(), "Second refilled token");
        assert!(!limiter.try_acquire(), "Should only refill 2 tokens");
    }

    #[test]
    fn test_token_bucket_capacity_cap() {
        let limiter = TokenBucket::new(3, 100.0);

        // advance perceived time instead of sleeping
        limiter.advance_time_by(Duration::from_secs(1));

        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(
            !limiter.try_acquire(),
            "Number of tokens should not exceed capacity"
        );
    }
}
