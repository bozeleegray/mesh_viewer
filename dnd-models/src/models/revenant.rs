//! Revenant, Medium, 25 mm base: a murdered man who has climbed out of his grave to find his killer.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, V3, linspace, rot, v};
use crate::kits::common::{arange, grain};
use crate::kits::monster::kobold::catmull;
use crate::kits::undead::Garment;
use crate::kits::{claws, ghoul};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Ring, Sphere, Tube, add, cuts, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Right hand with the index finger levelled, the other fingers folded into the palm and the thumb over them.
fn point_hand(cfg: &Cfg, ops: &mut Vec<Op>, wrist: V3, fwd: V3, palm_n: V3, s: f64) {
    let f = fwd.unit();
    let pn = palm_n.perp(f);
    let sd = pn.cross(f).unit();
    let bk = -pn;
    let mm = M3([sd, pn, f]);
    let pc = wrist + f * 0.75 * s;
    ops.push(add(Ellipsoid(pc, v(0.7, cfg.pick(0.36, 0.5), 0.88) * s, mm), 0.22));
    let r = cfg.pick(0.31, 0.5) * s;
    let tr = cfg.pick(0.12, 0.42);
    for [a, spread, curl, ln] in [[-1.5, 3.0, 5.0, 1.08], [-0.5, 3.0, 82.0, 0.88], [0.5, 3.0, 84.0, 0.84], [1.5, 3.0, 86.0, 0.74]]
    {
        let mut d = claws::rot_axis(f, pn, a * spread);
        if curl > 50.0 {
            d = claws::rot_axis(d, -sd, 38.0);
        }
        let knk = pc + f * 0.7 * s + sd * a * 0.34 * s;
        ops.push(add(Cone(wrist + f * 0.15 * s + sd * a * 0.12 * s + bk * 0.2 * s, knk + bk * 0.2 * s, tr, tr), 0.1));
        ops.push(add(Ellipsoid(knk + bk * 0.12 * s, v(0.24, 0.22, 0.26) * s, mm), 0.08));
        claws::digit(
            cfg,
            ops,
            knk,
            d,
            -sd,
            &[ln * s, ln * 0.74 * s, ln * 0.55 * s],
            r,
            curl,
            (if a < -1.0 { 0.6 } else { 0.25 }) * s,
            if a < -1.0 { 14.0 } else { 40.0 },
            bk,
        );
    }
    let tb = pc - sd * 0.55 * s - f * 0.2 * s + pn * 0.25 * s;
    claws::digit(
        cfg,
        ops,
        tb,
        (f * 0.7 - sd * 0.1 + pn * 0.6).unit(),
        sd,
        &[0.7 * s, 0.5 * s],
        r,
        30.0,
        0.3 * s,
        40.0,
        sd.cross((f * 0.7 - sd * 0.1 + pn * 0.6).unit()),
    );
}

