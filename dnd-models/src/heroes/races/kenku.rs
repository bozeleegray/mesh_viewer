//! Kenku: flightless crow-folk: a sleek head with a long, heavy, nearly straight beak, vestigial wings and taloned feet.
use super::avian::{self, Bird, Kit};
use crate::heroes::Race;
use crate::heroes::core::Body;

pub const RACE: Race = avian::race(
    "kenku",
    Body { scale: 0.94, head_scale: 1.1, bulk: 0.88, chest_mul: 0.96, ..Body::HUMAN },
    || Box::new(Kit(Bird { beak: 2.1, hook: 0.25, depth: 0.7, wings: 0.55, ..Bird::PLAIN })),
);
