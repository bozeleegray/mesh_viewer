//! Cleric: armoured battle-priest with a flanged mace raised beside the right shoulder and a heater shield
//! bearing a sun on the left forearm (port of the Dwarf Cleric detail pass, #22, onto any race).
//!
//! A broad stance. A mail hauberk to the knee (ring relief on the skirt, the sleeves and over the shoulders)
//! under a barrel-chested cuirass (front and back plates, a plackart over the belly, a rolled neck edge); a
//! cleric's tabard hangs over it front and back from the neck to below the belt (stiff edges widening to the
//! hem, a hem bead, slanting drape folds, a sun embroidered on the front skirt); a wide belt with a large
//! buckle; plate pauldrons (a dome with a rolled edge and three half lames); gauntlets with flared cuffs and
//! lames over the backs of the hands; plate greaves and fan-winged poleyns over heavy boots. The holy symbol is
//! a domed medallion (rolled rim, a rayed sun in relief, a bail) on a chain of alternating links round the
//! neck. Mace: a wrapped haft, a collared pommel, six bevelled flanges on a collared core and a top spike.
//! Shield: a bowed heater shield with a rolled rim and a raised sun. Headgear: a riveted spangenhelm skull cap
//! (four riveted ridges, a finial boss, a nasal bar unless the race has a muzzle) with hinged cheek guards;
//! the face stays open. Base: a closed prayer book behind the right heel.
use crate::bases::Style;
use crate::geom::{M3, Pair, V3, basis, linspace, v};
use crate::heroes::core::{Hero, Stance};
use crate::heroes::headgear::fitted;
use crate::heroes::{Class, ClassKit, wear};
use crate::kits::garb::{Dress, Gown};
use crate::kits::pose::{Joints, Sides};
use crate::kits::prims::{Disc, Inter, Plane, Plate};
use crate::kits::{biped, common, dwarf, garb, human, pose, townsfolk};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

pub const CLASS: Class = Class {
    key: "cleric",
    flags: &[],
    headgear: &["skullcap", "none"],
    base: Style::Flagstone,
    stance: Stance {
        pelvis_rot: v(0.0, 0.0, -12.0),
        chest_rot: v(4.0, 0.0, -6.0),
        head_rot: v(-2.0, 0.0, 14.0),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.1, -0.7)),
        feet: Pair([(-2.21, 1.4), (2.13, -1.6)]),
        crouch: 0.96,
        pelvis_xy: (0.0, 0.0),
        hands: Sides(v(-0.9, -3.4, -4.2), v(-0.74, -3.6, -6.4)),
    },
    kit: || Box::new(Kit::default()),
};

/// What later parts need to know of earlier ones.
#[derive(Default)]
struct Kit {
    hauberk: Option<Gown>,
    ms: f64,
    zt: f64,
}

impl ClassKit for Kit {
    fn body_ops(&mut self, cfg: &Cfg, hero: &Hero) -> (Vec<Op>, Vec<Op>) {
        let j = hero.j;
        let b = hero.body.bulk;
        let mut ops = pose::torso(&j, 0.3 + hero.body.belly, 1.15 * hero.body.chest_mul);
        let mut det: Vec<Op> = Vec::new();
        for sx in [-1.0, 1.0] {
            ops.extend(pose::arm(&j, sx, 1.16 * b, false));
            ops.extend(pose::leg(&j, sx, 1.08 * b));
            let (bo, de) = wear::footwear(cfg, hero, sx, "boots", 0.55, true);
            ops.extend(bo);
            det.extend(de);
        }
        (ops, det)
    }

