pub mod aarakocra;
pub mod aasimar;
pub mod air_genasi;
pub mod astral_elf;
pub mod autognome;
pub mod avian;
pub mod bariaur;
pub mod beast;
pub mod beasthead;
pub mod boggart;
pub mod bugbear;
pub mod centaur;
pub mod changeling;
pub mod deep_gnome;
pub mod dhampir;
pub mod dragonborn;
pub mod duergar;
pub mod duskling;
pub mod dwarf;
pub mod earth_genasi;
pub mod eladrin;
pub mod elemental;
pub mod elf;
pub mod fairy;
pub mod firbolg;
pub mod fire_genasi;
pub mod flamekin;
pub mod giff;
pub mod githyanki;
pub mod githzerai;
pub mod gnome;
pub mod goblin;
pub mod goliath;
pub mod grung;
pub mod hadozee;
pub mod half_elf;
pub mod half_orc;
pub mod halfling;
pub mod harengon;
pub mod hexblood;
pub mod hobgoblin;
pub mod human;
pub mod kalashtar;
pub mod kender;
pub mod kenku;
pub mod kithkin;
pub mod kobold;
pub mod leonin;
pub mod lizardfolk;
pub mod locathah;
pub mod loxodon;
pub mod lupin;
pub mod minotaur;
pub mod orc;
pub mod owlin;
pub mod plasmoid;
pub mod reborn;
pub mod rimekin;
pub mod satyr;
pub mod sea_elf;
pub mod shadar_kai;
pub mod shifter;
pub mod simic_hybrid;
pub mod tabaxi;
pub mod taur;
pub mod thri_kreen;
pub mod tiefling;
pub mod tortle;
pub mod triton;
pub mod variants;
pub mod vedalken;
pub mod verdan;
pub mod warforged;
pub mod water_genasi;
pub mod yuan_ti;

use super::Race;

pub const ALL: &[&Race] = &[
    &human::RACE,
    &half_elf::RACE,
    &vedalken::RACE,
    &air_genasi::RACE,
    &duskling::RACE,
    &verdan::RACE,
    &dhampir::RACE,
    &kender::RACE,
    &changeling::RACE,
    &aasimar::RACE,
    &giff::RACE,
    &elf::RACE,
    &astral_elf::RACE,
    &kalashtar::RACE,
    &half_orc::RACE,
    &hexblood::RACE,
    &eladrin::RACE,
    &deep_gnome::RACE,
    &water_genasi::RACE,
    &fairy::RACE,
    &shifter::RACE,
    &earth_genasi::RACE,
    &fire_genasi::RACE,
    &flamekin::RACE,
    &rimekin::RACE,
    &gnome::RACE,
    &githyanki::RACE,
    &githzerai::RACE,
    &plasmoid::RACE,
    &loxodon::RACE,
    &grung::RACE,
    &kithkin::RACE,
    &halfling::RACE,
    &reborn::RACE,
    &autognome::RACE,
    &warforged::RACE,
    &sea_elf::RACE,
    &triton::RACE,
    &simic_hybrid::RACE,
    &goliath::RACE,
    &thri_kreen::RACE,
    &shadar_kai::RACE,
    &firbolg::RACE,
    &yuan_ti::RACE,
    &locathah::RACE,
    &tortle::RACE,
    &harengon::RACE,
    &aarakocra::RACE,
    &owlin::RACE,
    &kenku::RACE,
    &hobgoblin::RACE,
    &centaur::RACE,
    &bariaur::RACE,
    &boggart::RACE,
    &goblin::RACE,
    &bugbear::RACE,
    &duergar::RACE,
    &dwarf::RACE,
    &minotaur::RACE,
    &orc::RACE,
    &leonin::RACE,
    &satyr::RACE,
    &lupin::RACE,
    &lizardfolk::RACE,
    &dragonborn::RACE,
    &kobold::RACE,
    &tabaxi::RACE,
    &tiefling::RACE,
    &hadozee::RACE,
];
