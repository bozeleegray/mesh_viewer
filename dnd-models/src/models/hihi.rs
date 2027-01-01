//! Hihi, Medium, 25 mm base: the giant baboon of Japanese folklore, an ancient monkey grown huge and shaggy with age,
//! strong enough to carry off people, which laughs with its upper lip flipped up over its eyes and demands maiden
//! sacrifices from villages until a hero and his dog slay it. It crouches on a mountain shrine's stone steps beside a
//! toppled offering box, huge and shaggy, mid-laugh with its upper lip rolled back over its face, one great hand
//! clutching the shrine's torn shimenawa rope and paper streamers.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::monster::num::sorted;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;

/// Big knuckled ape hand: wrist, a = wrist-to-knuckle direction, b = back-of-hand direction. The fingers curl
/// toward the palm side (-b). Returns the point inside the curled fingers (where a grip runs).
fn hand(f: &mut Field, wrist: V3, a: V3, b: V3, cfg: &Cfg, palm: V3) -> V3 {
    let (a, b) = (a.unit(), b.unit());
    let s = a.cross(b);
    let r = M3([s, a, b]);
    f.add(Ellipsoid(wrist + a * 0.6, palm, r), 0.2); // broad palm
    for i in 0..4 {
        let kn = wrist + a * 1.15 + s * (i as f64 - 1.5) * 0.45 + b * 0.12;
        f.add(Sphere(kn, 0.34), 0.06); // knuckle
        let m1 = kn + a * 0.3 - b * 0.42;
        let m2 = kn - a * 0.15 - b * 0.75;
        f.add(Tube::new(&[kn, m1, m2], &[cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.48)], false), 0.06);
        // curled finger
    }
    let th0 = wrist + a * 0.45 + s * 0.75 - b * 0.15;
    f.add(
        Tube::new(
            &[th0, th0 + a * 0.45 + s * 0.2 - b * 0.35, th0 + a * 0.75 - s * 0.2 - b * 0.55],
            &[0.4, cfg.pick(0.32, 0.5), cfg.pick(0.3, 0.48)],
            false,
        ),
        0.1,
    ); // thumb
    wrist + a * 1.1 - b * 0.4
}

