//! Clothing and gear that several classes wear (once `dnd-minis/src/heroes/parts.py`).
use crate::geom::{M3, V3, basis, linspace, v};
use crate::heroes::core::Hero;
use crate::kits::place::Union;
use crate::kits::prims::{Inter, Plane, Skirt};
use crate::kits::{bandit, biped, common, human, pose, townsfolk};
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add};
use crate::{Cfg, Result};
use std::f64::consts::PI;

/// Class footwear for side sx, unless the race has its own feet (then nothing: RaceKit.feet).
/// kind: boots | softboots | shoes | bare | sandals. Returns (body ops, detail ops).
pub fn footwear(cfg: &Cfg, hero: &Hero, sx: f64, kind: &str, top: f64, cuff: bool) -> (Vec<Op>, Vec<Op>) {
    if !hero.race.feet.is_empty() {
        return (vec![], vec![]);
    }
    let (j, s) = (hero.j, hero.s);
    if kind == "boots" {
        return pose::boot_ops(&j, sx, cuff, top, hero.g);
    }
    if kind == "softboots" {
        // bandit-kit soft boots: tall, close-fitting, ankle creases
        return bandit::boot_ops(cfg, &j, sx, hero.g, top, cuff, 0.16);
    }
    if kind == "shoes" {
        return pose::boot_ops(&j, sx, false, 0.14, hero.g);
    }
    let an = j.ankle[sx];
    let fw = j.toe[sx];
    let fw = v(fw[0], fw[1], 0.0).unit();
    let (body, mut det) = human::bare_foot_ops(cfg, an, fw, hero.g, s * hero.body.foot_mul, 1.0);
    if kind == "sandals" {
        let g = hero.g;
        det.push(add(
            Ellipsoid(v(an[0], an[1], g + 0.16 * s) + fw * 1.1 * s, v(1.15, 2.6, 0.2) * s, basis(v(0.0, 0.0, 1.0), fw)),
            0.05,
        )); // sole
        for t in [0.35, 1.25] {
            // straps over the instep and the toes
            let c = v(an[0], an[1], g + 0.55 * s) + fw * t * s;
            det.push(add(Ring(c, fw.unit(), 0.85 * s, cfg.r_feature(0.17)), 0.04));
        }
        det.push(add(Ring(an + v(0.0, 0.0, 0.25 * s), v(0.0, 0.0, 1.0).unit(), 0.86 * s, cfg.r_feature(0.17)), 0.04));
    }
    (body, det)
}

pub fn belt_points(f: &Field, hero: &Hero, dz: f64, tilt: f64, n: usize) -> (V3, Vec<V3>) {
    let (j, s) = (hero.j, hero.s);
    let pel = j.pelvis;
    let wc = v(pel[0], pel[1], pel[2] + dz * s);
    let pts = pose::surface_ring(
        f,
        wc,
        hero.rp * v(0.0, tilt, 1.0),
        hero.rp * v(0.0, -1.0, 0.0),
        n,
        0.1,
        8.0 * s * hero.girth + 2.0,
        None,
    );
    // drop hits on an arm hanging against the hip: keep the ring on the torso
    let r_max = 4.3 * s * hero.girth;
    let pts = pts.iter().copied().filter(|&q| (q[0] - wc[0]).hypot(q[1] - wc[1]) < r_max).collect::<Vec<_>>();
    (wc, pts)
}

pub fn on_surface_frame(f: &Field, q: V3) -> (V3, M3) {
    let nq = human::grad(f, q);
    let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
    (nq, M3([uu, nq.cross(uu), nq]))
}

pub fn buckle(cfg: &Cfg, f: &mut Field, q: V3, s: f64) {
    let (nq, m) = on_surface_frame(f, q);
    f.add(Cuboid(q + nq * 0.22, v(0.6 * s, 0.55 * s, cfg.fdm_min(0.2, 0.5)), 0.12, m), 0.05);
    f.sub(Cuboid(q + nq * 0.44, v(0.36 * s, 0.3 * s, 0.2), 0.06, m), 0.03);
}

