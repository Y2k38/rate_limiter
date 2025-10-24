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
    use std::thread;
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

        // Note: In real CI, sleep is unstable, but OK for local tests
        thread::sleep(Duration::from_millis(1000));

        assert!(limiter.try_acquire(), "First refilled token");
        assert!(limiter.try_acquire(), "Second refilled token");
        assert!(!limiter.try_acquire(), "Should only refill 2 tokens");
    }

    #[test]
    fn test_token_bucket_capacity_cap() {
        let limiter = TokenBucket::new(3, 100.0);

        thread::sleep(Duration::from_millis(1000));

        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(
            !limiter.try_acquire(),
            "Number of tokens should not exceed capacity"
        );
    }
}