    fn dress(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (up_c, fwd_c, rc) = (hero.up_c, hero.fwd_c, hero.rc);
        let pel = j.pelvis;
        let b = hero.body.bulk;
        for sx in [-1.0, 1.0] {
            if hero.race.feet.is_empty() {
                dwarf::heavy_boot(cfg, f, &j, sx, hero.g);
            }
            dwarf::greaves(cfg, f, &j, sx);
        }
        let (pitch, amp) = (cfg.pick(0.82, 1.3), cfg.pick(0.075, 0.11));
        for sx in [-1.0, 1.0] {
            let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
            for (a, bb, first) in [(sh, el, true), (el, wr, false)] {
                let ax = (bb - a).unit();
                let where_ = |x: V3| {
                    let q = x - a;
                    let tt = q.dot(ax) / (bb - a).len();
                    let perp = (q - ax * q.dot(ax)).len();
                    (tt > (if first { 0.5 } else { 0.05 }) && tt < 1.1) && perp < 1.8 * s * b
                };
                garb::mail(f, where_, a, ax, if sx < 0.0 { -up_c } else { up_c }, pitch, amp);
            }
        }
        let (zt, hauberk) = (self.zt, self.hauberk.clone().expect("set by setup"));
        f.add(&hauberk, 0.3);
        garb::mail(
            f,
            |x: V3| {
                (x[2] < zt - 0.2 && x[2] > hauberk.z_bot - 0.6) && (x[0] - pel[0]).hypot(x[1] - pel[1]) < 6.5 * s * hero.girth
            },
            v(pel[0], pel[1], 0.0),
            v(0.0, 0.0, 1.0),
            v(0.0, 1.0, 0.0),
            pitch,
            amp,
        );
        let cc = j.chest;
        garb::mail(
            f,
            { |x: V3| (x[2] > cc[2] + 1.0 * s && x[2] < j.neck[2] + 0.6) && (x - cc).len() < 6.5 * s * hero.girth },
            cc,
            up_c,
            fwd_c,
            pitch,
            amp,
        );
        garb::cloth_noise(f, hero.seed, 0.03, 1.3, &[(j.head, 3.8 * hero.hs), (j.hand[-1.0], 2.0), (j.hand[1.0], 2.0)]);
        let z_neck = cuirass(cfg, f, &j);
        tabard_sun(cfg, f, hero, z_neck - 0.35 * s, hauberk.z_bot + 1.0 * s)?;
        dwarf::wide_belt(cfg, f, &j);
        for sx in [-1.0, 1.0] {
            // pauldrons: a dome with a rolled edge, three half lames
            let (sh, el) = (j.sh[sx], j.elbow[sx]);
            let ax = (el - sh).unit();
            let out = (rc * v(sx * 1.0, 0.0, 0.45)).unit();
            let dc = sh + out * 0.35 * s + up_c * 0.3 * s;
            f.add(Ellipsoid(dc, v(2.0, 2.05, 1.3) * s * b, basis(out, fwd_c)), 0.12);
            f.add(Ring(dc + out * 0.55 * s * b, out.unit(), 1.92 * s * b, cfg.r_feature(0.24)), 0.06);
            for k in 0..3 {
                let c0 = sh + ax * (1.05 + 0.68 * k as f64) * s + out * 0.15 * s;
                let rr = (1.62 - 0.1 * k as f64) * s * 1.1 * b;
                let half = Plane(c0, (-(out - ax * out.dot(ax)).unit()).unit());
                f.add(Inter(Cone(c0 - ax * 0.32 * s, c0 + ax * 0.36 * s, rr + 0.08, rr + 0.02), &half, 0.0), 0.12);
                f.add(Inter(Ring(c0 + ax * 0.33 * s, ax.unit(), rr - 0.03, cfg.r_feature(0.12)), &half, 0.0), 0.12);
                if k == 0 {
                    if let Some(q) = f.surface_point(c0, out, 3.0 * b) {
                        f.add(Sphere(q, cfg.r_feature(0.2)), 0.03);
                    }
                }
            }
        }
        for sx in [-1.0, 1.0] {
            let (el, wr) = (j.elbow[sx], j.wrist[sx]);
            let axf = (wr - el).unit();
            f.add(Cone(wr - axf * 1.15 * s, wr + axf * 0.2 * s, 1.3 * s * b, 0.9 * s * b), 0.08);
            f.add(Ring(wr - axf * 1.1 * s, axf.unit(), 1.26 * s * b, cfg.r_feature(0.16)), 0.03);
        }
        let z_belt = dwarf::belt_top(&j, cfg.fdm_min(1.15, 1.5));
        let zc = (cc[2] - 0.6 * s).max(z_belt + 1.4 * s);
        sun_medallion(cfg, f, hero, v(cc[0], cc[1], zc))?;
        Ok(())
    }

