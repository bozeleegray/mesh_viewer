//! Modron Duodrone (#1067), Medium, 25 mm base: the second rank of the clockwork servants of Mechanus, an upright metal
//! box on two legs. It can carry out two orders at a time, so it does: it rings the hour with one hand and checks the day's
//! list with the other, one eye on each.
use crate::bases::{base_dims, bevel_base};
use crate::geom::{M3, V3, interp, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::modron::{GEAR_TOP, bolts, disc, floor_gear, foot, hand, tube_limb, vane};
use crate::kits::monster::loft::Loft;
use crate::kits::monster::num::{cumsum, interp3, one_piece};
use crate::sdf::{Cone, Ellipsoid, Field, Func, Local, Op, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A row of a loft: center and three sizes.
fn at6(c: V3, a: f64, b: f64, d: f64) -> [f64; 6] {
    [c[0], c[1], c[2], a, b, d]
}

const E: V3 = v(4.1, 3.0, 5.3);
/// Two-part box with raised straps along its edges, rivets, and a waist seam.
fn case_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    o.push(add(bb.cuboid(v(0.0, 0.0, 0.0), E, 0.45, M3::ID), 0.0));
    let (w, t) = (0.55, 0.3);
    let V3([ex, ey, ez]) = E;
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            o.push(add(bb.cuboid(v(sx * (ex - w + t), sy * (ey - w + t), 0.0), v(w, w, ez + t), 0.2, M3::ID), 0.02));
        }
        for sz in [-1.0, 1.0] {
            o.push(add(bb.cuboid(v(sx * (ex - w + t), 0.0, sz * (ez - w + t)), v(w, ey + t, w), 0.2, M3::ID), 0.02));
        }
    }
    for sy in [-1.0, 1.0] {
        for sz in [-1.0, 1.0] {
            o.push(add(bb.cuboid(v(0.0, sy * (ey - w + t), sz * (ez - w + t)), v(ex + t, w, w), 0.2, M3::ID), 0.02));
        }
    }
    // waist: a double band with the seam between the halves
    for z in [-1.55, -0.75] {
        o.push(add(bb.cuboid(v(0.0, 0.0, z), v(ex + t, ey + t, 0.3), 0.1, M3::ID), 0.02));
    }
    let rv = cfg.pick(0.27, 0.44);
    for z in [-4.0, -2.6, 0.5, 2.1, 3.7] {
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                o.push(add(bb.sphere(v(sx * (ex + t), sy * (ey - 0.3), z), rv), 0.03));
                o.push(add(bb.sphere(v(sx * (ex - 0.3), sy * (ey + t), z), rv), 0.03));
            }
        }
    }
    for x in [-2.4, -0.8, 0.8, 2.4] {
        for sy in [-1.0, 1.0] {
            o.push(add(bb.sphere(v(x, sy * (ey + t), -ez + 0.25), rv), 0.03));
            o.push(add(bb.sphere(v(x, sy * (ey - 0.3), ez + t), rv), 0.03));
        }
    }
    // lid: a dome with a steam cap
    o.push(add(bb.ell(v(0.0, 0.0, ez), v(2.4, 1.9, 0.85), M3::ID), 0.1));
    o.push(add(disc(bb.p(v(0.0, 0.0, ez + 0.95)), bb.r.0[2], 0.85, 0.4, 0.1), 0.05));
    o.push(add(bb.sphere(v(0.0, 0.0, ez + 1.45), 0.5), 0.08));
}

/// Eyeball in a riveted bezel at (x, z) on the front, looking along `look` (body frame), under a half lid.
fn eye(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local, x: f64, z: f64, look: V3) {
    let (nn, cc) = (-bb.r.0[1], bb.p(v(x, -E[1], z)));
    o.push(add(disc(cc + nn * 0.3, nn, 1.78, 0.6, 0.15), 0.06));
    bolts(o, cc + nn * 0.86, nn, 1.52, cfg.pick(8.0, 6.0), cfg.pick(0.2, 0.36), 0.39, 0.03);
    let r = 1.3;
    o.push(sub(Sphere(cc + nn * 0.8, r + 0.02), 0.03));
    let c = cc + nn * 0.45;
    o.push(add(Sphere(c, r), 0.0));
    let ll = (bb.r * look.unit()).unit();
    o.push(sub(Ring(c + ll * (r * r - 0.8_f64.powi(2)).sqrt(), ll.unit(), 0.8, cfg.pick(0.1, 0.14)), 0.03));
    o.push(sub(Cone(c + ll * (r + 0.2), c + ll * (r - 0.3), 0.46, 0.38), 0.04));
    let ln = bb.r * v(0.0, -0.35, -1.0).unit();
    let lo = c + nn * 0.3 + bb.r.0[2] * 0.62;
    let cfg2 = *cfg;
    let lid = move |p: V3| {
        let q = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt();
        let s = (p[0] - lo[0]) * ln[0] + (p[1] - lo[1]) * ln[1] + (p[2] - lo[2]) * ln[2];
        (q - r - cfg2.pick(0.36, 0.6)).max(s)
    };
    o.push(add(Func(lid, c - V3::splat(r) - V3::splat(0.6), c + V3::splat(r) + V3::splat(0.6)), 0.05));
}

