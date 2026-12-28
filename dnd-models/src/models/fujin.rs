//! Fujin, Medium, 25 mm base: the wind god of Japanese myth, a wild, demon-like green deity who carries the winds in a
//! great bag slung over his shoulders and lets them loose across the world, the partner of the thunder god Raijin
//! (`raijin`). He lunges forward on a billowing cloud, grinning fiercely, his right fist flung high and his left held
//! out low, each gripping a tied end of his huge, taut wind bag which arcs behind and over his head; the wind streams
//! his hair, scarf and tiger-skin loincloth out behind him. He is turned 12 degrees toward the viewer's right, so set
//! beside Raijin (turned toward the viewer's left) with Fujin on the left the pair face each other.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::rot;
use crate::geom::{M3, UP, V3, frame, linspace, v};
use crate::kits::common::arclen;
use crate::kits::common::over;
use crate::kits::parts::{Panel, membrane, polyline};
use crate::kits::undead::spline;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::LazyLock;

const TURN: f64 = 12.0;
static WIND: LazyLock<V3> = LazyLock::new(|| v(0.62, 0.72, 0.3) / v(0.62, 0.72, 0.3).len());
/// Local-to-world rotation with local x along d (local z as near `up` as it can be).
fn turned(d: V3, up: V3) -> M3 {
    let (u, vv, w) = frame(d, up);
    M3([w, u, vv])
}

/// A streaming scarf end: a ribbon that ripples (the centre line waves along its normal) and twists a little,
/// narrowing toward the tip, with two soft fold ridges running along it.
fn scarf(cfg: &Cfg, f: &mut Field, pts: &[V3], up: V3, w0: f64, w1: f64, t: f64, phase: f64, n: usize) {
    let cc = spline(pts, n);
    let m = cc.len();
    let (mut cs, mut wss, mut ws) = (Vec::new(), Vec::new(), Vec::new());
    for (i, c) in cc.iter().copied().enumerate() {
        let u = i as f64 / (m as f64 - 1.0);
        let tt = (cc[(i + 1).min(m - 1)] - cc[i.saturating_sub(1)]).unit();
        let wd = tt.cross(up.cross(tt)).unit();
        let nn = tt.cross(wd);
        let tw = 0.5 * (phase + 4.0 * u).sin();
        let wd = wd * tw.cos() + nn * tw.sin();
        let nn = tt.cross(wd);
        cs.push(c + nn * 0.35 * (phase + 9.0 * u).sin() * (3.0 * u).min(1.0));
        wss.push(wd);
        ws.push(w0 + (w1 - w0) * u);
    }
    let aa =
        polyline(&cs.iter().copied().zip(wss.iter().copied()).enumerate().map(|(i, (c, w))| c - w * ws[i]).collect::<Vec<_>>());
    let bb =
        polyline(&cs.iter().copied().zip(wss.iter().copied()).enumerate().map(|(i, (c, w))| c + w * ws[i]).collect::<Vec<_>>());
    for o in membrane(aa, bb, Panel { t: t, nu: 2 * m, nv: 2, hint: up, k: 0.04, ..Panel::default() }) {
        f.add(o.prim, o.k);
    }
    for s in [-0.45, 0.4] {
        // fold ridges along the cloth
        let qq = (1..m - 1)
            .map(|i| cs[i] + wss[i] * s * ws[i] + (cs[i + 1] - cs[i - 1]).unit().cross(wss[i]) * t * 0.25)
            .collect::<Vec<_>>();
        f.add(Tube::new(&qq, &vec![cfg.pick(0.26, 0.34); qq.len()], false), 0.1);
    }
}

