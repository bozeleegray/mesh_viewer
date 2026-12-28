//! Hadozee: simian sailors of wildspace: a monkey face (a heavy brow ridge, a short muzzle, deep-set eyes,
//! small round ears), fur over the head and the bare limbs, gliding membranes stretched from the forearms to
//! the hips, a long prehensile tail and hand-like bare feet.
use super::beast;
use crate::geom::{V3, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::fur::{self, FurRegion};
use crate::kits::prims::Blade;
use crate::sdf::{Field, Local, Op, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 0.98, head_scale: 1.12, bulk: 0.95, arm_mul: 1.1, leg_mul: 0.92, ..Body::HUMAN },
    flags: &["muzzle", "tail"],
    feet: "bare",
    headgear: &["circlet", "goggles", "cap", "hat", "none"],
    skull: (v(0.0, 0.3, 0.3), v(1.8, 2.0, 1.85)),
    ..Race::new("hadozee", || Box::new(Kit::default()))
};

#[derive(Default)]
struct Kit {
    tail: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, _cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let l = Local { c: hero.j.head, r: hero.rh, s: hero.hs };
        let body = vec![
            add(l.ball(v(0.0, 0.3, 0.3), v(1.8, 2.0, 1.85)), 0.0),
            add(l.ball(v(0.0, -1.6, -0.7), v(1.05, 1.0, 0.85)), 0.6), // short muzzle
            add(l.ball(v(0.0, -1.85, 0.4), v(1.45, 0.5, 0.38)), 0.3), // heavy brow
        ];
        let mut det = vec![sub(l.cone(v(-0.7, -2.45, -1.0), v(0.7, -2.45, -1.0), 0.07, 0.07), 0.03)];
        for sx in [-1.0, 1.0] {
            det.push(sub(l.sphere(v(sx * 0.6, -2.0, 0.0), 0.36), 0.1));
            det.push(add(l.sphere(v(sx * 0.6, -1.82, -0.02), 0.28), 0.04));
            det.push(sub(l.sphere(v(sx * 0.22, -2.55, -0.45), 0.1), 0.02)); // nostril
            if !["helm", "hood"].contains(&cover) {
                det.push(add(l.ball(v(sx * 1.85, 0.2, -0.1), v(0.3, 0.55, 0.6)), 0.15)); // round ear
            }
        }
        (body, det, l)
    }

    fn head_detail(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, l: Local, _cover: &str) -> Result<()> {
        let head = [(l.p(v(0.0, 0.8, 0.6)), l.p(v(0.0, -0.8, 0.8)), 2.3 * l.s)];
        let tail: Vec<_> = self.tail.windows(2).map(|w| (w[0], w[1], hero.s)).collect();
        let along = self.tail[self.tail.len() - 1] - self.tail[0];
        let coats = [
            FurRegion::new(&head, hero.rh * v(0.0, 1.0, 0.0), 0.38, 2.4, 0.1, hero.seed),
            FurRegion::new(&tail, along, 0.38, 2.4, 0.1, hero.seed + 2),
        ];
        fur::fur_pass(f, &coats, &FurRegion::new(&[], v(0.0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), &[], 0.85);
        Ok(())
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        // gliding membrane: forearm to hip, folded slack
        for sx in [-1.0, 1.0] {
            let (wr, sh) = (j.wrist[sx], j.sh[sx]);
            if wr[2] > sh[2] - s {
                continue; // raised arm: the membrane would stretch into a thin sheet
            }
            let b = j.hip[sx] + hero.side_c * sx * 0.6 * s;
            let mut a = j.elbow[sx].lerp(wr, 0.6);
            let d = b - a;
            if d.len() > 6.0 * s {
                a = b - d * (6.0 * s / d.len());
            }
            let c = (a + b + sh) / 3.0 + hero.side_c * sx * 0.8 * s;
            let normal = (b - a).cross(sh - a).unit();
            let middle = a.lerp(b, 0.5).lerp(c, 0.6); // the slack sheet bows out between forearm and hip
            let half = [0.45 * s, 0.3 * (b - a).len(), 0.5 * s];
            f.add(Blade::new(&[a, middle, b], &half, cfg.pick(0.9, 1.05), normal), 0.4);
        }
        self.tail = beast::tail_path(hero, 14.0, -1.0, 1.2);
        f.apply_each(&beast::tail_ops(cfg, &self.tail, cfg.r_haft(0.55 * s), cfg.r_haft(0.42)));
        Ok(())
    }

    fn feet(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        beast::clawed_feet(cfg, f, hero, 1.1, 4);
        Ok(())
    }
}