fn front_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    let y = -E[1];
    eye(cfg, o, bb, -1.85, 2.55, v(-0.62, -1.0, 0.5)); // to the bell
    eye(cfg, o, bb, 1.85, 2.55, v(0.42, -1.0, -0.5)); // to the list
    o.push(add(bb.cuboid(v(0.0, y - 0.2, 4.7), v(1.15, 0.45, 0.62), 0.12, M3::ID), 0.04)); // brow plate, two strokes
    for x in [-0.4, 0.4] {
        o.push(sub(bb.cuboid(v(x, y - 0.68, 4.7), v(cfg.pick(0.16, 0.2), 0.25, 0.4), 0.02, M3::ID), 0.02));
    }
    // mouth
    o.push(add(bb.cuboid(v(0.0, y - 0.05, 0.25), v(1.75, 0.45, cfg.pick(0.6, 0.8)), 0.25, M3::ID), 0.04));
    o.push(sub(bb.cuboid(v(0.0, y - 0.5, 0.25), v(cfg.pick(1.35, 1.15), cfg.pick(0.45, 0.3), 0.32), 0.1, M3::ID), 0.03));
    for &x in cfg.choose(&[-0.8, 0.0, 0.8][..], &[0.0][..]) {
        o.push(add(bb.cone(v(x, y - 0.18, -0.2), v(x, y - 0.18, 0.7), cfg.pick(0.26, 0.45), cfg.pick(0.26, 0.45)), 0.02));
    }
    // pressure gauge below the waist
    let (nn, cc) = (-bb.r.0[1], bb.p(v(-1.1, y, -3.2)));
    o.push(add(disc(cc + nn * 0.2, nn, 1.42, 0.5, 0.1), 0.05));
    o.push(sub(disc(cc + nn * 0.75, nn, 1.08, 0.22, 0.03), 0.02));
    for a in [-120.0_f64, -60.0, 0.0, 60.0, 120.0] {
        let a = a.to_radians();
        let q = bb.r * v(a.sin(), 0.0, a.cos());
        o.push(add(Cone(cc + nn * 0.45 + q * 0.75, cc + nn * 0.45 + q * 1.1, cfg.pick(0.15, 0.24), cfg.pick(0.15, 0.24)), 0.02));
    }
    let q = bb.r * v(0.75, 0.0, 0.65).unit();
    o.push(add(Cone(cc + nn * 0.52 - q * 0.25, cc + nn * 0.52 + q * 0.75, cfg.pick(0.24, 0.36), cfg.pick(0.16, 0.28)), 0.02));
    o.push(add(Sphere(cc + nn * 0.55, cfg.pick(0.3, 0.42)), 0.02));
}

