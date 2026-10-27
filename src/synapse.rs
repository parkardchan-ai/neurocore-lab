use crate::{Error, NeuronId, Tick, EXTERNAL_SOURCE};

/// Immutable signed current impulse with a positive integer delay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Synapse {
    id: u32,
    source: NeuronId,
    target: NeuronId,
    weight: i32,
    delay: Tick,
}

impl Synapse {
    pub fn new(
        id: u32,
        source: NeuronId,
        target: NeuronId,
        weight: i32,
        delay: Tick,
    ) -> Result<Self, Error> {
        if delay == 0 {
            return Err(Error::InvalidConfig("synapse delay must be >= 1"));
        }
        if id == EXTERNAL_SOURCE || source == EXTERNAL_SOURCE || target == EXTERNAL_SOURCE {
            return Err(Error::InvalidConfig(
                "u32::MAX is reserved for external events",
            ));
        }
        Ok(Self {
            id,
            source,
            target,
            weight,
            delay,
        })
    }
    pub fn id(&self) -> u32 {
        self.id
    }
    pub fn source(&self) -> NeuronId {
        self.source
    }
    pub fn target(&self) -> NeuronId {
        self.target
    }
    pub fn weight(&self) -> i32 {
        self.weight
    }
    pub fn delay(&self) -> Tick {
        self.delay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_weights_and_positive_delay() {
        let synapse = Synapse::new(4, 0, 1, -200, 2).unwrap();
        assert_eq!((synapse.weight(), synapse.delay()), (-200, 2));
        assert!(Synapse::new(0, 0, 1, 100, 0).is_err());
        assert!(Synapse::new(EXTERNAL_SOURCE, 0, 1, 1, 1).is_err());
    }
}