/// A Japanese cloud scroll: a tapering coil curling inward in the plane of u and Z (seen face on from outside),
/// raised on a round backing lobe, the outer end starting at the bottom, in the cloud.
fn scroll(f: &mut Field, c: V3, u: V3, r0: f64, turns: f64, ra: f64, rb: f64, hand: f64) {
    let u = u.unit();
    let vv = v(0.0, 0.0, 1.0);
    let o = vv.cross(u); // out of the scroll's face
    let th = linspace(-0.5 * PI, -0.5 * PI + hand * turns * 2.0 * PI, (28.0 * turns) as usize).collect::<Vec<_>>();
    let span = (th[th.len() - 1] - th[0]).abs();
    let pp = th
        .iter()
        .copied()
        .map(|a| c + (u * a.cos() + vv * a.sin()) * (r0 * (1.0 - 0.68 * (a - th[0]).abs() / span)))
        .collect::<Vec<_>>();
    f.add(Ellipsoid(c - o * 0.35, v(r0 * 1.02, r0 * 1.02, 0.75), M3([u, vv, o])), 0.3);
    f.add(
        Tube::new(
            &pp.iter().copied().map(|p| p + o * 0.25).collect::<Vec<_>>(),
            &linspace(ra, rb, pp.len()).collect::<Vec<_>>(),
            false,
        ),
        0.08,
    );
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 9999;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 23.5), cfg.vox(cfg.pick(0.08, 0.086)));
    let mut rng = Rng::new(seed);
    let gg = hh + 0.2;
    // a low cloud of smooth, lobed billows
    f.add(Ellipsoid(v(0.0, 0.6, gg + 0.9), v(7.6, 6.6, 2.0), M3::ID), 0.5);
    for j in 0..11 {
        let a = j as f64 * 2.0 * PI / 11.0 + rng.uniform(-0.15, 0.15);
        let r = rng.uniform(4.6, 6.2);
        let p = v(r * a.cos(), 0.6 + r * a.sin() * 0.85, gg + rng.uniform(1.1, 1.8));
        f.add(Sphere(p, rng.uniform(1.6, 2.0)), 0.5);
    }
    for (p, r) in [
        (v(0.0, 0.0, gg + 2.0), 2.6),
        (v(-2.4, -2.4, gg + 1.8), 2.1),
        (v(2.6, 3.2, gg + 1.8), 2.1),
        (v(2.6, -1.0, gg + 1.6), 1.9),
        (v(-2.8, 2.0, gg + 1.7), 2.0),
    ] {
        f.add(Sphere(p, r), 0.6);
    }
    // curling cloud scrolls round the rim, alternating curl direction
    for (j, [a, s]) in
        [[-100.0_f64, 1.0_f64], [-30.0, -1.0], [40.0, 1.0], [120.0, -1.0], [200.0, 1.0], [260.0, -1.0]].into_iter().enumerate()
    {
        let a = a.to_radians();
        let d = v(a.cos(), a.sin() * 0.85, 0.0);
        let c = v(0.0, 0.6, 0.0) + d * (6.9 + 0.3 * (j % 2) as f64) + v(0.0, 0.0, gg + 1.75);
        let tng = v(a.sin(), -a.cos(), 0.0); // so the scroll's face looks outward
        scroll(&mut f, c, tng, 1.6, 1.6, cfg.pick(0.55, 0.6), cfg.pick(0.36, 0.5), s);
    }
    // two smaller scrolls curling up out of the cloud top, either side of him
    for (x, y, s) in [(-4.6, 0.6, -1.0), (4.4, -1.6, 1.0)] {
        scroll(&mut f, v(x, y, gg + 3.5), v(1.0, -0.3 * s, 0.0), 1.1, 1.4, cfg.pick(0.45, 0.55), cfg.pick(0.32, 0.5), s);
    }
    let zf = gg + 3.0; // cloud top under his feet
    // muscular body in a forward lunge
    let pp = v(0.1, 0.5, zf + 5.4); // pelvis
    // hip, knee, ankle, toe direction
    let legs = [
        [pp + v(-1.0, -0.2, -0.2), v(-2.1, -2.6, zf + 3.6), v(-2.3, -2.9, zf + 0.75), v(-0.2, -1.0, 0.0).unit()],
        [pp + v(1.0, 0.2, -0.2), v(1.9, 2.4, zf + 2.7), v(2.3, 4.4, zf + 1.0), v(0.1, -0.5, -0.6).unit()],
    ];
    for [hp, kn, an, td] in legs.iter().copied() {
        f.add(Tube::new(&[hp, (hp + kn) / 2.0 + v(0.0, 0.0, 0.1), kn], &[1.35, 1.2, 0.85], false), 0.35); // thigh
        // quadriceps
        f.add(Ellipsoid((hp + kn) / 2.0 + v(0.0, -0.45, 0.25), v(1.3, 0.95, 0.8), turned(kn - hp, v(0.0, 0.0, 1.0))), 0.3);
        let calf = kn + (an - kn) * 0.33;
        f.add(Tube::new(&[kn, calf, an], &[0.85, 0.9, 0.5], false), 0.25); // shin
        f.add(Ellipsoid(calf + v(0.0, 0.45, 0.1), v(1.0, 0.75, 0.6), turned(an - kn, v(0.0, 0.0, 1.0))), 0.25); // calf
        f.add(Sphere(kn + v(0.0, -0.35, 0.0), 0.72), 0.25); // kneecap
        f.add(Ring(an + (kn - an).unit() * 0.35, (kn - an).unit(), 0.55, cfg.r_feature(0.18)), 0.06); // anklet
        if td[2] > -0.2 {
            // front foot planted flat
            let ft = an + v(0.0, 0.0, -0.35) + td * 0.9;
            f.add(Ellipsoid(ft, v(1.35, 0.7, 0.45), turned(td, v(0.0, 0.0, 1.0))), 0.2);
            for t in [-0.42, 0.0, 0.42] {
                // toes
                f.add(Sphere(ft + td * 1.15 + v(t, 0.0, -0.05), 0.3), 0.12);
            }
        } else {
            // back foot pushing off the toes
            f.add(Tube::new(&[an, an + td * 1.2, an + td * 1.2 + v(0.0, -0.6, -0.5)], &[0.55, 0.45, 0.4], false), 0.2);
        }
    }
    let tt = v(-0.3, -0.5, zf + 8.6); // chest, leaning forward
    f.add(Tube::new(&[pp + v(0.0, 0.0, 0.3), tt + v(0.0, 0.3, -1.0)], &[1.65, 1.6], false), 0.6); // waist
    f.add(Ellipsoid(tt, v(2.35, 1.6, 1.9), rot(12.0, 0.0, 0.0)), 0.6);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(tt + v(sx * 0.95, -1.3, 0.45), v(1.0, 0.45, 0.75), M3::ID), 0.3); // pecs
        f.add(Ellipsoid(tt + v(sx * 1.4, 0.9, 0.6), v(0.9, 0.5, 1.1), M3::ID), 0.4); // lats
    }
    for z in [-0.6, -1.3, -2.0] {
        for sx in [-1.0, 1.0] {
            f.add(Ellipsoid(tt + v(sx * 0.42, -1.35 - 0.06 * z, z), v(0.42, 0.3, 0.28), M3::ID), 0.15); // abs
        }
    }
    f.add(Ellipsoid(tt + v(0.0, 0.2, 1.5), v(1.6, 1.0, 0.6), M3::ID), 0.5); // trapezius
    // tiger-skin kilt: a flared wrap with wavy tapering stripes and ragged flaps lifting in the wind
    let (ka, kb) = (pp + v(0.0, 0.0, 1.0), pp + v(0.0, -0.2, -0.9));
    let kilt = Cone(ka, kb, 1.75, 2.05);
    f.add(&kilt, 0.15);
    f.add(Ring(ka + v(0.0, 0.0, -0.05), UP, 1.75, cfg.r_feature(0.3)), 0.1); // belt cord
    let stripes = |p: V3| {
        let (dx, dy, dz) = (p[0] - pp[0], p[1] - pp[1], p[2] - pp[2]);
        let phi = dy.atan2(dx);
        let zz = ((dz + 0.9) / 1.9).clamp(0.0, 1.0); // 0 at the hem, 1 at the belt
        let s = (7.0 * phi + 1.6 * (3.0 * dz).sin() + 0.8 * dz).sin();
        let width = 0.55 + 0.4 * (2.0 * zz - 1.0).abs(); // stripes taper toward hem and belt
        let band = (width - s) * 0.45;
        let shell = kilt.at(p).abs() - 0.22;
        let lim = (-0.85 - dz).max(dz - 0.75);
        band.max(shell).max(lim)
    };
    let (klo, khi) = kilt.bbox();
    f.sub(Func(stripes, klo - V3::splat(0.1), khi + V3::splat(0.1)), 0.05);
    for a in [-0.9_f64, -0.2, 0.5, 1.6, 2.6] {
        // ragged flaps lifting in the gale
        let d = v(a.cos(), a.sin(), 0.0);
        let b0 = pp + d * 1.7 + v(0.0, 0.0, -0.6);
        let ll = if d.dot(*WIND) > 0.3 { 1.6 } else { 1.1 };
        let tip = b0 + (d * 0.6 + *WIND * 0.9 + v(0.0, 0.0, -0.9)).unit() * ll;
        f.add(Ellipsoid((b0 + tip) / 2.0, v(ll / 2.0 + 0.2, 0.7, cfg.pick(0.34, 0.45)), turned(tip - b0, d)), 0.15);
    }
    // arms: the right fist flung high, the left held out low, each gripping a tied end of the bag
    let hc = v(-0.45, -1.4, zf + 11.5);
    let (sh_r, sh_l) = (tt + v(-2.4, 0.15, 1.15), tt + v(2.35, 0.2, 1.0));
    let (f_r, f_l) = (v(-4.5, -0.2, zf + 14.0), v(5.4, -0.2, zf + 10.6));
    for [sh, el, fs] in [[sh_r, v(-4.6, -0.9, zf + 11.4), f_r], [sh_l, v(4.6, -0.6, zf + 8.6), f_l]] {
        f.add(Sphere(sh, 1.05), 0.4); // deltoid
        f.add(Tube::new(&[sh, el], &[1.0, 0.75], false), 0.3);
        // biceps
        f.add(Ellipsoid(sh + (el - sh) * 0.5 + v(0.0, -0.35, 0.0), v(1.05, 0.62, 0.62), turned(el - sh, v(0.0, 0.0, 1.0))), 0.25);
        f.add(Tube::new(&[el, el + (fs - el) * 0.4, fs], &[0.75, 0.78, 0.55], false), 0.25); // forearm
        f.add(Ring(fs + (el - fs).unit() * 0.75, (el - fs).unit(), 0.55, cfg.r_feature(0.18)), 0.06); // bracelet
    }
    // the wind bag: a smooth, taut sack arcing behind and over his head between the two fists
    let bag = spline(
        &[
            f_r + v(0.0, 0.3, 0.2),
            v(-4.3, 2.3, zf + 15.5),
            v(-0.6, 3.6, zf + 16.1),
            v(3.4, 3.2, zf + 15.0),
            v(5.6, 1.4, zf + 12.0),
            f_l + v(0.1, 0.2, 0.0),
        ],
        14,
    );
    let nb = bag.len();
    let cum = arclen(&bag);
    let rad = cum
        .iter()
        .map(|c| c / cum[nb - 1])
        .map(|x| 0.6 + 2.0 * (PI * ((x - 0.06) / 0.88).max(0.0).min(1.0)).sin().powf(0.45))
        .collect::<Vec<_>>();
    f.add(Tube::new(&bag, &rad, true), 0.3);
    for first in [true, false] {
        let at = |i: usize| if first { i } else { nb - 1 - i };
        let e = bag[at(0)];
        let ax = (bag[at(0)] - bag[at(3)]).unit(); // out of the mouth
        let fr = turned(ax, v(0.0, 0.0, 1.0));
        f.add(Sphere(e - ax * 0.15, 0.95), 0.2); // fist round the gathered neck
        for o in [0.32, 0.0, -0.32] {
            f.add(Ellipsoid(e - ax * 0.15 + fr.0[1] * o - fr.0[2] * 0.8, v(0.3, 0.22, 0.25), fr), 0.08); // knuckles
        }
        f.add(Tube::new(&[e, e + ax * 1.0], &[0.55, 0.5], false), 0.12); // neck past the fist
        for o in [0.55, 0.85] {
            f.add(Ring(e + ax * o, ax.unit(), 0.55, cfg.r_feature(0.16)), 0.04); // double tie cord
        }
        let mo = e + ax * 1.15;
        for j in 0..8 {
            // flared frill of fluttering cloth past the tie
            let a = j as f64 * 2.0 * PI / 8.0 + 0.2;
            let rd = fr.0[1] * a.cos() + fr.0[2] * a.sin();
            let dj = (ax * (1.0 + 0.25 * (3.0 * a).sin()) + rd * 0.9 + *WIND * 0.35).unit();
            let ll = 1.0 + 0.25 * (2.0 * a + 1.0).sin();
            f.add(Ellipsoid(mo + dj * ll * 0.5, v(ll * 0.55, cfg.pick(0.33, 0.45), 0.42), turned(dj, dj.cross(rd))), 0.12);
        }
        for j in 0..7 {
            // gathered pleats fanning from the tie into the swelling sack
            let a = j as f64 * 2.0 * PI / 7.0;
            let rd = fr.0[1] * a.cos() + fr.0[2] * a.sin();
            let qq = (2..24).step_by(2).map(|i| bag[at(i)] + rd * (rad[at(i)] * 0.93)).collect::<Vec<_>>();
            f.add(Tube::new(&qq, &linspace(0.3, 0.12, qq.len()).collect::<Vec<_>>(), false), 0.18);
        }
    }
    // a gust curling out of the left mouth
    let ax = (bag[bag.len() - 1] - bag[bag.len() - 4]).unit();
    let g0 = bag[bag.len() - 1] + ax * 1.4;
    let gp = vec![
        g0,
        g0 + v(0.7, -0.4, -0.6),
        g0 + v(0.9, -0.2, -1.8),
        g0 + v(0.3, 0.5, -2.4),
        g0 + v(-0.2, 0.5, -1.8),
        g0 + v(0.15, 0.2, -1.4),
    ];
    let g2 = spline(&gp, 5);
    f.add(Tube::new(&g2, &linspace(cfg.pick(0.6, 0.65), cfg.pick(0.36, 0.5), g2.len()).collect::<Vec<_>>(), false), 0.15);
    // the scarf: looped behind his neck, both ends streaming in the gale
    let nk = tt + v(0.0, 0.0, 1.9);
    f.add(Ring(nk, v(0.05, 0.25, 1.0).unit(), 1.35, 0.42), 0.25);
    scarf(
        cfg,
        &mut f,
        &[nk + v(1.1, 0.6, 0.0), nk + v(2.6, 2.0, -0.5), nk + v(4.0, 3.6, 0.3), nk + v(5.6, 4.8, -0.6), nk + v(7.0, 5.4, 0.2)],
        v(0.0, 0.0, 1.0),
        0.95,
        0.6,
        cfg.pick(0.75, 0.95),
        0.4,
        5,
    );
    scarf(
        cfg,
        &mut f,
        &[
            nk + v(-0.9, 0.9, -0.3),
            nk + v(0.0, 2.6, -1.6),
            nk + v(1.6, 4.2, -2.6),
            nk + v(3.2, 5.6, -2.2),
            nk + v(4.4, 6.6, -3.0),
        ],
        v(0.0, 0.0, 1.0),
        0.9,
        0.55,
        cfg.pick(0.75, 0.95),
        2.0,
        5,
    );
    // the head: wind-blown hair, small horns, heavy brow, bulging eyes, broad nose, fanged grin
    f.add(Tube::new(&[nk + v(0.0, 0.1, -0.2), hc + v(0.0, 0.4, -0.9)], &[0.95, 0.85], false), 0.4);
    f.add(Ellipsoid(hc, v(1.45, 1.4, 1.55), M3::ID), 0.3);
    f.add(Ellipsoid(hc + v(0.0, -0.55, -0.95), v(1.15, 0.9, 0.6), M3::ID), 0.35); // heavy jaw
    f.add(Ellipsoid(hc + v(0.0, -1.2, 0.55), v(1.25, 0.45, 0.32), M3::ID), 0.15); // brow ridge
    for sx in [-1.0, 1.0] {
        let e = hc + v(sx * 0.55, -1.3, 0.15);
        f.add(Sphere(e, 0.38), 0.03); // bulging eyes
        f.sub(Sphere(e + v(0.0, -0.31, 0.0), 0.17), 0.02); // pupils
        f.add(Cone(hc + v(sx * 0.55, -0.4, 1.25), hc + v(sx * 0.8, -0.15, 2.1), 0.33, cfg.r_feature(0.15)), 0.03); // horns
        // fangs
        f.add(
            Cone(hc + v(sx * 0.55, -1.38, -0.8), hc + v(sx * 0.6, -1.42, -0.25), cfg.pick(0.22, 0.26), cfg.r_feature(0.12)),
            0.02,
        );
        f.add(Ellipsoid(hc + v(sx * 1.35, -0.2, 0.15), v(0.25, 0.4, 0.55), M3::ID), 0.1); // ears
    }
    f.add(Cone(hc + v(0.0, -1.35, 0.15), hc + v(0.0, -1.75, -0.3), 0.38, 0.5), 0.12); // broad nose
    f.sub(Ellipsoid(hc + v(0.0, -1.3, -0.68), v(0.85, 0.35, 0.24), M3::ID), 0.04); // grin
    for j in 0..15 {
        // wild hair blown back in the gale
        let a = (-150.0 + 300.0 * j as f64 / 14.0).to_radians();
        let d = v(a.sin(), a.cos(), 0.0);
        let p = hc + d * 1.0 + v(0.0, 0.25, 0.75 + 0.15 * a.cos());
        let ll = 1.9 + 0.5 * (2.3 * j as f64).cos();
        let tip = p + (*WIND * 1.0 + d * 0.35 + v(0.0, 0.0, 0.15 * (j as f64).sin())).unit() * ll;
        let mid = (p + tip) / 2.0 + v(0.0, 0.0, 0.25 * (1.7 * j as f64).sin());
        f.add(Tube::new(&[p, mid, tip], &[0.48, 0.36, cfg.r_feature(0.22)], false), 0.12);
    }
    let head_top = bag
        .iter()
        .copied()
        .zip(rad.iter().copied())
        .map(|(q, r)| q[2] + r)
        .collect::<Vec<_>>()
        .iter()
        .copied()
        .fold(f64::MIN, f64::max)
        - hh;
    // FDM: grow everything so thin cloth and coils hold two lines; then clip to the base
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let m = m.rotate(0.0, 0.0, TURN); // face toward the viewer's right, toward Raijin
    let base = textured_base(25.0, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
