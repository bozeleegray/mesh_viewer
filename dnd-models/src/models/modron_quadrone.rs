//! Modron Quadrone (#1067), Medium, 25 mm base: the archer and field officer of the clockwork servants of Mechanus, a cube
//! with a face on every side, four arms and four legs. It works two bows at once: one shoots level, the other in a high arc.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, UP, V3, interp, linspace, modulo, rot, v};
use crate::kits::modron::{GEAR_TOP, bolts, disc, floor_gear, foot, hand, tube_limb};
use crate::kits::monster::num::one_piece;
use crate::sdf::{Cone, Cuboid, Field, Func, Local, Op, Ring, Sphere, Tube, add, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const HC: f64 = 4.2;
const CORNERS: [f64; 4] = [45.0, 135.0, 225.0, 315.0];
fn az(deg: f64) -> V3 {
    let t = deg.to_radians();
    v(t.sin(), -t.cos(), 0.0)
}

fn body_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    let dep = cfg.pick(0.34, 0.3);
    let bb2 = *bb;
    let shell = move |p: V3| {
        let d = v(p[0] - bb2.c[0], p[1] - bb2.c[1], p[2] - bb2.c[2]);
        let V3([x, y, z]) = bb2.r.inv(d).abs();
        let w = HC - 0.95; // panels are sunk between the posts
        let fx = x - HC + ((w - y).min(w - z) / 0.14).clamp(0.0, 1.0) * dep;
        let fy = y - HC + ((w - x).min(w - z) / 0.14).clamp(0.0, 1.0) * dep;
        let q = smax(smax(fx, fy, 0.2), z - HC, 0.25);
        q.max((x + y - (2.0 * HC) + 0.7) * 0.7071) * 0.95
    };
    let e = HC * 1.75 + 0.3;
    o.push(add(Func(shell, bb.c - V3::splat(e), bb.c + V3::splat(e)), 0.0));
    let (rv, m) = (cfg.pick(0.31, 0.62), HC - 0.5);
    for a in [0.0, 90.0, 180.0, 270.0] {
        let (n, s) = (az(a), UP.cross(az(a)));
        for t in linspace(-m + 0.5, m - 0.5, (cfg.pick(7.0, 4.0)) as usize) {
            for z in [-m, m] {
                if !(a == 0.0 && z > 0.0 && t.abs() < 2.2) {
                    // room for the rank plate
                    o.push(add(bb.sphere(n * HC + s * t + UP * z, rv), 0.03));
                }
            }
        }
        for z in linspace(-m + 1.0, m - 1.0, (cfg.pick(5.0, 3.0)) as usize) {
            for sg in [-1.0, 1.0] {
                o.push(add(bb.sphere(n * HC + s * sg * (m - 0.12) + UP * z, rv), 0.03));
            }
        }
    }
    // rank plate with four strokes
    let (pp, w) = (bb.p(v(0.0, -HC - 0.12, m)), cfg.pick(1.75, 2.35));
    o.push(add(Cuboid(pp, v(w, 0.42, 0.72), 0.1, bb.r), 0.04));
    for x in linspace(-1.0, 1.0, 4).map(|tt| tt * cfg.pick(1.17, 1.65)).collect::<Vec<_>>() {
        o.push(sub(Cuboid(pp + bb.r * v(x, -0.45, 0.0), v(cfg.pick(0.17, 0.24), 0.26, 0.45), 0.02, bb.r), 0.02));
    }
}