/// Long muscled ape arm with a deltoid, biceps, a knobbly elbow, a forearm bulge and hanging fur.
fn arm(f: &mut Field, sh: V3, el: V3, wr: V3, fwd: V3, cfg: &Cfg, rng: &mut Rng) {
    f.add(Sphere(sh, 1.15), 0.4); // deltoid
    f.add(Tube::new(&[sh, el], &[1.0, 0.72], false), 0.35);
    let mid = sh * 0.55 + el * 0.45;
    let ua = (el - sh).unit();
    let side = ua.cross(fwd).unit();
    let fr = side.cross(ua).unit();
    f.add(Ellipsoid(mid + fr * 0.35, v(0.8, 1.05, 0.75), M3([side, ua, fr])), 0.3); // biceps
    f.add(Sphere(el, 0.78), 0.2); // knobbly elbow
    f.add(Tube::new(&[el, wr], &[0.78, 0.55], false), 0.25);
    let fa = (wr - el).unit();
    let s2 = fa.cross(fwd).unit();
    f.add(Ellipsoid(el + fa * 0.9, v(0.85, 1.1, 0.8), M3([s2, fa, s2.cross(fa).unit()])), 0.3); // forearm bulge

    // shaggy fur hanging from the arm, longer on the forearm
    for (p, q, r0, l0) in [(sh, el, 0.95, 1.4), (el, wr, 0.75, 1.7)] {
        let d = (q - p).unit();
        for j in 0..5 {
            let t = 0.12 + 0.18 * j as f64;
            let ang = rng.uniform(0.0, 2.0 * PI);
            let u_ = d.cross(v(ang.cos(), ang.sin(), 0.3)).unit();
            let p0 = p + (q - p) * t + u_ * r0 * 0.75;
            let hang = (v(0.0, 0.0, -1.0) + u_ * 0.6 + d * 0.4).unit();
            let l = l0 + rng.uniform(0.0, 0.6);
            let qq = spline(&[p0, p0 + hang * l * 0.5 + u_ * 0.2, p0 + hang * l + V3(std::array::from_fn(|_| rng.normal(0.0, 0.12)))], 2);
            f.add(Tube::new(&qq, &linspace(cfg.pick(0.42, 0.55), cfg.pick(0.3, 0.47), qq.len()).collect::<Vec<_>>(), false), 0.15);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8787;
    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 17.0), cfg.vox(0.075));
    let nz = Arc::new(Noise3::new(0.8, seed));
    let nm = Arc::new(Noise3::new(0.35, seed + 5));
    let mut rng = Rng::new(seed);
    let g = h + 0.2;
    let rough = |p: V3| 0.07 * nz.at(v(p[0] * 2.2, p[1] * 2.2, p[2] * 2.2));
    let mossy = |p: V3| 0.09 * nm.at(p);
    // ---- rocky bank the steps are cut into (behind the landing and down both sides)
    for (x, y, rx, ry, rz) in [
        (0.5, 7.8, 6.5, 2.8, 3.6),
        (-5.6, 6.0, 2.0, 3.2, 3.0),
        (-5.4, 2.0, 1.6, 2.0, 1.8),
        (6.4, 2.4, 1.6, 1.8, 1.7),
        (6.6, 6.0, 1.6, 2.6, 3.1),
        (-2.5, 7.8, 2.6, 2.4, 4.2),
        (4.0, 7.9, 2.8, 2.2, 4.0),
    ] {
        f.add(
            Displace(Ellipsoid(v(x, y, g), v(rx, ry, rz), M3::ID), |p: V3| 0.3 * nz.at(v(p[0] * 1.3, p[1] * 1.3, p[2] * 1.3)), 0.35),
            0.4,
        );
    }
    // ---- stone steps: four treads of dressed blocks, then a landing
    let (dd, rise) = (1.9, 0.85);
    let y0s = (0..4).map(|j| -3.0 + dd * j as f64).collect::<Vec<_>>();
    let half_w = vec![4.8, 4.5, 4.3, 4.2];
    for j in 0..4 {
        let zt = g + rise * (j as f64 + 1.0);
        let y0 = y0s[j];
        let y1 = if j < 3 { y0 + dd + 0.4 } else { 8.6 };
        let xl = if j < 3 { -half_w[j] } else { -4.4 };
        let xr = if j < 3 { half_w[j] } else { 6.6 };
        let nb = if j % 2 == 0 { 3 } else { 2 };
        let cuts = sorted(&(0..nb - 1).map(|_| rng.uniform(0.3, 0.7)).collect::<Vec<_>>());
        let xs = [[vec![xl], cuts.iter().copied().map(|c| xl + (xr - xl) * c).collect::<Vec<_>>()].concat(), vec![xr]].concat();
        f.add(
            Cuboid(
                v((xl + xr) / 2.0, (y0 + 0.07 + y1) / 2.0, (zt - 0.07 + g - 0.6) / 2.0),
                v((xr - xl) / 2.0 - 0.07, (y1 - y0 - 0.07) / 2.0, (zt - 0.07 - (g - 0.6)) / 2.0),
                0.0,
                M3::ID,
            ),
            0.0,
        ); // solid core: the joints are only surface seams
        for b in 0..xs.len() - 1 {
            let dz = rng.uniform(-0.05, 0.05);
            let ctr = v((xs[b] + xs[b + 1]) / 2.0, (y0 + y1) / 2.0 + rng.uniform(-0.06, 0.06), (zt + dz + g - 0.6) / 2.0);
            let ext = v((xs[b + 1] - xs[b]) / 2.0 - 0.02, (y1 - y0) / 2.0, (zt + dz - (g - 0.6)) / 2.0);
            f.add(Displace(Cuboid(ctr, ext, 0.18, rot(0.0, 0.0, rng.uniform(-1.5, 1.5))), rough, 0.08), 0.03);
        }
    }
    // moss: cushions along the tread edges drooping over the risers, and in the back corners of the treads
    for j in 0..4 {
        let zt = g + rise * (j as f64 + 1.0);
        let y0 = y0s[j];
        let hw_j = half_w[j.min(2)];
        for xx in [-hw_j + 0.9 + rng.uniform(0.0, 0.4), hw_j - 0.9 - rng.uniform(0.0, 0.4), rng.uniform(-0.8, 0.8)] {
            if [1, 2].contains(&j) && xx.abs() < 3.3 {
                continue; // under the hihi
            }
            let w = rng.uniform(0.5, 0.9);
            f.add(Displace(Ellipsoid(v(xx, y0 + 0.3, zt + 0.02), v(w, 0.45, cfg.pick(0.22, 0.35)), M3::ID), mossy, 0.1), 0.12);
            f.add(Displace(Ellipsoid(v(xx + 0.1, y0 - 0.02, zt - 0.3), v(w * 0.7, cfg.pick(0.22, 0.35), 0.38), M3::ID), mossy, 0.1), 0.12);
        }
        if j < 3 {
            for sx in [-1.0, 1.0] {
                f.add(
                    Displace(Ellipsoid(v(sx * (half_w[j] - 0.7), y0 + dd - 0.05, zt + 0.1), v(0.8, 0.45, 0.35), M3::ID), mossy, 0.1),
                    0.15,
                );
            }
        }
    }
    // ---- the hokora shrine on the landing
    let z0 = g + rise * 4.0;
    let sh = v(3.9, 6.1, z0);
    f.add(Displace(Cuboid(sh + v(0.0, 0.0, 0.1), v(2.1, 1.8, 0.5), 0.12, M3::ID), rough, 0.08), 0.03); // stone plinth
    let bt = z0 + 0.6 + 2.6;
    f.add(Cuboid(v(sh[0], sh[1], (z0 + 0.3 + bt) / 2.0), v(1.5, 1.2, 1.45), 0.06, M3::ID), 0.03); // body
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            f.add(
                Tube::new(
                    &[v(sh[0] + sx * 1.5, sh[1] + sy * 1.2, z0 + 0.3), v(sh[0] + sx * 1.5, sh[1] + sy * 1.2, bt)],
                    &[0.3, 0.3],
                    false,
                ),
                0.03,
            ); // pillars
        }
    }
    f.add(Cuboid(v(sh[0], sh[1] - 1.55, z0 + 0.6), v(1.4, 0.35, 0.32), 0.05, M3::ID), 0.03); // front sill step
    if !cfg.fdm {
        // lattice doors
        for i in 0..5 {
            f.sub(Cuboid(v(sh[0] - 1.0 + 0.5 * i as f64, sh[1] - 1.2, (z0 + 0.6 + bt) / 2.0), v(0.07, 0.12, 1.05), 0.02, M3::ID), 0.01);
        }
        for i in 0..4 {
            f.sub(Cuboid(v(sh[0], sh[1] - 1.2, z0 + 1.2 + 0.5 * i as f64), v(1.1, 0.12, 0.07), 0.02, M3::ID), 0.01);
        }
        f.sub(Cuboid(v(sh[0], sh[1] - 1.2, (z0 + 0.6 + bt) / 2.0), v(0.06, 0.15, 1.15), 0.02, M3::ID), 0.01);
    }
    let ang: f64 = 38.0;
    let (ca, sa) = (ang.to_radians().cos(), ang.to_radians().sin());
    let run = 2.0;
    let ridge = v(sh[0], sh[1], bt + 0.15 + run * ang.to_radians().tan());
    let l = run / ca + 0.35;
    let t = cfg.pick(0.36, 0.45);
    let hw = 2.25;
    for s in [-1.0, 1.0] {
        // steep gable roof, the ridge along x
        let d = v(0.0, -s * ca, -sa);
        let nrm = v(0.0, -s * sa, ca);
        f.add(Cuboid(ridge + d * (l / 2.0 - 0.15) - nrm * t, v(hw, l / 2.0, t), 0.06, rot(s * ang, 0.0, 0.0)), 0.03);
    }
    f.add(Tube::new(&[ridge + v(-hw, 0.0, 0.0), ridge + v(hw, 0.0, 0.0)], &[0.32, 0.32], false), 0.04); // ridge beam
    for sx in [-1.0, 1.0] {
        // chigi: the bargeboards crossing above the ridge at both gable ends
        for s in [-1.0, 1.0] {
            let d = v(0.0, s * ca, sa);
            let pt = ridge + v(sx * (hw - 0.15), 0.0, 0.0);
            f.add(Cuboid(pt + d * 0.45, v(cfg.pick(0.32, 0.4), 1.0, 0.32), 0.06, rot(s * ang, 0.0, 0.0)), 0.02);
        }
    }
    for x in [-1.1, 0.0, 1.1] {
        // katsuogi logs across the ridge
        f.add(Tube::new(&[ridge + v(x, -0.55, 0.32), ridge + v(x, 0.55, 0.32)], &[cfg.pick(0.3, 0.5); 2], false), 0.05);
    }
    // suzu bell under the front eave on a twisted bell rope
    let bell = v(sh[0], sh[1] - 1.75, bt - 0.45);
    f.add(Tube::new(&[bell + v(0.0, 0.0, 0.3), v(sh[0], bell[1], bt + 0.55)], &[cfg.pick(0.3, 0.5); 2], false), 0.04);
    f.add(Sphere(bell, 0.55), 0.03);
    if !cfg.fdm {
        f.sub(Tube::new(&[bell + v(-0.6, -0.1, -0.1), bell + v(0.6, -0.1, -0.1)], &[0.08, 0.08], false), 0.01);
        // bell slit
    }
    let (rz0, rz1) = (bell[2] - 0.5, z0 + 0.35);
    let zz = linspace(rz0, rz1, 22).collect::<Vec<_>>();
    for ph in [0.0, PI] {
        // two twisted strands
        let qq = zz
            .iter()
            .copied()
            .map(|z| v(sh[0] + 0.2 * (ph + 9.0 * (rz0 - z)).cos(), bell[1] + 0.2 * (ph + 9.0 * (rz0 - z)).sin(), z))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &vec![cfg.pick(0.32, 0.4); qq.len()], false), 0.04);
    }
    f.add(Cone(v(sh[0], bell[1], z0 + 0.8), v(sh[0], bell[1], z0 + 0.15), 0.3, 0.45), 0.06); // tassel

    // ---- stone lantern (toro) beside the foot of the steps
    let sl = v(-6.6, -2.4, g);
    f.add(Displace(Cuboid(sl + v(0.0, 0.0, 0.2), v(1.2, 1.2, 0.55), 0.15, M3::ID), rough, 0.08), 0.05); // kiso
    f.add(Tube::new(&[sl + v(0.0, 0.0, 0.7), sl + v(0.0, 0.0, 2.7)], &[0.55, 0.5], false), 0.08); // sao
    for z in (if !cfg.fdm { &[1.0, 2.4][..] } else { &[][..] }).iter().copied() {
        f.add(Ring(sl + v(0.0, 0.0, z), v(0.0, 0.0, 1.0).unit(), 0.55, 0.12), 0.04);
    }
    f.add(Cuboid(sl + v(0.0, 0.0, 2.95), v(0.95, 0.95, cfg.pick(0.3, 0.47)), 0.1, M3::ID), 0.05); // chudai
    f.add(Cuboid(sl + v(0.0, 0.0, 3.8), v(0.75, 0.75, 0.6), 0.08, M3::ID), 0.05); // hibukuro
    for d in (if !cfg.fdm { &[[0.0, -1.0], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]][..] } else { &[][..] }).iter().copied() {
        f.sub(
            Cuboid(
                sl + v(d[0] * 0.7, d[1] * 0.7, 3.85),
                v(if d[0] == 0.0 { 0.35 } else { 0.2 }, if d[0] == 0.0 { 0.2 } else { 0.35 }, 0.33),
                0.05,
                M3::ID,
            ),
            0.02,
        );
    }
    let ez = cfg.pick(0.45, 0.95);
    let kasa = |p: V3| {
        let m = (p[0] - sl[0]).abs().max((p[1] - sl[1]).abs());
        let corner = (((p[0] - sl[0]).abs().min((p[1] - sl[1]).abs()) - 0.7) / 0.9).clamp(0.0, 1.0);
        let zb = sl[2] + 4.35 + 0.3 * corner;
        let hw_ = 1.6 + 0.2 * corner - 0.95 * ((p[2] - zb - ez) / 0.7).clamp(0.0, 1.0);
        (m - hw_).max((p[2] - (sl[2] + 5.45)).max(zb - p[2])) * 0.8
    };
    f.add(Func(kasa, sl + v(-2.2, -2.2, 3.9), sl + v(2.2, 2.2, 5.6)), 0.05); // kasa
    f.add(Sphere(sl + v(0.0, 0.0, 5.75), 0.45), 0.1); // hoju jewel
    f.add(Cone(sl + v(0.0, 0.0, 5.4), sl + v(0.0, 0.0, 6.35), 0.25, cfg.r_feature(0.15)), 0.1);
    for (dx, dy, z, w) in [(0.9, -0.9, 0.7, 0.6), (-0.8, 0.6, 0.72, 0.5), (0.4, 0.4, 5.25, 0.55)] {
        // moss on the lantern
        f.add(Displace(Ellipsoid(sl + v(dx, dy, z), v(w, w * 0.8, cfg.pick(0.22, 0.35)), M3::ID), mossy, 0.1), 0.12);
    }
    // ---- toppled offering box (saisen-bako) spilling coins
    let ob = v(6.4, -5.2, g + 0.8);
    let rb = rot(0.0, 70.0, 25.0);
    f.add(Cuboid(ob, v(1.4, 0.9, 0.9), 0.1, rb), 0.05);
    if !cfg.fdm {
        for i in 0..4 {
            // slatted top
            f.sub(Cuboid(ob + rb * v(-0.9 + 0.6 * i as f64, 0.0, 0.9), v(0.1, 0.7, 0.12), 0.03, rb), 0.01);
        }
    }
    for (dx, dy) in [(-1.2, -1.3), (-2.0, -0.5), (-0.4, -1.9), (-1.6, -2.1)] {
        f.add(Ellipsoid(ob + v(dx, dy, -0.72), v(0.4, 0.4, 0.32), M3::ID), 0.03);
        // spilt coins
    }
    // ---- the hihi, crouched on the steps: haunches on the third tread, feet gripping the edge of the first
    let bc = v(0.0, 1.0, g + 5.5);
    let rt = rot(25.0, 0.0, 0.0);
    let rad = v(2.6, 2.2, 2.8);
    f.add(Displace(Ellipsoid(bc, rad, rt), |p: V3| 0.15 * nz.at(v(p[0] * 2.0, p[1] * 2.0, p[2] * 2.0)), 0.2), 0.6);
    f.add(Ellipsoid(bc + v(0.0, -0.4, 2.0), v(2.3, 1.5, 1.1), M3::ID), 0.5); // shoulder hump
    f.add(Ellipsoid(v(0.0, -0.2, g + 2.45), v(2.6, 1.0, 0.8), M3::ID), 0.3); // belly fur draped onto the step
    f.add(Ellipsoid(v(0.0, 1.7, g + 2.6), v(2.3, 1.3, 0.6), M3::ID), 0.3); // haunches settled on the third step
    f.add(Ellipsoid(v(0.0, 3.3, g + 3.45), v(2.2, 0.9, 0.5), M3::ID), 0.3); // fur heaped on the landing behind
    for sx in [-1.0, 1.0] {
        // short bent legs, long gripping feet
        let hp = bc + v(sx * 1.7, 0.3, -1.9);
        let kn = v(sx * 2.7, -1.5, g + 4.3);
        let an = v(sx * 2.4, -2.0, g + 1.45);
        f.add(Tube::new(&[hp, kn], &[1.25, 0.85], false), 0.35);
        f.add(Tube::new(&[kn, an], &[0.85, 0.55], false), 0.25);
        f.add(Ellipsoid(v(an[0], -2.2, g + rise + 0.35), v(0.8, 1.0, 0.38), M3::ID), 0.2);
        for i in 0..4 {
            // toes curled over the step edge
            let tx = an[0] + sx * (-0.45 + 0.3 * i as f64);
            f.add(
                Tube::new(
                    &[v(tx, -2.9, g + rise + 0.35), v(tx, -3.2, g + rise + 0.1), v(tx, -3.15, g + rise - 0.25)],
                    &[cfg.pick(0.28, 0.48), cfg.pick(0.27, 0.47), cfg.pick(0.25, 0.46)],
                    false,
                ),
                0.06,
            );
        }
    }
    // arms: the left knuckle-walks on the first step, the right raises a fist gripping the torn rope
    let sh_l = bc + v(2.45, -0.9, 1.75);
    let el_l = v(4.5, -0.9, g + 4.3);
    let wr_l = v(4.6, -2.0, g + rise + 1.65);
    arm(&mut f, sh_l, el_l, wr_l, v(0.0, -1.0, 0.0), cfg, &mut rng);
    hand(&mut f, wr_l, v(0.0, -0.2, -1.0), v(0.0, -1.0, 0.2), cfg, v(0.95, 0.75, 0.5));
    let sh_r = bc + v(-2.45, -0.9, 1.75);
    let el_r = v(-4.6, -0.6, g + 6.3);
    let wr_r = v(-4.9, -2.1, g + 8.7);
    arm(&mut f, sh_r, el_r, wr_r, v(0.0, -1.0, 0.2), cfg, &mut rng);
    let a_r = v(0.0, -0.35, 1.0).unit();
    let b_r = (v(0.0, -1.0, 0.0) - a_r * v(0.0, -1.0, 0.0).dot(a_r)).unit();
    let grip = hand(&mut f, wr_r, a_r, b_r, cfg, v(0.95, 0.75, 0.5));
    let rp =
        spline(&[grip + v(1.0, 0.1, 0.0), grip, grip + v(-0.6, -1.2, -0.5), grip + v(-0.8, -1.8, -1.6), grip + v(-0.9, -2.0, -2.8)], 3);
    for ph in [0.0, PI] {
        // the broken shimenawa: two twisted straw strands
        let qq = rp
            .iter()
            .copied()
            .enumerate()
            .map(|(i, pt)| pt + v(0.0, 0.17 * (ph + 1.4 * i as f64).cos(), 0.17 * (ph + 1.4 * i as f64).sin()))
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &vec![cfg.pick(0.3, 0.42); qq.len()], false), 0.06);
    }
    let end = rp[rp.len() - 1];
    for i in 0..4 {
        // frayed straw end
        let a_ = i as f64 * PI / 2.0 + 0.4;
        f.add(Cone(end, end + v(0.3 * a_.cos(), 0.3 * a_.sin(), -0.75), cfg.pick(0.3, 0.42), cfg.pick(0.3, 0.47)), 0.04);
    }
    for pt in [rp[4], rp[7]] {
        for j in 0..3 {
            // zigzag shide streamers
            let q = pt + v(0.28 * (if j % 2 != 0 { 1.0 } else { -1.0 }), -0.25, -0.65 - 0.62 * j as f64);
            f.add(Cuboid(q, v(0.42, cfg.pick(0.3, 0.45), 0.32), 0.05, M3::ID), 0.02);
        }
    }
    // ---- the head: long baboon muzzle, upper lip flipped up over the eyes, gums and teeth bared, jaw dropped
    let hc = bc + v(0.0, -3.0, 3.1);
    f.add(Tube::new(&[bc + v(0.0, -1.0, 2.0), hc + v(0.0, 0.5, -0.4)], &[1.2, 1.0], false), 0.4); // thick neck
    f.add(Ellipsoid(hc, v(1.55, 1.5, 1.45), M3::ID), 0.35); // cranium
    let am = v(0.0, -1.0, 0.12).unit(); // head thrown back in the laugh
    let sx_ = v(1.0, 0.0, 0.0);
    let mut um = am.cross(sx_).unit(); // muzzle up
    if um[2] < 0.0 {
        um = -um;
    }
    let o = hc + v(0.0, -0.85, -0.45);
    let pt = |m: f64, s: f64, u: f64| o + am * m + sx_ * s + um * u;
    let fm = M3([sx_, am, um]);
    f.add(Tube::new(&[pt(0.0, 0.0, 0.0), pt(3.0, 0.0, 0.0)], &[1.1, 0.78], false), 0.35); // long muzzle
    f.add(Ellipsoid(pt(3.62, 0.0, 0.15), v(0.62, 0.26, 0.5), fm), 0.1); // flat nose pad
    for s in [-1.0, 1.0] {
        f.sub(Sphere(pt(3.9, s * 0.22, 0.2), cfg.pick(0.15, 0.2)), 0.03); // nostrils
        if !cfg.fdm {
            f.sub(Tube::new(&[pt(0.9, s * 0.95, 0.2), pt(2.4, s * 0.7, 0.15)], &[0.09, 0.07], false), 0.02);
            // muzzle ridge groove
        }
        f.add(Ellipsoid(hc + v(s * 1.45, 0.25, 0.2), v(cfg.pick(0.25, 0.4), 0.42, 0.52), M3::ID), 0.1);
        // small ears
    }
    // the upper lip flipped up: a fat fold lying back along the muzzle and rolled over the eyes
    f.add(Ellipsoid(pt(1.4, 0.0, 0.75), v(1.2, 1.55, 0.42), fm), 0.2);
    let rim = linspace(-1.35, 1.35, 9)
        .map(|tt| hc + v(1.35 * tt.sin(), -1.3 + 0.55 * (1.0 - tt.cos()), 0.3 + 0.22 * tt.cos()))
        .collect::<Vec<_>>();
    f.add(Tube::new(&rim, &[0.4, 0.46, 0.5, 0.52, 0.52, 0.52, 0.5, 0.46, 0.4], false), 0.15); // rolled rim covering the eyes
    let rim2 =
        linspace(-1.3, 1.3, 9).map(|tt| pt(0.75 + 0.35 * (1.0 - tt.cos()), 1.2 * tt.sin(), 1.05 + 0.1 * tt.cos())).collect::<Vec<_>>();
    f.add(Tube::new(&rim2, &vec![0.34; 9], false), 0.1); // the inner edge of the lip, turned out

    // lower jaw dropped open
    let jd = cfg.pick(48.0, 60.0);
    let (cj, sj) = (jd.to_radians().cos(), jd.to_radians().sin());
    let bj = am * cj - um * sj;
    let ubj = am * sj + um * cj;
    let fj = M3([sx_, bj, ubj]);
    let j0 = pt(0.2, 0.0, -0.55);
    f.add(Tube::new(&[j0, j0 + bj * 2.7], &[0.8, 0.52], false), 0.3);
    f.add(Ellipsoid(j0 + bj * 2.7 - ubj * 0.1, v(0.55, 0.36, 0.38), fj), 0.15); // chin
    f.sub(Ellipsoid(pt(1.95, 0.0, -1.15), v(0.62, 1.8, 0.66), M3([sx_, (am * 0.8 - um * 0.2).unit(), (um * 0.8 + am * 0.2).unit()])), 0.08); // gaping mouth
    if !cfg.fdm {
        f.add(Ellipsoid(j0 + bj * 1.4 + ubj * 0.3, v(0.42, 0.9, 0.22), fj), 0.08);
        // tongue
    }
    // bared upper gums and a U of teeth along the upper jaw; long fangs at the corners
    let uu = linspace(-1.45, 1.45, 11).map(|tt| pt(1.0 + 1.75 * tt.cos().sqrt(), 0.62 * tt.sin(), -0.55)).collect::<Vec<_>>();
    f.add(Tube::new(&uu, &vec![cfg.pick(0.27, 0.42); uu.len()], false), 0.08); // gum ridge
    for tt in linspace(-0.95, 0.95, 5) {
        let tp = pt(1.0 + 1.85 * tt.cos().sqrt(), 0.62 * tt.sin(), -0.62);
        f.add(Cone(tp, tp - um * 0.55 + am * 0.05, cfg.pick(0.31, 0.38), cfg.pick(0.27, 0.34)), 0.02);
        // upper teeth
    }
    for s in [-1.0, 1.0] {
        let fb = pt(2.05, s * 0.6, -0.6);
        f.add(Cone(fb, fb - um * 0.9 + am * 0.15, cfg.pick(0.34, 0.42), cfg.pick(0.27, 0.34)), 0.03); // long upper fangs
        let lb = j0 + bj * 2.0 + ubj * 0.35 + sx_ * s * 0.42;
        f.add(Cone(lb, lb + ubj * 0.5, cfg.pick(0.32, 0.4), cfg.pick(0.27, 0.34)), 0.03);
        // lower fangs
    }
    for tt in linspace(-0.7, 0.7, 3).filter(|_| !cfg.fdm) {
        let lt = j0 + bj * (2.15 + 0.2 * tt.cos()) + ubj * 0.35 + sx_ * 0.3 * tt.sin();
        f.add(Cone(lt, lt + ubj * 0.4, cfg.pick(0.3, 0.36), cfg.pick(0.27, 0.33)), 0.02);
        // lower teeth
    }
    // ---- the shaggy coat: five layered rows of fur locks, longer and wilder toward the hem
    let mut rngc = Rng::new(seed + 11);
    for (row, el) in [62.0, 38.0, 14.0, -10.0, -34.0].into_iter().enumerate() {
        let nl = 18;
        for j in 0..nl {
            let a = (j as f64 + 0.5 * (row % 2) as f64 + rngc.uniform(-0.2, 0.2)) * 2.0 * PI / nl as f64;
            if row == 4 && a.sin() < -0.5 {
                continue; // leave the belly front clear above the step
            }
            let (ce, se) = (f64::to_radians(el).cos(), f64::to_radians(el).sin());
            let dr = v(ce * a.cos(), ce * a.sin(), se);
            let p0 = bc + rt * (dr.zip(rad, |a, b| a * b) * 0.92);
            let outw = v(a.cos(), a.sin(), 0.0).unit();
            let lf = 1.1 + 0.3 * row as f64 + rngc.uniform(0.0, 1.1);
            let wob = V3(std::array::from_fn(|_| rngc.normal(0.0, 0.22)));
            let r0 = cfg.pick(rngc.uniform(0.38, 0.62), rngc.uniform(0.52, 0.66));
            let qq = spline(
                &[
                    p0,
                    p0 + outw * 0.35 + v(0.0, 0.0, -lf * 0.5) + wob,
                    p0 + outw * (0.45 + 0.1 * row as f64) + v(0.0, 0.1, -lf) + wob * 1.6,
                ],
                2,
            );
            f.add(Tube::new(&qq, &linspace(r0, cfg.pick(0.3, 0.47), qq.len()).collect::<Vec<_>>(), false), 0.15);
        }
    }
    for j in 0..24 {
        // long mane from the crown and cheeks, falling over the shoulders and down the back
        let a = (-130.0 + 260.0 * j as f64 / 23.0).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let pt = hc + d * 1.1 + v(0.0, 0.25, 0.8 - 0.4 * a.sin().abs());
        let side = a.sin().abs() > 0.65;
        let lm = 3.4 + 0.9 * rngc.unit();
        let drop = v(d[0] * (if side { 1.9 } else { 0.9 }), 0.9 + (if side { 0.0 } else { 1.0 }), -lm);
        let qq = spline(
            &[
                pt,
                pt + d * 0.6 + v(0.0, 0.3, 0.1) + V3(std::array::from_fn(|_| rngc.normal(0.0, 0.12))),
                pt + drop * 0.55 + V3(std::array::from_fn(|_| rngc.normal(0.0, 0.18))),
                pt + drop + V3(std::array::from_fn(|_| rngc.normal(0.0, 0.2))),
            ],
            3,
        );
        f.add(Tube::new(&qq, &linspace(cfg.pick(0.5, 0.58), cfg.pick(0.3, 0.47), qq.len()).collect::<Vec<_>>(), false), 0.15);
    }
    for s in [-1.0, 1.0] {
        // cheek tufts swept back from the muzzle
        for i in 0..3 {
            let pt = hc + v(s * 1.3, -0.6 + 0.2 * i as f64, -0.6 - 0.35 * i as f64);
            f.add(
                Tube::new(
                    &spline(&[pt, pt + v(s * 0.6, 0.6, -0.3), pt + v(s * 0.9, 1.4, -0.9)], 2),
                    &linspace(cfg.pick(0.38, 0.52), cfg.pick(0.3, 0.47), 5).collect::<Vec<_>>(),
                    false,
                ),
                0.12,
            );
        }
    }
    let head_top = hc[2] + 2.0 - h; // -> info
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    // ---- clip to the base
    f.map(|p, d| d.max(h - 0.6 - p[2]));
    f.map(|p, d| d.max((p[0] * p[0] + p[1] * p[1]).sqrt() - (r_top - 0.3)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let mut m = f.to_solid()?;
    let parts = m.decompose();
    if parts.len() > 1 {
        let mut big = parts.iter().filter(|&pt| pt.volume() > 1.0).collect::<Vec<_>>();
        m = big[0].clone();
        for pt in &mut big[1..] {
            m = m.union(pt);
        }
    }
    let base = textured_base(DIAM, Style::Rocky, seed, cfg)?;
    let solid = base.union(&m);
    Ok(Built { pieces: vec![("", solid)], info: vec![("head_top", head_top)] })
}
