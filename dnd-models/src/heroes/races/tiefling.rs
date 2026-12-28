//! Tiefling: human proportions with an infernal heritage. The naturalistic head given tiefling features
//! (brows low at the nose sweeping up to sharp outer points, high hard cheekbones over hollow cheeks, a narrow
//! pointed chin, a smirk, long flat leaf ears swept back) and ram horns rooted at the top of the brow,
//! sweeping up and back over the skull and curling down behind the ears to blunt points beside the temples,
//! with an elliptic section and growth grooves; slicked-back hair; a long tail from the small of the back,
//! round to the right, its spade tip lying on the base.
use super::beast;
use crate::geom::v;
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::bandit;
use crate::kits::prims::{Diff, Plate};
use crate::models::tiefling_warlock::{face_ops, horn_field, horn_spine};
use crate::sdf::{Cone, Field, Local, Op, add};
use crate::{Cfg, Result, union};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.14, ..Body::HUMAN },
    flags: &["horns", "tail"],
    headgear: &["circlet", "goggles", "none"],
    ..Race::new("tiefling", || Box::new(Kit))
};

struct Kit;

/// Tail round to one side (1 left, -1 right) whose spade tip lies on the base.
fn spade_tail(cfg: &Cfg, f: &mut Field, hero: &Hero, side: f64, length: f64) {
    let pts = beast::tail_path(hero, length, side, 1.0);
    f.apply_each(&beast::tail_ops(cfg, &pts, cfg.r_haft(0.78 * hero.s), cfg.r_haft(0.42)));
    let (before, end) = (pts[pts.len() - 2], pts[pts.len() - 1]);
    let mut along = (end - before).with_z(0.0).unit();
    let mut c = end + along * 0.8 + v(0.0, 0.0, -0.1);
    if c[0].hypot(c[1]) > hero.r_top - 2.4 {
        along = v(-c[1], c[0], 0.0).unit() * -side.signum(); // too near the rim: lies along it
        c = end + along * 0.8;
    }
    let across = v(0.0, 0.0, 1.0).cross(along);
    let k = hero.s.max(0.8);
    let spade = [(-0.3, 0.0), (0.35, 0.8), (0.9, 1.0), (1.55, 0.55), (2.15, 0.0), (1.55, -0.55), (0.9, -1.0), (0.35, -0.8)]
        .map(|(a, b)| (a * k, b * k));
    f.add(Plate::new(c, along, across, &spade, cfg.pick(0.7, 1.1)).rounded(0.15), 0.1);
    if !cfg.fdm {
        let top = c + v(0.0, 0.0, 0.38);
        f.sub(Cone(top + along * 0.1, top + along * 1.8 * k, 0.07, 0.07), 0.02);
    }
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let hs = hero.hs;
        let l = Local { c: hero.j.head, r: hero.rh, s: hs };
        let (body, mut det) = bandit::head_ops(cfg, &hero.j, false, false, 0.84, 0.0, false);
        let (face, ears) = face_ops(cfg, &hero.j, |q| l.p(q));
        det.extend(face);
        det.extend(ears);
        if !hero.has("bald") {
            // slicked-back hair, its hairline cut back from the brow and the temples
            let cap = union!(0.5 * hs;
                l.ball(v(0.0, 0.42, 0.42), v(1.97, 2.32, 2.02)),
                l.ball(v(0.0, 1.05, -1.2), v(1.9, 1.35, 2.0)));
            let brow = union!(0.4 * hs;
                l.ball(v(0.0, -2.25, -0.55), v(1.8, 1.55, 2.05)),
                l.ball(v(0.0, -0.6, -2.0), v(2.6, 1.6, 1.25)));
            det.push(add(Diff(cap, brow, 0.25 * hs), 0.15));
        }
        (body, det, l)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        for sx in [-1.0, 1.0] {
            let (pts, rs) = horn_spine(cfg, |q| l.p(q), sx, hero.hs);
            let seed = hero.seed.wrapping_add_signed(sx as i64);
            f.add(horn_field(cfg, &pts, &rs, hero.rh * v(sx, 0.0, 0.0), seed, true), 0.12);
        }
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        spade_tail(cfg, f, hero, -1.0, 14.0);
        Ok(())
    }
}
