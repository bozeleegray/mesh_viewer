//! Barbarian: a muscular warrior in a wide, aggressive stance (left foot forward), a double-bitted greataxe
//! raised overhead in both hands mid-swing, the left hand low near the butt, the right hand above it, the
//! head poised to come down (re-authored from the Half-Orc Barbarian detail pass, #25, on the shared skeleton
//! so it fits any race; tusks, mohawks, fur and scales come from the race).
//!
//! Bare, modelled torso: pectoral masses with a lower border and a sternal furrow, serratus fingers, obliques,
//! a rectus abdominis cut by three tendinous grooves and the linea alba, lats, scapulae, erector spinae and a
//! spinal furrow; muscled bare arms and legs with veins over the forearms and biceps; groove scars across the
//! chest, the right upper arm and the left thigh. A fur loincloth (front, back and side flaps of hide with
//! ragged hems and strand fur) on a broad belt with a skull buckle; a fur mantle over the left shoulder (a pelt
//! dome over the deltoid hanging fore and aft, a dangling paw with three claws on the chest) held by a strap
//! across the chest to the right hip; leather wraps spiralling round both forearms; hide boots with crossed
//! bindings and rolled cuffs. Greataxe: two crescent blades with ground bevels and nicks, an oval socket with
//! forged lips, riveted langets, a long spiral leather grip and an iron ferrule. Rocky base.
use crate::bases::Style;
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::{Class, ClassKit};
use crate::kits::garb::Drape;
use crate::kits::outfit::{AxeBlade, ShellCap, SideDrape};
use crate::kits::pose::Sides;
use crate::kits::{bandit, biped, common, orc, outfit, parts, pose};
use crate::models::half_orc_barbarian;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "barbarian",
    flags: &[],
    headgear: &["none"],
    base: Style::Rocky,
    stance: Stance {
        pelvis_rot: v(0.0, 0.0, -8.0),
        chest_rot: v(-6.0, 0.0, -6.0),
        head_rot: v(-8.0, 0.0, -6.0),
        toe: Sides(v(-0.4, -0.9, 0.0), v(0.2, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.1, 0.4), v(1.0, -0.2, 0.3)),
        feet: Pair([(-4.4, 2.3), (4.4, -2.3)]),
        crouch: 0.9,
        pelvis_xy: (0.0, 0.1),
        hands: Sides(v(3.6, -2.2, 9.4), v(-3.3, -2.6, 8.6)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    b: V3,
    t: V3,
    ax: f64,
    dir: V3,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, _cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let (j, s) = (hero.j, hero.s);
        let b = hero.body.bulk;
        let (rc, rp) = (hero.rc, hero.rp);
        let (pc, pp) = (|q: V3| hero.pc(q), |q: V3| hero.pp(q));
        let ec = |q: V3, r: V3, k: f64| add(Ellipsoid(pc(q), r * s * b, rc), k);
        let ep = |q: V3, r: V3, k: f64| add(Ellipsoid(pp(q), r * s * b, rp), k);
        let mut ops = {
            let mut all: Vec<Op> = pose::torso(&j, hero.body.belly, 1.16 * hero.body.chest_mul);
            all.extend(bandit::torso_extra_ops(&j));
            all
        };
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(bandit::arm_ops(&j, sx, 1.18 * b, true));
            ops.extend(bandit::leg_ops(&j, sx, 1.1 * b));
            ops.push(ec(v(sx * 2.9, 0.6, -0.6), v(1.2, 1.9, 2.9), 0.8)); // lats
            ops.push(ep(v(sx * 2.4, -0.8, 2.0), v(1.0, 1.5, 1.5), 0.7)); // obliques
            det.push(ec(v(sx * 1.55, -1.5, 0.75), v(1.75, 0.95, 1.3), 0.5)); // pectoral mass
            det.push(sub(Cone(pc(v(sx * 0.35, -2.6, -0.4)), pc(v(sx * 3.0, -1.85, -0.25)), 0.15 * s, 0.15 * s), 0.12)); // lower pec border
            det.push(ep(v(sx * 0.7, -1.75, 2.6), v(0.65, 0.42, 2.1), 0.35)); // rectus abdominis
            det.push(ec(v(sx * 1.9, 1.95, 1.0), v(1.2, 0.45, 1.2), 0.35)); // scapulae
            det.push(ep(v(sx * 0.75, 1.55, 3.0), v(0.6, 0.55, 2.4), 0.4)); // erector spinae
            for z in [-0.4, -1.2, -2.0] {
                // serratus fingers
                det.push(add(
                    Ellipsoid(
                        pc(v(sx * 2.95, -1.35, z)),
                        v(0.35, 0.55, 0.36) * s * b,
                        rc * basis(v(sx * 0.4, -1.0, 0.3), v(0.0, 0.0, 1.0)),
                    ),
                    0.2,
                ));
            }
            if hero.race.feet.is_empty() {
                let (bo, bd, _) = orc::boot_ops(j.ankle[sx], j.toe[sx], 1.1 * s * hero.body.foot_mul, hero.g);
                ops.extend(bo);
                det.extend(bd);
            }
        }
        for z in [2.0, 3.0, 4.0] {
            // tendinous intersections
            det.push(sub(Cone(pp(v(-1.3, -2.25, z + 0.1)), pp(v(1.3, -2.25, z - 0.1)), 0.13 * s, 0.13 * s), 0.1));
        }
        det.push(sub(Cone(pp(v(0.0, -2.2, 1.0)), pp(v(0.0, -2.25, 4.6)), 0.13 * s, 0.13 * s), 0.1)); // linea alba
        det.push(sub(Cone(pc(v(0.0, -2.65, -0.6)), pc(v(0.0, -2.35, 2.0)), 0.16 * s, 0.16 * s), 0.12)); // sternal furrow
        det.push(sub(Cone(pc(v(0.0, 2.5, -3.0)), pc(v(0.0, 2.55, 2.0)), 0.2 * s, 0.2 * s), 0.14)); // spinal furrow
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (jj, s, gi) = (hero.j, hero.s, hero.girth);
        let (pc, pp) = (|q: V3| hero.pc(q), |q: V3| hero.pp(q));
        let b = hero.body.bulk;
        let pel = jj.pelvis;
        let seed = hero.seed;
        for sx in [-1.0, 1.0] {
            // veins, wraps
            let (ss, e, w) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
            outfit::vein(
                cfg,
                f,
                e.lerp(w, 0.1),
                w - e,
                0.8 * (w - e).len(),
                [(if sx < 0.0 { -110.0_f64 } else { 70.0 }).to_radians(), 0.35],
                (seed as f64 + 3.0 + sx) as u64,
                0.13,
            );
            outfit::vein(
                cfg,
                f,
                ss.lerp(e, 0.35),
                e - ss,
                0.5 * (e - ss).len(),
                [90.0_f64.to_radians(), 0.25],
                (seed as f64 + 7.0 + sx) as u64,
                0.12,
            );
            half_orc_barbarian::forearm_wrap(cfg, f, e, w, 1.3 + sx, 3.0);
        }
        let c0 = pc(v(0.0, -0.5, 0.0));
        half_orc_barbarian::groove_scar(
            f,
            &[(-0.65, -1.0, 0.42), (-0.4, -1.0, 0.22), (-0.15, -1.0, 0.06), (0.1, -1.0, -0.1), (0.35, -1.0, -0.26)]
                .into_iter()
                .map(|vv| (c0, (hero.rc * v(vv.0, vv.1, vv.2)).unit()))
                .collect::<Vec<_>>(),
            0.15,
        );
        let (ss, e) = (jj.sh[-1.0], jj.elbow[-1.0]);
        half_orc_barbarian::groove_scar(
            f,
            &[0.3, 0.42, 0.54, 0.66]
                .into_iter()
                .map(|t| (ss.lerp(e, t), v(-1.0, -0.7, -0.2 + 0.8 * (t - 0.3)).unit()))
                .collect::<Vec<_>>(),
            0.15,
        );
        let (hp, kn) = (jj.hip[1.0], jj.knee[1.0]);
        half_orc_barbarian::groove_scar(
            f,
            &[0.35, 0.45, 0.55, 0.66]
                .into_iter()
                .map(|t| (hp.lerp(kn, t), v(0.6, -1.0, 0.6 - 1.4 * (t - 0.35)).unit()))
                .collect::<Vec<_>>(),
            0.15,
        );
        if hero.race.feet.is_empty() {
            // crossed boot bindings and rolled cuffs
            for sx in [-1.0, 1.0] {
                let a = jj.ankle[sx];
                let kz = jj.knee[sx];
                let top = a.lerp(kz, 0.45);
                let hgt = top[2] - a[2];
                for sg in [-1.0, 1.0] {
                    let mut rays: Vec<(V3, V3)> = Vec::new();
                    for t in linspace(0.0, 1.0, 13) {
                        let ang = (sg * 540.0 * t + (if sg > 0.0 { 0.0 } else { 180.0 })).to_radians();
                        rays.push((a + v(0.0, 0.0, 0.1 + hgt * 0.85 * t), v(ang.cos(), ang.sin(), 0.0)));
                    }
                    biped::strap(
                        cfg,
                        f,
                        &biped::rays_points(f, &rays, 0.0, 3.5 * s * b),
                        0.5 * 0.8_f64.max(s),
                        0.3,
                        0.08,
                        false,
                        0,
                        0.28,
                    );
                }
                let ring = biped::rays_points(
                    f,
                    &common::arange(0.0, 360.0, 30.0)
                        .map(|q| q.to_radians())
                        .map(|q| (a + v(0.0, 0.0, hgt), v(q.cos(), q.sin(), 0.0)))
                        .collect::<Vec<_>>(),
                    0.0,
                    3.5 * s * b,
                );
                if ring.len() > 3 {
                    let rc = cfg.pick(0.42, 0.6);
                    biped::tube(
                        f,
                        &{
                            let mut all: Vec<V3> = ring.iter().copied().map(|(p, nn)| p + nn * (0.4 - rc)).collect::<Vec<_>>();
                            all.extend(vec![ring[0].0 + ring[0].1 * (0.4 - rc)]);
                            all
                        },
                        &[rc],
                        0.12,
                        false,
                    );
                }
            }
        }
        // loincloth: front, back and side flaps of fur hide below the belt
        let th = cfg.pick(1.4, 1.55);
        let (zt, zb) = (pel[2] + 1.4 * s, pel[2] - 6.0 * s);
        let (yf, yb) = (pel[1] - 2.95 * s * gi, pel[1] + 3.1 * s * gi);
        f.add(
            Drape::new(
                pel[0],
                (2.1 * s * gi, 2.6 * s * gi),
                (yf, yf - 0.9 * s),
                (zt, zb),
                th,
                seed + 40,
                (2.2 * s, 0.42 * s, 0.4),
            ),
            0.12,
        );
        if !hero.has("tail") {
            f.add(
                Drape::new(
                    pel[0],
                    (2.4 * s * gi, 2.8 * s * gi),
                    (yb, yb + 0.85 * s),
                    (zt, zb - 0.4 * s),
                    th,
                    seed + 41,
                    (2.5 * s, 0.42 * s, 1.7),
                ),
                0.12,
            );
        }
        for sx in [-1.0, 1.0] {
            f.add(
                SideDrape(
                    sx,
                    pel[1],
                    Drape::new(
                        0.0,
                        (1.5 * s, 1.9 * s),
                        (pel[0] * sx + 2.95 * s * gi, pel[0] * sx + 4.2 * s * gi),
                        (zt - 0.3 * s, pel[2] - 3.2 * s),
                        th,
                        (seed as f64 + 42.0 + sx) as u64,
                        (2.2 * s, 0.3 * s, 0.9 * sx),
                    ),
                ),
                0.12,
            );
        }
        let caps = vec![
            (v(pel[0], yf - 0.45 * s, zt - 0.8 * s), v(pel[0], yf - 0.85 * s, zb + 0.4 * s), 2.9 * s * gi),
            (v(pel[0], yb + 0.4 * s, zt - 0.8 * s), v(pel[0], yb + 0.8 * s, zb), 3.1 * s * gi),
            (v(pel[0] + 3.4 * s * gi, pel[1], zt - 0.8 * s), v(pel[0] + 3.6 * s * gi, pel[1], pel[2] - 2.8 * s), 2.2 * s),
            (v(pel[0] - 3.4 * s * gi, pel[1], zt - 0.8 * s), v(pel[0] - 3.6 * s * gi, pel[1], pel[2] - 2.8 * s), 2.2 * s),
        ];
        let caps = caps.iter().copied().collect::<Vec<_>>();
        half_orc_barbarian::strand_fur(
            cfg,
            f,
            &caps,
            v(0.0, 0.0, -1.0),
            seed + 7,
            0.7 * 0.95_f64.max(s),
            1.4 * 0.95_f64.max(s),
            cfg.pick(0.1, 0.13),
            &[(v(pel[0] - 6.0, pel[1], zb - 0.2), v(pel[0] + 6.0, pel[1], zb - 0.2), 1.2)],
        );
        let wc = v(pel[0], pel[1] + 0.3 * s, pel[2] + 1.5 * s);
        let belt = biped::rays_points(
            f,
            &common::arange(0.0, 360.0, 15.0)
                .map(|q| q.to_radians())
                .map(|a| (wc, v(a.cos(), a.sin(), -0.05)))
                .collect::<Vec<_>>(),
            0.1,
            8.0 * s * gi,
        );
        biped::strap(cfg, f, &belt, 1.35 * 0.8_f64.max(s), 0.5, 0.08, true, 0, 0.28);
        if let Some(q) = f.surface_point(wc, hero.fwd_p, 8.0 * s * gi) {
            f.apply_each(&parts::small_skull(cfg, q + hero.fwd_p * 0.35 * s, 0.0, -5.0, 0.0, 0.5 * 0.95_f64.max(s), false, None));
        }
        if !hero.has("no_cloak") {
            // fur mantle over the left shoulder
            let sh = jj.sh[1.0];
            let sm = sh + hero.up_c * 0.0 * s - hero.side_c * 0.9 * s;
            let tm = cfg.pick(1.0, 1.55);
            let up = hero.up_c;
            f.add(ShellCap(sm, 2.9 * s * b, tm, (up + hero.side_c * 0.35).unit(), 62.0), 0.25);
            f.add(
                ShellCap(
                    sm + (-hero.fwd_c * 0.3 - up * 0.4) * s,
                    3.2 * s * b,
                    tm,
                    (-hero.fwd_c * 0.85 + up * 0.45 + hero.side_c * 0.15).unit(),
                    48.0,
                ),
                0.3,
            );
            f.add(
                ShellCap(
                    sm + (hero.fwd_c * 0.2 - up * 0.4) * s,
                    3.2 * s * b,
                    tm,
                    (hero.fwd_c * 0.9 + up * 0.35 + hero.side_c * 0.1).unit(),
                    42.0,
                ),
                0.3,
            );
            let paw0 = pc(v(2.4 * gi, -3.35 * gi, 1.4));
            let paw1 = pc(v(2.2 * gi, -3.55 * gi, -0.6));
            let ps = 0.8_f64.max(s);
            f.add(Cone(paw0 + v(0.2, 0.3, 0.9) * ps, paw1, 0.75 * ps, 0.62 * ps), 0.25);
            f.add(Ellipsoid(paw1 + v(0.0, -0.05, -0.35) * ps, v(0.85, 0.55, 0.6) * ps, M3::ID), 0.2);
            for j in [-1.0, 0.0, 1.0] {
                let c1 = paw1 + v(0.42 * j, -0.25, -0.75) * ps;
                f.add(Cone(c1, c1 + v(0.05 * j, 0.25, -0.6) * ps, cfg.r_feature(0.32), cfg.r_feature(0.2)), 0.06);
            }
            let caps_m = vec![
                (sm + up * 1.2 * s, sm + hero.side_c * 1.4 * s + up * 0.6 * s, 3.4 * s),
                (sm - hero.fwd_c * 1.8 * s - up * 1.2 * s, sm - hero.fwd_c * 2.4 * s - up * 3.0 * s, 2.4 * s),
                (paw0, paw1, 1.0 * ps),
            ];
            half_orc_barbarian::strand_fur(
                cfg,
                f,
                &caps_m,
                v(0.25, 0.0, -1.0),
                seed + 9,
                0.65 * ps,
                1.25 * ps,
                cfg.pick(0.11, 0.13),
                &[(jj.head, jj.head, 2.8 * hero.hs)],
            );
            let mut rays = linspace(0.0, 1.0, 9)
                .map(|t| (pc(v(2.2, -0.6, 1.2)).lerp(pp(v(-3.0, -0.2, 2.2)), t), (hero.fwd_c * -1.0 + v(0.0, 0.0, 0.25)).unit()))
                .collect::<Vec<_>>();
            rays.extend(linspace(0.08, 1.0, 9).map(|t| {
                (pp(v(-3.0, -0.2, 2.2)).lerp(pc(v(2.4, 0.4, 1.4)), t), (-hero.fwd_c * -1.0 + v(0.0, 0.0, 0.25)).unit())
            }));
            biped::strap(cfg, f, &biped::rays_points(f, &rays, 0.05, 8.0 * s * gi), 0.95 * ps, 0.4, 0.08, false, 0, 0.28);
        }
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let j = hero.j;
        let d = self.dir;
        let rh = cfg.r_haft(0.55);
        if self.ax >= 0.99 {
            half_orc_barbarian::double_greataxe(cfg, f, self.b, self.t, v(0.0, -1.0, 0.0), hero.seed + 50);
        } else {
            small_greataxe(cfg, f, self.b, self.t, d, self.ax, hero.seed + 50);
        }
        for sx in [1.0, -1.0] {
            let hc = j.hand[sx];
            let out = (v(sx * 0.35, -1.0, 0.25) - d * v(sx * 0.35, -1.0, 0.25).dot(d)).unit();
            let (fb, fd) = hero.fist(cfg, hc, d, out, rh);
            f.apply_each(&fb);
            f.apply_each(&fd);
            (hero.race.hand_detail)(cfg, f, hero, hc, d, out)?;
        }
        Ok(())
    }

    fn setup(&mut self, _cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (h1, h2) = (j.hand[1.0], j.hand[-1.0]);
        self.dir = (h2 - h1).unit();
        if self.dir[2] < 0.3 {
            self.dir = (self.dir + v(0.0, 0.0, 0.6)).unit();
        }
        self.ax = 1.0_f64.min(0.55 + 0.45 * s); // axe scale (the kit's axe is sized for a Medium wielder)
        self.b = h1 - self.dir * 1.6 * self.ax;
        self.t = self.b + self.dir * 10.0 * self.ax;
        hero.extents.extend(vec![self.t + self.dir * 2.0, self.t + v(0.0, 6.0, 0.0), self.t - v(0.0, 6.0, 0.0)]);
        Ok(())
    }
}

