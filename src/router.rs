use crate::{Error, NeuronId, Tick};
use std::collections::BTreeMap;

pub const MAX_QUEUE_CAPACITY: usize = 1_000_000;

/// Total order, independent of hash seeds, thread scheduling or wall time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EventKey {
    pub at: Tick,
    pub target: NeuronId,
    pub source: NeuronId,
    pub synapse: u32,
    pub sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpikeEvent {
    pub key: EventKey,
    pub weight: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpikeEventRouter {
    queue: BTreeMap<EventKey, i32>,
    capacity: usize,
    next_tick: Tick,
    next_sequence: u64,
}

impl SpikeEventRouter {
    pub fn new(capacity: usize) -> Result<Self, Error> {
        if capacity == 0 || capacity > MAX_QUEUE_CAPACITY {
            return Err(Error::InvalidConfig(
                "queue capacity must be in 1..=1,000,000",
            ));
        }
        Ok(Self {
            queue: BTreeMap::new(),
            capacity,
            next_tick: 0,
            next_sequence: 0,
        })
    }
    pub fn pending(&self) -> usize {
        self.queue.len()
    }
    pub fn next_tick(&self) -> Tick {
        self.next_tick
    }

    pub fn schedule(
        &mut self,
        at: Tick,
        target: NeuronId,
        source: NeuronId,
        synapse: u32,
        weight: i32,
    ) -> Result<EventKey, Error> {
        if at < self.next_tick {
            return Err(Error::PastEvent {
                at,
                earliest: self.next_tick,
            });
        }
        // Tick MAX has no representable successor and cannot be drained.
        if at == Tick::MAX {
            return Err(Error::TimeOverflow);
        }
        if self.queue.len() == self.capacity {
            return Err(Error::QueueFull {
                capacity: self.capacity,
            });
        }
        let successor = self
            .next_sequence
            .checked_add(1)
            .ok_or(Error::SequenceOverflow)?;
        let key = EventKey {
            at,
            target,
            source,
            synapse,
            sequence: self.next_sequence,
        };
        self.queue.insert(key, weight);
        self.next_sequence = successor;
        Ok(key)
    }

    /// Only the next tick can be consumed. Rejected calls leave state unchanged.
    pub fn drain_tick(&mut self, tick: Tick) -> Result<Vec<SpikeEvent>, Error> {
        if tick != self.next_tick {
            return Err(Error::UnexpectedTick {
                requested: tick,
                expected: self.next_tick,
            });
        }
        let next = tick.checked_add(1).ok_or(Error::TimeOverflow)?;
        let mut events = Vec::new();
        while self
            .queue
            .first_key_value()
            .is_some_and(|(key, _)| key.at == tick)
        {
            let (key, weight) = self.queue.pop_first().expect("queue inspected above");
            events.push(SpikeEvent { key, weight });
        }
        self.next_tick = next;
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn total_order_and_duplicate_preservation() {
        let mut router = SpikeEventRouter::new(8).unwrap();
        router.schedule(1, 0, 0, 0, 77).unwrap();
        router.schedule(0, 2, 0, 0, 10).unwrap();
        router.schedule(0, 1, 2, 0, 20).unwrap();
        router.schedule(0, 1, 0, 3, 30).unwrap();
        router.schedule(0, 1, 0, 1, 40).unwrap();
        router.schedule(0, 1, 0, 1, -40).unwrap();
        let events = router.drain_tick(0).unwrap();
        assert_eq!(
            events.iter().map(|e| e.weight).collect::<Vec<_>>(),
            [40, -40, 30, 20, 10]
        );
        assert_eq!(router.drain_tick(1).unwrap()[0].weight, 77);
    }
    #[test]
    fn capacity_and_time_errors_preserve_state() {
        let mut router = SpikeEventRouter::new(1).unwrap();
        router.schedule(0, 0, 0, 0, 1).unwrap();
        let before = router.clone();
        assert_eq!(
            router.schedule(1, 0, 0, 0, 1),
            Err(Error::QueueFull { capacity: 1 })
        );
        assert!(router.drain_tick(1).is_err());
        assert_eq!(router, before);
        router.drain_tick(0).unwrap();
        assert!(matches!(
            router.schedule(0, 0, 0, 0, 1),
            Err(Error::PastEvent { .. })
        ));
        assert!(router.schedule(Tick::MAX, 0, 0, 0, 1).is_err());
        router.schedule(1, 0, 0, 0, 1).unwrap();
    }
    #[test]
    fn sequence_overflow_is_explicit() {
        let mut router = SpikeEventRouter::new(2).unwrap();
        router.next_sequence = u64::MAX;
        assert_eq!(router.schedule(0, 0, 0, 0, 1), Err(Error::SequenceOverflow));
        assert_eq!(router.pending(), 0);
    }
    #[test]
    fn invalid_capacity_rejected() {
        assert!(SpikeEventRouter::new(0).is_err());
        assert!(SpikeEventRouter::new(MAX_QUEUE_CAPACITY + 1).is_err());
    }

    #[test]
    fn last_representable_tick_then_terminal_state() {
        let mut router = SpikeEventRouter::new(1).unwrap();
        router.next_tick = Tick::MAX - 1;
        router.schedule(Tick::MAX - 1, 0, 0, 0, 7).unwrap();
        assert_eq!(router.drain_tick(Tick::MAX - 1).unwrap()[0].weight, 7);
        assert_eq!(router.next_tick(), Tick::MAX);
        let before = router.clone();
        assert_eq!(router.drain_tick(Tick::MAX), Err(Error::TimeOverflow));
        assert_eq!(
            router.schedule(Tick::MAX, 0, 0, 0, 1),
            Err(Error::TimeOverflow)
        );
        assert_eq!(router, before);
    }
}
