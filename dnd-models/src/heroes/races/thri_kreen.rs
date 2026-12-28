//! Thri-kreen: insectoid nomads: a mantis-like head (a triangular chitin head, large faceted compound eyes,
//! mandibles closing over the mouth, two long segmented antennae swept back), chitin plates on the bare limbs,
//! and a second pair of arms below the first, folded at the waist with clawed three-fingered hands.
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{biped, place, townsfolk};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.0, bulk: 0.9, chest_mul: 0.95, leg_mul: 1.04, ..Body::HUMAN },
    flags: &["muzzle", "four_arms"],
    headgear: &["circlet", "none"],
    skull: (v(0.0, 0.2, 0.6), v(1.9, 1.7, 1.5)),
    ..Race::new("thri_kreen", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    p: Local,
}

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (_jj, s) = (hero.j, hero.s);
        for sx in [-1.0, 1.0] {
            // lower arm pair, folded at the waist
            let sh = hero.pc(v(sx * 3.0, -0.3, -1.8));
            let hand = hero.pp(v(sx * 1.2, -3.2, 2.2));
            let (el, hand2) = place::two_bone(sh, hand, 4.2 * s, 4.0 * s, v(sx * 1.0, 0.3, -0.6));
            biped::tube(f, &[sh, el, hand2], &[0.75 * s, 0.55 * s, 0.5 * s], 0.3, false);
            f.add(Sphere(el, 0.6 * s), 0.2);
            let fw = (hand2 - el).unit();
            for j in [-1.0, 0.0, 1.0] {
                // three clawed fingers
                let d = (fw + fw.cross(v(0.0, 0.0, 1.0)) * j * 0.4 + v(0.0, 0.0, -0.2)).unit();
                f.add(Cone(hand2, hand2 + d * 1.1 * s, cfg.r_feature(0.24 * s).max(0.3), 0.3), 0.08);
            }
            if !cfg.fdm {
                // chitin plate seams
                for t in [0.3, 0.7] {
                    f.sub(Ring(sh.lerp(el, t), (el - sh).unit(), 0.72 * s, 0.07), 0.02);
                }
            }
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, _cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let body = vec![
            add(e(v(0.0, 0.2, 0.6), v(1.9, 1.7, 1.5)), 0.0),
            add(e(v(0.0, -1.2, -0.6), v(1.1, 1.3, 1.3)), 0.6),
            add(e(v(0.0, -1.8, -1.5), v(0.7, 0.8, 0.6)), 0.4),
        ]; // tapering face
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            det.push(add(e(v(sx * 1.3, -0.9, 0.5), v(0.75, 0.9, 0.85)), 0.15)); // compound eye
            let (m0, m1) = (p.p(v(sx * 0.55, -2.0, -1.7)), p.p(v(sx * 0.15, -2.5, -2.0)));
            det.push(add(Cone(m0, m1, cfg.r_feature(0.3 * hs).max(0.32), 0.3), 0.08)); // mandible
            let a0 = p.p(v(sx * 0.55, -1.2, 1.6));
            let pts =
                linspace(0.0, 1.0, 6).map(|u| a0 + rh * v(sx * 0.3 * u, 1.6 * u, 1.8 * (u * 1.4).sin()) * hs).collect::<Vec<_>>();
            det.extend(pts.windows(2).map(|q| (q[0], q[1])).map(|(a, b)| add(Cone(a, b, 0.32, 0.3), 0.05))); // antenna
        }
        self.p = p;
        (body, det, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        if cfg.fdm {
            return Ok(());
        }
        let hs = hero.hs;
        for sx in [-1.0, 1.0] {
            // faceted eyes
            let c = p.p(v(sx * 1.3, -0.9, 0.5));
            let where_ = |x: V3| (x - c).len() < 0.9 * hs;
            townsfolk::texture(f, where_, 0.06, 0.18, (hero.seed as f64 + sx) as u64, v(1.0, 1.0, 1.0), 0.2);
        }
        Ok(())
    }
}
