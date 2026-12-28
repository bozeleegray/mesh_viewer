//! Reborn: the dead brought back to life, stitched together: a gaunt, sunken face (hollow cheeks and eyes,
//! a thin mouth), lank thin hair, and stitched seams with raised cross-stitches across the face, round the
//! neck and on the bare forearms.
use crate::geom::{V3, linspace, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::races::variants as variants_race;
use crate::heroes::{Race, RaceKit};
use crate::sdf::{Ellipsoid, Field, Local, Op, Sphere, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const RACE: Race = Race {
    body: Body { scale: 1.03, head_scale: 1.12, bulk: 0.9, chest_mul: 0.92, ..Body::HUMAN },
    ..Race::new("reborn", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        if !["helm"].contains(&hero.cover) {
            // round the neck
            let c = j.neck + hero.up_c * 0.2 * s;
            let dirs = linspace(-1.4, 1.4, 9).map(|a| (hero.rc * v(a.sin(), -a.cos(), 0.0)).unit()).collect::<Vec<_>>();
            variants_race::stitch_seam(cfg, f, &variants_race::surface_line(f, c, &dirs, 3.0 * s), s);
        }
        if ["barbarian", "monk", "druid", "artificer"].contains(&hero.class.key) {
            for sx in [-1.0, 1.0] {
                // round the bare forearm
                let (el, wr) = (j.elbow[sx], j.wrist[sx]);
                let c = (el + wr) * 0.5;
                let ax = (wr - el).unit();
                let u = ax.cross(v(0.0, 0.0, 1.0)).unit();
                let vv = ax.cross(u);
                let dirs = linspace(0.0, 2.0 * PI, 13).map(|a| u * a.cos() + vv * a.sin()).collect::<Vec<_>>();
                variants_race::stitch_seam(cfg, f, &variants_race::surface_line(f, c, &dirs, 2.0 * s), s);
            }
        }
        Ok(())
    }

    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let (hb, mut hd, p) = human_race::natural_head(cfg, hero, cover, 0.95, 1.0, true, 26, (1.6, 2.6), 20);
        let (hs, rh) = (hero.hs, hero.rh);
        let e = |q: V3, r: V3| Ellipsoid(p.p(q), r * hs, rh);
        for sx in [-1.0, 1.0] {
            hd.push(sub(e(v(sx * 0.95, -1.95, -1.0), v(0.4, 0.24, 0.45)), 0.25));
            hd.push(sub(Sphere(p.p(v(sx * 0.62, -2.25, -0.05)), 0.36 * hs), 0.12));
        }
        (hb, hd, p)
    }

    fn head_detail(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, p: Local, cover: &str) -> Result<()> {
        if cover == "helm" {
            return Ok(());
        }
        // a seam from the left temple across the brow and down the right cheek
        let locs = vec![
            v(1.5, -1.4, 0.9),
            v(0.8, -2.0, 0.9),
            v(0.0, -2.2, 0.7),
            v(-0.6, -2.15, 0.2),
            v(-1.0, -1.9, -0.6),
            v(-1.1, -1.6, -1.4),
        ];
        variants_race::stitch_seam(cfg, f, &variants_race::head_line(f, hero, p, &locs, 5.0), hero.hs);
        Ok(())
    }
}
