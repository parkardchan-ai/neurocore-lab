use crate::Error;

/// Voltage units are integers; a tick is abstract simulation time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LifConfig {
    pub rest: i32,
    pub reset: i32,
    pub threshold: i32,
    pub retention_numerator: u16,
    pub retention_denominator: u16,
    /// Number of complete ticks ignored after a spike.
    pub refractory_ticks: u32,
}

impl Default for LifConfig {
    fn default() -> Self {
        Self {
            rest: 0,
            reset: 0,
            threshold: 1_000,
            retention_numerator: 9,
            retention_denominator: 10,
            refractory_ticks: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lif {
    config: LifConfig,
    voltage: i32,
    refractory_remaining: u32,
}

impl Lif {
    pub fn new(config: LifConfig) -> Result<Self, Error> {
        if config.retention_denominator == 0
            || config.retention_numerator > config.retention_denominator
        {
            return Err(Error::InvalidConfig(
                "retention must be a fraction in [0, 1]",
            ));
        }
        if config.threshold <= config.rest || config.reset >= config.threshold {
            return Err(Error::InvalidConfig(
                "rest and reset must be below threshold",
            ));
        }
        Ok(Self {
            voltage: config.rest,
            config,
            refractory_remaining: 0,
        })
    }

    pub fn voltage(&self) -> i32 {
        self.voltage
    }

    pub fn refractory_remaining(&self) -> u32 {
        self.refractory_remaining
    }

    /// Integrates the aggregated input exactly once. Integer division truncates
    /// toward zero. Clamp to i32, fire at >= threshold, and reset immediately.
    /// Inputs during refractory ticks are discarded, including inhibitory input.
    pub fn step(&mut self, input: i64) -> bool {
        if self.refractory_remaining > 0 {
            self.refractory_remaining -= 1;
            self.voltage = self.config.reset;
            return false;
        }
        let delta = i64::from(self.voltage) - i64::from(self.config.rest);
        let leaked = delta * i64::from(self.config.retention_numerator)
            / i64::from(self.config.retention_denominator);
        let next = (i64::from(self.config.rest) + leaked).saturating_add(input);
        self.voltage = next.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        if self.voltage >= self.config.threshold {
            self.voltage = self.config.reset;
            self.refractory_remaining = self.config.refractory_ticks;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leak_and_threshold_reset() {
        let mut neuron = Lif::new(LifConfig::default()).unwrap();
        assert!(!neuron.step(500));
        assert_eq!(neuron.voltage(), 500);
        assert!(!neuron.step(0));
        assert_eq!(neuron.voltage(), 450);
        assert!(neuron.step(595)); // 450 * .9 + 595 == 1000
        assert_eq!(neuron.voltage(), 0);
    }

    #[test]
    fn refractory_skips_exactly_configured_ticks() {
        let mut neuron = Lif::new(LifConfig {
            refractory_ticks: 2,
            ..Default::default()
        })
        .unwrap();
        assert!(neuron.step(1000));
        assert!(!neuron.step(1000));
        assert_eq!(neuron.refractory_remaining(), 1);
        assert!(!neuron.step(-1000));
        assert_eq!(neuron.voltage(), 0);
        assert!(neuron.step(1000));
    }

    #[test]
    fn zero_refractory_allows_consecutive_spikes() {
        let mut neuron = Lif::new(LifConfig {
            refractory_ticks: 0,
            ..Default::default()
        })
        .unwrap();
        assert!(neuron.step(1000));
        assert!(neuron.step(1000));
    }

    #[test]
    fn inhibitory_leak_truncates_toward_zero() {
        let mut neuron = Lif::new(LifConfig::default()).unwrap();
        assert!(!neuron.step(-101));
        assert!(!neuron.step(0));
        assert_eq!(neuron.voltage(), -90);
    }

    #[test]
    fn leak_is_relative_to_rest() {
        let mut neuron = Lif::new(LifConfig {
            rest: -100,
            reset: -100,
            ..Default::default()
        })
        .unwrap();
        assert!(!neuron.step(500));
        assert!(!neuron.step(0));
        assert_eq!(neuron.voltage(), 350);
    }

    #[test]
    fn extreme_inputs_saturate_without_wrapping() {
        let mut neuron = Lif::new(LifConfig::default()).unwrap();
        assert!(!neuron.step(i64::MIN));
        assert_eq!(neuron.voltage(), i32::MIN);
        assert!(neuron.step(i64::MAX));
    }

    #[test]
    fn invalid_configs_rejected() {
        for config in [
            LifConfig {
                retention_denominator: 0,
                ..Default::default()
            },
            LifConfig {
                retention_numerator: 11,
                ..Default::default()
            },
            LifConfig {
                threshold: 0,
                ..Default::default()
            },
            LifConfig {
                reset: 1000,
                ..Default::default()
            },
        ] {
            assert!(Lif::new(config).is_err());
        }
    }
}