/// The double greataxe scaled by k for a Small wielder: haft, ferrule, spiral grip, socket and two
/// crescent blades with nicks.
pub fn small_greataxe(cfg: &Cfg, f: &mut Field, bb: V3, tt: V3, d: V3, k: f64, seed: u64) {
    let e = (v(0.0, -1.0, 0.0) - d * v(0.0, -1.0, 0.0).dot(d)).unit();
    let nrm = d.cross(e);
    let rh = cfg.r_haft(0.55 * k);
    biped::tube(f, &[bb, tt + d * 1.45 * k], &[rh * 1.06, rh], 0.05, false);
    f.add(Cone(bb - d * 0.15 * k, bb + d * 0.9 * k, rh + 0.18, rh + 0.14), 0.05);
    f.add(Sphere(bb - d * 0.25 * k, rh + 0.1), 0.1);
    let (u, vv, _) = frame(d, UP);
    let l = (tt - bb).len();
    let n_turn = 0.45 * l / 0.42;
    let ts = linspace(0.1, 0.55, (n_turn * 10.0) as usize + 2).collect::<Vec<_>>();
    let pts = ts
        .iter()
        .copied()
        .map(|t| {
            bb + (tt - bb) * t
                + (u * (2.0 * PI * n_turn * (t - 0.1) / 0.45).cos() + vv * (2.0 * PI * n_turn * (t - 0.1) / 0.45).sin())
                    * (rh + 0.02)
        })
        .collect::<Vec<_>>();
    biped::tube(f, &pts, &[cfg.r_feature(0.17)], 0.04, false);
    let mh = M3([e, nrm, d]);
    f.add(Cuboid(tt, v(0.9 * k, 0.8 * k, 1.45 * k), 0.3 * k, mh), 0.12);
    let vv2 = half_orc_barbarian::CRESCENT.iter().copied().map(|[a, b]| [a * k, b * k]).collect::<Vec<_>>();
    let te = cfg.pick(0.62, 1.02);
    for sg in [-1.0, 1.0] {
        let es = e * sg;
        f.add(
            AxeBlade::new(
                tt,
                d,
                es,
                d.cross(es),
                &vv2,
                (cfg.pick(1.6, 1.75) * k, cfg.pick(1.05, 1.25) * k.max(0.8), 3.0 * k),
                (te, 0.22),
                seed + u64::from(sg > 0.0),
            ),
            0.18,
        );
        f.sub(Sphere(tt + d * (-0.5 * sg) * k + es * (5.47 + 0.12) * k, 0.26 * k), 0.04);
    }
}