/// Winding key and the two fans of vanes.
fn back_ops(cfg: &Cfg, o: &mut Vec<Op>, bb: &Local) {
    let (nn, cc) = (bb.r.0[1], bb.p(v(0.0, E[1], 1.3)));
    o.push(add(disc(cc + nn * 0.25, nn, 1.5, 0.45, 0.1), 0.05));
    bolts(o, cc + nn * 0.7, nn, 1.12, 6.0, cfg.pick(0.22, 0.36), 0.0, 0.03);
    o.push(add(Cone(cc, cc + nn * 2.6, 0.62, 0.62), 0.06));
    o.push(add(disc(cc + nn * 1.75, nn, 0.92, 0.25, 0.08), 0.03));
    let t = 24.0_f64.to_radians(); // the key has stopped a little past level
    let d = bb.r * v(t.cos(), 0.0, t.sin());
    let u = bb.r * v(-t.sin(), 0.0, t.cos());
    let kk = cc + nn * 2.9;
    for s in [-1.0, 1.0] {
        let ps =
            linspace(0.0, 2.0 * PI, 25).map(|a| kk + d * s * (1.75 + 1.25 * a.cos()) + u * 1.05 * a.sin()).collect::<Vec<_>>();
        o.push(add(Tube::new(&ps, &vec![cfg.pick(0.42, 0.52); 25], false), 0.05));
    }
    o.push(add(Sphere(kk, 0.85), 0.1));
    for s in [-1.0, 1.0] {
        let pp = bb.p(v(s * 3.1, E[1] + 0.7, 3.6));
        o.push(add(Cone(bb.p(v(s * 2.9, E[1] - 0.4, 3.4)), pp, 0.95, 0.85), 0.15));
        let nw = bb.r * v(s * 0.25, 1.0, -0.3).unit();
        let out = (bb.r * v(s, -0.2, 0.0)).unit();
        let up = nw.cross(out).unit();
        let up = if up[2] > 0.0 { up } else { -up };
        for (j, [deg, ll]) in [[74.0_f64, 7.4_f64], [50.0, 7.2], [26.0, 6.4], [2.0, 5.2]].into_iter().enumerate() {
            let a = deg.to_radians();
            o.push(add(
                vane(
                    pp + nw * (0.42 - 0.21 * j as f64),
                    out * a.cos() + up * a.sin(),
                    nw + up * 0.1,
                    ll,
                    1.15,
                    cfg.pick(0.42, 0.56),
                ),
                0.04,
            ));
        }
        o.push(add(disc(pp + nw * 0.4, nw, 1.2, 0.8, 0.12), 0.05));
        o.push(add(Sphere(pp + nw * 1.2, 0.5), 0.05));
    }
}

