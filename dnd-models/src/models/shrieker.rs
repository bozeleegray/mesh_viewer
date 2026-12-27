//! Shrieker, Medium, 25 mm base: a giant cave fungus, a squat, swollen stalk crowned by a broad,
//! lumpy cap. Its pale stem is split by a ragged vertical mouth-slit that gapes as it shrieks, sound
//! rings rippling out across the cave floor. It is ringed by a cluster of lesser toadstools and puffballs.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{frame, linspace, modulo, rot, v, M3, UP, V3};
use crate::kits::monster::undead::skull_ops;
use crate::kits::common::{crust, largest};
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Displace, Ellipsoid, Field, Func, Op, Prim, Sphere, Tube};
use crate::{figure, Built, Cfg, Manifold, Result};
use std::f64::consts::{PI, TAU};

/// f(u, v, w) in the frame m about c, valid within r of c.
fn local(c: V3, m: M3, r: f64, f: impl Fn(V3) -> f64 + Send + Sync + 'static) -> impl Prim {
    Func(move |p| f(m.inv(p - c)), c - V3::splat(r), c + V3::splat(r))
}

/// Cap outline: relative radius at azimuth a, irregular with one deep lobe.
fn rim(a: f64) -> f64 {
    1.0 + 0.035 * (2.0 * a + 0.6).sin() + 0.03 * (5.0 * a + 1.9).sin() + 0.018 * (9.0 * a).sin()
}

/// Cap flesh: the upper part of an ellipsoid (radius rc, height hc), hollowed below into a shallow cone zu
/// deep at the rim, which leaves an inrolled lip round the edge.
fn shell(rc: f64, hc: f64, zu: f64, wob: f64) -> impl Fn(V3) -> f64 {
    move |V3([u, vs, w])| {
        let a = vs.atan2(u);
        let r = u.hypot(vs) / rim(a);
        // the rim rises and falls
        let w = w - wob * (r / rc).powi(2) * (3.0 * a + 0.8).sin();
        let k0 = (r / rc).hypot(w / hc);
        let k1 = (r / rc.powi(2)).hypot(w / hc.powi(2)) + 1e-6;
        let dome = k0 * (k0 - 1.0) / k1;
        let lip = (r - rc + 0.55).hypot(w + 0.1) - 0.75;
        let under = (zu * (1.0 - r / rc).clamp(0.0, 1.0) - w) * 0.95;
        smin(smax(dome, under, 0.25), lip, 0.4) * 0.92
    }
}

/// Radial gills hanging from the hollow, every other one short, their lower edges level with the lip.
fn gills(rc: f64, zu: f64, n: f64, w0: f64) -> impl Fn(V3) -> f64 {
    move |V3([u, vs, w])| {
        let a = vs.atan2(u);
        let r = u.hypot(vs) / rim(a);
        let w = w - 0.45 * (r / rc).powi(2) * (3.0 * a + 0.8).sin();
        let blade = |off: f64, r_in: f64| {
            let t = modulo(a + off + PI / n, TAU / n) - PI / n;
            (t.abs() * r - w0 / 2.0).max(r_in - r).max(r - rc + 0.6)
        };
        let d = blade(0.0, 0.0).min(blade(PI / n, 0.62 * rc));
        // bellied lower edge
        let low = -0.12 - 0.5 * ((r / rc).clamp(0.0, 1.0) * PI).sin() - w;
        d.max(low).max(w - zu * (1.0 - r / rc).clamp(0.0, 1.0) - 0.5) * 0.9
    }
}

