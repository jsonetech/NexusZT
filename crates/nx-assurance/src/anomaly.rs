#![forbid(unsafe_code)]

/// Pure one-sided CUSUM detector for behavioral anomaly scoring.
#[derive(Clone, Debug)]
pub struct CusumDetector {
    target_mean: f64,
    slack: f64,
    threshold: f64,
    sum_pos: f64,
}

impl CusumDetector {
    pub fn new(target_mean: f64, slack: f64, threshold: f64) -> Self {
        Self {
            target_mean,
            slack,
            threshold,
            sum_pos: 0.0,
        }
    }

    pub fn update(&mut self, value: f64) -> bool {
        let diff = value - self.target_mean - self.slack;
        self.sum_pos = (self.sum_pos + diff).max(0.0);
        self.sum_pos >= self.threshold
    }

    pub fn score(&self) -> f64 {
        self.sum_pos
    }
}

/// Pure EWMA detector.
#[derive(Clone, Debug)]
pub struct EwmaDetector {
    alpha: f64,
    value: f64,
    initialized: bool,
}

impl EwmaDetector {
    pub fn new(alpha: f64) -> Self {
        Self {
            alpha: alpha.clamp(0.0, 1.0),
            value: 0.0,
            initialized: false,
        }
    }

    pub fn update(&mut self, sample: f64) -> f64 {
        if !self.initialized {
            self.value = sample;
            self.initialized = true;
        } else {
            self.value = self.alpha * sample + (1.0 - self.alpha) * self.value;
        }
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cusum_triggers_on_sustained_shift() {
        let mut d = CusumDetector::new(1.0, 0.5, 5.0);
        assert!(!d.update(1.0));
        assert!(!d.update(3.0));
        assert!(!d.update(3.0));
        assert!(d.update(4.0));
    }
}
