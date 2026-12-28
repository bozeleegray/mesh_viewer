//! Aarakocra: bird-folk of the high places: an eagle's head with a hooked beak, brows and a crest swept back, folded
//! wings and taloned feet.
use super::avian::{self, Bird, Kit};
use crate::heroes::Race;
use crate::heroes::core::Body;

pub const RACE: Race = avian::race(
    "aarakocra",
    Body { head_scale: 1.1, bulk: 0.9, chest_mul: 1.02, ..Body::HUMAN },
    || Box::new(Kit(Bird { beak: 1.5, hook: 0.8, depth: 0.85, crest: 0.9, ..Bird::PLAIN })),
);
