//! Elf: slender and tall (32 mm to the crown), a slightly smaller head; the naturalistic head given the elf
//! wizard's fine features (high cheekbones over soft hollows, a narrow pointed chin, a slim straight nose
//! bridge, finely arched brows) and long leaf-shaped ears swept up and back, with an inner fold. Long
//! strand-clump hair falling to the nape when the head is bare, shorter under a hat, none under a helm or
//! hood; the ears poke out through a hood that has ear openings and fold away under the others.
use crate::Cfg;
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, elf, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Ellipsoid, Local, Op, add};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.08, bulk: 0.92, leg_mul: 1.03, chest_mul: 0.94, ..Body::HUMAN },
    flags: &["ears_through_hood"],
    ..Race::new("elf", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        elf_head(cfg, hero, cover, 0.84, 50, (2.0, 3.0), true)
    }
}

pub fn elf_head(
    cfg: &Cfg,
    hero: &Hero,
    cover: &str,
    jaw: f64,
    hair_n: usize,
    hair_len: (f64, f64),
    _ears_long: bool,
) -> (Vec<Op>, Vec<Op>, Local) {
    let j = hero.j;
    let (hb, hd) = bandit::head_ops(cfg, &j, false, false, jaw, 0.0, false);
    let p = Local { c: j.head, r: j.rh, s: j.hs };
    let (face, ears) = elf::face_ops(cfg, &j);
    let mut hd = {
        let mut all: Vec<Op> = hd;
        all.extend(face);
        all
    };
    let show_ears = ["none", "circlet", "goggles", "hat", "cap", "skullcap"].contains(&cover)
        || cover == "hood" && hero.has("ears_through_hood") && hero.class.key == "rogue";
    if show_ears {
        hd = {
            let mut all: Vec<Op> = hd;
            all.extend(ears);
            all
        };
    }
    let mut rng = Rng::new(hero.seed + 202);
    if !hero.has("bald") {
        if ["none", "circlet", "goggles"].contains(&cover) {
            hd.extend(townsfolk::hair_clumps(
                cfg,
                &|q| p.p(q),
                hero.hs,
                &mut rng,
                hair_n,
                v(0.0, 0.5, 2.4),
                false,
                hair_len,
                0.36,
                0.1,
                human_race::CRANIUM,
            ));
            hd.push(add(Ellipsoid(p.p(v(0.0, 1.0, -1.3)), v(1.95, 1.35, 2.0) * hero.hs, hero.rh), 0.5)); // down the nape
            for sx in [-1.0, 1.0] {
                hd.push(add(Ellipsoid(p.p(v(sx * 1.45, 0.75, -1.6)), v(0.62, 0.9, 1.8) * hero.hs, hero.rh), 0.45));
            }
        } else if ["hat", "cap", "skullcap"].contains(&cover) {
            hd.extend(townsfolk::hair_clumps(
                cfg,
                &|q| p.p(q),
                hero.hs,
                &mut rng,
                20,
                v(0.0, 0.2, 2.6),
                false,
                (1.4, 2.2),
                0.34,
                0.05,
                human_race::CRANIUM,
            ));
            hd.push(add(Ellipsoid(p.p(v(0.0, 1.0, -1.3)), v(1.9, 1.3, 1.9) * hero.hs, hero.rh), 0.5));
        }
    }
    (hb, hd, p)
}
