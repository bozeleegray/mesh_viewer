pub mod artificer;
pub mod barbarian;
pub mod bard;
pub mod cleric;
pub mod druid;
pub mod fighter;
pub mod monk;
pub mod paladin;
pub mod ranger;
pub mod rogue;
pub mod sorcerer;
pub mod warlock;
pub mod wizard;

use super::Class;

pub const ALL: &[&Class] = &[
    &artificer::CLASS,
    &barbarian::CLASS,
    &bard::CLASS,
    &cleric::CLASS,
    &druid::CLASS,
    &fighter::CLASS,
    &monk::CLASS,
    &paladin::CLASS,
    &ranger::CLASS,
    &rogue::CLASS,
    &sorcerer::CLASS,
    &warlock::CLASS,
    &wizard::CLASS,
];
