//! Heroes: every race in `races/` in the outfit of every class in `classes/` (`dnd-minis/src/heroes/`).
//!
//! A race file has the proportions of the race, its head, feet, skin, tail and wings; a class file has the stance, the
//! garments and the weapons. The model of the pair is `hero-<race>_<class>`.
pub mod classes;
pub mod core;
pub mod headgear;
pub mod races;
pub mod wear;

use self::core::{Body, Hero, Stance};
use crate::bases::{Style, on_base};
use crate::geom::{V3, v};
use crate::sdf::{Field, Local, Op, Prim, add};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::sync::Arc;

/// Before the key of a hero, whose name can be that of another figure ("human_fighter").
pub const PREFIX: &str = "hero-";

/// A garment that the setup of a class makes and later parts use.
pub type Shape = Arc<dyn Prim>;

/// The shape as the only part of a list, if there is one.
pub fn opt_op(shape: Option<Shape>) -> Vec<Op> {
    shape.into_iter().map(|q| add(q, 0.0)).collect()
}

/// The parts of a list that add or cut something else than the shoulder balls of `kits::pose::torso`.
pub fn without_deltoids(mut ops: Vec<Op>, j: &crate::kits::pose::Joints) -> Vec<Op> {
    let ball = |sx: f64| (j.sh[sx] - V3::splat(1.42 * j.s), j.sh[sx] + V3::splat(1.42 * j.s));
    ops.retain(|o| {
        let (lo, hi) = o.prim.bbox();
        [-1.0, 1.0].into_iter().all(|sx| (lo - ball(sx).0).len() + (hi - ball(sx).1).len() > 1e-6)
    });
    ops
}

pub type HandDetail = fn(&Cfg, &mut Field, &Hero, V3, V3, V3) -> Result<()>;

pub struct Race {
    pub key: &'static str,
    pub body: Body,
    /// Traits that the outfits ask for, such as "tail", "shell", "no_cloak".
    pub flags: &'static [&'static str],
    /// The race's own kind of feet, "" for the footwear of the class.
    pub feet: &'static str,
    /// The kinds of headgear that the head can wear.
    pub headgear: &'static [&'static str],
    /// Offset and radii of the skull in units of the head, for fitting headgear.
    pub skull: (V3, V3),
    /// A further offset of the skull, in the directions of the world (mm): the reptiles raise theirs on the neck.
    pub skull_lift: V3,
    /// Claws, webs or fur on a gripping hand (center, axis of the haft, back of the hand).
    pub hand_detail: HandDetail,
    /// Scale of the animal body of a taur, whose withers carry the humanoid half (`races/taur.rs`).
    pub taur: Option<f64>,
    pub kit: fn() -> Box<dyn RaceKit>,
}

impl Race {
    /// The values of a race that differs from a human in nothing but the head.
    pub const fn new(key: &'static str, kit: fn() -> Box<dyn RaceKit>) -> Race {
        Race {
            key,
            body: Body::HUMAN,
            flags: &[],
            feet: "",
            headgear: &["helm", "skullcap", "hood", "hat", "cap", "circlet", "goggles", "none"],
            skull: (v(0.0, 0.3, 0.2), v(1.85, 2.2, 2.15)),
            skull_lift: v(0.0, 0.0, 0.0),
            hand_detail: |_, _, _, _, _, _| Ok(()),
            taur: None,
            kit,
        }
    }
}

/// The parts of a race. A kit lives for one build and keeps what later parts need to know of earlier ones.
pub trait RaceKit {
    /// Skin that goes with the body of the class, such as the animal body of a taur.
    fn body_ops(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        Vec::new()
    }
    /// Body ops, detail ops and frame of the head under this kind of headgear.
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local);
    /// Fur, scales and hair on the finished head.
    fn head_detail(&mut self, _cfg: &Cfg, _f: &mut Field, _hero: &Hero, _p: Local, _cover: &str) -> Result<()> {
        Ok(())
    }
    /// The race's own feet, if `Race::feet` is set.
    fn feet(&mut self, _cfg: &Cfg, _f: &mut Field, _hero: &Hero) -> Result<()> {
        Ok(())
    }
    /// Tail, wings, shell and bare skin, after the outfit.
    fn extras(&mut self, _cfg: &Cfg, _f: &mut Field, _hero: &Hero) -> Result<()> {
        Ok(())
    }
}

pub struct Class {
    pub key: &'static str,
    /// Traits that the class adds to those of the race: the monk is "bald".
    pub flags: &'static [&'static str],
    /// The kinds of headgear in order of preference.
    pub headgear: &'static [&'static str],
    pub base: Style,
    pub stance: Stance,
    pub kit: fn() -> Box<dyn ClassKit>,
}