pub fn pouch(cfg: &Cfg, f: &mut Field, q: V3, s: f64, drop: f64) -> V3 {
    let (nq, m) = on_surface_frame(f, q);
    let pc = q + nq * 0.65 * s - v(0.0, 0.0, drop * s);
    f.add(Cuboid(pc, v(0.85 * s, 0.95 * s, 0.5 * s), 0.35 * s, m), 0.12);
    f.add(Cuboid(pc + nq * 0.42 * s + v(0.0, 0.0, 0.45 * s), v(0.88 * s, 0.55 * s, cfg.fdm_min(0.14, 0.5)), 0.18, m), 0.05);
    f.add(Sphere(pc + nq * 0.62 * s + v(0.0, 0.0, 0.05), cfg.r_feature(0.2)), 0.03);
    pc
}

pub fn hang_scabbard(cfg: &Cfg, f: &mut Field, hero: &Hero, q: V3, length: f64, d_local: V3) {
    let s = hero.s;
    let nq = human::grad(f, q);
    let dd = (hero.rp * d_local).unit();
    let top = q + nq * 0.65 * s;
    let mut bot = top + dd * length * s;
    if bot[2] < hero.h + 2.0 {
        bot = top + dd * ((top[2] - hero.h - 2.0) / -dd[2]);
    }
    biped::tube(f, &[top, top.lerp(bot, 0.5), bot], &[0.62, 0.56, 0.48], 0.06, false);
    f.add(Cone(top - dd * 0.15, top + dd * 0.85, 0.72, 0.68), 0.04); // locket
    f.add(Cone(bot - dd * 0.9, bot + dd * 0.1, 0.56, 0.4), 0.04); // chape
    f.add(Sphere(bot + dd * 0.15, 0.42), 0.04);
    biped::tube(f, &[q + nq * 0.2, top + dd * 0.4], &[cfg.r_feature(0.28)], 0.06, false); // hanger
}

pub fn side_point(_f: &Field, hero: &Hero, pts: &[V3], d_local: V3) -> V3 {
    pts.iter()
        .copied()
        .max_by(|&a, &b| a.dot((hero.rp * d_local).unit()).total_cmp(&b.dot((hero.rp * d_local).unit())))
        .expect("a point")
}

/// Belt round the waist with a front buckle, a pouch on the right hip and (optionally) an empty
/// scabbard hanging on the left.
pub fn sword_belt(cfg: &Cfg, f: &mut Field, hero: &Hero, scabbard: bool, pouch_on: bool, width: f64) -> Option<Vec<V3>> {
    let s = hero.s;
    let (wc, pts) = belt_points(f, hero, 1.55, 0.12, 44);
    pose::add_strap(f, &pts, wc, cfg.fdm_min(width * s, 1.3), cfg.fdm_min(0.42, 1.0), true, 0.1, 2.5);
    if pts.is_empty() {
        return None;
    }
    let front = pts
        .iter()
        .copied()
        .min_by(|&a, &b| a.dot(hero.rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(hero.rp * v(0.0, 1.0, 0.0))))
        .expect("a point");
    buckle(cfg, f, front, s);
    if pouch_on {
        pouch(cfg, f, side_point(f, hero, &pts, v(-1.0, 0.5, 0.0)), s, 0.9);
    }
    if scabbard {
        hang_scabbard(cfg, f, hero, side_point(f, hero, &pts, v(1.0, 0.1, 0.0)), 9.0, v(0.15, 0.55, -1.0));
    }
    Some(pts)
}

/// Shift a held disc-like item (shield) of the given radius inward so it stays over the base.
pub fn keep_on_base(hero: &Hero, mut c: V3, radius: f64, margin: f64) -> V3 {
    let r = c[0].hypot(c[1]);
    let over = r + radius - (hero.r_top - margin);
    if over > 0.0 && r > 1e-06 {
        c = v(c[0] - c[0] / r * over, c[1] - c[1] / r * over, c[2]);
    }
    c
}

