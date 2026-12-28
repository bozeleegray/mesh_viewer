//! Simic Hybrid: humans altered with animal traits by the Simic Combine: a ridged carapace grown over the
//! shoulders and the back of the skull, a fin crest from the brow over the crown, gill slits on the neck and
//! thin manta-like gliding flaps along the forearms.
use crate::geom::{basis, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::sea_elf as sea_elf_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::prims::Plate;
use crate::sdf::{Ellipsoid, Field, Local, Op, Ring};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.12, bulk: 1.0, ..Body::HUMAN },
    flags: &["bald"],
    headgear: &["circlet", "goggles", "none"],
    hand_detail: sea_elf_race::hand_detail,
    ..Race::new("simic_hybrid", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        sea_elf_race::extras(cfg, f, hero)?;
        let (j, s) = (hero.j, hero.s);
        let t = cfg.pick(0.68, 1.0);
        for sx in [-1.0, 1.0] {
            let sh = j.sh[sx];
            let out = (hero.side_c * sx + hero.up_c * 0.6).unit();
            f.add(Ellipsoid(sh + out * 0.6 * s, v(1.9, 1.7, 0.9) * s * hero.body.bulk, basis(out, hero.fwd_c)), 0.3); // shoulder carapace
            let (el, wr) = (j.elbow[sx], j.wrist[sx]);
            let ax = (wr - el).unit();
            let down = (v(0.0, 0.0, -1.0) - ax * ax[2]).unit();
            let q = f.surface_point(el.lerp(wr, 0.5), down, 3.0 * s);
            if let Some(q) = q {
                f.add(
                    Plate::new(q, ax, down, &[(-1.6 * s, -0.2), (1.4 * s, -0.2), (0.9 * s, 0.9 * s), (-1.2 * s, 0.7 * s)], t)
                        .rounded(0.15),
                    0.08,
                );
            }
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        human_race::natural_head(cfg, hero, cover, 1.0, 0.2, true, 0, (1.4, 2.2), 38)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, _cover: &str) -> Result<()> {
        let (hs, rh) = (hero.hs, hero.rh);
        let t = cfg.pick(0.6, 0.9);
        f.add(Ellipsoid(p.p(v(0.0, 0.9, 0.5)), v(1.95, 1.6, 2.0) * hs, rh), 0.3); // carapace over the back of the skull
        if !cfg.fdm {
            for a in linspace(-1.2, 1.2, 5) {
                f.sub(Ring(p.p(v(0.0, 0.9, 0.5)), (rh * v(a.sin(), 0.4, a.cos())).unit(), 1.85 * hs, 0.07), 0.02);
            }
        }
        let base = linspace(0.0, 1.0, 6).map(|u| p.p(v(0.0, -1.4 + 2.8 * u, 2.1 + 0.2 * (PI * u).sin()))).collect::<Vec<_>>();
        for (a, b) in base.windows(2).map(|q| (q[0], q[1])) {
            let up = (a.lerp(b, 0.5) - p.p(v(0.0, 0.2, 0.2))).unit();
            let lg = (b - a).len();
            f.add(
                Plate::new(
                    a.lerp(b, 0.5),
                    (b - a).unit(),
                    up,
                    &[(-lg / 2.0 - 0.1, -0.3), (lg / 2.0 + 0.1, -0.3), (lg / 2.0, 0.6 * hs), (-lg / 2.0, 0.4 * hs)],
                    t,
                )
                .rounded(0.12),
                0.08,
            );
        }
        Ok(())
    }
}