    fn hands(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero) -> Result<()> {
        let (j, s) = (hero.j, hero.s);
        let (rh, lh) = (j.hand[-1.0], j.hand[1.0]);
        let (up, ms) = (MACE_UP, self.ms);
        let rhh = cfg.r_haft(0.45);
        f.add(Cone(rh - up * H_LO * ms, rh + up * H_HI * ms, rhh, rhh), 0.05);
        pose::grip_wrap(f, rh + up * 0.2, up, 2.6 * ms, rhh, 5.0, s);
        f.add(Sphere(rh - up * H_LO * ms, 0.6 * ms), 0.05);
        f.add(Ring(rh - up * (H_LO - 0.45) * ms, up.unit(), rhh + 0.1, cfg.r_feature(0.16)), 0.04);
        let top = rh + up * H_HI * ms;
        f.add(Cone(top - up * 0.3 * ms, top + up * 2.4 * ms, 0.62 * ms, 0.55 * ms), 0.06);
        f.add(Ring(top - up * 0.15 * ms, up.unit(), 0.68 * ms, cfg.r_feature(0.22)), 0.05);
        f.add(Ring(top + up * 2.35 * ms, up.unit(), 0.6 * ms, cfg.r_feature(0.18)), 0.05);
        let ub = up.cross(v(0.0, -1.0, 0.0)).unit();
        let vb = up.cross(ub);
        let ft = cfg.pick(0.62, 1.0);
        for a in common::arange(0.0, 360.0, 60.0).map(|t| (t + 15.0).to_radians()) {
            let d = ub * a.cos() + vb * a.sin();
            f.add(
                Plate::new(
                    top,
                    d,
                    up,
                    &[
                        (0.2 * ms, 0.15 * ms),
                        (1.15 * ms, 0.55 * ms),
                        (1.25 * ms, 1.45 * ms),
                        (1.05 * ms, 2.0 * ms),
                        (0.2 * ms, 2.25 * ms),
                    ],
                    ft,
                )
                .rounded(0.1),
                0.05,
            );
        }
        f.add(Cone(top + up * 2.4 * ms, top + up * 3.1 * ms, 0.42 * ms, cfg.r_feature(0.18)), 0.06);
        let back_r = v(-0.75, 0.0, -0.3);
        let (fb, fd) = hero.fist(cfg, rh, up, back_r, rhh);
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, rh, up, back_r)?;
        let sh_n = v(0.3, -1.0, 0.05).unit();
        let (el, wr) = (j.elbow[1.0], j.wrist[1.0]);
        let fa = el.lerp(wr, 0.6);
        let size = 1.0_f64.min(0.5 + 0.5 * s);
        let sc_c = fa + sh_n * (0.95 * s * hero.body.bulk + cfg.pick(0.9, 1.25) / 2.0 - 0.1) + hero.side_c * 1.4 * s;
        let sc_c = wear::keep_on_base(hero, sc_c, 4.6 * size, 0.35);
        heater_shield_sun(cfg, f, sc_c, sh_n, v(0.0, 0.0, 1.0), size);
        let back_l = sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0;
        let (fb, fd) = hero.fist(cfg, lh, v(0.05, 0.1, 1.0), back_l, 0.4);
        f.apply_each(&fb);
        f.apply_each(&fd);
        (hero.race.hand_detail)(cfg, f, hero, lh, v(0.05, 0.1, 1.0), back_l)?;
        wear::gauntlet_lames(f, hero, &[(rh, back_r, -1.0), (lh, back_l, 1.0)]);
        // prayer book on the flagstones behind the right heel
        let an = j.ankle[-1.0];
        let (mut bx, mut by) = (an[0] - 3.2, an[1] + 3.0);
        let rr = bx.hypot(by);
        let lim = hero.r_top - 2.2;
        if rr > lim {
            (bx, by) = (bx * lim / rr, by * lim / rr);
        }
        prayer_book(cfg, f, (bx, by), (-35.0_f64).to_radians(), hero.h);
        Ok(())
    }

    fn headgear(&mut self, cfg: &Cfg, f: &mut Field, hero: &Hero, _p: Local) -> Result<()> {
        if hero.cover != "skullcap" {
            return Ok(());
        }
        let (j2, p2) = fitted(hero, 1.0);
        let hs = j2.hs;
        f.apply_each(&dwarf::skull_cap(cfg, &j2));
        let (c, r) = (v(0.0, 0.25, 0.6), v(2.55, 2.75, 2.5));
        for phi in [0.0_f64, 90.0, 180.0, 270.0].into_iter().map(|t| t.to_radians()) {
            let pts = linspace(0.12, 1.45, 9)
                .map(|el| p2.p(c + r.zip(v(el.cos() * phi.sin(), -el.cos() * phi.cos(), el.sin()), |a, b| a * b) * 1.01))
                .collect::<Vec<_>>();
            biped::tube(f, &pts, &[cfg.r_feature(0.24 * hs)], 0.06, false);
            if !cfg.fdm {
                for q in pts[1..7].iter().copied().step_by(2) {
                    f.add(Sphere(q + (q - p2.p(c)).unit() * 0.2 * hs, cfg.r_feature(0.17 * hs)), 0.03);
                }
            }
        }
        f.add(Sphere(p2.p(c + v(0.0, 0.0, r[2] * 1.02)), 0.42 * hs), 0.12);
        if !hero.has("muzzle") {
            let (a, b) = (p2.p(v(0.0, -2.62, 0.95)), p2.p(v(0.0, -2.98, -0.42)));
            let vv = (b - a).unit();
            let side = hero.rh * v(1.0, 0.0, 0.0);
            let mut nrm = vv.cross(side).unit();
            if nrm.dot(hero.rh * v(0.0, -1.0, 0.0)) < 0.0 {
                nrm = -nrm;
            }
            let m = M3([side, nrm, vv]);
            let l = (b - a).len();
            f.add(Cuboid(a.lerp(b, 0.5), v(cfg.fdm_min(0.26 * hs, 0.55), cfg.pick(0.3, 0.5), l / 2.0), 0.1, m), 0.06);
            f.add(Cuboid(b - vv * 0.1, v(cfg.fdm_min(0.36 * hs, 0.6), cfg.pick(0.32, 0.5), 0.22), 0.12, m), 0.04);
        }
        for sx in [-1.0, 1.0] {
            f.apply_each(&[dwarf::cheek_guard(cfg, &j2, sx, -1.9)]);
        }
        Ok(())
    }

    fn prims(&mut self, _cfg: &Cfg, _hero: &Hero) -> Vec<Op> {
        vec![add(self.hauberk.clone().expect("set by setup"), 0.0)]
    }

    fn setup(&mut self, cfg: &Cfg, hero: &mut Hero) -> Result<()> {
        let (j, s, gi) = (hero.j, hero.s, hero.girth);
        let pel = j.pelvis;
        self.zt = pel[2] + 1.0 * s;
        self.hauberk = Some(Gown::new(
            Dress {
                c: v(pel[0], pel[1] + 0.05, 0.0),
                rx: 3.5 * s * gi,
                ry: 2.7 * s * gi,
                z_top: self.zt,
                z_bot: j.knee[1.0][2] + 0.6 * s,
                flare: 0.2,
                folds: (0.12, 12.0),
                hem_amp: 0.12,
                bead: cfg.pick(0.3, 0.55),
                back_bulge: 0.0,
            },
            0.0,
            hero.seed,
            0.0,
            (0.0, 0.0),
        ));
        self.ms = 1.0_f64.min(0.55 + 0.45 * s); // mace size
        let rh = j.hand[-1.0];
        hero.extents.push(rh + MACE_UP * (H_HI + 3.5) * self.ms);
        Ok(())
    }
}