/// Eye, lid and mouth of the side at azimuth a. lid_drop: height of the lid's edge above the eye's middle.
fn face_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, a: f64, lid_drop: f64, look: &[f64]) {
    let ff = bb.r * rot(0.0, 0.0, a); // x across, -y out, z up
    let (nn, ss, uu) = (-ff.0[1], ff.0[0], ff.0[2]);
    let on = |x: f64, z: f64, y: f64| bb.c + nn * (HC + y) + ss * x + uu * z;
    let ee = on(0.0, 0.8, 0.0);
    o.push(add(Cuboid(ee, v(cfg.pick(2.4, 2.55), 0.62, 2.4), 0.25, ff), 0.06));
    for x in [-1.0, 1.0] {
        for z in [-1.0, 1.0] {
            o.push(add(Sphere(ee + (ss * x + uu * z) * cfg.pick(1.95, 2.05) + nn * 0.6, cfg.pick(0.36, 0.55)), 0.03));
        }
    }
    o.push(sub(Sphere(ee + nn * 0.75, cfg.pick(1.78, 1.72)), 0.03));
    let (er, ec) = (1.68, ee - nn * 0.05);
    o.push(add(Sphere(ec, er), 0.0));
    let gg = (nn + ss * look[0] + uu * look[1]).unit(); // line of sight
    if !cfg.fdm {
        o.push(sub(Ring(ec + gg * (er * er - 1.05_f64.powi(2)).sqrt(), gg.unit(), 1.05, 0.12), 0.03));
    }
    o.push(sub(Cone(ec + gg * (er + 0.3), ec + gg * (er - 0.32), 0.58, 0.46), 0.05));
    o.push(add(Sphere(ec + gg * (er - 0.38) - ss * 0.2 + uu * 0.24, cfg.pick(0.3, 0.42)), 0.05));
    let ln = (nn * 0.42 - uu).unit();
    let p0 = ec + nn * 0.8 + uu * cfg.pick(lid_drop, lid_drop.min(0.7));
    let cfg2 = *cfg;
    let lid = move |p: V3| {
        let q = ((p[0] - ec[0]).powi(2) + (p[1] - ec[1]).powi(2) + (p[2] - ec[2]).powi(2)).sqrt();
        let s = (p[0] - p0[0]) * ln[0] + (p[1] - p0[1]) * ln[1] + (p[2] - p0[2]) * ln[2];
        (q - er - cfg2.pick(0.7, 1.12)).max(s)
    };
    o.push(add(Func(lid, ec - V3::splat(er) - V3::splat(1.2), ec + V3::splat(er) + V3::splat(1.2)), 0.05));
    // square-cornered mouth with grille bars
    let (zc, w) = (-2.5, cfg.pick(1.8, 1.9));
    o.push(add(Cuboid(on(0.0, zc, -0.2), v(w, 0.55, 0.8), 0.2, ff), 0.05));
    o.push(sub(Cuboid(on(0.0, zc, cfg.pick(0.5, 0.72)), v(w - cfg.pick(0.55, 0.8), 0.55, cfg.pick(0.34, 0.28)), 0.06, ff), 0.02));
    for &x in cfg.choose(&[-0.44, 0.44][..], &[0.0][..]) {
        o.push(add(Cuboid(on(x, zc, -0.05), v(cfg.pick(0.27, 0.62), 0.3, 0.6), 0.04, ff), 0.02));
    }
}

/// Arrow from its nock along d; fletch: distances of the vanes' ends from the nock.
fn arrow(cfg: &Cfg, o: &mut Vec<Op>, tail: V3, d: V3, ll: f64, fletch: [f64; 2], head: bool) {
    let d = d.unit();
    o.push(add(Cone(tail, tail + d * ll, cfg.pick(0.42, 0.55), cfg.pick(0.42, 0.55)), 0.03));
    let mut rr = M3([d.cross(v(1.0, 0.13, 0.0)).unit(), V3::default(), d]);
    rr.0[1] = rr.0[2].cross(rr.0[0]);
    let [f0, f1] = fletch;
    for i in [0, 1] {
        // two crossed vanes
        let mut e = v(0.0, 0.0, (f1 - f0) / 2.0);
        (e[i], e[1 - i]) = (cfg.pick(0.92, 1.0), cfg.pick(0.32, 0.6));
        o.push(add(Cuboid(tail + d * (f0 + f1) / 2.0, e, 0.06, rr), 0.05));
    }
    if head {
        let tt = tail + d * (ll - 2.0);
        o.push(add(disc(tt, d, cfg.pick(0.72, 0.85), cfg.pick(0.3, 0.5), 0.1), 0.04));
        let cfg2 = *cfg;
        let point = move |p: V3| {
            // four-edged head
            let q = v(p[0] - tt[0], p[1] - tt[1], p[2] - tt[2]);
            let V3([b, c, h]) = rr.inv(q);
            let w = interp(h, &[0.0, 0.7, 2.6], &[0.6, cfg2.pick(1.25, 1.35), cfg2.pick(0.45, 0.72)]);
            ((b.abs() + c.abs() - w) * 0.65).max(-h).max(h - 2.45)
        };
        o.push(add(Func(point, tt - V3::splat(2.8), tt + V3::splat(2.8)), 0.05));
    }
}

