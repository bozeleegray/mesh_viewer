//! Shadar-kai: gaunt elves of the Shadowfell. A slender elven build; a lean face (deeper hollows under high
//! cheekbones, sunken eyes); a shaved head with a single crest of spiked locks from brow to nape; ritual
//! piercings (two rings through each long ear, a stud in the brow) and grooved tattoo lines across the
//! cheeks.
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, elf};
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, Ring, Sphere, add, sub};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.08, bulk: 0.88, leg_mul: 1.04, chest_mul: 0.9, ..Body::HUMAN },
    flags: &["ears_through_hood"],
    ..Race::new("shadar_kai", || Box::new(Kit::default()))
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    ears_on: bool,
}

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let j = hero.j;
        let (hs, rh) = (hero.hs, hero.rh);
        let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 0.8, 0.6, false);
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        let (face, ears) = elf::face_ops(cfg, &j);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(face);
            all
        };
        for sx in [-1.0, 1.0] {
            hd.push(sub(e(v(sx * 0.95, -1.95, -1.0), v(0.38, 0.22, 0.42)), 0.25)); // gaunt hollows
            hd.push(sub(Sphere(p.p(v(sx * 0.62, -2.2, 0.0)), 0.36 * hs), 0.12)); // sunken eyes
        }
        if ["none", "circlet", "goggles", "hat", "cap", "skullcap"].contains(&cover)
            || cover == "hood" && hero.class.key == "rogue"
        {
            hd.extend(ears);
            self.ears_on = true;
        } else {
            self.ears_on = false;
        }
        if ["none", "circlet", "goggles"].contains(&cover) && !hero.has("bald") {
            for t in linspace(0.12, 0.92, 6) {
                // crest of spiked locks
                let th = (-60.0 + 170.0 * t).to_radians();
                let base = p.p(v(0.0, 0.3 + 2.25 * th.sin() * 0.95, 0.2 + 2.2 * th.cos()));
                let out = (base - p.p(v(0.0, 0.3, 0.2))).unit();
                let tip = base + out * (0.85 - 0.3 * (t - 0.4).abs()) * hs + rh * v(0.0, 0.5, 0.0) * hs;
                hd.push(add(Cone(base - out * 0.2 * hs, tip, 0.5 * hs, cfg.r_feature(0.14).max(0.38)), 0.12));
            }
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        if self.ears_on {
            let down = rh * v(0.0, 0.0, -1.0);
            for sx in [-1.0, 1.0] {
                // two rings through the lower edge of each ear
                let (base, tip) = (p.p(v(sx * 1.9, 0.2, -0.35)), p.p(v(sx * 2.95, 1.05, 0.3)));
                let ax = (tip - base).unit();
                for t in [0.3, 0.5] {
                    let q = f.surface_point(base.lerp(tip, t), down, 1.5 * hs);
                    if let Some(q) = q {
                        f.add(Ring(q + down * 0.15 * hs, ax.unit(), 0.32 * hs, cfg.r_feature(0.1).max(0.32)), 0.02);
                    }
                }
            }
        }
        if cover == "helm" {
            return Ok(());
        }
        let fwd = rh * v(0.0, -1.0, 0.0);
        if let Some(q) = f.surface_point(p.p(v(0.55, -1.2, 0.62)), fwd, 3.0 * hs) {
            f.add(Sphere(q, cfg.r_feature(0.14)), 0.02); // brow stud
        }
        if !cfg.fdm {
            for sx in [-1.0, 1.0] {
                // tattoo lines across the cheeks
                let mut pts: Vec<V3> = Vec::new();
                for t in linspace(0.0, 1.0, 6) {
                    let loc = v(sx * (0.5 + 0.9 * t), -2.0 + 0.5 * t, -0.65 - 0.35 * t);
                    pts.extend(f.surface_point(p.p(v(0.0, -0.2, -0.6)), (rh * (loc - v(0.0, -0.2, -0.6))).unit(), 4.0 * hs));
                }
                for (a, b) in pts.windows(2).map(|q| (q[0], q[1])) {
                    f.sub(Cone(a, b, 0.06, 0.06), 0.02);
                }
            }
        }
        Ok(())
    }
}
