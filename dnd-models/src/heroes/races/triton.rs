//! Triton: guardians of the ocean depths: human proportions; finned ears (a fan of spines webbed between),
//! a low fin crest running from the brow back over the skull, gill slits on the neck, small fins on the
//! forearms, webbed hands; hair swept back in wet locks.
use crate::geom::{linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::sea_elf as sea_elf_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::prims::Plate;
use crate::sdf::{Field, Local, Op};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.03, head_scale: 1.12, bulk: 1.0, ..Body::HUMAN },
    hand_detail: sea_elf_race::hand_detail,
    ..Race::new("triton", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        sea_elf_race::extras(cfg, f, hero)?;
        let (j, s) = (hero.j, hero.s);
        let t = cfg.pick(0.6, 0.9);
        for sx in [-1.0, 1.0] {
            // small fins on the outside of the forearms
            let (el, wr) = (j.elbow[sx], j.wrist[sx]);
            let ax = (wr - el).unit();
            let out = (ax.cross(v(0.0, 0.0, 1.0)) * -sx).unit();
            let Some(q) = f.surface_point(el.lerp(wr, 0.4), out, 3.0 * s) else { continue };
            f.add(Plate::new(q, ax, out, &[(-0.9 * s, -0.2), (0.6 * s, -0.2), (0.0, 0.75 * s)], t).rounded(0.12), 0.06);
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 1.0, 0.1, false, 30, (2.0, 2.8), 29);
        if !["helm", "hood"].contains(&cover) {
            for sx in [-1.0, 1.0] {
                hd.extend(sea_elf_race::fin_ear(cfg, hero, p, sx));
            }
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if !["none", "circlet", "goggles"].contains(&cover) {
            return Ok(());
        }
        let hs = hero.hs;
        let t = cfg.pick(0.6, 0.9);
        let base = linspace(0.0, 1.0, 6).map(|u| p.p(v(0.0, -1.4 + 2.8 * u, 2.05 + 0.25 * (PI * u).sin()))).collect::<Vec<_>>();
        for (a, b) in base.windows(2).map(|q| (q[0], q[1])) {
            // low fin crest over the skull
            let up = (a.lerp(b, 0.5) - p.p(v(0.0, 0.2, 0.2))).unit();
            let lg = (b - a).len();
            f.add(
                Plate::new(
                    a.lerp(b, 0.5),
                    (b - a).unit(),
                    up,
                    &[(-lg / 2.0 - 0.1, -0.3), (lg / 2.0 + 0.1, -0.3), (lg / 2.0, 0.55 * hs), (-lg / 2.0, 0.35 * hs)],
                    t,
                )
                .rounded(0.12),
                0.08,
            );
        }
        Ok(())
    }
}