/// Three lames over the back of each gripping hand. hands: [(centre, back dir, side)].
pub fn gauntlet_lames(f: &mut Field, hero: &Hero, hands: &[(V3, V3, f64)]) {
    let (jj, s) = (hero.j, hero.s);
    for (hand, bk, sx) in hands.iter().copied() {
        let bkn = bk.unit();
        let ax2 = (jj.wrist[sx] - hand).unit();
        for j in 0..3 {
            // each lame laid on the surface found under it (no lame left hanging off the hand)
            let q = f.surface_point(hand + ax2 * (0.35 + 0.42 * j as f64) * s - bkn * 0.3, bkn, 3.0);
            let Some(q) = q else {
                continue;
            };
            f.add(Ellipsoid(q + bkn * 0.05, v(0.75, 0.3, 0.3) * s, M3([0, 1, 2].map(|i| basis(bkn, ax2).0[[0, 2, 1][i]]))), 0.06);
        }
    }
}

/// Raised emblem on the chest front, in the chest frame.
pub fn chest_emblem(cfg: &Cfg, f: &mut Field, hero: &Hero, kind: &str, z: f64, size: f64) {
    let s = hero.s;
    let cc = hero.pc(v(0.0, 0.0, z));
    let (ux, uz, fwd) = (hero.side_c, hero.up_c, hero.fwd_c);
    let sz = size * s;
    let d = move |p: V3| {
        let q = v(p[0] - cc[0], p[1] - cc[1], p[2] - cc[2]);
        let (x, zz) = (q.dot(ux) / sz, q.dot(uz) / sz);
        let front = -q.dot(fwd);
        let mut dist: f64;
        if kind == "cross" {
            dist = (x.abs() - 0.42).min((zz - 0.75).abs() - 0.4);
            dist = dist.max(zz - 2.6).max(-2.9 - zz);
            dist = dist.max(x.abs() - 2.3);
        } else if kind == "sun" {
            let r = x.hypot(zz);
            let th = zz.atan2(x);
            let ray = (r - (1.35 + 0.65 * (8.0 * th).cos().max(0.0).powi(4))).max(1.15 - r); // eight rays
            dist = (r - 0.9).min(ray); // disc and rays
        } else if kind == "chevron" {
            dist = (zz + x.abs() * 0.8 - 0.3).abs() - 0.38;
            dist = dist.max(x.abs() - 2.2);
        } else {
            dist = x.abs() + zz.abs() - 1.4;
        }
        (dist * sz).max(front)
    };
    townsfolk::shell_panel(f, cfg.pick(0.18, 0.45), d, cc - V3::splat(5.0 * s), cc + V3::splat(5.0 * s), 0.03, |_| 1.0);
}

/// Sleeveless surcoat grown over the torso from the waist to the neck (feathered armholes) and a
/// raised emblem on the chest: 'cross', 'sun', 'chevron' or None.
pub fn surcoat(cfg: &Cfg, f: &mut Field, hero: &Hero, zt: f64, emblem: &str, t: Option<f64>) {
    let (j, s) = (hero.j, hero.s);
    let arms = [-1.0, 1.0].into_iter().map(|sx| (j.sh[sx], j.elbow[sx])).collect::<Vec<_>>();
    let nk = j.neck;
    let bulk = hero.body.bulk;
    let hc = j.head;
    let region = {
        let hero = hero;
        move |p: V3| {
            let hd = ((p[0] - hc[0]).powi(2) + (p[1] - hc[1]).powi(2) + (p[2] - hc[2]).powi(2)).sqrt(); // never over the head (low, wide heads)
            (zt + 0.4 * s - p[2]).max(1.35 * s - ((p[0] - nk[0]).powi(2) + (p[1] - nk[1]).powi(2)).sqrt()).max(2.3 * hero.hs - hd)
        }
    };
    let taper = move |p: V3| {
        let mut w: f64 = 1.0;
        for (c, e) in arms.iter().copied() {
            let ab = e - c;
            let tt = (((p[0] - c[0]) * ab[0] + (p[1] - c[1]) * ab[1] + (p[2] - c[2]) * ab[2]) / ab.dot(ab)).clamp(-0.3, 1.0);
            let dd =
                ((p[0] - c[0] - ab[0] * tt).powi(2) + (p[1] - c[1] - ab[1] * tt).powi(2) + (p[2] - c[2] - ab[2] * tt).powi(2))
                    .sqrt();
            w = w.min(((dd - 1.85 * s * bulk) / 0.8).clamp(0.0, 1.0));
        }
        w
    };
    let pel = j.pelvis;
    let r = 7.0 * s * hero.girth;
    let slo = v(pel[0] - r, pel[1] - r, zt - 0.5);
    let shi = v(pel[0] + r, pel[1] + r, nk[2] + 1.0);
    townsfolk::shell_panel(f, t.unwrap_or(cfg.pick(0.55, 0.65)), region, slo, shi, 0.06, taper);
    if !emblem.is_empty() {
        chest_emblem(cfg, f, hero, emblem, -0.6, 1.0);
    }
}