pub const MACE_UP: V3 = v(-0.2930481571492777, 0.2747326473274478, 0.9157754910914927);

pub const H_LO: f64 = 1.8;

pub const H_HI: f64 = 5.2;

/// Barrel-chested cuirass (front and back plates): a smooth shell over the chest, a sculpted plackart
/// over the belly, a raised medial ridge, a rolled neck edge. Returns the neck-edge Z.
pub fn cuirass(cfg: &Cfg, f: &mut Field, j: &Joints) -> f64 {
    let (s, rc) = (j.s, j.rc);
    let pc = Local { c: j.chest, r: rc, s: s };
    let up_c = rc * v(0.0, 0.0, 1.0);
    let shell = Ellipsoid(pc.p(v(0.0, 0.05, 0.05)), v(3.75, 3.0, 2.75) * s, rc);
    f.add(Ellipsoid(pc.p(v(0.0, 0.45, 2.0)), v(2.7, 1.7, 1.1) * s, rc), 0.8); // trapezius: shoulders slope from the neck
    f.add(shell, 0.5); // domed over the top so the shoulders round into the neck
    f.add(Ellipsoid(pc.p(v(0.0, -0.45, -1.9)), v(3.45, 2.55, 1.7) * s, rc), 0.6); // plackart over the belly
    let ring = pose::surface_ring(f, pc.p(v(0.0, 0.0, 2.05)), up_c, rc * v(0.0, -1.0, 0.0), 40, 0.05, 8.0, None);
    if ring.len() > 6 {
        biped::tube(
            f,
            &{
                let mut all: Vec<V3> = ring.clone();
                all.extend(vec![ring[0]]);
                all
            },
            &[cfg.r_feature(0.26)],
            0.06,
            false,
        ); // rolled neck edge
    }
    pc.p(v(0.0, 0.0, 2.35))[2]
}