/// Laid rope along a dense point list: a core with beads spiralling round it.
fn rope(ops: &mut Vec<Op>, pts: &[V3], r: f64, k: f64) {
    ops.push(add(Tube::new(&pts, &vec![r; pts.len()], false), k));
    for i in 0..pts.len() - 1 {
        let t = (pts[i + 1] - pts[i]).unit();
        let o = v(0.3, 0.5, 0.8).perp(t);
        let a = 1.9 * i as f64;
        ops.push(add(Sphere((pts[i] + pts[i + 1]) * 0.5 + (o * a.cos() + t.cross(o) * a.sin()) * r * 0.45, r * 0.85), 0.05));
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1074;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let tt = hh;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 26.0), cfg.vox(cfg.pick(0.085, 0.092)));
    let (n1, n2, n3) =
        (Arc::new(Noise3::new(0.32, seed + 1)), Arc::new(Noise3::new(1.4, seed + 2)), Arc::new(Noise3::new(0.16, seed + 3)));
    let skin = grain([(0.025, &n3), (0.03, &n1)]);
    let soil = grain([(0.14, &n2), (0.05, &n3)]);
    let cloth = grain([(0.03, &n1)]);
    let wood = {
        let n3 = n3.clone();
        move |p: V3| 0.035 * n3.at(v(p[0] * 0.9, p[1] * 0.12, p[2] * 0.9))
    };
    let vv = |x: f64, y: f64, z: f64| v(x, y, tt + z);
    let (xa, za) = (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
    // the grave: soil heap, coffin, lid boards
    let gx = -2.2;
    // coffin outline, head end at the back
    let rim = vec![[-1.7, 0.6], [-2.6, 5.9], [-1.6, 8.7], [1.6, 8.7], [2.6, 5.9], [1.7, 0.6]];
    let mut ops = Vec::new();
    let path = catmull(
        &rim.iter().copied().map(|[x, y]| v(gx + x * 1.42, y + (if y > 8.0 { 0.45 } else { 0.0 }), 0.0)).collect::<Vec<_>>(),
        5,
    );
    for q in path.iter().copied() {
        let r = rng.uniform(0.75, 1.1);
        ops.push(add(
            Displace(
                Ellipsoid(vv(q[0] + rng.uniform(-0.2, 0.2), q[1], 0.15), v(r * 1.15, r * 1.1, r * 0.95), {
                    let r = V3(std::array::from_fn(|_| rng.uniform(-25.0, 25.0)));
                    rot(r[0], r[1], r[2])
                }),
                soil.clone(),
                0.2,
            ),
            0.3,
        ));
    }
    f.apply_ops(&ops);
    let cw = cfg.pick(0.36, 0.52);
    let inner = rim.iter().copied().map(|[x, y]| vv(gx + x, y, 0.0)).collect::<Vec<_>>();
    // clear the inside of the coffin, then set its sides
    f.sub(Cuboid(vv(gx, 4.7, 1.25), v(1.75, 3.8, 1.2), 0.1, M3::ID), 0.1);
    f.sub(Cuboid(vv(gx, 5.9, 1.25), v(2.3, 1.6, 1.2), 0.1, M3::ID), 0.1);
    let mut ops = Vec::new();
    for (a, b) in inner.windows(2).map(|w| (w[0], w[1])) {
        let d = b - a;
        let ll = d.len();
        let yaw = d[1].atan2(d[0]).to_degrees();
        ops.push(add(
            Displace(Cuboid((a + b) * 0.5 + za * 0.6, v(ll / 2.0 + cw * 0.6, cw, 0.95), 0.08, rot(0.0, 0.0, yaw)), wood.clone(), 0.05),
            0.03,
        ));
    }
    f.apply_ops(&ops);
    // two boards of the lid thrown aside, one leaning over the rim on each side
    let (mut ops, mut cuts_) = (Vec::new(), Vec::new());
    let bt = cfg.pick(0.36, 0.52);
    for (c, e, rrr) in
        [(vv(2.75, 6.0, 1.15), [1.15, 3.3], rot(12.0, 42.0, -20.0)), (vv(-6.6, 4.4, 1.55), [1.0, 2.6], rot(-14.0, -40.0, 16.0))]
    {
        ops.push(add(Displace(Cuboid(c, v(e[0], e[1], bt), 0.08, rrr), wood.clone(), 0.05), 0.05));
        for uu in [-0.45, 0.5] {
            // splintered end
            cuts_.push(sub(
                Cuboid(c + rrr * v(uu * e[0], -e[1] - 0.2, 0.0), v(0.42, 0.42, 1.2), 0.0, rrr * rot(0.0, 0.0, 45.0)),
                0.03,
            ));
        }
        // batten
        ops.push(add(Displace(Cuboid(c + rrr * v(0.0, e[1] * 0.55, bt), v(e[0], 0.36, bt * 0.8), 0.08, rrr), wood.clone(), 0.05), 0.04));
        for uu in [-0.55, 0.55] {
            ops.push(add(Sphere(c + rrr * v(uu * e[0], e[1] * 0.55, bt * 1.75), cfg.pick(0.2, 0.32)), 0.04));
        }
    }
    f.apply_ops(&ops);
    f.apply_ops(&cuts_);
    // his headstone, toppled forward
    let sr = rot(90.0, 0.0, 0.0) * rot(0.0, 6.0, 0.0);
    let sc = vv(2.3, -2.7, 0.5);
    let st = 0.75;
    f.add(Displace(ghoul::headstone(sc, sr, 2.7, st, 4.4), grain([(0.05, &n2)]), 0.05), 0.15);
    let ss = |x: f64, h: f64, d: f64| sc + sr * v(x, 0.0, h) + za * (st + d);
    if !cfg.fdm {
        for [a, b] in [[(0.0, 6.3), (0.0, 4.9)], [(-0.6, 5.9), (0.6, 5.9)]] {
            // cross at its head
            f.sub(Cone(ss(a.0, a.1, 0.05), ss(b.0, b.1, 0.05), 0.17, 0.17), 0.05);
        }
    }
    f.sub(Cone(ss(-2.8, 2.9, 0.12), ss(-0.9, 2.2, 0.12), 0.2, 0.2), 0.05); // crack under the heel
    f.sub(Cone(ss(-0.9, 2.2, 0.12), ss(-0.2, 0.2, 0.12), 0.18, 0.18), 0.05);
    let mut ops = Vec::new();
    for (x, y, r) in [
        (5.0, -2.6, 0.8),
        (3.8, -1.7, 1.0),
        (1.6, -1.6, 0.9),
        (0.2, -2.6, 0.7),
        (-6.2, -4.6, 0.6),
        (-3.2, -7.8, 0.75),
        (7.6, 1.6, 0.7),
        (-9.2, -0.4, 0.6),
        (-1.6, -5.0, 0.5),
        (8.3, -4.0, 0.5),
    ] {
        ops.push(add(
            Displace(
                Ellipsoid(vv(x, y, 0.15), v(r * 1.2, r, r * 0.8), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                soil.clone(),
                0.15,
            ),
            0.25,
        ));
    }
    f.apply_ops(&ops);
    // spade, stood in the heap
    let (s0, s1) = (vv(7.3, 4.6, 0.6), vv(8.1, 5.6, 10.2));
    let sxx = (s1 - s0).unit();
    let s_r = ghoul::frame(sxx, v(-0.45, -1.0, 0.0));
    let mut ops = Vec::new();
    ops.push(add(Displace(Ellipsoid(vv(7.3, 4.6, 0.0), v(1.9, 1.7, 1.0), M3::ID), soil.clone(), 0.18), 0.3));
    ops.push(add(Cuboid(s0 + sxx * 1.2, v(1.15, cfg.pick(0.34, 0.52), 1.5), 0.15, s_r), 0.08));
    ops.push(add(Cone(s0 + sxx * 2.0, s0 + sxx * 3.9, 0.62, 0.5), 0.12));
    ops.push(add(Cone(s0, s1, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.05));
    let (g0, g1) = (s1 - s_r.0[0] * 1.05, s1 + s_r.0[0] * 1.05);
    ops.push(add(Cone(g0, g1, cfg.pick(0.44, 0.52), cfg.pick(0.44, 0.52)), 0.12));
    f.apply_ops(&ops);
    // trunk
    let (p0, p1, p2, p3, p4) =
        (vv(0.0, 1.6, 12.0), vv(0.0, 1.25, 14.2), vv(0.0, 0.7, 16.5), vv(0.0, 0.0, 18.7), vv(0.0, -0.5, 19.6));
    let u = (p3 - p1).unit();
    let b = xa.cross(u).unit(); // b points forward
    let b = if b[1] < 0.0 { b } else { -b };
    let mm = M3([xa, -b, u]);
    let mut ops = Vec::new();
    let rib_c = (p2 + p3) * 0.5 + b * 0.25;
    ops.push(add(Displace(Ellipsoid(rib_c, v(2.3, 1.6, 2.45), mm), skin.clone(), 0.07), 0.0));
    ops.push(add(Displace(Ellipsoid(p1 + b * 0.05, v(1.5, 1.05, 1.8), mm), skin.clone(), 0.07), 0.6));
    ops.push(add(Displace(Ellipsoid(p0, v(1.9, 1.4, 1.35), mm), skin.clone(), 0.07), 0.6));
    ops.push(add(Ellipsoid(p3 - u * 0.2, v(2.3, 0.75, 0.6), mm), 0.5)); // trapezius
    f.apply_ops(&ops);
    let mut ops = Vec::new();
    let rr = cfg.pick(0.3, 0.45);
    for z in [1.2_f64, 0.45, -0.3, -1.05] {
        let s = (1.0 - (z / 2.5).powi(2)).sqrt();
        for sx in [-1.0, 1.0] {
            let mut pts = Vec::new();
            for phi in linspace(-20.0, 66.0, 10) {
                let ph = phi.to_radians();
                pts.push(rib_c + xa * sx * 2.32 * s * ph.cos() + b * 1.62 * s * ph.sin() + u * (z - 0.5 * (phi + 20.0) / 86.0));
            }
            ops.push(add(Tube::new(&pts, &linspace(rr, rr * 0.85, 10).collect::<Vec<_>>(), false), 0.16));
        }
    }
    let (st0, st1) = (rib_c + b * 1.55 + u * 1.3, rib_c + b * 1.5 - u * 1.1);
    ops.push(add(Cone(st0, st1, cfg.pick(0.27, 0.4), cfg.pick(0.27, 0.4)), 0.2));
    let mut sh = Pair([V3::default(); 2]);
    for sx in [-1.0, 1.0] {
        sh[sx] = p3 + xa * sx * 2.4 + b * 0.1;
        ops.push(add(Cone(st0 + u * 0.2, sh[sx] + b * 0.2 + u * 0.15, cfg.pick(0.28, 0.42), 0.34), 0.18));
        ops.push(add(Ellipsoid(sh[sx] + u * 0.1, v(0.65, 0.65, 0.55), mm), 0.3));
    }
    f.apply_ops(&ops);
    // legs, trousers
    let (mut ops, mut segs) = (Vec::new(), Vec::new());
    let step = 2.0 * st - 0.25;
    let legs = Pair([
        (v(-1.9, 0.9, 6.4), v(-2.1, 4.6, 2.1), v(-2.2, 2.9, 0.45), [-0.1, -1.0]),
        (v(2.1, -3.1, 8.6), v(2.2, -3.4, step + 1.35), v(2.3, -5.4, step + 0.45), [0.12, -1.0]),
    ]);
    for sx in [1.0, -1.0] {
        let (kk, aa, bb, fw) = legs[sx];
        let hip = p0 + xa * sx * 1.1 - u * 0.3;
        let (knee, ankle, ball) = (vv(kk[0], kk[1], kk[2]), vv(aa[0], aa[1], aa[2]), vv(bb[0], bb[1], bb[2]));
        let out = ghoul::bend_out(hip, knee, ankle);
        let (th, sd) = ((knee - hip).unit(), (ankle - knee).unit());
        let rmin = cfg.pick(0.34, 0.56);
        let thigh = ghoul::seg(
            cfg,
            hip,
            knee,
            out,
            &[[0.0, 1.0, 1.0, -0.05], [0.3, 0.92, 0.95, 0.06], [0.65, 0.7, 0.72, 0.04], [1.0, 0.6, 0.55, -0.02]],
            Some(rmin),
        );
        let shin = ghoul::seg(
            cfg,
            knee,
            ankle,
            out,
            &[[0.0, 0.6, 0.56, 0.0], [0.34, 0.56, 0.68, -0.18], [0.65, 0.44, 0.48, -0.08], [1.0, 0.38, 0.38, 0.0]],
            Some(rmin),
        );
        ops.push(add(Displace(thigh.clone(), skin.clone(), 0.06), 0.35));
        ops.push(add(Displace(shin.clone(), skin.clone(), 0.05), 0.25));
        ops.push(add(Ellipsoid(knee + out * 0.38, v(0.38, 0.24, 0.45), ghoul::frame((th - sd).unit(), out)), 0.12));
        let g = ball[2] - 0.45;
        ghoul::foot(cfg, &mut ops, ankle, ball, v(fw[0], fw[1], 0.0), g, -sx);
        let zc = knee[2] - (if sx > 0.0 { 2.0 } else { 1.4 });
        let kx = knee;
        let keep = move |p: V3| {
            let a = (p[1] - kx[1]).atan2(p[0] - kx[0]);
            (zc + 0.42 * (4.0 * a + sx).sin() + 0.18 * (7.0 * a).sin() - p[2]) * 0.75
        };
        segs.push(Garment::new(cfg, vec![Box::new(thigh), Box::new(shin)], cfg.pick(0.36, 0.42)).blend(0.4).keep(keep));
    }
    ghoul::sturdy(&mut ops, cfg.pick(0.2, 0.5));
    f.apply_ops(&ops);
    for gg in segs {
        f.add(Displace(gg, grain([(0.1, &n2), (0.03, &n1)]), 0.12), 0.1);
    }
    // coat: yoke, back, skirts, lapels, belt
    let mut ops = Vec::new();
    let ct = cfg.pick(1.1, 1.5);
    let back = v(0.0, 1.0, 0.0);
    let ctop = p3 - b * 0.95 - u * 0.2;
    ops.push(add(
        Displace(
            ghoul::flap(
                ctop,
                xa,
                back,
                (ctop[2] - (tt + 4.6), 2.2, 3.6),
                ct,
                (cfg.pick(0.45, 0.4), 3.2),
                seed + 5,
                ghoul::Hang { cup: 0.1, lean: 0.2, jag: cfg.pick(0.95, 0.5) },
            ),
            cloth.clone(),
            0.03,
        ),
        0.3,
    ));
    for sx in [-1.0, 1.0] {
        ops.push(add(
            Displace(
                ghoul::flap(
                    p0 + xa * sx * 1.75 + u * 0.3 + back * 0.3,
                    back,
                    xa * sx,
                    (5.2 + 0.7 * sx, 1.2, 2.0),
                    ct,
                    (cfg.pick(0.3, 0.25), 1.8),
                    (seed as f64 + 7.0 + sx) as u64,
                    ghoul::Hang { cup: 0.08, lean: 0.2, jag: cfg.pick(0.7, 0.4) },
                ),
                cloth.clone(),
                0.03,
            ),
            0.3,
        ));
        let lp = catmull(
            &[
                p3 + xa * sx * 1.5 - b * 0.7 + u * 0.35,
                p3 + xa * sx * 1.55 + b * 0.35 + u * 0.55,
                rib_c + xa * sx * 1.55 + b * 1.35 + u * 0.8,
                rib_c + xa * sx * 1.75 + b * 1.15 - u * 1.1,
                p1 + xa * sx * 1.45 + b * 0.75 - u * 0.4,
                p0 + xa * sx * 1.5 + b * 0.95 + u * 0.3,
            ],
            16,
        );
        for (q0, q1) in lp.windows(2).map(|w| (w[0], w[1])) {
            // open front edge of the coat
            let nr = ((q0 + q1) * 0.5 - (rib_c - b * 0.6)).unit();
            ops.push(add(
                Cuboid(
                    (q0 + q1) * 0.5,
                    v(0.72, cfg.pick(0.3, 0.5), (q1 - q0).len() / 2.0 + 0.15),
                    0.12,
                    ghoul::frame(q1 - q0, nr),
                ),
                0.1,
            ));
        }
    }
    let belt = linspace(0.0, 2.0 * PI, 97)
        .map(|a| p0 + u * (0.55 + 0.08 * a.sin()) - b * 1.5 * a.sin() + xa * 2.05 * a.cos())
        .collect::<Vec<_>>();
    for (q0, q1) in belt.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(
            Cuboid(
                (q0 + q1) * 0.5,
                v(0.5, cfg.pick(0.3, 0.5), (q1 - q0).len() / 2.0 + 0.12),
                0.1,
                ghoul::frame(q1 - q0, (q0 + q1) * 0.5 - p0),
            ),
            0.05,
        ));
    }
    let bk = p0 + u * 0.55 + b * 1.72;
    f.apply_ops(&ops);
    f.add(Cuboid(bk, v(0.75, 0.3, 0.68), 0.12, mm), 0.05);
    f.sub(Cuboid(bk + b * 0.3, v(0.42, 0.18, 0.35), 0.05, mm), 0.04);
    // arms
    let mut ops = Vec::new();
    let (e_r, w_r) = (vv(-4.8, -0.9, 17.2), vv(-5.6, -4.8, 19.2));
    let (e_l, w_l) = (vv(4.7, 1.3, 15.6), vv(5.2, -2.1, 13.9));
    for (sx, e, w) in [(-1.0, e_r, w_r), (1.0, e_l, w_l)] {
        ghoul::arm(cfg, &mut ops, sh[sx], e, w, skin.clone(), xa * sx + u * 0.6, 1.08);
    }
    point_hand(cfg, &mut ops, w_r, v(-0.3, -1.0, 0.12), v(0.25, 0.0, -1.0), 1.12);
    let (gf, gp) = (v(0.05, -1.0, -0.25).unit(), v(-1.0, 0.0, 0.0));
    ghoul::left_hand(cfg, &mut ops, w_l, gf, gp, 1.1, 4.0, 60.0, 0.4, 40.0);
    ghoul::sturdy(&mut ops, cfg.pick(0.26, 0.5));
    f.apply_ops(&ops);
    for (sx, e, cut) in [(-1.0, e_r, 0.72), (1.0, e_l, 0.95)] {
        // torn sleeves
        let ax = (e - sh[sx]).unit();
        let ll = (e - sh[sx]).len() * cut;
        let o1 = za.perp(ax);
        let o2 = ax.cross(o1);
        let s = sh[sx];
        let keep = move |p: V3| {
            let (x, y, z) = (p[0] - s[0], p[1] - s[1], p[2] - s[2]);
            let a = (x * o2[0] + y * o2[1] + z * o2[2]).atan2(x * o1[0] + y * o1[1] + z * o1[2]);
            (x * ax[0] + y * ax[1] + z * ax[2] - ll - 0.28 * (3.0 * a + sx).sin() - 0.1 * (6.0 * a).sin()) * 0.75
        };
        f.add(
            Displace(
                Garment::new(cfg, vec![Box::new(Cone(s - ax * 0.3, e, 0.72, 0.62))], cfg.pick(0.3, 0.38)).keep(keep),
                grain([(0.1, &n2)]),
                0.1,
            ),
            0.12,
        );
    }
    // the sword through his chest
    let dv = v(-0.38, -1.0, -0.34).unit();
    let wv = v(1.0, 0.0, 0.7).perp(dv);
    let b_r = M3([wv, dv.cross(wv), dv]);
    let c0 = rib_c - xa * 0.3 - u * 0.1;
    let (pt, gd) = (c0 + dv * 6.6, c0 - dv * 4.1);
    let (bw, bh) = (0.78, cfg.pick(0.33, 0.52));
    let ll = (pt - gd).len();
    let mut ops = Vec::new();
    ops.push(add(Cuboid(gd + dv * (ll - 2.3) / 2.0, v(bw, bh, (ll - 2.3) / 2.0), 0.12, b_r), 0.0));
    for t0 in linspace(0.0, 1.0, 26).take(25) {
        // point
        ops.push(add(
            Cuboid(pt - dv * 2.3 * (1.0 - t0), v((bw * (1.0 - t0).powf(0.8)).max(cfg.pick(0.3, 0.45)), bh, 0.1), 0.08, b_r),
            0.03,
        ));
    }
    ops.push(add(Cone(gd - wv * 1.75, gd + wv * 1.75, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)), 0.08));
    for sg in [-1.0, 1.0] {
        ops.push(add(Sphere(gd + wv * sg * 1.8, cfg.pick(0.54, 0.6)), 0.08));
    }
    let ge = gd - dv * 2.5;
    ops.push(add(Cone(gd, ge, cfg.pick(0.42, 0.52), cfg.pick(0.42, 0.52)), 0.05));
    for z in arange(0.5, 2.3, 0.45).collect::<Vec<_>>() {
        ops.push(add(Ring(gd - dv * z, dv.unit(), cfg.pick(0.38, 0.46), 0.14), 0.05));
    }
    ops.push(add(Sphere(ge - dv * 0.35, 0.72), 0.08));
    f.apply_ops(&ops);
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            // fuller on the length that stands out
            f.sub(Cone(c0 + dv * 1.9 + b_r.0[1] * sg * 0.42, pt - dv * 2.4 + b_r.0[1] * sg * 0.42, 0.18, 0.18), 0.04);
        }
    }
    // neck, head, hair
    let hc = vv(-0.15, -1.75, 22.1);
    let hf = v(-0.24, -1.0, -0.06).unit();
    let hu = v(-0.07, 0.0, 1.0).perp(hf);
    let hs = hf.cross(hu).unit();
    let hs = if hs[0] > 0.0 { hs } else { -hs };
    let qq = |x: f64, y: f64, z: f64| hc + hs * x + hf * y + hu * z;
    let mut ops = Vec::new();
    ops.push(add(
        Displace(
            ghoul::seg(
                cfg,
                p4 - u * 0.6,
                hc - hu * 0.9 - hf * 0.6,
                -b,
                &[[0.0, 1.05, 0.95, 0.0], [0.5, 0.8, 0.8, 0.0], [1.0, 0.78, 0.78, 0.0]],
                None,
            ),
            skin.clone(),
            0.05,
        ),
        0.4,
    ));
    ops.push(add(Cone(hc - hu * 1.9, st0, 0.6, 0.5), 0.3));
    f.apply_ops(&ops);
    let (hadd, hcut, mut hdet) = ghoul::head(cfg, hc, hf, hu, skin.clone());
    let ear = [-1.0, 1.0].into_iter().map(|sx| [qq(sx * 1.25, -0.25, 0.0), qq(sx * 2.25, -1.75, 0.85)]).collect::<Vec<_>>();
    let is_ear = |o: &Op| {
        let (lo, hi) = o.prim.bbox();
        let c = (lo + hi) * 0.5;
        ear.iter().any(|&[a, z]| {
            let t = ((c - a).dot(z - a) / (z - a).dot(z - a)).clamp(0.0, 1.0);
            (c - a - (z - a) * t).len() < 0.06
        })
    };
    f.apply_ops(&hadd.into_iter().filter(|o| !is_ear(o)).collect::<Vec<_>>());
    f.apply_ops(&cuts(hcut.into_iter().skip(2).collect()));
    if cfg.fdm {
        // eyes, nasal bridge and tongue: a row of teeth would close the mouth
        hdet = hdet.into_iter().enumerate().filter(|(i, _)| [0, 1, 2, 13].contains(i)).map(|(_, o)| o).collect();
    }
    f.apply_ops(&hdet);
    let mut ops = Vec::new();
    ops.push(add(Displace(Ellipsoid(qq(0.0, -0.78, 0.62), v(1.5, 1.78, 1.5), M3([hs, hf, hu])), cloth.clone(), 0.03), 0.12));
    let n = cfg.choose(19, 12);
    let wind = hs * 1.0 - hf * 0.5; // the ends stream to his left and back
    for i in 0..n {
        // wet locks from the parting over the temples and the back of the head, blown aside at the ends
        let a = (-128.0 + 256.0 * (i as f64 + rng.uniform(-0.25, 0.25)) / (n as f64 - 1.0)).to_radians();
        let (sa, ca) = (a.sin(), a.cos());
        let ln = rng.uniform(2.6, 5.2);
        let g = rng.uniform(0.5, 1.5) * (if sa > -0.3 { 1.0 } else { 0.45 });
        let j = rng.uniform(-0.3, 0.3);
        let hr = cfg.pick(rng.uniform(0.3, 0.44), 0.52);
        let lift = rng.uniform(0.0, 0.14);
        let pts = vec![
            qq(0.45 * sa, -0.75 - 0.55 * ca, 1.92),
            qq((1.42 + lift) * sa, -0.72 - (1.66 + lift) * ca, 1.0),
            qq((1.56 + lift) * sa, -0.75 - (1.8 + lift) * ca, -0.6),
            qq(1.75 * sa + 0.5 * j, -0.8 - 1.95 * ca - 0.4 * j, -0.6 - 0.5 * ln) + wind * 0.25 * g,
            qq(1.8 * sa - 0.4 * j, -0.8 - 2.05 * ca + 0.5 * j, -0.6 - 0.8 * ln) + wind * 0.8 * g,
            qq(1.85 * sa + 0.6 * j, -0.85 - 2.1 * ca, -0.6 - ln) + wind * 1.7 * g,
        ];
        let c = catmull(&pts, 5);
        let rs = linspace(0.0, 1.0, c.len())
            .map(|t| {
                if t < 0.6 {
                    hr * (0.8 + 0.45 * (PI * (t * 1.2).min(1.0)).sin())
                } else {
                    (hr * (1.2 - 0.6 * (t - 0.6) / 0.4)).max(cfg.pick(0.27, 0.48))
                }
            })
            .collect::<Vec<_>>();
        ops.push(add(Tube::new(&c, &rs, false), 0.05));
    }
    f.apply_ops(&ops);
    let head_top = hc[2] + 2.1 - hh;
    // noose and its cut end
    let mut ops = Vec::new();
    let r = cfg.pick(0.34, 0.52);
    let nc = p4 + u * 0.15 + b * 0.75;
    let ring = linspace(0.0, 2.0 * PI, 30)
        .map(|a| nc + xa * 1.35 * a.cos() + b * 1.3 * a.sin() - u * 0.35 * a.sin())
        .collect::<Vec<_>>();
    rope(&mut ops, &ring, r, 0.06);
    let k0 = nc + xa * 0.85 + b * 1.25 - u * 0.3;
    let kd = v(0.5, -0.45, -0.8).unit();
    for z in arange(0.0, 1.9, 0.44).collect::<Vec<_>>() {
        // hangman's coils
        ops.push(add(Ring(k0 + kd * z, kd.unit(), 0.36, cfg.pick(0.29, 0.4)), 0.06));
    }
    ops.push(add(Cone(k0, k0 + kd * 1.8, 0.36, 0.36), 0.05));
    let grip = w_l + gf * (1.45 * 1.1 + 0.2) + gp.perp(gf) * 0.7;
    let k1 = k0 + kd * 1.8;
    let tail = catmull(
        &[
            k1,
            k1 + v(0.7, -0.5, -1.3),
            grip + v(-0.35, 0.0, 1.5),
            grip,
            grip + v(0.1, -0.1, -1.6),
            grip + v(0.35, 0.15, -3.4),
            grip + v(0.15, 0.3, -4.8),
        ],
        7,
    );
    rope(&mut ops, &tail, r, 0.06);
    let ee = tail[tail.len() - 1];
    for a in [0.3_f64, 2.3, 4.4] {
        // frayed strands
        ops.push(add(Cone(ee, ee + v(0.55 * a.cos(), 0.55 * a.sin(), -1.0), cfg.pick(0.3, 0.48), cfg.pick(0.24, 0.46)), 0.05));
    }
    f.apply_ops(&ops);
    f.map(|_, d| d - cfg.pick(0.035, 0.06)); // grow the skin a little: margin for the thinnest edges
    f.floor(hh - 0.6);
    f.within(r_top - 0.12);
    f.fill_voids();
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&f.to_solid()?);
    let out = largest(out);
    figure(out, &[("head_top", head_top)])
}