/// A lesser toadstool: a bent stem swollen at the foot and a domed cap with a nipple, flat beneath.
fn toadstool(cfg: &Cfg, x: f64, y: f64, h: f64, hh: f64, rc: f64, lean: (f64, f64)) -> Vec<Op> {
    let q = v(x, y, h - 0.2);
    let d = v(lean.0, lean.1, 0.0);
    let st = cfg.r_haft(rc * 0.36);
    let top = q + d * 0.6 + v(0.0, 0.0, hh);
    let axis = (d * 0.5 + UP).unit();
    let stem = [q, q + d * 0.45 + v(0.0, 0.0, hh * 0.35), q + d * 0.7 + v(0.0, 0.0, hh * 0.7), top];
    let (a, b, c) = frame(axis, UP);
    let cap = move |V3([u, vs, w])| {
        let r = f64::hypot(u, vs);
        let k0 = (r / rc).hypot(w / (rc * 0.85));
        let k1 = (r / rc.powi(2)).hypot(w / (rc * 0.85).powi(2)) + 1e-6;
        smax(k0 * (k0 - 1.0) / k1, -0.12 * rc - w, 0.2)
    };
    vec![
        add(Tube::new(&stem, &[st * 1.5, st * 1.1, st, st], false), 0.2),
        add(local(top, M3([a, b, c]), rc * 1.1, cap), 0.1),
        add(Sphere(top + axis * rc * 0.78, rc * 0.24), 0.25),
    ]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 1703;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(0.092);
    let mut rng = Rng::new(SEED);
    let lumpy = crust(SEED, 0.18, 0.0, 1.6);
    let foot = v(0.3, 1.5, h);
    // the stalk bows back, then forward into the cap; the cap is thrown back off the mouth
    let path =
        [v(0.0, 0.0, 1.2), v(-0.1, 0.35, 4.0), v(0.0, 0.35, 7.0), v(0.25, 0.0, 9.6), v(0.35, -0.2, 11.6)].map(|q| foot + q);
    // sinuous longitudinal fibres, dying out toward the swollen foot
    let bark = lumpy.clone();
    let fibres = move |p: V3| {
        let a = (p[1] - foot[1]).atan2(p[0] - foot[0]);
        let q = (19.0 * a + 0.9 * (0.55 * p[2]).sin() + 1.3 * (3.0 * a).sin()).sin();
        0.15 * q.abs() * ((p[2] - h - 0.8) / 2.0).clamp(0.0, 1.0) + bark(p)
    };

    // swollen foot
    let mut ops = vec![
        add(Displace(Ellipsoid(foot + v(0.0, 0.0, 1.5), v(4.3, 4.1, 2.5), M3::ID), lumpy.clone(), 0.3), 0.0),
        add(Displace(Tube::new(&path, &[3.7, 3.45, 3.1, 2.6, 2.4], false), fibres, 0.4), 1.4),
    ];
    // root cords gripping the rock
    for j in 0..9 {
        let a = TAU * (j as f64 + rng.uniform(-0.25, 0.25)) / 9.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let e = v(-d[1], d[0], 0.0) * rng.uniform(-0.7, 0.7);
        let ln = rng.uniform(1.2, 2.2);
        ops.push(add(
            Tube::new(
                &[
                    foot + d * 3.2 + v(0.0, 0.0, 1.3),
                    foot + d * 4.5 + v(0.0, 0.0, 0.45),
                    foot + d * (4.4 + ln) + e + v(0.0, 0.0, 0.05),
                ],
                &[0.75, 0.55, rf(0.32)],
                false,
            ),
            0.5,
        ));
    }
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, h + 20.0), hs);
    f.apply_ops(&ops);

    // mouth: a ragged gash, widest above the middle, rolled lips, strands of flesh across the throat
    let zs = linspace(1.9, 8.6, 13).collect::<Vec<_>>();
    let half = |t: f64| 1.45 * (PI * 1.0_f64.min(0.0_f64.max(t)).powf(0.8)).sin().powf(0.7);
    let mid = |t: f64| 0.3 + 0.28 * (5.5 * t + 0.4).sin();
    let mut lips = [Vec::new(), Vec::new()];
    for (i, z) in zs.iter().copied().enumerate() {
        let t = i as f64 / (zs.len() as f64 - 1.0);
        let w = 0.12_f64.max(half(t));
        for sx in [-1.0_f64, 1.0] {
            let x = mid(t) + sx * (w + (if 0 < i && i < (zs.len() - 1) { 0.12 * (2.6 * i as f64 + sx).sin() } else { 0.0 }));
            let tp = f.surface_point(v(x, foot[1] + 0.2, h + z), v(0.0, -1.0, 0.0), 6.0).ok_or("no stalk behind the lip")?;
            lips[usize::from(sx > 0.0)].push(v(x, tp[1] + 0.12, h + z));
        }
    }
    // cut after every lip point is measured on the uncut stalk
    for i in 1..(zs.len() - 1) {
        let t = i as f64 / (zs.len() as f64 - 1.0);
        let yf = lips[0][i][1].min(lips[1][i][1]);
        f.sub(Ellipsoid(v(mid(t), yf + 0.4, h + zs[i]), v(0.12_f64.max(half(t)), 2.5, 0.75), M3::ID), fp(0.12, 0.4));
    }
    for sx in [-1.0_f64, 1.0] {
        let rs = (0..13)
            .map(|i| rf(0.34 + 0.2 * (PI * i as f64 / 12.0).sin() + 0.07 * (2.1 * i as f64 + sx).sin()))
            .collect::<Vec<_>>();
        f.add(Tube::new(&lips[usize::from(sx > 0.0)], &rs, false), 0.3);
    }
    for (i, dz) in [(3, 0.5), (6, -0.6), (9, 0.35)] {
        let (a, b): (V3, V3) = (lips[0][i] + v(0.0, 0.75, 0.0), lips[1][i] + v(0.0, 0.75, dz));
        let m = (a + b) / 2.0 + v(0.0, 0.15, -0.2);
        let (r0, r1) = (fp(0.36, 0.62), fp(0.33, 0.6));
        f.add(Tube::new(&[a, (a + m) / 2.0, m, (b + m) / 2.0, b], &[0.55, r0, r1, r0, 0.55], false), 0.15);
    }

    // veil: the torn skirt left on the stalk, gone in front of the mouth
    let vc = v(foot[0] + 0.25, foot[1], h + 9.9);
    let veil = |p: V3| {
        let (dx, dy, z) = (p[0] - vc[0], p[1] - vc[1], p[2] - vc[2]);
        // 0 at the back
        let a = dx.atan2(dy);
        let r = (dx * dx + dy * dy).sqrt();
        let t = (-z / 1.9).clamp(0.0, 1.0);
        let shell1 = (r - (2.75 + fp(1.35, 0.55) * t.powf(1.5) + 0.16 * t * (11.0 * a).sin())).abs() * 0.75 - fp(0.42, 0.85);
        let hem = -(1.55 + 0.3 * (4.0 * a + 1.0).sin() + 0.2 * (9.0 * a).sin()) * ((2.45 - a.abs()) / 0.35).clamp(0.0, 1.0)
            + 2.0 * ((a.abs() - 2.4) / 0.3).clamp(0.0, 1.0);
        smax(smax(shell1, hem - z, 0.5), z - 0.2, 0.3) * 0.85
    };

    f.add(Func(&veil, vc - v(5.2, 5.2, 2.6), vc + v(5.2, 5.2, 0.6)), 0.3);

    // cap
    let cc = path[path.len() - 1] + v(0.0, -0.1, -0.2);
    let ms = rot(-13.0, 5.0, 0.0);
    let (rc, hc, zu) = (7.6, 5.0, 1.7);
    f.add(Displace(local(cc, ms, 9.0, shell(rc, hc, zu, 0.45)), &lumpy, 0.3), 0.35);
    f.add(local(cc, ms, 9.0, gills(rc, zu, fp(24.0, 13.0), fp(0.76, 1.5))), 0.06);
    // the stalk runs up into the cap
    f.add(Cone(path[path.len() - 2], cc + ms * v(0.0, 0.0, 2.0), 2.5, 2.7), 0.5);
    // warts: torn, flattened scabs in loose rings, big at the crown and small toward the rim
    for (ring, (th, ns, sz)) in
        [(0.0, 1, 1.15), (0.36, 6, 0.95), (0.68, 10, 0.78), (0.98, 14, 0.62), (1.22, 17, 0.5)].into_iter().enumerate()
    {
        for j in 0..ns {
            let a = TAU * (j as f64 + rng.uniform(-0.28, 0.28)) / ns as f64 + ring as f64 * 0.7;
            let t = th + (if ring != 0 { rng.uniform(-0.08, 0.08) } else { 0.0 });
            let d = ms * v(t.sin() * a.cos(), t.sin() * a.sin(), t.cos() * hc / rc);
            let o = cc + ms * v(0.0, 0.0, 2.2);
            let Some(tp) = f.surface_point(o, d, 9.0) else {
                continue;
            };
            let slope = |e: V3| f.sample(tp + e) - f.sample(tp - e);
            let nrm = v(slope(v(0.5, 0.0, 0.0)), slope(v(0.0, 0.5, 0.0)), slope(v(0.0, 0.0, 0.5))).unit();
            let (u, vs, _) = frame(nrm, UP);
            let sp = rng.uniform(0.0, PI);
            let (u, vs) = (u * sp.cos() + vs * sp.sin(), vs * sp.cos() - u * sp.sin());
            let s = sz * rng.uniform(0.8, 1.2);
            f.add(Ellipsoid(tp + nrm * 0.05, v(s, s * rng.uniform(0.6, 0.9), 0.4 * s + 0.1), M3([u, vs, nrm])), 0.08);
        }
    }
    f.floor(h - 0.6);
    let tp = f.surface_point(cc + v(0.0, 0.0, 2.2), UP, 9.0).ok_or("no cap over its middle")?;
    let head_top = tp[2] - h;
    let m_fig = largest(f.to_solid()?);

    // cave floor: the shriek's ripples thrown forward, toadstools, puffballs, a victim's skull
    let mut gops = Vec::new();
    for j in 0..3 {
        let r = 6.3 + 1.55 * j as f64;
        let arc = (50.0 - 5.0 * j as f64).to_radians();
        let a1 = linspace(-arc, arc, 25).collect::<Vec<_>>();
        let pts = a1.iter().copied().map(|a: f64| v(foot[0] + r * a.sin(), foot[1] - r * a.cos(), h + 0.12)).collect::<Vec<_>>();
        gops.push(add(
            Tube::new(
                &pts,
                &a1.iter().copied().map(|a: f64| 0.12 + 0.36 * (a / arc * PI / 2.0).cos().powf(0.6)).collect::<Vec<_>>(),
                false,
            ),
            0.12,
        ));
    }
    for (x, y, hh, r, lean) in [
        (-8.3, 3.6, 3.6, 1.65, (-0.7, 0.3)),
        (-6.8, 6.6, 2.5, 1.25, (-0.2, 0.7)),
        (-9.0, 0.7, 1.9, 1.0, (-0.5, -0.4)),
        (8.3, 4.6, 2.9, 1.45, (0.6, 0.3)),
        (6.3, 7.4, 1.9, 1.05, (0.2, 0.6)),
    ] {
        gops.extend(toadstool(cfg, x, y, h, hh, r, lean));
    }
    // puffballs, each with its pore
    for (x, y, r) in [(8.7, -1.0, 1.25), (9.3, 1.3, 0.85), (7.7, -3.0, 0.75)] {
        let c = v(x, y, h + r * 0.6);
        gops.extend([
            add(Displace(Sphere(c, r), lumpy.clone(), 0.2), 0.25),
            add(Sphere(c + v(0.0, 0.0, r * 0.95), r * 0.34), 0.25),
            sub(Sphere(c + v(0.0, 0.0, r * 1.35), r * 0.24), 0.08),
        ]);
    }
    gops.extend(skull_ops(cfg, v(-7.3, -5.0, h + 1.45), rot(-14.0, -12.0, -30.0), fp(0.78, 0.9), 0.0, !cfg.fdm).0);
    for (x, y, r) in [(-4.6, -9.0, 0.6), (4.4, 9.4, 0.7), (-3.2, 9.6, 0.5), (5.4, -8.4, 0.5)] {
        gops.push(add(Ellipsoid(v(x, y, h + 0.1), v(r, r * 0.8, r * 0.65), rot(0.0, 0.0, 40.0 * x)), 0.15));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.092), 0.6);
    ground.floor(h - 0.6);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;

    figure(Manifold::batch_union(&[base, ground.to_solid()?, m_fig]), &[("head_top", head_top)])
}
