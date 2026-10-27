//! A dependency-free, integer, synchronous SNN reference simulator.
//!
//! A tick drains input, updates neurons in ID order, then schedules spikes.
//! Synaptic delays are at least one tick. No wall clock or hash iteration is used.

mod lif;
mod network;
mod router;
mod synapse;

pub use lif::{Lif, LifConfig};
pub use network::{demo_network, Network, TickResult};
pub use router::{EventKey, SpikeEvent, SpikeEventRouter, MAX_QUEUE_CAPACITY};
pub use synapse::Synapse;

pub type Tick = u64;
pub type NeuronId = u32;
pub const EXTERNAL_SOURCE: u32 = u32::MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidConfig(&'static str),
    InvalidNeuron(NeuronId),
    DuplicateSynapse(u32),
    PastEvent { at: Tick, earliest: Tick },
    UnexpectedTick { requested: Tick, expected: Tick },
    QueueFull { capacity: usize },
    TimeOverflow,
    SequenceOverflow,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig(message) => write!(f, "invalid configuration: {message}"),
            Self::InvalidNeuron(id) => write!(f, "unknown neuron: {id}"),
            Self::DuplicateSynapse(id) => write!(f, "duplicate synapse: {id}"),
            Self::PastEvent { at, earliest } => write!(f, "event at {at} is before {earliest}"),
            Self::UnexpectedTick {
                requested,
                expected,
            } => {
                write!(f, "requested tick {requested}, expected {expected}")
            }
            Self::QueueFull { capacity } => write!(f, "event queue capacity {capacity} exceeded"),
            Self::TimeOverflow => write!(f, "tick overflow"),
            Self::SequenceOverflow => write!(f, "event sequence overflow"),
        }
    }
}

impl std::error::Error for Error {}
