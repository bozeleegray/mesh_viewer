//! Salamander, Large, 50 mm base: a fire-serpent of the elemental plane, its long scaled tail coiled
//! round the base and rearing up into a muscular humanoid torso, lunging with a barbed spear held in both
//! hands, flames streaming off its spine and the frill behind its head.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::fiend::{cubic, lick};
use crate::kits::pose::{arm, torso, Pose, Sides};
use crate::kits::serpent::Scales;
use crate::kits::talons::hand;
use crate::rng::Rng;
use crate::sdf::{add, rod, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

/// Centre line from the hips down behind, then a spiral round the figure to the tip; with radii.
fn tail_curve(pelvis: V3, zf: impl Fn(f64) -> f64) -> (Vec<V3>, Vec<f64>) {
    let rise = [pelvis + v(0.0, 0.5, -1.0), pelvis + v(0.0, 4.0, -6.0), v(0.0, 8.5, zf(6.0)), v(0.0, 8.8, zf(3.4))];
    let mut pts: Vec<V3> = linspace(0.0, 1.0, 14).map(|t| cubic(&rise, t)).collect();
    let n = 70;
    for i in 1..(n + 1) {
        let u = i as f64 / n as f64;
        let th = (90.0 + 395.0 * u).to_radians();
        let r = 8.8 + 11.0 * u;
        let rt = 3.4 * (1.0 - u) + 0.6 * u;
        pts.push(v(r * th.cos() * 0.98, r * th.sin(), zf(rt * 0.9 + 0.1 * (1.0 - u))));
    }
    let m = pts.len();
    let mut rads = (0..m)
        .map(|i| {
            if i < 14 {
                4.5 - 1.1 * i as f64 / 13.0
            } else {
                3.4 * (1.0 - (i as f64 - 13.0) / n as f64) + 0.6 * (i as f64 - 13.0) / n as f64
            }
        })
        .collect::<Vec<_>>();
    rads[0] = 4.3;
    (pts, rads)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 9090;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let h1 = cfg.vox(0.15);
    let zs = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    // the spear raised clear of the snout
    let js = Pose {
        scale: 1.6,
        pelvis: v(0.0, 3.0, zs(15.0)),
        pelvis_rot: v(6.0, 0.0, 0.0),
        chest_rot: v(14.0, 0.0, 18.0),
        head_rot: v(-12.0, 0.0, 12.0),
        span_mul: 0.95,
        head_scale: 1.05,
        ankle: Sides(v(-2.0, 3.0, zs(1.0)), v(2.0, 3.0, zs(1.0))),
        hand: Sides(v(-4.0, -7.0, zs(17.0)), v(6.0, -7.0, zs(26.0))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.5), v(0.8, 0.4, -0.8)),
        ..Pose::default()
    }
    .solve();
    let s = js.s;
    let mut ops = torso(&js, -0.3, 1.05);
    let pc = |q: V3| js.chest + js.rc * (q * s);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.0, true));
        // pectorals
        // deltoids
        ops.extend([
            add(Ellipsoid(pc(v(sx * 1.35, -1.75, 1.45)), v(1.35, 0.6, 0.95) * s, js.rc), 0.5),
            add(Ellipsoid(js.sh[sx] + js.rc * v(sx * 0.45, -0.1, 0.25) * s, v(1.05, 1.15, 1.0) * s, js.rc), 0.5),
        ]);
        // abdominal blocks
        for j in 0..3 {
            ops.push(add(Ellipsoid(pc(v(sx * 0.6, -1.75, -0.6 - 0.95 * j as f64)), v(0.62, 0.42, 0.48) * s, js.rc), 0.35));
        }
    }

    // the spear through both hands
    let (h_r, h_l) = (js.hand[-1.0], js.hand[1.0]);
    let ax = (h_l - h_r).unit();
    let (butt, tipb) = (h_r - ax * 11.0, h_l + ax * 10.5);
    let rh = cfg.r_haft(0.85);
    ops.push(add(Cone(butt, tipb, rh, rh * 0.92), 0.0));
    let mut hops = Vec::<Op>::new();
    for (sx, c) in [(-1.0, h_r), (1.0, h_l)] {
        let wr = js.wrist[sx];
        hops.extend(hand(cfg, wr, (c - wr).unit(), (ax.cross(UP) * -sx + v(0.0, 0.0, -0.3)).unit(), s * 1.1, 6.0, 62.0, 0.8));
    }

    // the tail
    let (pts, rads) = tail_curve(js.pelvis, zs);
    for i in 0..(pts.len() - 1) {
        ops.push(add(Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), if i < 14 { 0.6 } else { 0.35 }));
    }
    let end = pts[pts.len() - 1];
    let on = (end - pts[pts.len() - 2]).unit();
    ops.push(add(Cone(end, end + on * 1.4, rads[rads.len() - 1], cfg.tip(0.3)), 0.2));

    // head: a reptilian wedge snout, brow, open fanged jaw, eyes
    let (rhs, hs) = (js.rh, js.hs);
    let ps = |q: V3| js.head + rhs * (q * hs);
    let e = |q: V3, r: V3| Ellipsoid(ps(q), r * hs, rhs);
    // upper snout
    // lower jaw, dropped
    ops.extend([
        add(e(v(0.0, 0.3, 0.2), v(1.9, 2.2, 1.8)), 0.0),
        add(e(v(0.0, -1.8, -0.3), v(1.25, 1.9, 0.95)), 0.6),
        add(e(v(0.0, -1.5, -1.45), v(1.1, 1.7, 0.55)), 0.4),
        add(Cone(js.neck - UP, ps(v(0.0, 0.4, -0.8)), 1.6 * s, 1.3 * s), 0.6),
    ]);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, zs(58.0)), h1);
    f.apply_ops(&ops);
    f.apply_each(&hops);

    // scales: rows over the tail crossed by raised chevron bands, and fiery scales over the torso
    Scales { amp: fp(0.24, 0.3), from: 1.0, around: 18, long: 1.0, band: Some((6.5, 0.9, fp(0.22, 0.26))) }
        .apply(&mut f, &pts, &rads);
    let tpts = [js.pelvis + v(0.0, 0.0, -1.0), js.chest, js.neck - v(0.0, 0.0, 0.6)];
    Scales { amp: fp(0.16, 0.24), from: 0.6, around: 34, long: 0.75, band: None }.apply(
        &mut f,
        &tpts,
        &[5.5 * s, 4.8 * s, 3.0 * s],
    );
    // the gape, deep
    f.sub(e(v(0.0, -2.45, -1.05), v(0.98, 1.5, 0.42)), 0.15);
    // the lower jaw, dropped further
    f.add(e(v(0.0, -1.35, -1.85), v(1.0, 1.6, 0.42)), 0.35);
    for sx in [-1.0, 1.0] {
        // brow ridge
        f.add(e(v(sx * 0.85, -1.2, 0.55), v(0.55, 0.75, 0.3)), 0.25);
        // eye
        f.add(Sphere(ps(v(sx * 0.98, -1.35, 0.25)), 0.38 * hs), 0.05);
        if !cfg.fdm {
            // slit pupil
            f.sub(rod(ps(v(sx * 1.28, -1.45, 0.55)), ps(v(sx * 1.28, -1.45, -0.05)), 0.12), 0.02);
        }
        // nostril
        f.sub(Sphere(ps(v(sx * 0.35, -3.55, -0.05)), rf(0.16)), 0.03);
        // fewer, bigger fangs, readable at print scale
        for j in 0..3 {
            let y = -3.25 + 0.75 * j as f64;
            let ln = if j == 0 { 0.75 } else { 0.55 };
            f.add(
                Cone(
                    ps(v(sx * 0.72 * (0.7 + 0.12 * j as f64), y, -0.72)),
                    ps(v(sx * 0.7 * (0.7 + 0.12 * j as f64), y, -0.72 - ln)),
                    rf(0.3),
                    cfg.tip(0.12),
                ),
                0.03,
            );
            f.add(
                Cone(
                    ps(v(sx * 0.66 * (0.7 + 0.12 * j as f64), y + 0.3, -1.6)),
                    ps(v(sx * 0.64 * (0.7 + 0.12 * j as f64), y + 0.3, -1.6 + ln * 0.85)),
                    rf(0.28),
                    cfg.tip(0.12),
                ),
                0.03,
            );
        }
    }

    // the crown frill: swept-back spines, wreathed in flame
    let mut fops = Vec::new();
    for j in 0..9 {
        let a = (-80.0 + 160.0 * j as f64 / 8.0).to_radians();
        let b = ps(v(1.6 * a.sin(), 0.6 + 0.6 * a.cos(), 1.1 + 0.6 * a.cos()));
        let d = (rhs * v(0.7 * a.sin(), 1.0, 0.8 * a.cos() + 0.2)).unit();
        let ln = 3.2 - 1.2 * a.sin().abs();
        f.add(Cone(b, b + d * ln, rf(0.6), rf(0.26)), 0.2);
        lick(
            cfg,
            &mut fops,
            b + d * ln * 0.3,
            (d + v(0.0, 0.5, 0.9)).unit(),
            rng.uniform(3.4, 5.0) * (if j % 2 == 0 { 1.0 } else { 0.75 }),
            rf(0.85),
            &mut rng,
            v(0.0, 1.2, 0.5),
            true,
            9,
        );
    }

    // spine ridge down the back
    for j in 0..9 {
        let t = j as f64 / 8.0;
        let q = pc(v(0.0, 2.6 - 0.3 * t, 2.8 - 5.0 * t));
        let tp = f.surface_point(q - js.rc * v(0.0, 2.0, 0.0) * s, js.rc * v(0.0, 1.0, 0.3), 8.0);
        if let Some(tp) = tp {
            let d = (js.rc * v(0.0, 1.0, 0.9)).unit();
            f.add(Cone(tp - d * 0.3, tp + d * (1.5 - 0.5 * t), rf(0.55), cfg.tip(0.2)), 0.15);
        }
    }
    // spines raking back off the shoulders
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            let q = js.sh[sx] + js.rc * v(sx * (0.3 + 0.35 * j as f64), 0.5 + 0.25 * j as f64, 1.0 - 0.15 * j as f64) * s;
            let d = (js.rc * v(sx * 0.5, 0.9, 0.9)).unit();
            f.add(Cone(q - d * 0.3, q + d * (1.9 - 0.4 * j as f64), rf(0.55), cfg.tip(0.16)), 0.12);
        }
    }

    // a girdle of overlapping scale plates where the hips meet the tail, with a front boss
    let gc = js.pelvis + js.rp * v(0.0, 0.0, 0.4) * s;
    for j in 0..16 {
        let a = TAU * j as f64 / 16.0;
        let dv = js.rp * v(a.cos(), a.sin(), 0.0);
        let tp = f.surface_point(gc, dv, 9.0);
        if let Some(tp) = tp {
            let rg = M3([(js.rp * UP).cross(dv), dv, js.rp * UP]) * rot(-12.0, 0.0, 0.0);
            f.add(Ellipsoid(tp - dv * 0.1, v(1.05, 0.42, 0.9) * s, rg), 0.08);
        }
    }
    let tpb = f.surface_point(gc, js.rp * v(0.0, -1.0, 0.0), 9.0);
    if let Some(tpb) = tpb {
        let nb = js.rp * v(0.0, -1.0, 0.0);
        // boss
        f.add(Ellipsoid(tpb + nb * 0.2, v(1.0, 0.5, 1.0) * s, js.rp), 0.08);
        f.add(Sphere(tpb + nb * 0.7, rf(0.5)), 0.05);
    }
    // flame tongues licking down from the front of the girdle (ported from #1505); own random stream
    let mut rng_b = Rng::new(SEED + 11);
    for j in 0..5 {
        let a = (-60.0 + 30.0 * j as f64).to_radians();
        let bq = f.surface_point(gc, (js.rp * v(a.sin(), -a.cos(), 0.0)).unit(), 10.0);
        if let Some(bq) = bq {
            lick(cfg, &mut fops, bq, v(a.sin() * 0.4, -0.8, -0.6).unit(), 2.6, rf(0.7), &mut rng_b, v(0.0, -1.0, -0.4), false, 9);
        }
    }

    // dorsal spines along the tail, flames off every third; ventral plates up the rising front
    let up = UP;
    for i in (4..(pts.len() - 4)).step_by(3) {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let sd = tg.cross(up);
        let mut dors = if sd.len() > 0.001 { sd.cross(tg).unit() } else { v(0.0, 1.0, 0.0) };
        if i < 14 {
            dors = (dors * 0.3 + v(0.0, 1.0, 0.2)).unit();
        }
        let r = rads[i];
        let base_p = pts[i] + dors * r * 0.75;
        let sl = 0.6_f64.max(1.8 * r / 3.6);
        f.add(Cone(base_p, base_p + (dors - tg * 0.5).unit() * sl, rf(0.5 * (r / 3.6).max(0.6)), cfg.tip(0.18)), 0.15);
        if i % 6 == 4 && i < (pts.len() - 16) {
            lick(
                cfg,
                &mut fops,
                base_p + dors * 0.4,
                (dors + up * 0.6).unit(),
                rng.uniform(2.6, 4.0),
                rf(0.75),
                &mut rng,
                v(0.0, 1.0, 0.5),
                true,
                9,
            );
        }
    }
    // ventral plates: broad flat scutes up the rising front
    for i in 3..13 {
        let tg = (pts[i + 1] - pts[i - 1]).unit();
        let belly = (v(0.0, -1.0, 0.0) - tg * tg.dot(v(0.0, -1.0, 0.0))).unit();
        let sd2 = tg.cross(belly).unit();
        f.add(Ellipsoid(pts[i] + belly * rads[i] * 0.82, v(rads[i] * 0.62, 0.45, 0.55), M3([sd2, belly, tg])), 0.12);
    }
    f.apply_ops(&fops);

    // spear head: a barbed flame-shaped blade, a binding below it, and a butt cap
    for j in 0..5 {
        f.add(Ring(tipb - ax * (0.4 + 0.35 * j as f64), ax.unit(), rh + 0.05, rf(0.18)), 0.03);
    }
    let sd = ax.cross(UP).unit();
    let blade_c = tipb + ax * 3.6;
    let mb = M3([sd, ax.cross(sd), ax]);
    f.add(Ellipsoid(blade_c, v(2.1, fp(0.55, 0.6), 4.2), mb), 0.2);
    // the mid-rib
    f.add(Ellipsoid(blade_c, v(0.5, 0.75, 3.6), mb), 0.2);
    f.add(Cone(blade_c + ax * 3.2, tipb + ax * 9.6, rf(0.65), cfg.tip(0.2)), 0.2);
    // barbs, and flame-curl edges
    for sx in [-1.0, 1.0] {
        let b0 = tipb + ax * 1.3 + sd * sx * 1.2;
        f.add(Cone(b0, b0 - ax * 2.0 + sd * sx * 2.0, rf(0.55), cfg.tip(0.18)), 0.1);
        for (ts, ln) in [(0.8, 1.5), (2.6, 1.2)] {
            let b1 = blade_c + ax * (ts - 1.2) + sd * sx * 1.6;
            f.add(Cone(b1, b1 + ax * ln + sd * sx * 1.0, rf(0.5), cfg.tip(0.16)), 0.1);
        }
    }
    f.add(Sphere(butt, rh * 1.5), 0.1);
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(js.head, UP, 5.0);
    let head_top = tp.ok_or("no head")?[2] - h;
    let m_fig = f.to_solid()?;

    // volcanic floor: lava rivulets winding through cracks, cinders and embers
    let mut gops = Vec::new();
    let lt = fp(0.34, 0.52);
    for ks in 0..5 {
        let a = TAU * ks as f64 / 5.0 + rng.uniform(-0.3, 0.3);
        let mut q = v(5.0 * a.cos(), 5.0 * a.sin(), zs(0.0));
        let mut dd = v(a.cos(), a.sin(), 0.0);
        for i in 0..22 {
            dd = (dd + v(rng.normal(0.0, 1.0) * 0.35, rng.normal(0.0, 1.0) * 0.35, 0.0)).unit();
            dd[2] = 0.0;
            q = q + dd * 0.85;
            if q[0].hypot(q[1]) > (r_top - 1.2) {
                break;
            }
            let w = 0.75 - 0.025 * i as f64;
            gops.push(add(Ellipsoid(q, v(w, w, lt), rot(0.0, 0.0, dd[1].atan2(dd[0]).to_degrees())), 0.25));
        }
    }
    // cinders
    for _ in 0..28 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(4.0, r_top - 1.5));
        let sz = rng.uniform(0.35, 0.7);
        gops.push(add(
            Cuboid(
                v(r * a.cos(), r * a.sin(), zs(0.15)),
                v(sz, sz * 0.8, sz * 0.6),
                0.08,
                rot(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 90.0)),
            ),
            0.05,
        ));
    }
    // embers
    for _ in 0..18 {
        let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(4.0, r_top - 1.5));
        gops.push(add(Sphere(v(r * a.cos(), r * a.sin(), zs(0.1)), rf(0.38)), 0.05));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(h - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