/// The parts of a class. A kit lives for one build and keeps what later parts need to know of earlier ones.
pub trait ClassKit {
    /// Garment shapes, and the points of weapons (`Hero::extents`).
    fn setup(&mut self, _cfg: &Cfg, _hero: &mut Hero) -> Result<()> {
        Ok(())
    }
    /// Torso, limbs and footwear: body ops, detail ops.
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>);
    /// Large garments, which the field has to hold.
    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        Vec::new()
    }
    /// Outfit and armor.
    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()>;
    /// Headgear under the head, such as a mail coif.
    fn headgear_under(&mut self, _cfg: &Cfg, _f: &mut Field, _hero: &Hero, _p: Local) -> Result<()> {
        Ok(())
    }
    fn headgear(&mut self, _cfg: &Cfg, _f: &mut Field, _hero: &Hero, _p: Local) -> Result<()> {
        Ok(())
    }
    /// Hands, weapons and what else is held.
    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()>;
    /// Loose things on the base.
    fn base_props(&mut self, _cfg: &Cfg, _hero: &Hero) -> Result<Option<Manifold>> {
        Ok(None)
    }
}

/// A part whose window is at least this much wider than its box, so that later blends stay smooth.
struct Wide<'a>(&'a dyn Prim, f64);

impl Prim for Wide<'_> {
    fn bbox(&self) -> (V3, V3) {
        self.0.bbox()
    }
    fn at(&self, p: V3) -> f64 {
        self.0.at(p)
    }
    fn pad(&self) -> f64 {
        self.0.pad().max(self.1)
    }
}

/// Parts whose windows are at least `pad` wider than their boxes.
fn apply_wide(f: &mut Field, ops: &[Op], pad: f64) {
    for o in ops {
        let q = Wide(&*o.prim, pad);
        if o.cut { f.sub(q, o.k) } else { f.add(q, o.k) }
    }
}

/// The race and the class of a key without the prefix.
pub fn find(key: &str) -> Option<(&'static Race, &'static Class)> {
    classes::ALL.iter().find_map(|c| {
        let race = key.strip_suffix(c.key)?.strip_suffix('_')?;
        Some((*races::ALL.iter().find(|r| r.key == race)?, *c))
    })
}

/// The keys of all heroes, with the prefix.
pub fn keys() -> impl Iterator<Item = String> {
    races::ALL.iter().flat_map(|r| classes::ALL.iter().map(|c| format!("{PREFIX}{}_{}", r.key, c.key)))
}

/// `compose.py`: body and head, then the outfit pass by pass, then the base. The seed of the base and of the textures
/// follows from the key.
pub fn build(race: &'static Race, class: &'static Class, cfg: &Cfg) -> Result<Built> {
    let seed = format!("{}_{}", race.key, class.key).bytes().map(u64::from).sum::<u64>() % 997 + 1;
    let mut hero = Hero::new(race, class, seed);
    let (mut rk, mut ck) = ((race.kit)(), (class.kit)());
    ck.setup(cfg, &mut hero)?;
    let (mut body, detail) = ck.body_ops(cfg, &hero);
    body.extend(rk.body_ops(cfg, &hero));
    let (head, head_detail, p) = rk.head(cfg, &hero, hero.cover);
    let garments = ck.prims(cfg, &hero);

    let parts = [&body, &detail, &head, &head_detail, &garments].into_iter().flatten().filter(|o| !o.cut).map(|o| o.prim.bbox());
    let (lo, hi) = crate::sdf::bounds(parts.chain(hero.extents.iter().map(|&q| (q, q))));
    let (lo, hi) = (lo - V3::splat(1.6), hi + V3::splat(1.6));
    let r = hero.r_top;
    let lo = v(lo[0].min(-r), lo[1].min(-r), hero.h - 1.0);
    let hi = v(hi[0].max(r), hi[1].max(r), hi[2]);
    // The voxels grow with the body: small figures keep their detail, large ones their triangle count.
    let mut f = Field::new(lo, hi, cfg.vox(0.125 * (hero.s / 1.02).clamp(0.75, 1.2)));
    apply_wide(&mut f, &body, 2.5);
    f.apply_each(&detail);
    if !race.feet.is_empty() {
        rk.feet(cfg, &mut f, &hero)?;
    }
    ck.dress(cfg, &mut f, &hero)?;
    ck.headgear_under(cfg, &mut f, &hero, p)?;
    rk.extras(cfg, &mut f, &hero)?;
    apply_wide(&mut f, &head, 0.5);
    f.apply_each(&head_detail);
    rk.head_detail(cfg, &mut f, &hero, p, hero.cover)?;
    ck.headgear(cfg, &mut f, &hero, p)?;
    ck.hands(cfg, &mut f, &hero)?;
    f.floor(hero.h - 0.6);

    let mut solids = vec![f.to_solid()?];
    solids.extend(ck.base_props(cfg, &hero)?);
    figure(on_base(cfg, hero.d, class.base, seed, &solids)?, &[("crown", hero.j.crown[2] - hero.h)])
}
