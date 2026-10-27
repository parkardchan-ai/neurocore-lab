use crate::{Error, Lif, LifConfig, NeuronId, SpikeEventRouter, Synapse, Tick, EXTERNAL_SOURCE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TickResult {
    pub tick: Tick,
    pub spikes: Vec<NeuronId>,
    pub voltages: Vec<i32>,
    pub pending_events: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    neurons: Vec<Lif>,
    outgoing: Vec<Vec<Synapse>>,
    router: SpikeEventRouter,
}

impl Network {
    pub fn new(
        configs: Vec<LifConfig>,
        mut synapses: Vec<Synapse>,
        queue_capacity: usize,
    ) -> Result<Self, Error> {
        if configs.is_empty() || configs.len() >= u32::MAX as usize {
            return Err(Error::InvalidConfig(
                "network must have 1..u32::MAX neurons",
            ));
        }
        let neurons = configs
            .into_iter()
            .map(Lif::new)
            .collect::<Result<Vec<_>, _>>()?;
        synapses.sort_by_key(Synapse::id);
        for pair in synapses.windows(2) {
            if pair[0].id() == pair[1].id() {
                return Err(Error::DuplicateSynapse(pair[0].id()));
            }
        }
        let mut outgoing = vec![Vec::new(); neurons.len()];
        for synapse in synapses {
            for id in [synapse.source(), synapse.target()] {
                if id as usize >= neurons.len() {
                    return Err(Error::InvalidNeuron(id));
                }
            }
            outgoing[synapse.source() as usize].push(synapse);
        }
        Ok(Self {
            neurons,
            outgoing,
            router: SpikeEventRouter::new(queue_capacity)?,
        })
    }
    pub fn tick(&self) -> Tick {
        self.router.next_tick()
    }
    pub fn pending_events(&self) -> usize {
        self.router.pending()
    }
    pub fn voltages(&self) -> Vec<i32> {
        self.neurons.iter().map(Lif::voltage).collect()
    }

    pub fn inject(&mut self, at: Tick, target: NeuronId, weight: i32) -> Result<(), Error> {
        if target as usize >= self.neurons.len() {
            return Err(Error::InvalidNeuron(target));
        }
        self.router
            .schedule(at, target, EXTERNAL_SOURCE, EXTERNAL_SOURCE, weight)?;
        Ok(())
    }

    /// Transactional reference implementation: on error, the entire tick is
    /// unchanged. Cloning has O(neurons + synapses + pending events) cost.
    pub fn step(&mut self) -> Result<TickResult, Error> {
        let mut candidate = self.clone();
        let result = candidate.advance()?;
        *self = candidate;
        Ok(result)
    }

    fn advance(&mut self) -> Result<TickResult, Error> {
        let tick = self.tick();
        let events = self.router.drain_tick(tick)?;
        let mut inputs = vec![0_i64; self.neurons.len()];
        for event in events {
            // <= 1,000,000 i32 events: the exact sum always fits i64.
            inputs[event.key.target as usize] += i64::from(event.weight);
        }
        let mut spikes = Vec::new();
        for (id, (neuron, input)) in self.neurons.iter_mut().zip(inputs).enumerate() {
            if neuron.step(input) {
                spikes.push(id as NeuronId);
            }
        }
        for &source in &spikes {
            for synapse in &self.outgoing[source as usize] {
                let at = tick
                    .checked_add(synapse.delay())
                    .ok_or(Error::TimeOverflow)?;
                self.router.schedule(
                    at,
                    synapse.target(),
                    source,
                    synapse.id(),
                    synapse.weight(),
                )?;
            }
        }
        Ok(TickResult {
            tick,
            spikes,
            voltages: self.voltages(),
            pending_events: self.pending_events(),
        })
    }
}

/// Three-neuron delayed excitatory chain with inhibitory feedback.
/// External stimuli are injected by the caller at ticks 0, 6, 12, ... .
pub fn demo_network() -> Result<Network, Error> {
    Network::new(
        vec![LifConfig::default(); 3],
        vec![
            Synapse::new(0, 0, 1, 1_100, 2)?,
            Synapse::new(1, 1, 2, 1_200, 1)?,
            Synapse::new(2, 2, 0, -200, 1)?,
        ],
        4096,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delayed_chain_and_inhibitory_feedback() {
        let mut network = demo_network().unwrap();
        network.inject(0, 0, 1200).unwrap();
        assert_eq!(network.step().unwrap().spikes, [0]);
        assert!(network.step().unwrap().spikes.is_empty());
        assert_eq!(network.step().unwrap().spikes, [1]);
        assert_eq!(network.step().unwrap().spikes, [2]);
        assert_eq!(network.step().unwrap().voltages[0], -200);
        assert_eq!(network.step().unwrap().voltages[0], -180);
    }
    #[test]
    fn aggregate_before_clamp_and_threshold() {
        let mut network = Network::new(vec![LifConfig::default()], vec![], 8).unwrap();
        network.inject(0, 0, i32::MAX).unwrap();
        network.inject(0, 0, i32::MAX).unwrap();
        network.inject(0, 0, -i32::MAX).unwrap();
        network.inject(0, 0, -i32::MAX).unwrap();
        let result = network.step().unwrap();
        assert!(result.spikes.is_empty());
        assert_eq!(result.voltages, [0]);
    }
    #[test]
    fn topology_order_does_not_change_replay() {
        let edges = vec![
            Synapse::new(5, 0, 1, 500, 1).unwrap(),
            Synapse::new(2, 0, 1, 600, 1).unwrap(),
        ];
        let mut a = Network::new(vec![LifConfig::default(); 2], edges.clone(), 10).unwrap();
        let mut b = Network::new(
            vec![LifConfig::default(); 2],
            edges.into_iter().rev().collect(),
            10,
        )
        .unwrap();
        a.inject(0, 0, 1000).unwrap();
        b.inject(0, 0, 1000).unwrap();
        for _ in 0..10 {
            assert_eq!(a.step(), b.step());
        }
        assert_eq!(a, b);
    }
    #[test]
    fn queue_overflow_rolls_back_entire_tick() {
        let mut network = Network::new(
            vec![LifConfig::default(); 2],
            vec![
                Synapse::new(0, 0, 1, 1000, 1).unwrap(),
                Synapse::new(1, 0, 1, 1000, 2).unwrap(),
            ],
            1,
        )
        .unwrap();
        network.inject(0, 0, 1000).unwrap();
        let before = network.clone();
        assert_eq!(network.step(), Err(Error::QueueFull { capacity: 1 }));
        assert_eq!(network, before);
        assert!(network.step().is_err());
        assert_eq!(network, before);
    }
    #[test]
    fn delayed_tick_overflow_rolls_back() {
        let mut network = Network::new(
            vec![LifConfig::default()],
            vec![Synapse::new(0, 0, 0, 1, Tick::MAX).unwrap()],
            2,
        )
        .unwrap();
        network.inject(0, 0, 1000).unwrap();
        let before = network.clone();
        assert_eq!(network.step(), Err(Error::TimeOverflow));
        assert_eq!(network, before);
    }

    #[test]
    fn positive_delay_self_loop_is_causal() {
        let config = LifConfig {
            refractory_ticks: 0,
            ..Default::default()
        };
        let mut network = Network::new(
            vec![config],
            vec![Synapse::new(0, 0, 0, 1000, 1).unwrap()],
            2,
        )
        .unwrap();
        network.inject(0, 0, 1000).unwrap();
        for tick in 0..5 {
            let result = network.step().unwrap();
            assert_eq!(result.tick, tick);
            assert_eq!(result.spikes, [0]);
            assert_eq!(result.pending_events, 1);
        }
    }
    #[test]
    fn invalid_topology_and_input_rejected() {
        assert!(Network::new(vec![], vec![], 10).is_err());
        assert!(Network::new(
            vec![LifConfig::default()],
            vec![Synapse::new(0, 0, 1, 1, 1).unwrap()],
            10
        )
        .is_err());
        let edge = Synapse::new(0, 0, 0, 1, 1).unwrap();
        assert_eq!(
            Network::new(vec![LifConfig::default()], vec![edge.clone(), edge], 10),
            Err(Error::DuplicateSynapse(0))
        );
        let mut network = demo_network().unwrap();
        assert_eq!(network.inject(0, 3, 1), Err(Error::InvalidNeuron(3)));
        network.step().unwrap();
        assert!(matches!(
            network.inject(0, 0, 1),
            Err(Error::PastEvent { .. })
        ));
    }
}
