//! Violet Fungus, Medium, 25 mm base: a man-high toadstool that shuffles across the cave floor on its root
//! mat and lashes at prey with rotting tendrils.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, interp, linspace, rot, v};
use crate::kits::common::{arclen, grain};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::kobold::catmull;
use crate::kits::{bones, parts};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Op, Sphere, Tube, add, cuts, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

type Bumps = Arc<dyn Fn(V3) -> f64 + Send + Sync>;

fn bumps(f: &Bumps) -> impl Fn(V3) -> f64 + Send + Sync + 'static {
    let f = f.clone();
    move |p| f(p)
}

/// Tapered tube along a dense point list.
fn chain(ops: &mut Vec<Op>, pts: &[V3], r0: f64, r1: f64, k: f64, disp: Option<&Bumps>, amp: f64) {
    let n = pts.len();
    for i in 0..n - 1 {
        let ra = r0 + (r1 - r0) * i as f64 / (n as f64 - 1.0);
        let rb = r0 + (r1 - r0) * (i as f64 + 1.0) / (n as f64 - 1.0);
        let p = Cone(pts[i], pts[i + 1], ra, rb);
        ops.push(match disp {
            Some(d) => add(Displace(p, bumps(d), amp), k),
            None => add(p, k),
        });
    }
}

/// Resample a polyline to roughly uniform spacing.
fn resample(pts: &[V3], step: f64) -> Vec<V3> {
    let s = arclen(pts);
    let n = ((s[s.len() - 1] / step).ceil() as usize + 1).max(2);
    linspace(0.0, s[s.len() - 1], n)
        .map(|t| V3(std::array::from_fn(|k| interp(t, &s, &pts.iter().map(|p| p[k]).collect::<Vec<_>>()))))
        .collect()
}
/// Centre line of the stalk from the foot to the cap apex (slight S, leaning forward-right).
fn stalk_axis(tt: f64) -> Vec<V3> {
    let ctrl = vec![
        v(0.0, 0.6, tt - 0.3),
        v(0.1, 0.5, tt + 4.0),
        v(-0.3, 0.0, tt + 8.5),
        v(-0.5, -0.6, tt + 12.5),
        v(-0.6, -1.1, tt + 15.6),
    ];
    resample(&catmull(&ctrl, 8), 0.35)
}

/// Stalk radius at fraction s of its length: flared foot, swollen middle, narrower neck.
fn stalk_radius(s: f64) -> f64 {
    let foot = 1.6 * (-(s / 0.07).powi(2)).exp();
    let belly = 0.35 * (-((s - 0.4) / 0.18).powi(2)).exp();
    2.0 - 0.35 * s + foot + belly
}

fn axis_at(axis: &[V3], s: f64) -> [V3; 2] {
    let i = ((s * (axis.len() as f64 - 1.0)) as usize).min(axis.len() - 2);
    let u = s * (axis.len() as f64 - 1.0) - i as f64;
    let p = axis[i] * (1.0 - u) + axis[i + 1] * u;
    let t = (axis[i + 1] - axis[i]).unit();
    [p, t]
}

