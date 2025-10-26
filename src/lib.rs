mod gcra;
pub use gcra::GcraLimiter;

mod leaky_bucket;
mod token_bucket;

use leaky_bucket::LeakyBucket;
use token_bucket::TokenBucket;

pub trait RateLimiter: Send + Sync {
    fn try_acquire(&self) -> bool;
}

#[derive(Debug, Clone, PartialEq)]
pub enum Algorithm {
    TokenBucket,
    LeakyBucket,
}

#[derive(Debug, Clone)]
pub struct LimiterConfig {
    pub algorithm: Algorithm,
    pub capacity: usize,
    pub rate_per_sec: f64,
}

pub enum Limiter {
    Token(TokenBucket),
    Leaky(LeakyBucket),
}

impl Limiter {
    pub fn new(config: LimiterConfig) -> Self {
        match config.algorithm {
            Algorithm::TokenBucket => {
                Limiter::Token(TokenBucket::new(config.capacity, config.rate_per_sec))
            }
            Algorithm::LeakyBucket => {
                Limiter::Leaky(LeakyBucket::new(config.capacity, config.rate_per_sec))
            }
        }
    }
}

impl RateLimiter for Limiter {
    fn try_acquire(&self) -> bool {
        match self {
            Limiter::Token(tb) => tb.try_acquire(),
            Limiter::Leaky(lb) => lb.try_acquire(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::thread;

    #[test]
    fn test_limiter_factory_token_bucket() {
        let config = LimiterConfig {
            algorithm: Algorithm::TokenBucket,
            capacity: 3,
            rate_per_sec: 1.0,
        };
        let limiter = Limiter::new(config);

        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(!limiter.try_acquire());
    }

    #[test]
    fn test_limiter_factory_leaky_bucket() {
        let config = LimiterConfig {
            algorithm: Algorithm::LeakyBucket,
            capacity: 3,
            rate_per_sec: 1.0,
        };
        let limiter = Limiter::new(config);

        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(limiter.try_acquire());
        assert!(!limiter.try_acquire());
    }

    #[test]
    fn test_concurrency_safety() {
        let config = LimiterConfig {
            algorithm: Algorithm::TokenBucket,
            capacity: 10,
            rate_per_sec: 0.0,
        };
        let limiter = Arc::new(Limiter::new(config));
        let success_count = Arc::new(AtomicUsize::new(0));
        let mut handles = vec![];

        for _ in 0..100 {
            let limiter_clone = Arc::clone(&limiter);
            let success_count_clone = Arc::clone(&success_count);

            handles.push(thread::spawn(move || {
                if limiter_clone.try_acquire() {
                    success_count_clone.fetch_add(1, Ordering::SeqCst);
                }
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(success_count.load(Ordering::SeqCst), 10);
    }
}
