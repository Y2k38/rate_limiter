use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct GcraLimiter {
    t: Duration,
    tau: Duration,
    tat_store: HashMap<String, Instant>,
}

impl GcraLimiter {
    pub fn new(limit: u32, period: Duration, burst: u32) -> Self {
        let limit = limit.max(1);

        let t = period.checked_div(limit).unwrap_or(period);
        let tau = t.checked_mul(burst).unwrap_or(Duration::ZERO);

        GcraLimiter {
            t,
            tau,
            tat_store: HashMap::new(),
        }
    }

    pub fn check(&mut self, key: &str) -> Result<(), Duration> {
        let current_time = Instant::now();

        let tat = self.tat_store.get(key).cloned().unwrap_or(current_time);

        let next_allowed_time = tat.checked_sub(self.tau).unwrap_or(current_time);

        if current_time < next_allowed_time {
            let wait_time = next_allowed_time.duration_since(current_time);
            return Err(wait_time);
        }

        let new_tat = tat
            .max(current_time)
            .checked_add(self.t)
            .unwrap_or(current_time);
        self.tat_store.insert(key.to_string(), new_tat);

        Ok(())
    }

    // Test-only: advance stored TAT for a key (simulate time passage without sleeping)
    #[cfg(test)]
    pub fn advance_time_by(&mut self, key: &str, dur: Duration) {
        use std::time::Instant;
        match self.tat_store.get_mut(key) {
            Some(tat) => {
                *tat = tat.checked_sub(dur).unwrap_or_else(Instant::now);
            }
            None => {
                // if no TAT present, insert a past time so next check behaves as if time advanced
                let new = Instant::now().checked_sub(dur).unwrap_or_else(Instant::now);
                self.tat_store.insert(key.to_string(), new);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_gcra_rate_control() {
        let mut limiter = GcraLimiter::new(3, Duration::from_secs(3), 0);

        assert!(limiter.check("key").is_ok());
        assert!(limiter.check("key").is_err());

        // avoid thread::sleep; advance internal TAT instead
        limiter.advance_time_by("key", Duration::from_secs(1));

        assert!(limiter.check("key").is_ok());
    }

    #[test]
    fn test_gcra_basic_burst() {
        let mut limiter = GcraLimiter::new(3, Duration::from_secs(3), 1);

        assert!(limiter.check("key").is_ok());
        assert!(limiter.check("key").is_ok());
        assert!(limiter.check("key").is_err());

        // avoid thread::sleep; advance internal TAT instead
        limiter.advance_time_by("key", Duration::from_secs(1));

        assert!(limiter.check("key").is_ok());
    }
}