/// A domed cap cut square at its lower edge and overlapping riveted lames over the top and outside of
/// each upper arm.
pub fn pauldrons(cfg: &Cfg, f: &mut Field, hero: &Hero, lames: usize, cap_r: V3) -> Result<()> {
    let (j, s) = (hero.j, hero.s);
    let b = hero.body.bulk;
    let pt = cfg.pick(0.02, 0.06);
    let (up_c, fwd_c) = (hero.up_c, hero.fwd_c);
    for sx in [-1.0, 1.0] {
        let (sh, el) = (j.sh[sx], j.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (hero.rc * v(sx * 1.0, 0.0, 0.45)).unit();
        let outp = (out - ax * out.dot(ax)).unit();
        let dc = sh + out * 0.3 * s + up_c * 0.25 * s;
        let cap = Ellipsoid(dc, cap_r * s * b, basis(out, fwd_c));
        f.add(Inter(cap, Plane(sh + ax * 1.05 * s, ax.unit()), 0.05), 0.12);
        if !cfg.fdm {
            let mut rim: Vec<V3> = Vec::new();
            for a in linspace(-1.35, 1.35, 11) {
                let d = (outp * a.cos() + ax.cross(outp) * a.sin()).unit();
                let Some(q) = f.surface_point(sh + ax * 0.92 * s, d, 4.0 * b) else { continue };
                rim.push(q);
            }
            let rim = rim.iter().copied().filter(|&q| ((q - sh).dot(ax) - 0.92 * s).abs() < 0.5).collect::<Vec<_>>();
            for (q0, q1) in rim.windows(2).map(|q| (q[0], q[1])) {
                if (q1 - q0).len() < 1.2 {
                    f.add(Cone(q0, q1, 0.13, 0.13), 0.04);
                }
            }
        }
        for k in 0..lames {
            let t0 = (0.95 + 0.56 * k as f64) * s;
            let (c0, c1) = (sh + ax * t0 + outp * 0.12 * s, sh + ax * (t0 + 0.72 * s) + outp * 0.12 * s);
            let (r0, r1) = ((1.5 - 0.09 * k as f64) * s * b, (1.7 - 0.09 * k as f64) * s * b);
            f.add(Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.55 * s, (-outp).unit()), 0.04), pt);
            for a in [-1.15_f64, 1.15] {
                let d = (outp * a.cos() + ax.cross(outp) * a.sin()).unit();
                let Some(q) = f.surface_point(c0.lerp(c1, 0.5), d, 3.0 * b) else { continue };
                f.add(Sphere(q, cfg.r_feature(0.12)), 0.02);
            }
        }
    }
    Ok(())
}

/// Knee cops with a rolled rim and a side wing.
pub fn poleyns(cfg: &Cfg, f: &mut Field, hero: &Hero) {
    let (j, s) = (hero.j, hero.s);
    let b = hero.body.bulk;
    for sx in [-1.0, 1.0] {
        let kn = j.knee[sx];
        let kfw = v(j.toe[sx][0], j.toe[sx][1], 0.0).unit();
        f.add(
            Ellipsoid(
                kn + kfw * 0.62 * s * b,
                v(1.15, 0.65, 1.15) * s * b,
                M3([0, 1, 2].map(|i| basis(kfw, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]])),
            ),
            0.15,
        );
        f.add(Ring(kn + kfw * 0.75 * s * b, kfw.unit(), 0.95 * s * b, cfg.r_feature(0.16)), 0.04);
        let side_k = kfw.cross(v(0.0, 0.0, 1.0));
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s * b, v(0.45, 0.8, 0.8) * s * b, M3::ID), 0.2);
    }
}