/// Realism pass: one seamless tendril (Tube) whose radius swells and pinches irregularly as it tapers
/// (no ring cuts, no bead at every sample), drawn to a fine curled tip; sunken rot blisters (flattened,
/// surface-aligned lumps, some with a burst pit) scattered along it instead of round balls.
fn tendril_ops(
    cfg: &Cfg,
    ops: &mut Vec<Op>,
    det: &mut Vec<Op>,
    cut: &mut Vec<Op>,
    pts: &[V3],
    r0: f64,
    r1: f64,
    skin: &Bumps,
    rng: &mut Rng,
) {
    let n = pts.len();
    let us = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let ph = rng.uniform(0.0, 2.0 * PI);
    let mut rs = Vec::new();
    for u in us.iter().copied() {
        let base = r1 + (r0 - r1) * (1.0 - u).powf(1.25);
        let wob = 1.0 + 0.12 * (11.0 * u + ph).sin() * (1.0 - u) + 0.06 * (23.0 * u + 2.0 * ph).sin();
        rs.push(r1.max(base * wob));
    }
    ops.push(add(Displace(Tube::new(pts, &rs, false), bumps(&skin), 0.04), 0.14));
    let pr = cfg.pick(0.3, 0.5);
    for i in 3..(n as f64 * 0.8) as usize {
        let r = rs[i];
        if rng.unit() > 0.3 || r < 0.45 {
            continue;
        }
        let t = (pts[(i + 1).min(n - 1)] - pts[i - 1]).unit();
        let side = rng.normal3(0.0, 1.0).perp(t);
        let b = cfg.r_feature(pr * rng.uniform(0.8, 1.2) * (r / 0.7 + 0.2).min(1.0));
        let c = pts[i] + side * (r - b * 0.25);
        let mm = M3([t.perp(side), side.cross(t.perp(side)), side]);
        det.push(add(Ellipsoid(c, v(b * 1.3, b, (b * 0.55).max(cfg.pick(0.2, 0.5))), mm), 0.06));
        if !cfg.fdm && b > 0.28 && rng.unit() < 0.5 {
            cut.push(add(Sphere(c + side * b * 0.5, b * 0.42), 0.03)); // burst blister
        }
    }
}