/// Outline of a rayed sun: n points alternating between radii r1 (ray tips) and r0.
pub fn sun_poly(r0: f64, r1: f64, n: usize, phase: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for i in 0..2 * n {
        let a = phase + PI * i as f64 / n as f64;
        let r = if i % 2 == 0 { r1 } else { r0 };
        out.push((r * a.cos(), r * a.sin()));
    }
    out
}

/// Tabard: front and back panels grown off the armour (stiff edges), a hem bead, slanting drape folds,
/// a sun embroidered on the front skirt.
pub fn tabard_sun(cfg: &Cfg, f: &mut Field, hero: &Hero, z_top: f64, z_hem: f64) -> Result<()> {
    let (j, s) = (hero.j, hero.s);
    let (pel, cc) = (j.pelvis, j.chest);
    let (fwd_c, side_c) = (hero.fwd_c, hero.side_c);
    let t = cfg.pick(0.55, 0.9);
    let gi = hero.girth;
    let hw = |z: f64| (1.35 * s + 0.8 * s * ((z_top - 1.0 * s - z) / (7.0 * s)).clamp(0.0, 1.0)) * gi;
    let mk = |front: bool| {
        let region = {
            let hw = hw.clone();
            move |p: V3| {
                let q = v(p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
                let (fw, sd) = (q.dot(fwd_c), q.dot(side_c));
                let fwd_term = if front { -(fw - 0.3) } else { fw + 0.3 };
                (z_hem - p[2]).max(p[2] - z_top).max(fwd_term).max(sd.abs() - hw(p[2]))
            }
        };
        region
    };
    let rr = 9.0 * s * gi;
    let (lo, hi) = (v(cc[0] - rr, cc[1] - rr, z_hem - 1.0), v(cc[0] + rr, cc[1] + rr, z_top + 1.0));
    for front in [true, false] {
        townsfolk::shell_panel(f, t, mk(front), lo, hi, 0.05, |_| 1.0);
    }
    let zb = dwarf::belt_top(&j, cfg.fdm_min(1.15, 1.5));
    for front in [true, false] {
        let dxy = (if front { fwd_c } else { -fwd_c }).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let mut hem: Vec<V3> = Vec::new();
        for u in linspace(-1.0, 1.0, 11) {
            let Some(q) = f.surface_point(v(pel[0], pel[1], z_hem + 0.2) + side_c * u * (hw(z_hem) - 0.15), dxy, 8.0 * s * gi)
            else {
                continue;
            };
            hem.push(q);
        }
        if hem.len() > 3 {
            biped::tube(f, &hem, &[cfg.r_feature(cfg.pick(0.22, 0.45))], 0.05, false);
        }
        if !cfg.fdm {
            for u in [-0.62, 0.62] {
                let rays = linspace(zb - 1.6 * s, z_hem + 0.5 * s, 7)
                    .map(|z| (v(pel[0], pel[1], z) + side_c * (u * 1.75 * s * gi + 0.15 * (zb - 1.6 * s - z)), dxy))
                    .collect::<Vec<_>>();
                let pts = townsfolk::surface_path(f, &rays, 8.0 * s * gi, 0.0);
                for (a, b) in pts.windows(2).map(|q| (q[0], q[1])) {
                    f.sub(Cone(a, b, 0.09, 0.09), 0.05);
                }
            }
        }
    }
    let zc = 0.5 * (zb - 1.0 * s + z_hem) + 0.2 * s;
    let Some(q) = f.surface_point(v(pel[0], pel[1], zc), fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit(), 8.0 * s * gi) else {
        return Ok(());
    };
    let nq = human::grad(f, q);
    let ma = basis(nq, v(0.0, 0.0, 1.0));
    let r = 0.95 * s;
    f.add(Plate::new(q + nq * 0.05, ma.0[0], ma.0[1], &sun_poly(0.5 * r, r, 10, 0.0), cfg.pick(0.3, 0.45)).rounded(0.06), 0.03);
    Ok(())
}

/// Domed medallion with a rolled rim, a rayed sun in relief and a bail, on a chain of alternating links
/// (a cord on FDM) round the neck.
pub fn sun_medallion(cfg: &Cfg, f: &mut Field, hero: &Hero, c_hint: V3) -> Result<()> {
    let (jj, s) = (hero.j, hero.s);
    let (up_c, side_c) = (hero.up_c, hero.side_c);
    let fwd_xy = hero.fwd_c.zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
    let Some(q0) = f.surface_point(c_hint - fwd_xy * 3.0 * s * hero.girth, fwd_xy, 10.0 * s * hero.girth) else { return Ok(()) };
    let nq = (fwd_xy * 0.85 + human::grad(f, q0) * 0.15).unit();
    let mh = basis(nq, up_c);
    let (ah, bh) = (mh.0[0], mh.0[1]);
    let r0 = 1.15 * 0.8_f64.max(s);
    let td = cfg.pick(0.5, 0.7);
    let dc = q0 + nq * (td / 2.0 + 0.05);
    f.add(Disc(dc, nq.unit(), r0, td / 2.0, 0.15), 0.06);
    f.add(Ring(dc + nq * td * 0.35, nq.unit(), r0 - 0.08, cfg.r_feature(0.15)), 0.03);
    let zf = dc + nq * (td / 2.0);
    let te = cfg.pick(0.28, 0.4);
    f.add(Plate::new(zf + nq * te / 2.0, ah, bh, &sun_poly(0.42 * r0, 0.85 * r0, 8, PI / 8.0), te).rounded(0.04), 0.02);
    f.add(Disc(zf + nq * te, nq.unit(), 0.38 * r0, te / 2.0, 0.06), 0.02);
    let bail = dc + bh * (r0 + 0.2);
    f.add(Ring(bail, ah.unit(), 0.32, cfg.r_feature(0.13)), 0.03);
    for sx in [-1.0, 1.0] {
        let a0 = bail + bh * 0.2;
        let a1 = jj.neck + side_c * sx * 1.35 * s * hero.girth - up_c * 0.3 * s;
        let mid = a0.lerp(a1, 0.5) + side_c * sx * 0.6 * s;
        let mut path: Vec<V3> = Vec::new();
        for i in 0..13 {
            let t = i as f64 / 12.0;
            let pp = a0 * (1.0 - t).powi(2) + mid * (2.0 * (1.0 - t) * t) + a1 * (t * t);
            let Some(qq) = f.surface_point(pp - fwd_xy * 2.5 * s, fwd_xy, 6.0 * s) else { continue };
            path.push(qq + human::grad(f, qq) * 0.12);
        }
        if path.len() < 3 {
            continue;
        }
        if cfg.fdm {
            biped::tube(f, &path, &[0.5], 0.04, false);
            continue;
        }
        let l = common::arclen(&path);
        for (j, u) in common::arange(0.1, l[l.len() - 1], 0.62).enumerate() {
            let i = (l.partition_point(|&a| a <= u) as f64 - 1.0).min(path.len() as f64 - 2.0) as usize;
            if l[i + 1] - l[i] > 1.3 {
                // a gap in the surface path: no link hanging in the air
                continue;
            }
            let tt = (u - l[i]) / (l[i + 1] - l[i]).max(1e-06);
            let c = path[i].lerp(path[i + 1], tt);
            let ax = (path[i + 1] - path[i]).unit();
            let ng = human::grad(f, c);
            let ring_ax = if j % 2 == 0 { ng } else { ax.cross(ng).unit() };
            let ring_ax = (ring_ax - ax * ring_ax.dot(ax)).unit();
            f.add(Ring(c - ng * 0.08, ring_ax.unit(), 0.36, cfg.r_feature(0.1)), 0.02);
        }
    }
    Ok(())
}

/// Bowed heater shield with a rolled rim and a raised sun (disc and twelve rays). Returns (frame, t).
pub fn heater_shield_sun(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, size: f64) -> (M3, f64) {
    let (c, nrm) = (c, nrm.unit());
    let m = basis(nrm, up_hint);
    let (a, b) = (m.0[0], m.0[1]);
    let t = cfg.pick(0.9, 1.25);
    let (w, hh) = (3.6 * size, 4.3 * size);
    let mut poly = vec![(-w, hh), (w, hh)];
    poly.extend(linspace(0.0, PI / 2.0, 8).map(|th| (w * th.cos(), 0.9 * size - 5.2 * size * th.sin())));
    poly.extend(
        linspace(PI / 2.0, 0.0, 9).collect::<Vec<_>>()[1..]
            .iter()
            .copied()
            .map(|th| (-w * th.cos(), 0.9 * size - 5.2 * size * th.sin())),
    );
    let plate = Plate::new(c, a, b, &poly, t).rounded(0.2);
    let bow = Sphere(c - nrm * (30.0 - t / 2.0 - 0.15), 30.0);
    f.add(Inter(plate, bow, 0.05), 0.0);
    let ww = |x: f64, y: f64, z: f64| c + a * x + b * y + nrm * z;
    let ring = {
        let mut all: Vec<V3> = poly.iter().copied().map(|(x, y)| ww(x, y, 0.0)).collect::<Vec<_>>();
        all.extend(vec![ww(poly[0].0, poly[0].1, 0.0)]);
        all
    };
    biped::tube(f, &ring, &[(t * 0.6).max(cfg.r_feature(0.4))], 0.05, false);
    let zf = t / 2.0 + 0.35;
    let te = cfg.pick(0.45, 0.75);
    let sc = ww(0.0, 0.7 * size, zf);
    f.add(Plate::new(sc - nrm * 0.3, a, b, &sun_poly(1.1 * size, 2.3 * size, 12, 0.0), te * 0.7 + 0.3).rounded(0.08), 0.04); // rays, rooted in the bowed face
    f.add(Disc(sc + nrm * te * 0.35, nrm.unit(), 1.05 * size, te / 2.0, 0.12), 0.04); // disc
    if !cfg.fdm {
        f.add(Ring(sc + nrm * te * 0.85, nrm.unit(), 0.62 * size, 0.1), 0.02);
    }
    (m, t)
}

/// Closed prayer book lying on the flagstones: boards, a page block, a strap and a clasp.
pub fn prayer_book(cfg: &Cfg, f: &mut Field, c: (f64, f64), ang: f64, h: f64) {
    let m = basis(v(0.0, 0.0, 1.0), v(ang.cos(), ang.sin(), 0.0)); // columns: side, fwd, up
    let (a, b, u) = (m.0[0], m.0[1], m.0[2]);
    let c = v(c.0, c.1, h);
    let tb = cfg.pick(0.28, 0.45);
    let hp = cfg.pick(0.42, 0.5);
    f.add(Cuboid(c + u * (tb / 2.0), v(1.55, 1.12, tb / 2.0), 0.08, m), 0.08); // lower board
    f.add(Cuboid(c + u * (tb + hp / 2.0) + a * 0.02, v(1.45, 1.02, hp / 2.0), 0.04, m), 0.02); // page block
    f.add(Cuboid(c + u * (1.5 * tb + hp), v(1.55, 1.12, tb / 2.0), 0.08, m), 0.04); // upper board
    f.add(
        Cone(
            c - a * 1.55 - b * 1.12 + u * (tb + hp / 2.0),
            c - a * 1.55 + b * 1.12 + u * (tb + hp / 2.0),
            tb + hp / 2.0,
            tb + hp / 2.0,
        ),
        0.06,
    ); // rounded spine
    if !cfg.fdm {
        for z in linspace(tb + 0.1, tb + hp - 0.1, 3) {
            // page lines on the fore-edge
            f.sub(Cuboid(c + a * 1.47 + u * z, v(0.06, 0.95, 0.025), 0.01, m), 0.0);
        }
    }
    f.add(Cuboid(c + a * 1.35 + u * (tb + hp / 2.0), v(0.32, 0.3, tb + hp / 2.0 + 0.06), 0.06, m), 0.03); // clasp
    if !cfg.fdm {
        f.add(Cuboid(c + u * (2.0 * tb + hp) - a * 0.2, v(0.5, 0.5, 0.06), 0.03, m), 0.03); // cross on the cover
        f.add(Cuboid(c + u * (2.0 * tb + hp) - a * 0.2, v(0.16, 0.85, 0.06), 0.03, m), 0.03);
    }
}