/// Turret ring on the lid with a banded tube and four arrows, fletching up.
fn quiver(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    let n = bb.r * UP;
    o.push(add(disc(bb.p(v(0.0, 0.0, HC)), n, 3.35, 0.4, 0.12), 0.05));
    bolts(o, bb.p(v(0.0, 0.0, HC + 0.4)), n, 2.95, cfg.pick(12.0, 7.0), cfg.pick(0.31, 0.56), 0.0, 0.03);
    o.push(add(disc(bb.p(v(0.0, 0.0, HC + 0.8)), n, 2.05, 0.5, 0.08), 0.03));
    let nt = cfg.pick(12.0, 8.0);
    for i in 0..nt as usize {
        let t = i as f64 * 360.0 / nt;
        o.push(add(
            bb.cuboid(az(t) * 2.15 + UP * (HC + 0.85), v(cfg.pick(0.34, 0.55), 0.42, 0.45), 0.05, rot(0.0, 0.0, t)),
            0.02,
        ));
    }
    o.push(add(bb.cone(v(0.0, 0.0, HC + 0.6), v(0.0, 0.0, HC + 4.3), 1.45, 1.75), 0.1));
    for [z, w] in [[1.9, 0.3], [4.2, 0.42]] {
        o.push(add(disc(bb.p(v(0.0, 0.0, HC + z)), n, 1.72 + 0.06 * z, cfg.pick(w, 0.5), 0.1), 0.04));
    }
    o.push(sub(disc(bb.p(v(0.0, 0.0, HC + 6.65)), n, 3.0, 2.0, 0.05), 0.0)); // level rim
    o.push(sub(disc(bb.p(v(0.0, 0.0, HC + 5.4)), n, cfg.pick(1.2, 1.05), 1.2, 0.05), 0.04)); // open mouth
    for (i, t) in [40.0, 130.0, 220.0, 310.0].into_iter().enumerate() {
        let p = bb.p(az(t) * 0.95 + UP * (HC + 3.6));
        let d = bb.r * (az(t) * 0.26 + UP).unit();
        let ll = [4.6, 5.3, 4.3, 5.0][i];
        arrow(cfg, o, p + d * ll, -d, ll, [0.25, 2.5], false);
    }
}

/// Drawn recurve bow with cam wheels, held at g, shooting along a. Returns the nocking point of the string.
fn bow(cfg: &Cfg, o: &mut Vec<Op>, g: V3, a: V3, up: V3, draw: f64, span: f64) -> [V3; 2] {
    let a = a.unit();
    let up = (up - a * up.dot(a)).unit();
    let s = a.cross(up);
    let nock = g + up * 1.1 - a * draw;
    let u = linspace(-1.0, 1.0, 41).collect::<Vec<_>>();
    let off = u
        .iter()
        .copied()
        .map(|tt| 0.35 * tt.abs() - 3.1 * tt.abs().powf(2.2) + 1.1 * ((tt.abs() - 0.72) / 0.28).clamp(0.0, 1.0).powi(2))
        .collect::<Vec<_>>();
    let pp = u.iter().copied().zip(off.iter().copied()).map(|(t, q)| g + up * span * t + a * q).collect::<Vec<_>>();
    o.push(add(
        Tube::new(
            &pp,
            &u.iter()
                .map(|tt: &f64| interp(tt.abs(), &[0.0, 0.25, 0.4, 1.0], &[0.6, 0.62, 0.72, cfg.pick(0.46, 0.58)]))
                .collect::<Vec<_>>(),
            false,
        ),
        0.05,
    ));
    for sg in [-1.0, 1.0] {
        o.push(add(disc(g + up * sg * 1.75, up, 0.95, cfg.pick(0.3, 0.5), 0.1), 0.05)); // riser collars
        let c = if sg < 0.0 { pp[0] } else { pp[pp.len() - 1] };
        o.push(add(disc(c, s, 0.98, cfg.pick(0.4, 0.58), 0.1), 0.04));
        o.push(add(disc(c, s, 0.45, 0.72, 0.1), 0.04));
        o.push(add(Cone(c - a * 0.6, nock, cfg.pick(0.32, 0.54), cfg.pick(0.32, 0.54)), 0.03));
    }
    arrow(cfg, o, nock, a, draw + 3.1, [1.45, 3.3], true);
    [nock, up]
}