fn clamp_footprint(mut pts: Vec<V3>, rmax: f64, zmin: f64) -> Vec<V3> {
    for q in &mut pts {
        let rr = q[0].hypot(q[1]);
        if rr > rmax {
            q[0] *= rmax / rr;
            q[1] *= rmax / rr;
        }
        q[2] = q[2].max(zmin);
    }
    pts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 3141;
    let mut rng = Rng::new(seed);
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let ttt = hh;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 24.0), cfg.vox(0.095));
    let n1 = Arc::new(Noise3::new(0.35, seed + 1));
    let n2 = Arc::new(Noise3::new(1.4, seed + 2));
    let n3 = Arc::new(Noise3::new(0.15, seed + 3));
    let n4 = Arc::new(Noise3::new(2.6, seed + 4));
    let skin: Bumps = Arc::new(grain([(0.03, &n3), (0.035, &n1)]));
    let flesh: Bumps = Arc::new(grain([(0.08, &n1), (0.04, &n3), (0.12, &n2)]));
    let bark = grain([(0.05, &n1), (0.025, &n3), (0.03, &n2)]);
    let soil = grain([(0.06, &n2), (0.03, &n3)]);
    let axis = stalk_axis(ttt);
    let na = axis.len();
    let rmax = r_top - 1.1;
    // root mat
    let mut ops = Vec::new();
    for i in 0..8 {
        let th = (20.0 + 45.0 * i as f64 + rng.uniform(-12.0, 12.0)).to_radians();
        let d = v(th.cos(), th.sin(), 0.0);
        let mut ll = rng.uniform(4.6, 6.6);
        if d[1] < -0.5 {
            // shorter in front, the skull sits there
            ll *= 0.75;
        }
        let c0 = axis[0] + d * 2.4 + v(0.0, 0.0, 1.1);
        let ctrl = vec![
            c0,
            c0 + d * ll * 0.35 + v(0.0, 0.0, -0.7),
            c0 + d * ll * 0.7 + d.cross(UP).perp(d) * rng.uniform(-0.8, 0.8) + v(0.0, 0.0, -1.0),
            c0 + d * ll + v(0.0, 0.0, -1.1),
        ];
        let pts = clamp_footprint(resample(&catmull(&ctrl, 6), 0.3), rmax + 0.4, ttt + 0.25);
        chain(&mut ops, &pts, cfg.pick(0.9, 1.0), cfg.r_feature(0.32), 0.25, Some(&flesh), 0.12);
        if rng.unit() < 0.6 {
            // a side rootlet
            let j = pts.len() / 2;
            let sd = (d + UP.cross(d) * rng.choice(&[-1.0, 1.0]) * 0.9).unit();
            let sp = clamp_footprint(
                resample(&[pts[j], pts[j] + sd * 1.6 + v(0.0, 0.0, -0.2), pts[j] + sd * 2.8 + v(0.0, 0.0, -0.3)], 0.3),
                rmax + 0.4,
                ttt + 0.22,
            );
            chain(&mut ops, &sp, cfg.pick(0.5, 0.65), cfg.r_feature(0.3), 0.15, None, 0.0);
        }
    }
    f.apply_ops(&ops);
    // stalk
    let mut ops = Vec::new();
    for i in 0..na - 1 {
        let (s0, s1) = (i as f64 / (na as f64 - 1.0), (i as f64 + 1.0) / (na as f64 - 1.0));
        ops.push(add(Displace(Cone(axis[i], axis[i + 1], stalk_radius(s0), stalk_radius(s1)), bark.clone(), 0.1), 0.25));
    }
    f.apply_ops(&ops);
    // fibre grooves
    let mut cut = Vec::new();
    let gw = cfg.pick(0.12, 0.2);
    // FDM: no fibre grooves
    for g in 0..cfg.choose(26, 0) {
        // realism pass: fibrous striations of uneven length and spacing that wander and twist up the stalk,
        // some splitting the flesh higher up, instead of 16 even, ruler-straight flutes
        let ph = 2.0 * PI * g as f64 / 26.0 + rng.uniform(-0.1, 0.1);
        let s0 = rng.uniform(0.12, 0.4);
        let s1 = (s0 + rng.uniform(0.25, 0.6)).min(0.95);
        let wig = rng.uniform(0.0, 6.0);
        let mut line = Vec::new();
        for s in linspace(s0, s1, 22) {
            let [p, t] = axis_at(&axis, s);
            let u = v(1.0, 0.0, 0.0).perp(t);
            let vv = t.cross(u);
            let q = ph + 0.55 * s + 0.05 * (14.0 * s + wig).sin();
            line.push(p + (u * q.cos() + vv * q.sin()) * (stalk_radius(s) + 0.05));
        }
        let w = gw * rng.uniform(0.75, 1.15);
        let prof = (0..22).map(|j| w * (0.4 + 0.6 * (PI * j as f64 / 21.0).sin())).collect::<Vec<_>>(); // fades in and out
        cut.push(add(Tube::new(&line, &prof, false), 0.05));
    }
    f.apply_ops(&cuts(cut));
    // ring (annulus): drooping flaps
    let mut ops = Vec::new();
    let s_ring = 0.72;
    let [pr, tr] = axis_at(&axis, s_ring);
    let rr = stalk_radius(s_ring);
    let u0 = v(1.0, 0.0, 0.0).perp(tr);
    let v0 = tr.cross(u0);
    // realism pass: the annulus is a thin membranous skirt torn from the cap margin, flaring and hanging
    // down in soft pleats with a ragged, uneven hem (overlapping tapered gores), instead of a ring of
    // puffy lobes
    let t_flap = cfg.pick(0.62, 1.0);
    let n_g = 26;
    let torn = rng.sample(n_g, 3);
    for i in 0..n_g {
        let q = 2.0 * PI * i as f64 / n_g as f64 + rng.uniform(-0.05, 0.05);
        let out = u0 * q.cos() + v0 * q.sin();
        let tang = tr.cross(out);
        let pleat = 0.14 * (if i % 2 == 1 { 1.0 } else { -1.0 }) + rng.uniform(-0.05, 0.05);
        let a0 = pr + out * (rr + 0.05) + tr * 0.25;
        // lopsided, torn
        let ll = if torn.contains(&i) { 0.9 } else { rng.uniform(1.2, 2.6) * (1.0 + 0.15 * (2.0 * q).sin()) };
        let flare = rng.uniform(0.2, 0.55) + 0.12 * ll;
        let a1 = pr + out * (rr + 0.15 + flare + pleat) - tr * ll + tang * rng.uniform(-0.2, 0.2);
        let w1 = rng.uniform(0.3, 0.6);
        ops.push(add(FlatCone::new(a0, a1, 0.4, cfg.r_feature(w1), t_flap, tang).rounded(0.4 * t_flap), 0.1));
    }
    ops.push(add(Displace(Cone(pr - tr * 0.1, pr + tr * 0.45, rr + 0.3, rr + 0.1), bumps(&skin), 0.04), 0.2));
    f.apply_ops(&ops);
    // cap
    let apex = axis[axis.len() - 1];
    let cap_tilt = rot(-12.0, -9.0, 0.0); // tipped forward (toward -Y) and to its right
    let cz = apex + cap_tilt * v(0.0, 0.0, 0.6);
    let cap_up = cap_tilt * UP;
    let (crr, ch) = (6.6, 3.5);
    let t_cap = cfg.pick(1.3, 1.6); // even shell thickness of the dome
    let lip = 0.9; // rim hangs this far below the cap centre
    let rim_wave = grain([(0.22, &n4), (0.08, &n2), (0.03, &n3)]);
    let mut ops = Vec::new();
    ops.push(add(Displace(Ellipsoid(cz, v(crr, crr * 0.96, ch), cap_tilt), rim_wave.clone(), 0.3), 0.5));
    for _ in 0..5 {
        // lumps that make the dome lopsided
        let a = rng.uniform(0.0, 2.0 * PI);
        let rl = rng.uniform(1.5, 3.8);
        let p = cz + cap_tilt * v(rl * a.cos(), rl * a.sin(), ch * (1.0 - (rl / crr).powi(2)).max(0.0).sqrt() - 1.0);
        ops.push(add(Ellipsoid(p, v(1.8, 1.6, 1.0), cap_tilt), 0.9));
    }
    f.apply_ops(&ops);
    let inner_c = cz;
    let ih = ch - t_cap;
    // straight inner rim wall
    f.apply_ops(&vec![
        sub(Ellipsoid(cz, v(crr - t_cap, crr * 0.96 - t_cap, ih), cap_tilt), 0.3),
        sub(Ellipsoid(cz - cap_up * lip, v(crr - t_cap, crr * 0.96 - t_cap, ih), cap_tilt), 0.3),
        sub(Displace(Cuboid(cz - cap_up * (lip + 1.4), v(10.0, 10.0, 1.4), 0.0, cap_tilt), rim_wave.clone(), 0.3), 0.2),
    ]);
    // stalk apex filling the cap hollow
    let mut ops = Vec::new();
    for i in (na as f64 * 0.55) as usize..na - 1 {
        // re-seat the upper stalk the hollow cut away
        let (s0, s1) = (i as f64 / (na as f64 - 1.0), (i as f64 + 1.0) / (na as f64 - 1.0));
        ops.push(add(Displace(Cone(axis[i], axis[i + 1], stalk_radius(s0), stalk_radius(s1)), bark.clone(), 0.1), 0.25));
    }
    ops.push(add(
        Displace(Cone(axis[axis.len() - 3], inner_c + cap_up * (ih - 0.3), stalk_radius(0.97), 1.6), bumps(&flesh), 0.1),
        0.6,
    ));
    f.apply_ops(&ops);
    // radial gill grooves on the underside
    let mut cut = Vec::new();
    let gw = cfg.pick(0.12, 0.2);
    let n_gill = if !cfg.fdm { 22 } else { 16 };
    let a1 = crr - t_cap;
    for g in 0..n_gill {
        let q = 2.0 * PI * g as f64 / n_gill as f64;
        let mut line = Vec::new();
        for r in linspace(3.0, a1 - 0.35, 6) {
            let zz = ih * (1.0 - (r / a1).powi(2)).max(0.0).sqrt();
            line.push(inner_c + cap_tilt * v(r * q.cos(), r * 0.96 * q.sin(), zz + 0.02));
        }
        for (a, b) in line.windows(2).map(|w| (w[0], w[1])) {
            cut.push(add(Cone(a, b, gw, gw), 0.03));
        }
    }
    f.apply_ops(&cuts(cut));
    // warty scales on top of the cap
    let mut ops = Vec::new();
    for _ in 0..64 {
        // realism pass: flat, irregular veil patches, larger and denser toward the centre
        let a = rng.uniform(0.0, 2.0 * PI);
        let rl = crr * rng.uniform(0.0, 0.8).sqrt();
        let zz = ch * (1.0 - (rl / crr).powi(2)).max(0.0).sqrt();
        let nrm = (cap_tilt * v(rl * a.cos() / crr.powi(2), rl * a.sin() / crr.powi(2), zz / ch.powi(2))).unit();
        let p = cz + cap_tilt * v(rl * a.cos(), rl * 0.96 * a.sin(), zz) - nrm * 0.12;
        let rs = cfg.pick(rng.uniform(0.5, 0.95), rng.uniform(0.6, 0.9)) * (1.0 - 0.45 * rl / crr);
        let tx = rng.normal3(0.0, 1.0).perp(nrm);
        ops.push(add(
            Displace(
                Ellipsoid(
                    p + nrm * 0.05,
                    v(rs * rng.uniform(1.0, 1.4), rs * 0.8, (rs * 0.38).max(cfg.pick(0.3, 0.5))),
                    M3([tx, nrm.cross(tx), nrm]),
                ),
                bumps(&skin),
                0.04,
            ),
            0.12,
        ));
    }
    f.apply_ops(&ops);
    // tendrils
    let s_t = 0.52;
    let [root, _] = axis_at(&axis, s_t);
    let rss = stalk_radius(s_t);
    let skull_c = v(-4.6, -6.9, ttt + 1.0);
    // front-right: rears up and forward, S-curve, hooked tip; left: sweeps out sideways, tip drooping;
    // rear: hangs and trails over the floor
    let specs = [
        vec![
            v(-0.6, -0.8, 0.2),
            v(-2.6, -2.0, 0.8),
            v(-4.6, -3.2, 1.8),
            v(-6.0, -4.8, 2.8),
            v(-6.4, -6.6, 3.2),
            v(-5.4, -7.6, 2.6),
            v(-4.8, -7.2, 1.8),
        ],
        vec![v(0.8, -0.2, 0.1), v(3.0, -0.6, 0.9), v(5.6, -1.4, 2.4), v(7.6, -2.2, 2.0), v(8.6, -3.2, 0.4), v(8.4, -4.0, -0.6)],
        vec![v(0.3, 0.8, -0.1), v(1.6, 2.8, -1.6), v(2.4, 4.6, -4.4), v(2.0, 6.6, -6.6), v(0.8, 8.4, -6.9), v(-0.6, 9.4, -6.7)],
    ];
    let (mut ops, mut det, mut cut) = (Vec::new(), Vec::new(), Vec::new());
    let r0 = cfg.pick(0.85, 0.95);
    for ctrl in &specs {
        let mut pts = ctrl.iter().map(|&c| root + c).collect::<Vec<_>>();
        pts[0] = root + (v(ctrl[0][0], ctrl[0][1], 0.0) + V3::splat(1e-06)).unit() * (rss - 0.3);
        let pts = clamp_footprint(resample(&catmull(&pts, 7), 0.3), rmax, ttt + 0.5);
        tendril_ops(cfg, &mut ops, &mut det, &mut cut, &pts, r0, cfg.r_feature(0.3), &skin, &mut rng);
    }
    // front-left: creeps along the ground and coils round the skull
    let mut ctrl = vec![
        root + v(-0.2, -1.0, 0.0).unit() * (rss - 0.3),
        root + v(-0.3, -2.2, -1.6),
        v(-1.6, -4.4, ttt + 1.0),
        v(-3.2, -5.4, ttt + 0.65),
    ];
    let ang0 = (-5.4 - skull_c[1]).atan2(-3.2 - skull_c[0]);
    for j in 1..9 {
        // spiral round the skull, rising over its crown
        let a = ang0 - j as f64 * 0.62;
        let rrr = 2.0 - 0.06 * j as f64;
        ctrl.push(skull_c + v(rrr * a.cos(), rrr * a.sin(), -0.3 + 0.32 * j as f64));
    }
    let pts = clamp_footprint(resample(&catmull(&ctrl, 6), 0.3), rmax, ttt + 0.5);
    tendril_ops(cfg, &mut ops, &mut det, &mut cut, &pts, r0, cfg.r_feature(0.3), &skin, &mut rng);
    f.apply_ops(&ops);
    f.apply_ops(&det);
    f.apply_ops(&cuts(cut));
    // stalk swellings where the tendrils sprout
    let mut ops = Vec::new();
    for d in [[-0.6, -0.8], [0.8, -0.2], [0.3, 0.8], [-0.2, -1.0]] {
        let dd = v(d[0], d[1], 0.0).unit();
        ops.push(add(Displace(Ellipsoid(root + dd * (rss - 0.1), v(0.9, 0.9, 0.75), M3::ID), bumps(&flesh), 0.08), 0.4));
    }
    f.apply_ops(&ops);
    // pustules / budding buttons on the lower stalk
    let mut ops = Vec::new();
    for _ in 0..9 {
        let s = rng.uniform(0.08, 0.45);
        let [p, t] = axis_at(&axis, s);
        let a = rng.uniform(0.0, 2.0 * PI);
        let u = v(1.0, 0.0, 0.0).perp(t);
        let vv = t.cross(u);
        let o = u * a.cos() + vv * a.sin();
        ops.push(add(Sphere(p + o * (stalk_radius(s) + 0.05), rng.uniform(0.35, 0.6)), 0.15));
    }
    f.apply_ops(&ops);
    // base dressing
    let mut ops = Vec::new();
    ops.extend(parts::small_skull(cfg, skull_c, 25.0, 8.0, 6.0, cfg.pick(0.7, 0.8), false, Some(seed)));
    ops.push(add(Displace(Ellipsoid(skull_c + v(0.0, 0.0, -1.1), v(2.0, 1.8, 0.5), M3::ID), soil.clone(), 0.08), 0.4)); // half-buried
    // rusted, dented open helm lying on its side
    let hc = v(5.6, -5.9, ttt + 1.4);
    let h_r = rot(80.0, 0.0, -35.0);
    let t_helm = cfg.pick(0.6, 1.05);
    f.apply_ops(&ops);
    f.apply_ops(&vec![add(Displace(Ellipsoid(hc, v(1.9, 1.9, 2.1), h_r), grain([(0.08, &n2)]), 0.08), 0.0)]);
    // dent
    f.apply_ops(&vec![
        sub(Ellipsoid(hc - h_r * v(0.0, 0.0, 0.35), v(1.9 - t_helm, 1.9 - t_helm, 2.1 - t_helm), h_r), 0.05),
        sub(Cuboid(hc - h_r * v(0.0, 0.0, 2.55), v(3.0, 3.0, 2.0), 0.0, h_r), 0.0),
        sub(Sphere(hc + h_r * v(1.6, 0.6, 0.8), 0.7), 0.4),
    ]);
    let mut ops = Vec::new();
    let rim = linspace(0.0, 2.0 * PI, 19)
        .map(|q| hc - h_r * v(0.0, 0.0, 0.55) + h_r * v(1.85 * q.cos(), 1.85 * q.sin(), 0.0))
        .collect::<Vec<_>>();
    chain(&mut ops, &rim, cfg.pick(0.32, 0.5), cfg.pick(0.32, 0.5), 0.08, None, 0.0);
    // nasal bar
    ops.push(add(
        Cone(hc + h_r * v(0.0, -1.75, 0.6), hc + h_r * v(0.0, -1.6, -1.9), cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)),
        0.1,
    ));
    ops.push(add(Sphere(hc + h_r * v(0.0, -0.4, 2.0), 0.45), 0.3)); // crown knob
    // long bone
    ops.extend(bones::bone(cfg, v(1.6, -9.0, ttt + 0.4), v(6.2, -8.2, ttt + 0.45), 0.5, 0.8));
    // spawn: clump of young button mushrooms at the back
    let buttons = [
        ([-6.4, 5.6], 2.4, 1.05),
        ([-7.6, 4.2], 1.6, 0.8),
        ([-5.4, 7.0], 1.2, 0.65),
        ([6.8, 5.4], 1.9, 0.9),
        ([7.8, 3.9], 1.1, 0.6),
    ];
    for ([x, y], hgt, cr) in buttons.iter().copied() {
        let b = v(x, y, ttt + 0.1);
        let tp = v(x + 0.2, y + 0.15, ttt + hgt);
        ops.push(add(Cone(b, tp, cfg.pick(0.5, 0.6), cfg.pick(0.38, 0.5)), 0.15));
        ops.push(add(Displace(Ellipsoid(tp + v(0.0, 0.0, 0.1), v(cr, cr, cr * 0.7), M3::ID), bumps(&skin), 0.04), 0.12));
        for _ in 0..3 {
            let a = rng.uniform(0.0, 2.0 * PI);
            ops.push(add(Sphere(tp + v(cr * 0.5 * a.cos(), cr * 0.5 * a.sin(), cr * 0.55), 0.22 * cr + 0.12), 0.06));
        }
    }
    // rot patches: lumpy fungal growth on the soil
    for ([x, y], rx, ry) in [([-2.2, 7.4], 1.8, 1.2), ([8.6, -0.6], 1.2, 1.6), ([-8.4, -1.4], 1.4, 1.1)] {
        ops.push(add(
            Displace(Ellipsoid(v(x, y, ttt + 0.05), v(rx, ry, 0.45), M3::ID), grain([(0.2, &n4), (0.08, &n1)]), 0.2),
            0.35,
        ));
    }
    for (c, r) in [([-9.2, 2.8], 0.6), ([9.4, -4.2], 0.5), ([-1.0, -9.6], 0.45), ([3.4, 9.2], 0.55), ([-8.0, -5.0], 0.42)] {
        ops.push(add(
            Displace(
                Ellipsoid(v(c[0], c[1], ttt + 0.12), v(r * 1.2, r, r * 0.7), rot(0.0, 0.0, rng.uniform(0.0, 180.0))),
                grain([(0.05, &n2)]),
                0.05,
            ),
            0.15,
        ));
    }
    f.apply_ops(&ops);
    let mut cut = Vec::new(); // gills under the button caps
    for ([x, y], hgt, cr) in [&buttons[..2], &buttons[3..4]].concat().iter().copied() {
        let tp = v(x + 0.2, y + 0.15, ttt + hgt);
        cut.push(add(Ellipsoid(tp - v(0.0, 0.0, 0.4), v(cr * 0.7, cr * 0.7, 0.22), M3::ID), 0.06));
    }
    f.apply_ops(&cuts(cut));
    let mut ops = Vec::new();
    for ([x, y], hgt, _) in [&buttons[..2], &buttons[3..4]].concat().iter().copied() {
        let tp = v(x + 0.2, y + 0.15, ttt + hgt);
        ops.push(add(Cone(tp - v(0.0, 0.0, 0.9), tp, cfg.pick(0.38, 0.5), cfg.pick(0.38, 0.5)), 0.05));
    }
    f.apply_ops(&ops);
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let fig = f.to_solid()?;
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    let out = base.union(&fig);
    let top = out.bounding_box().ok_or("empty figure")?.max()[2] - hh;
    figure(out, &[("fig_top", top)])
}
