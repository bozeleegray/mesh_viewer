//! Owlin: owl-folk of Strixhaven: a round head whose facial disc frames big eyes, a short hooked beak, ear tufts,
//! folded wings and taloned feet.
use super::avian::{self, Bird, Kit};
use crate::heroes::Race;
use crate::heroes::core::Body;

pub const RACE: Race = avian::race(
    "owlin",
    Body { scale: 0.98, head_scale: 1.16, bulk: 0.95, chest_mul: 1.05, belly: 0.3, ..Body::HUMAN },
    || Box::new(Kit(Bird { beak: 0.75, hook: 0.9, depth: 0.7, disc: true, tufts: 1.0, round: 1.1, ..Bird::PLAIN })),
);