/// Fat-headed tadpole of chaos, tail thrashing, wedged between the gear teeth.
fn tadpole(cfg: &Cfg, o: &mut Vec<Op>, p: V3, yaw: f64) {
    let tt = Local { c: p, r: rot(0.0, 0.0, yaw), s: 1.0 };
    o.push(add(tt.ell(v(0.0, 0.0, 0.75), v(1.25, 1.45, 0.95), M3::ID), 0.1));
    for s in [-1.0, 1.0] {
        o.push(add(tt.sphere(v(s * 0.72, -0.62, 1.5), cfg.pick(0.45, 0.58)), 0.1));
        o.push(add(tt.cone(v(s * 1.0, 0.3, 0.6), v(s * 1.75, -0.3, 0.35), cfg.pick(0.36, 0.55), cfg.pick(0.36, 0.55)), 0.12));
    }
    o.push(sub(
        Tube::new(
            &linspace(-0.9, 0.9, 9).map(|t| tt.p(v(1.05 * t.sin(), -1.42 * t.cos(), 0.62))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.17, 0.22); 9],
            false,
        ),
        0.04,
    ));
    let q = linspace(0.0, 1.0, 15)
        .map(|t| tt.p(v(0.75 * (4.2 * t).sin() * t, 1.0 + 3.1 * t, 0.7 + 1.1 * t.powi(2))))
        .collect::<Vec<_>>();
    o.push(add(Tube::new(&q, &linspace(0.75, cfg.pick(0.36, 0.55), 15).collect::<Vec<_>>(), false), 0.15));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1067;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let ww = r_top + 0.7;
    let mut f = Field::new(v(-ww, -ww, hh - 0.7), v(ww, ww, hh + 29.0), cfg.vox(0.102));
    let mut o = Vec::new();
    let bb = Local { c: vv(0.0, 0.9, 13.2), r: rot(5.0, 0.0, 0.0) * rot(0.0, 0.0, 4.0), s: 1.0 };
    body_ops(cfg, &mut o, &bb);
    for (a, drop, look) in
        [(0.0, 0.75, [0.05, -0.32]), (90.0, 0.55, [-0.3, 0.0]), (180.0, 0.05, [0.1, -0.1]), (270.0, 1.05, [0.25, 0.3])]
    {
        face_ops(cfg, &mut o, &bb, a, drop, &look);
    }
    quiver(cfg, &mut o, &bb);
    // legs, one on each gear
    let rf = 8.0;
    for (a, kr, kz) in [(45.0, 8.0, 8.3), (135.0, 7.9, 7.9), (225.0, 8.1, 8.3), (315.0, 7.9, 8.0)] {
        let c = az(a) * rf;
        let hip = bb.p(az(a) * 4.5 - UP * (HC - 0.1));
        let (kn, an) = (az(a) * kr + vv(0.0, 0.2, kz), vv(c[0], c[1], GEAR_TOP + 1.75));
        o.push(add(Sphere(hip, 1.3), 0.12));
        o.push(add(disc(hip - bb.r * az(a) * 0.45, bb.r * az(a), 1.5, 0.3, 0.1), 0.05));
        tube_limb(cfg, &mut o, hip, kn, 0.88, 1.0);
        tube_limb(cfg, &mut o, kn, an, 0.78, 1.2);
        o.push(add(Sphere(kn, 1.12), 0.06));
        o.push(add(disc(kn, (kn - hip).cross(UP), 0.68, 1.25, 0.12), 0.04));
        foot(&mut o, an, a, 0.0, 1.75);
    }
    // bows: level on the left, high on the right
    let (g1, a1) = (vv(8.8, -4.6, 15.6), v(-0.12, -1.0, 0.05).unit());
    let (g2, a2) = (vv(-8.5, -3.8, 21.0), v(0.08, -0.74, 0.68).unit());
    let [n1, u1] = bow(cfg, &mut o, g1, a1, UP, 7.2, 6.1);
    let [n2, u2] = bow(cfg, &mut o, g2, a2, UP, 7.2, 6.1);
    let arms = [
        (45.0, vv(6.9, -6.4, 11.9), g1 + v(-1.25, 0.2, -0.5), g1, u1),
        (135.0, vv(8.1, 7.9, 17.6), n1 - a1 * 1.35 + v(-0.35, 0.0, 0.1), n1, u1),
        (315.0, vv(-6.5, -6.0, 17.6), g2 + v(1.25, 0.1, -0.5), g2, u2),
        (225.0, vv(-8.1, 7.2, 12.2), n2 - a2 * 1.35 + v(0.35, 0.0, 0.0), n2, u2),
    ];
    for (a, el, wr, g, ax) in arms.iter().copied() {
        let sh = bb.p(az(a) * 6.0 + UP * 1.7);
        o.push(add(disc(bb.p(az(a) * 5.3 + UP * 1.7), bb.r * az(a), 1.3, 0.5, 0.12), 0.06));
        o.push(add(Sphere(sh, 1.12), 0.08));
        tube_limb(cfg, &mut o, sh, el, 0.72, 1.0);
        tube_limb(cfg, &mut o, el, wr, 0.66, 1.1);
        o.push(add(Sphere(el, 0.98), 0.05));
        o.push(add(disc(el, (el - sh).cross(wr - el), 0.58, 1.1, 0.1), 0.04));
        hand(cfg, &mut o, wr, g - wr, v(0.0, 0.0, 1.0), Some((g, ax)));
    }
    // ground: four gears in mesh (an even ring turns freely) round a hatch
    let (r1, nt, rc) = (rf * 0.5_f64.sqrt() - 0.06, cfg.pick(16.0, 12.0), r_top - 0.25);
    for (i, a) in CORNERS.iter().copied().enumerate() {
        let c = az(a) * rf;
        o.push(add(floor_gear(cfg, [c[0], c[1]], r1, nt, (i % 2) as f64 * PI / nt, hh - 0.6, hh + GEAR_TOP, 4.0, rc), 0.0));
    }
    let cfg2 = *cfg;
    let land = move |p: V3| {
        // no window of a gear leaves a sliver along the edge of the base
        let q = p[0].hypot(p[1]);
        let off = (modulo(p[0].atan2(-p[1]) + PI, PI / 2.0) - PI / 4.0).abs() * q;
        (q - rc).max(rc - cfg2.pick(1.1, 1.5) - q).max(off - 6.6).max((p[2] - hh - GEAR_TOP).max(hh - 0.6 - p[2]))
    };
    o.push(add(Func(land, v(-rc, -rc, hh - 0.6), v(rc, rc, hh + GEAR_TOP)), 0.0));
    o.push(add(Cuboid(vv(0.0, 0.0, 0.35), v(2.5, 2.5, 0.95), 0.12, rot(0.0, 0.0, 45.0)), 0.0));
    for a in CORNERS.iter().copied() {
        o.push(add(Sphere(az(a + 45.0) * 2.6 + vv(0.0, 0.0, 1.3), cfg.pick(0.36, 0.55)), 0.03));
    }
    o.push(add(Ring(vv(0.0, 0.0, 1.35), UP.unit(), 1.0, cfg.pick(0.32, 0.5)), 0.04));
    tadpole(cfg, &mut o, vv(0.1, -8.6, GEAR_TOP - 0.25), 12.0);
    f.apply_ops(&o);
    f.floor(hh - 0.6);
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.2) - 0.8 * ((p[2] - hh - 1.0) / 3.0).clamp(0.0, 1.0)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    figure(one_piece(bevel_base(diam, cfg).union(&f.to_solid()?))?, &[])
}
