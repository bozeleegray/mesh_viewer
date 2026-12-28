//! Wizard: robed spellcaster with a crystal-headed staff and an orb conjured over the open palm (port of the
//! Elf Wizard detail pass onto any race; the race supplies the head, ears and hair).
//!
//! Standing easy, the weight on the back foot, the right hand gripping a knotted staff (bark grooves, ringed
//! knot scars, a carved spiral band, leather binding below the hand, five twisting roots cradling a quartz
//! crystal), the left hand open and palm up under a swirl-grooved orb fed by three spiralling wisps. A long
//! robe pooling at the feet with irregular folds, cloth eased over the forward knee and the chest, folds down
//! the bodice and gathers under a wide sash knotted at the left hip with two fringed tails; an embroidered band
//! above the hem (two raised borders, lozenges and dots between them); a flap pouch with a toggle; a strapped
//! spell book on the right hip. Bell sleeves with hanging drapes and rolled, stitched hems; a shoulder mantle
//! open at the throat over a high rolled neckline. Headgear: a wide soft-brimmed hat whose tall crown bends back
//! and to the side (creases, a band, a crescent pin), fitted to the race's cranium. Pointed slippers peep from
//! under the hem (unless the race has its own feet). Base: a quartz cluster and two fallen leaves on flagstones.
use crate::bases::Style;
use crate::geom::{M3, Pair, UP, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, Shape, without_deltoids};
use crate::kits::pose::Sides;
use crate::kits::wizard::{Crystal, Robe};
use crate::kits::{biped, garb, human, outfit, pose, townsfolk, wizard};
use crate::models::elf_wizard;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub const CLASS: Class = Class {
    key: "wizard",
    flags: &[],
    headgear: &["hat", "none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-3.0, 0.0, -6.0),
        head_rot: v(1.0, 0.0, 16.0),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        elbow_pole: Sides(v(-0.6, 0.8, -0.6), v(1.0, 0.4, -1.0)),
        feet: Pair([(-1.51, 0.85), (1.42, -1.51)]),
        crouch: 0.994,
        pelvis_xy: (0.0, 0.38),
        hands: Sides(v(-0.38, -3.23, -7.52), v(-0.94, -5.55, -4.81)),
        ..Stance::PLAIN
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    b: V3,
    r_o: f64,
    t: V3,
    cuffs: [[V3; 3]; 2],
    fin: V3,
    hand_c: V3,
    hat: Vec<Op>,
    mantle: Option<Shape>,
    orb_c: V3,
    robe: Option<Robe>,
    sd: V3,
    waist: V3,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, _cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = without_deltoids(pose::torso(&j, hero.body.belly, 0.88 * hero.body.chest_mul), &j);
        for sx in [-1.0, 1.0] {
            ops.extend(pose::arm(&j, sx, 0.78 * b, false));
        }
        (ops, vec![])
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (rp, rc, up_c, fwd_c) = (hero.rp, hero.rc, hero.up_c, hero.fwd_c);
        let pel = j.pelvis;
        let g = hero.g;
        let (lh, rh) = (j.hand[1.0], j.hand[-1.0]);
        let waist = self.waist;
        f.add(self.robe.clone().expect("set by setup"), 0.8);
        let kn = j.knee[1.0];
        f.add(Ellipsoid(kn + v(0.0, -0.8, 0.2) * s, v(1.4, 1.1, 2.4) * s * hero.girth, M3::ID), 1.4);
        f.add(Ellipsoid(hero.pc(v(0.0, 0.1, -2.0)), v(2.85, 2.15, 2.6) * s * hero.girth, rc), 0.9); // bodice
        if !cfg.fdm {
            for x in [-1.5, -0.6, 0.5, 1.4] {
                let fp = townsfolk::surface_path(
                    f,
                    &linspace(-0.6, -3.6, 6)
                        .map(|z| (hero.pc(v(x * 0.4, 0.1, z)), rc * v(x * 0.35, -1.0, 0.0).unit()))
                        .collect::<Vec<_>>(),
                    6.0 * s,
                    0.0,
                );
                townsfolk::groove_line(f, &fp, 0.11, 0.08, 0.04, 1.6);
            }
        }
        garb::cloth_noise(f, hero.seed, 0.05, 1.4, &[(j.head, 3.2 * hero.hs), (lh, 2.0), (rh, 2.0)]);
        if !cfg.fdm {
            // gathers under the sash
            for x in linspace(-2.6, 2.6, 13) {
                for side in [-1.0, 1.0] {
                    let Some(q) =
                        f.surface_point(waist - UP * 0.9 * s + rp * v(x * s, 0.0, 0.0), rp * v(0.0, side * 1.0, 0.0), 6.0 * s)
                    else {
                        continue;
                    };
                    f.sub(Cone(q + UP * 0.45 * s, q - UP * (0.9 + 0.3 * (x * 3.0).sin().abs()) * s, 0.08, 0.04), 0.04);
                }
            }
        }
        // embroidered band above the hem
        let (z0, z1) = (g + 2.1 * s, g + 3.4 * s);
        let o = (pel[0], pel[1] - 0.05 * s);
        let tm = 9.0 * s * hero.girth;
        for z in [z0, z1] {
            let ring = {
                let mut list = Vec::new();
                for th in (0..96).map(|i| (2.0 * PI) * i as f64 / 96.0) {
                    list.extend(f.surface_point(v(o.0, o.1, z), v(th.sin(), -th.cos(), 0.0), tm));
                }
                list
            };
            for (a, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
                if (b - a).len() < 0.9 {
                    f.add(Cone(a, b, cfg.r_feature(cfg.pick(0.2, 0.42)), cfg.r_feature(cfg.pick(0.2, 0.42))), 0.08);
                }
            }
        }
        if !cfg.fdm {
            let zm = (z0 + z1) / 2.0;
            for (i, th) in (0..40).map(|i| (2.0 * PI) * i as f64 / 40.0).enumerate() {
                let Some(q) = f.surface_point(v(o.0, o.1, zm), v(th.sin(), -th.cos(), 0.0), tm) else { continue };
                let nq = human::grad(f, q);
                if nq[2].abs() > 0.6 {
                    continue;
                }
                let tg = UP.cross(nq).unit();
                let hsz = 0.4 * 1.0_f64.min(s);
                if i % 2 == 0 {
                    townsfolk::groove_line(
                        f,
                        &[q + UP * hsz, q + tg * 0.9 * hsz, q - UP * hsz, q - tg * 0.9 * hsz, q + UP * hsz],
                        0.06,
                        0.03,
                        0.02,
                        1.6,
                    );
                } else {
                    f.sub(Sphere(q, 0.13), 0.02);
                }
            }
        }
        // sash knotted at the left hip with two fringed tails
        let belt =
            pose::surface_ring(f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.05, 8.0 * s * hero.girth, None);
        pose::add_strap(f, &belt, waist, 1.25 * s, cfg.fdm_min(0.5, 1.0), true, 0.14, 2.5);
        let kd = rp * v(0.65, -1.0, 0.0).unit();
        if let Some(kq) = f.surface_point(waist, kd, 8.0 * s * hero.girth) {
            f.add(Ellipsoid(kq + kd * 0.3 * s, v(0.6, 0.45, 0.55) * s, basis(kd, v(0.0, 0.0, 1.0))), 0.12);
            for (ox, ln) in [(-0.3, 5.6), (0.35, 4.6)] {
                let o0 = waist + rp * v(ox * s, 0.0, 0.0);
                let pts = {
                    let mut all: Vec<V3> = vec![kq + kd * 0.25 * s];
                    all.extend(townsfolk::surface_path(
                        f,
                        &linspace(0.8, ln, 7)
                            .map(|dz| (o0 - v(0.0, 0.0, dz * s), (kd + rp * v(ox * 0.4, 0.0, 0.0)).unit()))
                            .collect::<Vec<_>>(),
                        10.0 * s,
                        0.0,
                    ));
                    all
                };
                if pts.len() > 2 {
                    townsfolk::band_panel(f, &pts, 1.15 * s, cfg.pick(0.62, 0.8), 0.05);
                    let e = pts[pts.len() - 1];
                    let nq = human::grad(f, e);
                    let tg = nq.cross(UP).unit();
                    if !cfg.fdm {
                        for t in linspace(-0.4, 0.4, 5) {
                            f.sub(
                                Cuboid(e + tg * t * s + nq * 0.4 - UP * 0.05, v(0.045, 0.6 * s, 0.25), 0.02, basis(UP, tg)),
                                0.01,
                            );
                        }
                    }
                }
            }
        }
        let pd = rp * v(-0.8, -0.6, 0.0).unit();
        if let Some(pq) = f.surface_point(waist, pd, 8.0 * s * hero.girth) {
            elf_wizard::pouch(cfg, f, pq, human::grad(f, pq), s);
        }
        let bd = rp * v(-0.75, 0.66, 0.0).unit();
        let bq = f.surface_point(waist - UP * 3.2 * s, bd, 9.0 * s * hero.girth);
        if let Some(bq) = bq.filter(|_| s > 0.75) {
            // strapped spell book on the right hip (Small casters carry it in hand)
            let nb = human::grad(f, bq).zip(v(1.0, 1.0, 0.3), |a, b| a * b).unit();
            let mut br = M3([UP.cross(nb).unit(), nb, UP]);
            br.0[0] = br.0[1].cross(br.0[2]);
            let bc = bq + nb * (0.55 + cfg.pick(0.4, 0.64) - 0.15);
            if cfg.fdm {
                f.add(Cuboid(bc + br.0[0] * 0.1, v(2.05, 1.05, 1.62), 0.2, br), 0.05);
                f.add(Cone(bc - br.0[0] * 1.9 - br.0[2] * 1.6, bc - br.0[0] * 1.9 + br.0[2] * 1.6, 1.0, 1.0), 0.15);
            } else {
                wizard::book(cfg, f, bc, br);
            }
            if let Some(tq) = f.surface_point(waist, bd.unit(), 8.0 * s * hero.girth) {
                pose::add_strap(
                    f,
                    &[tq + human::grad(f, tq) * 0.1, tq.lerp(bc + UP * 1.7, 0.5) + nb * 0.5, bc + UP * 1.75 - br.0[0] * 1.4],
                    bc,
                    cfg.fdm_min(0.6, 1.0),
                    cfg.pick(0.62, 0.75),
                    false,
                    0.08,
                    2.5,
                );
            }
        }
        // bell sleeves, mantle, neckline
        self.cuffs = wizard::sleeves(cfg, f, &j);
        f.add(self.mantle.clone().expect("set by setup"), 0.3);
        wizard::mantle_details(cfg, f, &j, |q| hero.pc(q), up_c, fwd_c);
        f.add(Cone(j.neck - up_c * 1.6 * s + fwd_c * 0.2 * s, j.neck + up_c * 0.35 * s, 1.25 * s, 0.85 * s), 0.5);
        let nl = pose::surface_ring(f, j.neck + up_c * 0.25 * s, up_c, fwd_c, 28, 0.0, 5.0 * s, None);
        for (a, b) in nl.iter().copied().zip(nl.iter().copied().cycle().skip(1)) {
            if (b - a).len() < 1.2 {
                f.add(Cone(a, b, cfg.r_feature(cfg.pick(0.22, 0.4)), cfg.r_feature(cfg.pick(0.22, 0.4))), 0.08);
            }
        }
        if hero.race.feet.is_empty() {
            // pointed slippers peeping from under the hem
            for sx in [-1.0, 1.0] {
                let an = j.ankle[sx];
                let fw = v(j.toe[sx][0], j.toe[sx][1], 0.0).unit();
                let c0 = f.surface_point(v(an[0], pel[1], hero.h + 0.55 * s), fw, 8.0 * s).map_or(an, |q| q - fw * 0.5 * s);
                let c0 = v(c0[0], c0[1], hero.h + 0.5 * s);
                f.add(Ellipsoid(c0, v(0.8, 1.25, 0.58) * s, basis(v(0.0, 0.0, 1.0), fw)), 0.3);
                biped::tube(
                    f,
                    &[c0 + fw * 0.8 * s, c0 + fw * 1.7 * s + v(0.0, 0.0, 0.1 * s), c0 + fw * 2.2 * s + v(0.0, 0.0, 0.5 * s)],
                    &[0.58 * s, 0.42 * s, cfg.r_feature(0.3)],
                    0.2,
                    false,
                );
            }
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s) = (hero.j, hero.s);
        let rh = jj.hand[-1.0];
        // orb over the open left palm
        let oh = pose::open_hand(cfg, self.hand_c, self.fin, v(0.0, 0.0, 1.0), s * 0.95 * hero.body.hand_mul, 1.8);
        f.apply_each(&oh);
        f.add(Cone(jj.wrist[1.0] - self.cuffs[1][1] * 0.9 * s, self.hand_c, 0.5 * s, 0.6 * s), 0.2);
        let (orb_c, r_o) = (self.orb_c, self.r_o);
        f.add(Sphere(orb_c, r_o), 0.0);
        if !cfg.fdm {
            for j in 0..3 {
                let mut pts: Vec<V3> = Vec::new();
                for t in linspace(0.0, 1.0, 16) {
                    let a = 2.0 * PI * (t * 1.2 + j as f64 / 3.0);
                    let z = (-0.85 + 1.7 * t) * r_o / 1.55;
                    let rr2 = (r_o * r_o - z * z).max(0.05).sqrt();
                    pts.push(orb_c + v(rr2 * a.cos(), rr2 * a.sin(), z));
                }
                townsfolk::groove_line(f, &pts, 0.07, 0.03, 0.01, 1.2);
            }
        }
        let p0 = self.hand_c + v(0.0, 0.0, 0.25 * s);
        let p1 = orb_c - v(0.0, 0.0, r_o * 0.6);
        for j in 0..3 {
            let mut pts: Vec<V3> = Vec::new();
            for t in linspace(0.0, 1.0, 12) {
                let a = 2.0 * PI * (1.1 * t + j as f64 / 3.0);
                let rr2 = (0.55 * (PI * t).sin() + 0.15) * s;
                pts.push(p0.lerp(p1, t) + v(rr2 * a.cos(), rr2 * a.sin(), 0.0));
            }
            biped::tube(f, &pts, &vec![cfg.pick(0.32, 0.52); pts.len()], 0.08, false);
        }
        // knotted staff
        let (b, tt, sd) = (self.b, self.t, self.sd);
        let rs = cfg.r_haft(0.56 * 1.0_f64.min(0.6 + 0.4 * s));
        let l = (tt - b).len();
        let pts = linspace(0.0, l, 15)
            .map(|t| b + sd * t + v(0.14 * (t * 0.55).sin(), 0.1 * (t * 0.41).cos(), 0.0))
            .collect::<Vec<_>>();
        biped::tube(
            f,
            &pts,
            &{
                let mut all: Vec<f64> = vec![rs * 1.15];
                all.extend(vec![rs; 13]);
                all.extend(vec![rs * 1.1]);
                all
            },
            0.05,
            false,
        );
        let mb = basis(sd, sd.cross(v(1.0, 0.0, 0.0)).unit());
        for (tt2, a) in [(0.15, 0.3_f64), (0.36, 2.2), (0.56, 4.0), (0.88, 1.1)] {
            let q = b.lerp(tt, tt2);
            if (q - rh).len() < 1.6 {
                continue;
            }
            let dvec = mb * v(a.cos(), a.sin(), 0.0);
            f.add(Ellipsoid(q + dvec * rs * 0.55, v(rs * 0.85, rs * 0.85, rs * 1.25), basis(sd, dvec)), 0.15);
            f.add(Ring(q + dvec * (rs * 1.35), dvec.unit(), 0.3, cfg.r_feature(0.12)), 0.04);
            if !cfg.fdm {
                f.sub(Sphere(q + dvec * (rs * 1.42), 0.17), 0.04);
            }
        }
        if !cfg.fdm {
            let c0 = rh - sd * 3.6 * s;
            let sp = linspace(0.0, 1.0, 20)
                .map(|t| c0 + sd * (1.6 * t) + (mb.0[0] * (10.0 * t).cos() + mb.0[1] * (10.0 * t).sin()) * (rs + 0.02))
                .collect::<Vec<_>>();
            townsfolk::groove_line(f, &sp, 0.08, 0.03, 0.03, 0.8);
            for z in [0.0, 1.6] {
                f.add(Ring(c0 + sd * z, sd.unit(), rs + 0.02, cfg.r_feature(0.11)), 0.03);
            }
            for j in 0..3 {
                let gp = linspace(0.62, 0.95, 12)
                    .map(|t| {
                        b.lerp(tt, t)
                            + (mb.0[0] * (j as f64 * 2.1 + t * 6.0).cos() + mb.0[1] * (j as f64 * 2.1 + t * 6.0).sin()) * rs
                    })
                    .collect::<Vec<_>>();
                let gp = gp.iter().copied().filter(|&q| (q - rh).len() > 1.5).collect::<Vec<_>>();
                townsfolk::groove_line(f, &gp, 0.06, 0.03, 0.02, 2.5);
            }
        }
        outfit::streaks(f, b, tt, rs * 1.6, cfg.pick(0.04, 0.0), hero.seed + 3, (0.25, 0.15), (0.05, 0.95));
        let out = v(-1.0, -0.3, 0.15).unit();
        for kk in 0..4 {
            // leather binding below the hand
            f.add(
                Ring(
                    rh - sd * (1.3 + 0.4 * kk as f64) * s,
                    (sd + out * 0.12 * (-1.0_f64).powf(kk as f64)).unit(),
                    rs - 0.05,
                    cfg.r_feature(0.17),
                ),
                0.04,
            );
        }
        let cr = tt + sd * 2.1;
        f.add(Crystal::new(cr, sd, 0.8, (1.3, 1.75), 58.0, 15.0), 0.03);
        let u = sd.cross(v(0.3, 0.6, 0.1)).unit();
        let vv2 = sd.cross(u);
        for kk in 0..5 {
            let a = kk as f64 * 2.0 * PI / 5.0 + 0.3;
            let dr = u * a.cos() + vv2 * a.sin();
            let dt = u * (a + 0.6).cos() + vv2 * (a + 0.6).sin();
            let claw = vec![
                tt - sd * 0.6,
                tt + dr * 0.8 + sd * 0.5,
                cr + dt * 1.05 - sd * 0.4,
                cr + dt * 0.85 + sd * 0.9,
                cr + (u * (a + 1.1).cos() + vv2 * (a + 1.1).sin()) * 0.55 + sd * 1.55,
            ];
            biped::tube(
                f,
                &claw,
                &[rs * 0.8, rs * 0.68, cfg.r_feature(0.36), cfg.r_feature(0.32), cfg.r_feature(0.3)],
                0.15,
                false,
            );
        }
        f.add(Ellipsoid(tt, v(rs * 1.55, rs * 1.55, rs * 1.3), basis(sd, v(1.0, 0.0, 0.0))), 0.2);
        let cuff = self.cuffs[0][1];
        f.add(Cone(jj.wrist[-1.0] - cuff * 1.0 * s, rh + out * 0.7 * s + cuff * 0.1, 0.54 * s, 0.5 * s), 0.2);
        let back = v(-0.8, 0.45, 0.2);
        let (fb, fd) = hero.fist(cfg, rh, sd, back, rs);
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, rh, sd, back)?;
        elf_wizard::base_props(cfg, f, hero.h);
        Ok(())
    }

    fn headgear(&mut self, _cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover == "hat" {
            f.apply_each(&self.hat);
        }
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        vec![add(self.robe.clone().expect("set by setup"), 0.0), add(self.mantle.clone().expect("set by setup"), 0.0)]
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let pel = j.pelvis;
        let mut rng = Rng::new(hero.seed);
        self.waist = pel + hero.rp * (v(0.0, 0.0, 1.35) * s);
        let mut folds: Vec<[f64; 4]> = Vec::new();
        for i in 0..14 {
            let th = -PI + 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / 14.0;
            if i % 2 != 0 {
                folds.push([th, rng.uniform(0.1, 0.16), -rng.uniform(0.45, 0.7), rng.uniform(0.0, 4.0)]);
            } else {
                folds.push([th, rng.uniform(0.17, 0.28), rng.uniform(0.45, 0.8), rng.uniform(0.0, 5.0)]);
            }
        }
        folds.extend([-150.0_f64, 160.0, 100.0, -100.0].into_iter().map(|a| [a.to_radians(), 0.13, -0.7, 1.0]));
        self.robe = Some(Robe {
            c: v(pel[0], pel[1] - 0.05 * s, 0.0),
            r: (2.9 * s * gi, 2.4 * s * gi),
            z_top: self.waist[2] + 0.6 * s,
            ground: hero.g,
            flare: 0.17,
            folds: folds,
            pool: 0.6 * s,
            lift: cfg.pick(0.9, 1.05),
            back: 0.55,
            gather: 0.1,
        });
        self.mantle = Some(Arc::new(elf_wizard::mantle(&j).0));
        let rh = j.hand[-1.0];
        self.b = v(rh[0] - 1.0 * s, rh[1] + 0.4 * s, hero.h - 0.2);
        self.sd = (rh - self.b).unit();
        self.t = self.b + self.sd * ((j.crown[2] + 2.5 * s - self.b[2]) / self.sd[2]);
        hero.extents.push(self.t + self.sd * 4.0);
        let lh = j.hand[1.0];
        self.fin = v(0.2, -1.0, 0.0).unit();
        self.hand_c = lh + v(0.0, 0.0, -0.15 * s);
        self.r_o = 1.55 * 1.0_f64.min(0.5 + 0.5 * s);
        self.orb_c = self.hand_c + v(0.0, 0.0, 2.9 * s) + self.fin * 0.3 * s;
        hero.extents.push(self.orb_c + v(0.0, 0.0, 2.0));
        if hero.cover == "hat" {
            let (j2, _) = fitted(hero, 1.0);
            let (hat, tip) = elf_wizard::hat_ops(cfg, &j2);
            self.hat = hat;
            hero.extents.push(tip + UP * 1.0);
        }
        Ok(())
    }
}
