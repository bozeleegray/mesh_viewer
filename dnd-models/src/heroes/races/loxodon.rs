//! Loxodon: elephant-folk of Ravnica, tall and massive: an elephant head (a high domed brow, small eyes, a long
//! trunk falling in a soft curve to the chest with a wrinkled, ringed surface and a two-lipped tip, short tusks
//! curving forward, and large, flat, rounded ears with a rolled rim), wrinkled skin over the head.
use crate::geom::{M3, V3, basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::elemental as elemental_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::townsfolk;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Ring, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body {
        scale: 1.12,
        head_scale: 1.12,
        bulk: 1.2,
        chest_mul: 1.12,
        belly: 0.5,
        span_mul: 1.05,
        hand_mul: 1.1,
        ..Body::HUMAN
    },
    flags: &["muzzle"],
    headgear: &["circlet", "none"],
    skull: (v(0.0, 0.0, 0.6), v(1.85, 2.0, 2.1)),
    ..Race::new("loxodon", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    trunk: Vec<V3>,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (j, hs, rh) = (hero.j, hero.hs, hero.rh);
        let cc = j.head;
        let p = Local { c: cc, r: rh, s: hs };
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut body = vec![add(e(v(0.0, 0.0, 0.6), v(1.85, 2.0, 2.1)), 0.0), add(e(v(0.0, -1.1, -0.5), v(1.5, 1.4, 1.5)), 0.6)]; // high domed brow
        let trunk = vec![
            p.p(v(0.0, -1.9, -0.4)),
            p.p(v(0.0, -2.6, -1.6)),
            p.p(v(0.0, -2.7, -3.0)),
            p.p(v(0.1, -2.35, -4.2)),
            p.p(v(0.25, -2.6, -5.0)),
        ];
        body.extend(
            trunk
                .windows(2)
                .map(|q| (q[0], q[1]))
                .zip([0.85, 0.7, 0.58, 0.5])
                .zip([0.7, 0.58, 0.5, 0.45])
                .map(|(((a, b), c), d)| (a, b, c, d))
                .map(|(a, b, ra, rb)| add(Cone(a, b, ra * hs, rb * hs), 0.25)),
        );
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            det.push(sub(Sphere(p.p(v(sx * 1.05, -1.55, 0.2)), 0.28 * hs), 0.08));
            det.push(add(Sphere(p.p(v(sx * 1.0, -1.45, 0.2)), 0.22 * hs), 0.03)); // small eye
            let (t0, t1, t2) = (p.p(v(sx * 0.6, -1.8, -1.3)), p.p(v(sx * 0.85, -2.55, -1.9)), p.p(v(sx * 0.8, -3.05, -1.4)));
            det.push(add(Cone(t0, t1, cfg.r_feature(0.3 * hs).max(0.32), cfg.r_feature(0.24 * hs).max(0.32)), 0.08));
            det.push(add(Cone(t1, t2, cfg.r_feature(0.24 * hs).max(0.32), 0.32), 0.06)); // tusk
            if !["helm"].contains(&cover) {
                let ec = p.p(v(sx * 2.4, 0.3, -0.2));
                let n = (rh * v(sx * 0.35, -1.0, 0.0)).unit();
                det.push(add(
                    Ellipsoid(
                        ec,
                        v(1.9 * hs, cfg.pick(0.4, 0.6), 2.2 * hs),
                        M3([0, 1, 2].map(|i| basis(n, rh * v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]])),
                    ),
                    0.3,
                )); // big flat ear
                det.push(add(Ring(ec + n * 0.15, n.unit(), 1.85 * hs, cfg.r_feature(0.16 * hs).max(0.32)), 0.08)); // rolled rim
            }
        }
        let tip = trunk[trunk.len() - 1];
        det.push(sub(Sphere(tip + rh * v(0.0, -0.2, -0.35) * hs, 0.22 * hs), 0.03)); // trunk tip opening
        self.trunk = trunk;
        (body, det, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local, _cover: &str) -> Result<()> {
        let hs = hero.hs;
        if !cfg.fdm {
            for (a, b) in self.trunk.windows(2).map(|q| (q[0], q[1])) {
                // rings round the trunk
                let ax = (b - a).unit();
                for t in linspace(0.15, 0.85, 3) {
                    let c = a.lerp(b, t);
                    f.sub(Ring(c, ax.unit(), 0.62 * hs, 0.07), 0.03);
                }
            }
            townsfolk::texture(f, elemental_race::head_zone(hero, 2.8), 0.06, 0.4, hero.seed + 9, v(1.0, 1.0, 0.5), 0.3); // wrinkles
        }
        Ok(())
    }
}