/// Apply a hanging cloak (a `Skirt`), with a yoke draping over the shoulders up to the neck, a rolled
/// collar that thins out under the shoulders, folds fanning from it and a heavy hem.
pub fn cloak_yoke(
    cfg: &Cfg,
    f: &mut Field,
    hero: &Hero,
    cloak: &Skirt,
    z_sh: f64,
    collar: bool,
    folds: bool,
    hem: bool,
) -> Result<()> {
    let (jj, s, gi) = (hero.j, hero.s, hero.girth);
    let (up_c, fwd_c) = (hero.up_c, hero.fwd_c);
    let pel = jj.pelvis;
    f.add(cloak, 0.3);
    let yc = v(pel[0] - 0.2 * s, pel[1] + 1.2 * s, z_sh - 1.0 * s);
    let nk = jj.neck;
    let yoke = Union(
        vec![
            Box::new(Ellipsoid(
                yc,
                v(4.0 * s * gi + 0.8, 2.9 * s * gi + 0.8, 1.9 * s),
                basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)),
            )),
            Box::new(Ellipsoid(nk - up_c * 0.9 * s - fwd_c * 0.25 * s, v(3.3 * gi, 2.75 * gi, 2.2) * s, hero.rc)),
        ],
        1.2 * s,
    );
    let behind = Plane(nk + fwd_c * 0.35 * s, fwd_c.unit());
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(v(0.0, 0.0, z_sh - 1.3 * s), v(0.0, 0.0, -1.0).unit()), 0.3), 1.1);
    if collar {
        let mut col: Vec<V3> = Vec::new();
        for a in linspace(-1.5, 1.5, 13) {
            let d = (-fwd_c * a.cos() + hero.side_c * a.sin()).unit();
            let q = f.surface_point(nk + up_c * (0.35 * s - 0.3 * a.abs()), d, 6.0 * s);
            if let Some(q) = q {
                col.push(q);
            }
        }
        let cr = cfg.pick(0.48, 0.6) * s;
        for (i, (aa, b)) in col.windows(2).map(|q| (q[0], q[1])).enumerate() {
            if (b - aa).len() < 2.0 {
                let ra = cr * 1.0_f64.min(0.45 + 0.55 * (i as f64).min(col.len() as f64 - 1.0 - i as f64) / 2.0);
                let rb = cr * 1.0_f64.min(0.45 + 0.55 * (i as f64 + 1.0).min(col.len() as f64 - 2.0 - i as f64) / 2.0);
                f.add(Cone(aa, b, ra, rb), 0.3);
            }
        }
    }
    if folds && !cfg.fdm {
        for a in linspace(-1.5, 1.5, 7) {
            let d = (-fwd_c * a.cos() + hero.side_c * a.sin()).unit();
            let pts = {
                let mut list = Vec::new();
                for j in 0..4 {
                    list.extend(f.surface_point(
                        nk - up_c * (0.6 + 0.8 * j as f64) * s + d * (0.4 * j as f64) * s,
                        d - up_c * 0.2,
                        7.0 * s,
                    ));
                }
                list
            };
            if pts.len() > 2 {
                biped::tube(f, &pts, &vec![0.12, 0.2, 0.24, 0.24][..pts.len()], 0.15, true);
            }
        }
    }
    if hem {
        let yaw = cloak.yaw.to_radians();
        let mut out: Vec<V3> = Vec::new();
        for a in common::arange(-180.0, 181.0, 10.0).map(|t| t.to_radians()) {
            if (a - yaw).abs() < cloak.open.1 + 0.03 && a.abs() < PI - 0.2 {
                continue;
            }
            let d = v(a.sin(), -a.cos(), 0.0);
            let Some(q) = f.surface_point(
                v(pel[0] - 0.2 * s, pel[1] + 1.1 * s, cloak.z_bot + 0.35 + 0.3 * (6.0 * (a - yaw) + 1.3).sin()),
                d,
                10.0 * s * gi,
            ) else {
                continue;
            };
            out.push(q);
        }
        for (aa, b) in out.windows(2).map(|q| (q[0], q[1])) {
            if (b - aa).len() < 2.5 {
                f.add(Cone(aa, b, cfg.pick(0.55, 0.8), cfg.pick(0.55, 0.8)), 0.25);
            }
        }
    }
    Ok(())
}
