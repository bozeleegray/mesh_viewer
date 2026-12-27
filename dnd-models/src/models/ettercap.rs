//! Ettercap, Medium, 25 mm base: a hunched spider-thing in humanoid shape crouched beside its web in a dark forest,
//! spindly arms raised with hooked claws, its fanged mandibles spread wide, a fat bulbous abdomen sagging behind, a
//! victim cocooned in silk hanging from the web strands.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, v};
use crate::kits::bones::{bezier_tube, bone};
use crate::kits::fur::{LockFur, fur_pass, limb_regions};
use crate::kits::pose::{Pose, Sides, arm, leg, torso};
use crate::kits::talons::hand;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Field, Func, Op, Prim, Sphere, add, sub};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const SEED: u64 = 4444;

fn ss(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Flat-ended upright cylinder from c up to c + h.
fn cyl(c: V3, r: f64, h: f64) -> impl Prim {
    Func(
        move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((p[2] - c[2] - h / 2.0).abs() - h / 2.0),
        c - v(r, r, 0.1),
        c + v(r, r, h + 0.1),
    )
}

/// Chitin plates: grooves along the seams between the cells of neighboring seeds, and a low dome in each plate's middle.
fn plates(f: &mut Field, seeds: &[V3], mask: impl Fn(V3) -> f64 + Sync, groove: f64, dome: f64) {
    f.map(|p, d| {
        let m = if d.abs() < 0.45 { mask(p) } else { 0.0 };
        if m <= 1e-3 {
            return d;
        }
        let (a, b) = seeds.iter().map(|q| (p - *q).len()).fold((f64::INFINITY, f64::INFINITY), |(a, b), l| (a.min(l), b.min(l.max(a))));
        d + m * (groove * ss(1.0 - (b - a) / 0.16) - dome * ss((b - a) / 0.7))
    });
}

/// A broken tree stump: flat-sided trunk with bark furrows, a jagged splintered top, flaring roots.
fn stump(cfg: &Cfg, c: V3, r: f64, h: f64, rng: &mut Rng) -> Vec<Op> {
    let mut ops = vec![add(cyl(c, r, h), 0.0)];
    for j in 0..9 {
        // bark furrows
        let a = 2.0 * PI * j as f64 / 9.0 + rng.uniform(-0.15, 0.15);
        let e = v(a.cos(), a.sin(), 0.0) * (r + 0.05);
        ops.push(sub(Cone(c + e + v(0.0, 0.0, 0.3), c + e + v(0.0, 0.0, h - 0.4), 0.16, 0.16), 0.06));
    }
    for j in 0..7 {
        // splinters round the broken top
        let a = 2.0 * PI * j as f64 / 7.0 + rng.uniform(-0.2, 0.2);
        let e = v(a.cos(), a.sin(), 0.0) * (r - 0.35);
        let top = c + e + v(0.0, 0.0, h);
        ops.push(add(
            Cone(top - v(0.0, 0.0, 0.6), top + v(0.0, 0.0, rng.uniform(0.5, 1.6)) + e * 0.1, cfg.pick(0.5, 0.65), cfg.pick(0.3, 0.6)),
            0.1,
        ));
    }
    for j in 0..4 {
        // flaring roots
        let a = 2.0 * PI * (j as f64 + 0.3) / 4.0 + rng.uniform(-0.3, 0.3);
        let e = v(a.cos(), a.sin(), 0.0);
        ops.push(add(Cone(c + e * (r - 0.2) + v(0.0, 0.0, 1.4), c + e * (r + 1.5) + v(0.0, 0.0, 0.05), 0.55, cfg.r_feature(0.35)), 0.35));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(0.085);
    let z = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let pose = Pose {
        scale: 0.9,
        pelvis: v(0.0, 1.8, z(9.8)),
        pelvis_rot: v(18.0, 0.0, 0.0),
        chest_rot: v(28.0, 0.0, 8.0),
        head_rot: v(-30.0, 0.0, -6.0),
        span_mul: 0.85,
        arm_mul: 1.25,
        head_scale: 1.0,
        ankle: Sides(v(-3.6, 3.4, z(1.6)), v(3.4, -0.6, z(1.6))),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        knee_pole: Sides(v(-0.9, -0.6, 0.0), v(0.9, -0.6, 0.0)),
        hand: Sides(v(-6.0, -4.0, z(18.0)), v(5.6, -5.6, z(16.0))),
        elbow_pole: Sides(v(-1.0, 0.4, -0.5), v(1.0, 0.4, -0.5)),
        ..Default::default()
    };
    let j = Pose::solve(&pose);
    let s = j.s;
    let rp = j.rp;
    let mut ops = torso(&j, -0.5, 0.85);
    let pp = |q: V3| j.pelvis + rp * (q * s);
    let ac = pp(v(0.0, 3.6, 0.6));
    let arad = v(2.8, 3.4, 2.6) * s;
    ops.push(add(Ellipsoid(ac, arad, rp), 0.8)); // bulbous abdomen
    ops.push(add(Ellipsoid(pp(v(0.0, 1.3, 0.3)), v(1.3, 1.0, 1.2) * s, rp), 0.5)); // narrow pedicel waist into it
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&j, sx, 0.72, true));
        ops.extend(leg(&j, sx, 0.72));
        ops.push(add(Sphere(j.elbow[sx], 0.72 * s), 0.2));
        ops.push(add(Sphere(j.knee[sx], 0.9 * s), 0.25));
        let (an, tf) = (j.ankle[sx], j.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let ball = v(an[0], an[1], z(0.4)) + tf * 1.0;
        ops.push(add(Cone(an, ball, 0.5, 0.42), 0.2));
        for a in [-1.0, 0.0, 1.0] {
            let dd = (tf + sd * a * 0.6).unit();
            ops.push(add(Cone(ball, ball + dd * 1.3, 0.32, 0.28), 0.08));
            ops.push(add(Cone(ball + dd * 1.3, ball + dd * 2.0 + v(0.0, 0.0, -0.35), 0.28, cfg.r_feature(0.25)), 0.04));
        }
    }
    // head: bulbous dome over a jutting face plate
    let rh = j.rh;
    let hc = j.head;
    let hs = j.hs;
    let p = |q: V3| hc + rh * (q * hs);
    let e = |q: V3, rr: V3| Ellipsoid(p(q), rr * hs, rh);
    ops.push(add(e(v(0.0, 0.2, 0.4), v(1.9, 2.3, 2.0)), 0.0));
    ops.push(add(e(v(0.0, -1.2, -0.9), v(1.4, 1.2, 1.0)), 0.6));
    ops.push(add(Cone(j.neck - v(0.0, 0.0, 0.6), p(v(0.0, 0.3, -1.4)), 0.9 * s, 0.8 * s), 0.4));
    let mut hands = Vec::new();
    for sx in [-1.0, 1.0] {
        let fwd = (j.hand[sx] - j.elbow[sx] + v(0.0, 0.0, 0.4)).unit();
        hands.extend(hand(cfg, j.wrist[sx], fwd, v(0.0, -0.6, -0.6), 1.0, 20.0, 48.0, 0.9));
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z(24.0)), hh);
    f.apply_ops(&ops);
    // chitin plates over the torso and head dome (cellular seams), replacing the knobbled lumps
    let mut pts = Vec::new();
    for _ in 0..140 {
        let dd = rng.normal3(0.0, 1.0).unit();
        let o = if rng.unit() < 0.7 { j.chest } else { hc };
        if let Some(tp) = f.surface_point(o, dd, 8.0) {
            pts.push(tp);
        }
    }
    let ch = j.chest;
    let plate_mask = |q: V3| {
        let near = ((q - ch).len() / (3.4 * s)).min((q - hc).len() / (2.6 * hs));
        ss((1.0 - near) / 0.2) * ss((rp.inv(q - ac).zip(arad, |a, b| a / b).len() - 1.05) / 0.15)
    };
    plates(&mut f, &pts, plate_mask, cfg.pick(0.09, 0.12), 0.04);
    // coarse hair: shaggy on the abdomen, stiff and lying along the forearms and shins
    let mut regs = vec![LockFur::new(
        cfg,
        vec![(pp(v(0.0, 1.8, 0.4)), pp(v(0.0, 6.0, 0.3)), 3.0 * s)],
        rp * v(0.0, 1.0, -0.25),
        0.24,
        0.38,
        0.07,
        SEED + 1,
    )];
    let mut segs = Vec::new();
    for sx in [-1.0, 1.0] {
        segs.extend([(j.elbow[sx], j.wrist[sx], 0.75), (j.knee[sx], j.ankle[sx], 0.8)]);
    }
    if !cfg.fdm {
        // (on FDM the limb hair would only blur the 1 mm feet and claws)
        regs.extend(limb_regions(cfg, &segs, SEED + 10, 0.2, 0.34, 0.07));
    }
    fur_pass(&mut f, &regs, &LockFur::new(cfg, vec![], v(0.0, 0.0, -1.0), 0.3, 2.0, 0.0, SEED + 20), &[], 0.9);
    // abdomen: transverse bands, deeper over the back, and a dorsal folium of chevrons (resin)
    if !cfg.fdm {
        f.map(|p, d| {
            if d.abs() >= 0.45 {
                return d;
            }
            let q = rp.inv(p - ac).zip(arad, |a, b| a / b);
            let on = ss((1.25 - q.len()) / 0.15) * ss((q[1] + 0.55) / 0.2);
            let top = ss((q[2] + 0.2) / 0.5);
            let band = ss(((q[1] * 11.0 + 0.6).sin() - 0.55) / 0.35);
            let chevron = ss((((q[1] + 1.6 * q[0].abs()) * 14.0).sin() - 0.4) / 0.4) * ss((0.35 - q[0].abs()) / 0.12) * top;
            d + on * (0.07 * band * (0.4 + 0.6 * top) + 0.06 * chevron)
        });
    }
    f.apply_ops(&hands);
    // eight eyes in a spider's layout: two big principal eyes, smaller laterals, a posterior arc
    for (x, y, zz, rr) in [(0.3, -2.13, 0.45, 0.46), (0.9, -1.9, 0.3, 0.33), (0.42, -1.72, 1.4, 0.34), (1.25, -1.2, 1.15, 0.3)] {
        for sx in [-1.0, 1.0] {
            let q = p(v(sx * x, y, zz));
            let out = (q - p(v(0.0, 0.0, 0.3))).unit();
            f.sub(Sphere(q + out * 0.05, cfg.r_feature(rr) + 0.06), 0.08); // socket
            f.add(Sphere(q - out * 0.05, cfg.r_feature(rr)), 0.02); // glossy dome
        }
    }
    // two separate chelicerae: stout basal segments with tooth rows, curved fangs hooking inward
    for sx in [-1.0, 1.0] {
        let (b0, b1) = (p(v(sx * 0.55, -1.9, -1.35)), p(v(sx * 0.62, -2.35, -2.15)));
        f.add(Cone(b0, b1, 0.55 * hs, 0.45 * hs), 0.15); // basal segment
        for jj in 0..3 {
            // teeth along its inner edge
            let q = b0 + (b1 - b0) * (0.35 + 0.25 * jj as f64) + rh * v(-sx * 0.38, -0.1, 0.0) * hs;
            f.add(Cone(q, q + rh * v(-sx * 0.3, -0.1, -0.1) * hs, cfg.r_feature(0.3), cfg.tip(0.1)), 0.03);
        }
        f.apply_ops(&bezier_tube(
            b1,
            p(v(sx * 0.85, -2.95, -2.5)),
            p(v(sx * 0.48, -3.05, -3.05)),
            cfg.r_feature(0.38),
            cfg.r_feature(0.3),
            7,
            0.1,
        ));
        f.add(Cone(p(v(sx * 0.48, -3.05, -3.05)), p(v(sx * 0.32, -2.85, -3.3)), cfg.r_feature(0.3), cfg.tip(0.1)), 0.04); // fang tip
        f.apply_ops(&bezier_tube(
            p(v(sx * 0.95, -1.75, -1.4)),
            p(v(sx * 1.35, -2.4, -1.9)),
            p(v(sx * 1.15, -2.55, -2.6)),
            cfg.r_feature(0.3),
            cfg.r_feature(0.3),
            5,
            0.06,
        )); // palps, outside the fangs
        f.add(Sphere(p(v(sx * 1.15, -2.55, -2.6)), cfg.r_feature(0.36)), 0.05);
    }
    // spinnerets: three jointed finger-like spinnerets and a small anal tubercle at the abdomen tip
    let tipa = pp(v(0.0, 6.75, -0.35));
    for sx in [-1.0, 0.0, 1.0] {
        let dd = (rp * v(sx * 0.45, 0.8, if sx != 0.0 { -0.55 } else { -0.25 })).unit();
        let j0 = tipa + rp * v(sx * 0.35, 0.0, if sx != 0.0 { -0.15 } else { 0.2 });
        let j1 = j0 + dd * 0.55;
        f.add(Cone(j0 - dd * 0.2, j1, cfg.r_feature(0.42), cfg.r_feature(0.36)), 0.08);
        f.add(Sphere(j1, cfg.r_feature(0.38)), 0.03);
        f.add(Cone(j1, j1 + (dd + v(0.0, 0.0, -0.3)).unit() * 0.5, cfg.r_feature(0.34), cfg.r_feature(0.3)), 0.03);
    }
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.25)));
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map(|q| q[2] - h);
    let m_fig = f.to_solid()?;
    // an orb web between two broken stumps: frame threads, radii, a spiral, guy lines to the floor
    let (s_a, s_b) = (v(-8.6, 5.0, z(0.0)), v(8.2, 6.4, z(0.0)));
    let mut gops = stump(cfg, s_a, 1.35, 9.0, &mut rng);
    gops.extend(stump(cfg, s_b, 1.25, 7.0, &mut rng));
    let hub = v(-0.2, 6.2, z(4.3));
    let frame = [
        s_a + v(1.1, 0.1, 8.2),
        s_a + v(1.2, 0.1, 4.6),
        s_a + v(1.3, 0.2, 1.2),
        v(-3.4, 6.2, z(0.25)),
        v(3.2, 6.6, z(0.25)),
        s_b + v(-1.2, 0.0, 1.0),
        s_b + v(-1.1, 0.0, 3.8),
        s_b + v(-1.05, 0.0, 6.5),
    ];
    let tr = cfg.r_feature(0.27);
    let sides = || (0..8).map(|i| (frame[i], frame[(i + 1) % 8]));
    for (aa, b) in sides() {
        // frame threads
        gops.push(add(Cone(aa, b, tr, tr), 0.04));
    }
    // radii: from the hub at even angles in the web's plane out to the frame
    let mut ends = Vec::new();
    for th in linspace(0.0, 2.0 * PI, 15).take(14).map(|t| t + 0.1) {
        let (c, s) = (th.cos(), th.sin());
        let mut best: Option<(f64, V3)> = None;
        for (a, b) in sides() {
            // the ray hub + t (c, s) meets a + u (b - a) in the plane y = 0
            let (e, o) = (b - a, a - hub);
            let det = s * e[0] - c * e[2];
            if det.abs() < 1e-9 {
                continue;
            }
            let (t, u) = ((o[2] * e[0] - o[0] * e[2]) / det, (c * o[2] - s * o[0]) / det);
            if t > 0.0 && (-1e-6..=1.0 + 1e-6).contains(&u) && best.is_none_or(|q| t < q.0) {
                best = Some((t, a + e * u));
            }
        }
        ends.extend(best.map(|q| q.1));
    }
    for &ee in &ends {
        gops.push(add(Cone(hub, ee, tr, tr), 0.04));
    }
    let mut sp = Vec::new();
    let nsp = ends.len();
    for k in 0..(nsp as f64 * 4.2) as usize {
        // the capture spiral, widening from the hub
        let fr = 0.2 + 0.72 * k as f64 / (nsp as f64 * 4.2);
        sp.push(hub + (ends[k % nsp] - hub) * fr);
    }
    for (aa, b) in sp.windows(2).map(|q| (q[0], q[1])) {
        gops.push(add(Cone(aa, b, tr, tr), 0.04));
    }
    for (aa, b) in [(frame[3], v(-5.6, 3.0, z(0.2))), (frame[4], v(5.4, 3.6, z(0.2))), (frame[0], s_a + v(-0.2, -1.6, 0.4))] {
        gops.push(add(Cone(aa, b, tr, tr), 0.04)); // guy lines to the floor
    }
    gops.extend(bone(cfg, v(4.0, -8.6, z(0.4)), v(7.4, -6.2, z(0.4)), 0.38, 0.65));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.3)));
    // the cocoon: a victim's shape (head, shoulders, arms bound to the body, legs, a boot poking out)
    // under crossing wraps of silk, slung from the hub
    let cc = hub + v(0.3, -0.2, -2.6);
    let mut cops = vec![
        add(Sphere(cc + v(0.0, 0.0, 2.0), 0.75), 0.0),
        add(Ellipsoid(cc + v(0.0, 0.0, 1.05), v(1.2, 0.85, 0.6), M3::ID), 0.45),
        add(Ellipsoid(cc + v(0.0, 0.0, 0.0), v(1.0, 0.8, 1.2), M3::ID), 0.45),
        add(Ellipsoid(cc + v(0.0, 0.0, -1.5), v(0.85, 0.7, 1.15), M3::ID), 0.4),
        add(Ellipsoid(cc + v(0.0, -0.1, -2.5), v(0.6, 0.6, 0.55), M3::ID), 0.3),
        add(Cone(cc + v(0.25, -0.2, -2.7), cc + v(0.35, -1.0, -2.85), 0.42, 0.35), 0.1),
        add(Cone(cc + v(0.0, 0.0, 2.5), hub, tr * 1.3, tr * 1.3), 0.15),
    ]; // the hanging strand
    for sx in [-1.0, 1.0] {
        cops.push(add(Ellipsoid(cc + v(sx * 0.95, -0.05, 0.1), v(0.35, 0.45, 1.0), M3::ID), 0.25)); // bound arms
    }
    cops.push(sub(Ellipsoid(cc + v(0.0, -0.75, -1.6), v(0.12, 0.2, 1.0), M3::ID), 0.15)); // cleft between the legs
    let mut cf = Field::from_ops(&cops, cfg.vox(0.08), 0.6);
    if !cfg.fdm {
        for direc in [1.0, -1.0] {
            // silk wraps spiralling both ways round the bundle, as raised strands
            let mut prev: Option<V3> = None;
            for t in linspace(0.0, 1.0, 90) {
                let a = direc * 2.0 * PI * 7.0 * t;
                let o = cc + v(0.0, 0.0, 2.2 - 4.9 * t);
                let q = cf.surface_point(o, v(a.cos(), a.sin(), 0.25 * direc), 3.0);
                if let (Some(a), Some(b)) = (prev, q) {
                    if (b - a).len() < 0.9 {
                        cf.add(Cone(a, b, 0.12, 0.12), 0.03);
                    }
                }
                prev = q;
            }
        }
    } else {
        for jj in 0..6 {
            cf.add(Ellipsoid(cc + v(0.0, 0.0, -1.9 + 0.8 * jj as f64), v(1.1, 0.9, 0.35), M3::ID), 0.2);
        }
    }
    let base = textured_base(d, Style::Earth, SEED, cfg)?;
    let m = base.union(&ground.to_solid()?).union(&cf.to_solid()?).union(&m_fig);
    Ok(Built { info: vec![("head_top", head_top.expect("a head"))], ..m.into() })
}
