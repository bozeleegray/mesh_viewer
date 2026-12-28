//! Sea Elf: an elf of the deep water. Slender elven build and fine features; in place of leaf ears, finned
//! ears (a fan of four spines webbed between them, swept back); three gill slits down each side of the neck;
//! long hair swept back in heavy wet locks; webbing between the fingers of a gripping hand.
use crate::geom::{M3, V3, basis, v};
use crate::heroes::core::{Body, Hero};
use crate::heroes::races::human as human_race;
use crate::heroes::{Race, RaceKit};
use crate::kits::{bandit, elf, townsfolk};
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Local, Op, add};
use crate::{Cfg, Result};

pub const RACE: Race = Race {
    body: Body { scale: 1.04, head_scale: 1.08, bulk: 0.94, leg_mul: 1.02, ..Body::HUMAN },
    hand_detail: hand_detail,
    ..Race::new("sea_elf", || Box::new(Kit))
};

struct Kit;

impl RaceKit for Kit {
    fn head(&mut self, cfg: &Cfg, hero: &Hero, cover: &str) -> (Vec<Op>, Vec<Op>, Local) {
        let j = hero.j;
        let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 0.84, 0.0, false);
        let p = Local { c: j.head, r: j.rh, s: j.hs };
        let (face, _) = elf::face_ops(cfg, &j);
        let mut hd = {
            let mut all: Vec<Op> = hd;
            all.extend(face);
            all
        };
        if !["helm", "hood"].contains(&cover) {
            for sx in [-1.0, 1.0] {
                hd.extend(fin_ear(cfg, hero, p, sx));
            }
        }
        let mut rng = Rng::new(hero.seed + 303);
        if !hero.has("bald") && ["none", "circlet", "goggles", "hat", "cap", "skullcap"].contains(&cover) {
            hd.extend(townsfolk::hair_clumps(
                cfg,
                &|q| p.p(q),
                hero.hs,
                &mut rng,
                34,
                v(0.0, -0.4, 2.3),
                false,
                (2.2, 3.2),
                0.42,
                0.02,
                human_race::CRANIUM,
            ));
            hd.push(add(Ellipsoid(p.p(v(0.0, 1.15, -1.5)), v(1.9, 1.3, 2.1) * hero.hs, hero.rh), 0.5));
        }
        (hb, hd, p)
    }

    fn extras(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        extras(cfg, f, hero)
    }
}

pub fn extras(_cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
    let (jj, s) = (hero.j, hero.s);
    if ["helm"].contains(&hero.cover) {
        return Ok(());
    }
    for sx in [-1.0, 1.0] {
        // gill slits down the side of the neck
        for j in 0..3 {
            let c = jj.neck + hero.rc * (v(sx * 0.95, -0.1, 0.55 - 0.32 * j as f64) * s);
            let d = (hero.rc * v(sx * 1.0, -0.2, 0.0)).unit();
            let q = f.surface_point(c - d * 1.0 * s, d, 3.0 * s);
            if let Some(q) = q {
                f.sub(
                    Cone(q - hero.fwd_c * 0.35 * s + hero.up_c * 0.05, q + hero.fwd_c * 0.35 * s - hero.up_c * 0.05, 0.07, 0.07),
                    0.03,
                );
            }
        }
    }
    Ok(())
}

/// Webbing between the fingers: a thin fin laid along the back of the knuckles.
pub fn hand_detail(cfg: &Cfg, f: &mut Field, hero: &Hero, c: V3, axis: V3, back: V3) -> Result<()> {
    let ax = axis.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let fw = ax.cross(bk);
    let s = hero.s;
    f.add(
        Ellipsoid(
            c + fw * 0.7 * s + bk * 0.2 * s,
            v(0.3, 1.05, cfg.pick(0.3, 0.5)).zip(v(s, s, 1.0), |a, b| a * b),
            M3([fw, ax, bk]),
        ),
        0.1,
    );
    Ok(())
}

/// Finned ear: four spines fanning up and back from the ear root, webbed between them.
pub fn fin_ear(cfg: &Cfg, hero: &Hero, p: Local, sx: f64) -> Vec<Op> {
    let (hs, rh) = (hero.hs, hero.rh);
    let root = p.p(v(sx * 1.9, 0.25, -0.35));
    let mut ops: Vec<Op> = Vec::new();
    let mut tips: Vec<V3> = Vec::new();
    for (_j, (dy, dz)) in [(0.6, 1.25), (1.15, 0.95), (1.45, 0.45), (1.5, -0.1)].into_iter().enumerate() {
        let tip = p.p(v(sx * 2.55, 0.25 + dy, -0.35 + dz));
        ops.push(add(Cone(root, tip, cfg.r_feature(0.22 * hs), cfg.r_feature(0.12)), 0.08));
        tips.push(tip);
    }
    let nrm = (rh * v(sx * 1.0, -0.1, 0.0)).unit();
    for (a, b) in tips.windows(2).map(|q| (q[0], q[1])) {
        // web between neighbouring spines
        let c = (root + a + b) / 3.0;
        ops.push(add(
            Ellipsoid(
                c,
                v(0.55 * hs, cfg.pick(0.16, 0.5), 0.8 * hs),
                M3([0, 1, 2].map(|i| basis(nrm, (a + b) / 2.0 - root).0[[0, 2, 1][i]])),
            ),
            0.1,
        ));
    }
    ops
}