/// Handbell from the grip g along ax: handle, crown, flaring body with a sound bow, clapper swung to one side.
fn bell(cfg: &Cfg, o: &mut Vec<Op>, g: V3, ax: V3) {
    let u = ax.cross(v(0.0, 1.0, 0.0)).unit();
    let vv = ax.cross(u);
    o.push(add(Cone(g - ax * 1.7, g + ax * 2.2, 0.55, 0.55), 0.03));
    o.push(add(Sphere(g - ax * 1.8, 0.75), 0.05));
    let b = g + ax * 2.0;
    let (zs, rs) = ([0.0, 0.35, 0.9, 2.2, 3.3, 3.9], [0.7, 1.2, 1.5, 1.72, 2.25, 2.65]);
    let th = cfg.pick(0.66, 1.05);
    let shell = move |at: V3| {
        let d = vec![at[0] - b[0], at[1] - b[1], at[2] - b[2]];
        let a = d.iter().copied().zip(ax.0.into_iter()).map(|(p, q)| p * q).sum::<f64>();
        let q = (d.iter().copied().map(|p| p * p).sum::<f64>() - a * a).max(0.0).sqrt();
        let r = interp(a, &zs, &rs) + 0.14 * ((0.28 - (a - 2.6).abs()) / 0.1).clamp(0.0, 1.0);
        let out = (q - r) * 0.85;
        let inn = ((q - interp(a, &zs, &rs) + th) * 0.85).max(1.0 - a);
        out.max(-inn).max(-a).max(a - 3.9)
    };
    o.push(add(Func(shell, b - V3::splat(5.0), b + V3::splat(5.0)), 0.03));
    o.push(add(Ring(b + ax * 3.75, ax.unit(), 2.42, cfg.pick(0.34, 0.45)), 0.04));
    let e = b + ax * 3.5 + u * 0.75 - vv * 0.3;
    o.push(add(Cone(b + ax * 0.8, e, cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.05));
    o.push(add(Sphere(e, 0.8), 0.05));
}

/// The list: a roller with knobs at g along x, the paper running down to the floor and off across it.
fn scroll(cfg: &Cfg, o: &mut Vec<Op>, g: V3, hh: f64, _rr: f64) {
    let xx = v(1.0, 0.0, 0.0);
    o.push(add(Cone(g - xx * 2.5, g + xx * 2.5, 0.52, 0.52), 0.02));
    for s in [-1.0, 1.0] {
        o.push(add(Sphere(g + xx * s * 2.75, 0.68), 0.04));
    }
    let z = |t: f64| hh + t;
    let f0 = GEAR_TOP + 0.35;
    let pts = vec![
        g + v(0.0, -0.55, 0.35),
        g + v(0.0, -1.05, -0.4),
        v(g[0], g[1] - 1.05, z(8.6)),
        v(g[0], g[1] - 0.75, z(5.6)),
        v(g[0], g[1] - 1.0, z(3.0)),
        v(g[0], g[1] - 1.7, z(f0 + 0.45)),
        v(g[0], g[1] - 2.7, z(f0)),
    ];
    let t = cfg.pick(0.42, 0.56);
    let ll = Loft::new(&pts.iter().copied().map(|p| at6(p, t, 1.75, 1.75)).collect::<Vec<_>>(), Some(xx), 40).blade(0.0);
    let (c, tt) = (ll.c.clone(), ll.t.clone());
    o.push(add(ll, 0.03));
    let e = pts[pts.len() - 1] + v(0.0, 0.05, 0.4); // its end still rolled up
    o.push(add(Cone(e - xx * 1.45, e + xx * 1.45, 0.85, 0.85), 0.05));
    let s = [vec![0.0], cumsum(&c.windows(2).map(|w| (w[1] - w[0]).len()).collect::<Vec<_>>())].concat();
    for q in arange(1.6, s[s.len() - 1] - 2.4, cfg.pick(1.35, 1.7)).collect::<Vec<_>>() {
        // a box to tick and a line of writing for each order
        let i = s.partition_point(|&x| x < q);
        let at = interp3(q, &s, &c);
        let n = xx.cross(tt[i]).unit();
        let n = if n[1] < 0.0 || n[2] > 0.5 { n } else { -n };
        let p = at + n * (1.4 * t + cfg.pick(0.0, 0.05));
        let r = cfg.pick(0.17, 0.24);
        o.push(sub(Cone(p - xx * 0.35, p + xx * 1.25, r, r), 0.02));
        o.push(add(Sphere(p - xx * 1.1 - n * 0.05, cfg.pick(0.3, 0.4)), 0.03));
    }
}

fn oil_can(cfg: &Cfg, o: &mut Vec<Op>, p: V3, yaw: f64) {
    let kk = Local { c: p, r: rot(0.0, 0.0, yaw), s: 1.0 };
    o.push(add(kk.cone(v(0.0, 0.0, 0.9), v(0.0, 0.0, 1.0), 1.3, 1.3), 0.05));
    o.push(add(disc(kk.p(v(0.0, 0.0, 0.35)), v(0.0, 0.0, 1.0), 1.5, 0.45, 0.12), 0.05));
    o.push(add(kk.cone(v(0.0, 0.0, 1.6), v(0.0, 0.0, 2.9), 0.85, 0.5), 0.15));
    o.push(add(
        Tube::new(
            &[v(0.0, 0.0, 2.7), v(0.5, 0.0, 3.7), v(1.5, 0.0, 4.5), v(2.5, 0.0, 4.9)]
                .into_iter()
                .map(|q| kk.p(q))
                .collect::<Vec<_>>(),
            &[0.5, cfg.pick(0.4, 0.5), cfg.pick(0.36, 0.5), cfg.pick(0.34, 0.5)],
            false,
        ),
        0.05,
    ));
    o.push(add(
        Tube::new(
            &linspace(0.1, PI, 9).map(|a| kk.p(v(-1.3 - 0.75 * a.sin(), 0.0, 1.35 - 0.95 * a.cos()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.33, 0.5); 9],
            false,
        ),
        0.08,
    ));
    o.push(add(kk.cone(v(-1.3, 0.0, 2.3), v(-0.4, 0.0, 2.3), cfg.pick(0.33, 0.5), cfg.pick(0.33, 0.5)), 0.08));
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let _seed = 1067;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let vv = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 28.0), cfg.vox(0.088));
    let bb = Local { c: vv(0.0, 1.6, 15.2), r: rot(4.0, 0.0, 0.0) * rot(0.0, -4.0, -6.0), s: 1.0 };
    let mut o = Vec::new();
    case_ops(cfg, &mut o, &bb);
    front_ops(cfg, &mut o, &bb);
    back_ops(cfg, &mut o, &bb);
    // legs: the right one straight, the left one stepped forward
    for (s, kn, an, yaw) in [
        (-1.0, vv(-3.0, 0.7, 5.9), vv(-3.0, 2.0, GEAR_TOP + 1.75), -14.0),
        (1.0, vv(2.5, -2.2, 6.3), vv(2.2, -2.0, GEAR_TOP + 1.75), 12.0),
    ] {
        let hip = bb.p(v(s * 2.2, 0.0, -E[2] - 0.45));
        o.push(add(disc(bb.p(v(s * 2.2, 0.0, -E[2] - 0.2)), bb.r.0[2], 1.6, 0.4, 0.1), 0.05));
        o.push(add(Sphere(hip, 1.3), 0.1));
        tube_limb(cfg, &mut o, hip, kn, 0.95, 1.0);
        tube_limb(cfg, &mut o, kn, an, 0.82, 1.2);
        o.push(add(Sphere(kn, 1.2), 0.06));
        o.push(add(disc(kn, v(1.0, 0.0, 0.0), 0.72, 1.32, 0.12), 0.04));
        foot(&mut o, an, yaw, 0.0, 1.75);
    }
    // arms
    let ax = v(-0.02, -0.28, 1.0).unit();
    let (gb, gs) = (vv(-7.3, -1.7, 19.4), vv(5.4, -6.0, 13.9));
    let back = v(-0.3, 1.0, -0.6); // from the grip to the wrist, square to the handle
    let back = (back - ax * back.dot(ax)).unit();
    for (s, el, wr) in [(-1.0, vv(-8.2, 1.4, 14.6), gb + back * 1.5), (1.0, vv(8.4, 0.2, 12.2), gs + v(0.0, 1.35, -0.75))] {
        let sh = bb.p(v(s * (E[0] + 0.95), 0.2, 2.6));
        o.push(add(disc(bb.p(v(s * (E[0] + 0.3), 0.2, 2.6)), bb.r.0[0], 1.55, 0.45, 0.12), 0.05));
        o.push(add(Sphere(sh, 1.2), 0.08));
        tube_limb(cfg, &mut o, sh, el, 0.74, 1.0);
        tube_limb(cfg, &mut o, el, wr, 0.68, 1.12);
        o.push(add(Sphere(el, 1.0), 0.05));
        o.push(add(disc(el, (el - sh).cross(wr - el), 0.6, 1.12, 0.1), 0.04));
        if s < 0.0 {
            hand(cfg, &mut o, wr, gb - wr, v(1.0, 0.0, 0.0), Some((gb, ax)));
        } else {
            hand(cfg, &mut o, wr, gs - wr, v(0.0, 0.0, 1.0), Some((gs, v(1.0, 0.0, 0.0))));
        }
    }
    bell(cfg, &mut o, gb, ax);
    scroll(cfg, &mut o, gs, hh, r_top);
    oil_can(cfg, &mut o, vv(-6.3, -5.6, GEAR_TOP - 0.1), 200.0);
    // floor of gears
    let (c1, r1, n1, ph1, rc) = ([1.4, 1.2], 7.4, cfg.pick(24.0, 16.0), 0.1, r_top - 0.25);
    o.push(add(floor_gear(cfg, [c1[0], c1[1]], r1, n1, ph1, hh - 0.6, hh + GEAR_TOP, 6.0, rc), 0.0));
    for (deg, n2, dz) in [
        (222.0_f64, cfg.pick(14.0_f64, 9.0_f64), 0.0_f64),
        (-62.0, cfg.pick(12.0, 8.0), -0.15),
        (150.0, cfg.pick(12.0, 8.0), -0.3),
    ] {
        let r2 = r1 * n2 / n1;
        let th = deg.to_radians();
        let c2 = [c1[0] + (r1 + r2 + 0.12) * th.cos(), c1[1] + (r1 + r2 + 0.12) * th.sin()];
        let ph2 = th + PI - (n1 * (ph1 - th) + PI) / n2;
        o.push(add(floor_gear(cfg, [c2[0], c2[1]], r2, n2, ph2, hh - 0.6, hh + GEAR_TOP + dz, 5.0, rc), 0.0));
        o.push(add(Ellipsoid(v(c2[0], c2[1], hh + GEAR_TOP + dz), v(0.8, 0.8, 0.45), M3::ID), 0.05));
    }
    o.push(add(Ellipsoid(v(c1[0], c1[1], hh + GEAR_TOP), v(1.3, 1.3, 0.3), M3::ID), 0.05));
    f.apply_ops(&o);
    f.map(|_, d| d - cfg.pick(0.0, 0.08));
    f.floor(hh - 0.6);
    f.within(r_top - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    figure(one_piece(bevel_base(diam, cfg).union(&f.to_solid()?).simplify(cfg.vox(0.004)))?, &[])
}
