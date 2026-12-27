//! Swarm of Bats, Medium, 25 mm base: a roost bursting off a cave stalagmite, bats streaming outward on every side and
//! one big bat leading them off the tip.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::common::crust;
use crate::kits::parts::{Panel, membrane, polyline, small_skull, stalagmite, stone_r};
use crate::kits::place::Local;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

const DIAM: f64 = 25.0;
const SEED: u64 = 3121;

const BATS: [(f64, f64, f64, f64, f64, f64); 7] = [
    (-112.0, 4.8, 44.0, 10.0, 24.0, 0.8),
    (20.0, 6.6, 54.0, -8.0, 32.0, 0.8),
    (150.0, 8.6, 46.0, 8.0, 26.0, 0.8),
    (-78.0, 11.2, 56.0, -12.0, 20.0, 0.82),
    (52.0, 13.0, 44.0, 10.0, 34.0, 0.8),
    (182.0, 15.0, 55.0, 10.0, 24.0, 0.8),
    (-48.0, 17.4, 48.0, -12.0, 28.0, 0.78),
];

const STONE: f64 = 21.0;

/// One bat. c: chest centre; R: local-to-world rotation (local +Y forward, +Z the back, +X a wing); beat: wing lift (deg); fold 0..1 draws the wings in for the crawling bat. Thickness is not scaled.
fn bat_ops(cfg: &Cfg, c: V3, r: M3, s: f64, beat: f64, seed: u64, fold: f64) -> Vec<Op> {
    let l = Local::new(c, r, s);
    let mut rng = Rng::new(seed);
    let fdm = cfg.fdm;
    let mut ops = Vec::new();
    // wings first, so the fur lies over their roots
    let t = cfg.pick(0.68, 1.1);
    let hint = r * v(0.0, 0.0, 1.0);
    let panel = |a: &dyn Fn(f64) -> V3, b: &dyn Fn(f64) -> V3, nu: usize, nv: usize, scallop: f64, sag: f64, closed: bool| {
        membrane(a, b, Panel { t, nu, nv, scallop, sag, hint, closed, ramp: 1.25, k: 0.0 })
    };
    let tail = l.p(0.0, -3.0, -0.1);
    for sx in [-1.0, 1.0] {
        let sh = v(0.7, 0.6, 0.15);
        // Wing point: x out along the wing, y forward, z above its plane; the outer wing lifts more.
        let w = |x: f64, y: f64, z: f64| {
            let x = x * (1.0 - 0.42 * fold);
            let b = beat.to_radians() * (0.55 + 0.45 * (x / 4.0).min(1.0));
            l.p(sx * (sh[0] + x * b.cos() - z * b.sin()), sh[1] + y, sh[2] + x * b.sin() + z * b.cos())
        };
        let (s0, el, wr) = (w(0.0, 0.0, 0.0), w(1.35, -0.75, 0.1), w(2.7, 0.95, 0.0));
        let ank = l.p(sx * 0.75, -2.7, -0.25);
        let d3 = [wr, w(4.5, 1.25, 0.1), w(6.1, 0.1, -0.25)];
        let d4 = [wr, w(4.1, -0.7, 0.2), w(5.0, -2.45, -0.2)];
        let d5 = [wr, w(2.95, -1.2, 0.2), w(3.1, -3.0, -0.15)];
        for (a, b) in [(d3, d4), (d4, d5)] {
            ops.extend(panel(&polyline(&a), &polyline(&b), 5, 4, 0.2, 0.25 * s, false));
        }
        // arm panel: from the elbow to the fifth finger on one side, down the flank to the ankle on the other
        ops.extend(panel(
            &polyline(&[el, wr, d5[1], d5[2]]),
            &polyline(&[el, s0, l.p(sx * 0.7, -1.2, -0.1), ank]),
            6,
            5,
            0.1,
            0.3 * s,
            false,
        ));
        ops.extend(panel(&polyline(&[s0, w(1.4, 0.75, 0.0), wr]), &polyline(&[s0, el, wr]), 4, 2, 0.0, 0.0, true));
        ops.extend(panel(&polyline(&[l.p(0.0, -1.4, 0.0), tail]), &polyline(&[l.p(0.0, -1.4, 0.0), ank]), 3, 2, 0.12, 0.0, false));
        ops.push(add(Tube::new(&[s0, el, wr], &[0.55, 0.5, 0.5], true), 0.1));
        ops.push(add(Sphere(wr, 0.55), 0.1));
        for d in [d3, d4, d5] {
            ops.push(add(Tube::new(&d, &[0.47, 0.45, cfg.pick(0.36, 0.55)], true), 0.06));
            ops.push(add(Sphere(d[1], cfg.pick(0.52, 0.62)), 0.08)); // knuckle
        }
        let th = w(3.0, 1.75, 0.35);
        ops.push(add(Cone(wr, th, cfg.r_feature(0.34), cfg.r_feature(0.3)), 0.08)); // thumb
        // hind leg and foot
        ops.push(add(
            Tube::new(&[l.p(sx * 0.55, -1.3, -0.2), l.p(sx * 1.05, -2.0, 0.0), ank], &[0.55, cfg.r_haft(0.45), cfg.r_haft(0.42)], true),
            0.1,
        ));
        for aa in [-0.35, 0.0, 0.35] {
            ops.push(add(Cone(ank, l.p(sx * (0.75 + aa), -3.35, -0.35), cfg.r_feature(0.28), cfg.r_feature(0.26)), 0.06));
        }
    }
    // body
    ops.push(add(l.ell([0.0, 0.25, 0.0], [1.05, 1.2, 1.0]), 0.25)); // chest
    ops.push(add(l.ell([0.0, -1.0, -0.05], [0.8, 1.15, 0.75]), 0.4)); // belly
    // overlapping rows of fur tufts, lying back along the body
    for (row, y) in linspace(1.25, -1.15, 6).enumerate() {
        let rx = 1.0 * (1.0 - ((y + 0.25) / 2.35).powi(2)).max(0.1).sqrt();
        let n = 10;
        for i in 0..n {
            let aa = 2.0 * PI * (i as f64 + 0.5 * (row % 2) as f64 + rng.uniform(-0.12, 0.12)) / n as f64;
            let u = v(aa.cos(), 0.0, aa.sin());
            if u[0].abs() > 0.92 && y > -1.0 {
                continue; // the wing roots
            }
            let p = u * rx * 0.97 + v(0.0, y, 0.0);
            let q = u * (rx * 0.93 + 0.17) + v(0.0, y - 0.72 - rng.uniform(0.0, 0.15), 0.0);
            ops.push(add(l.cone(p.0, q.0, 0.36, cfg.pick(0.27, 0.42) / s), 0.06));
        }
    }
    // head, lifted against the line of flight
    let hc = l.p(0.0, 1.85, 0.4);
    let rh_ = r * rot(rng.uniform(-8.0, 6.0), 0.0, rng.uniform(-16.0, 16.0));
    let h = Local::new(hc, rh_, s * 1.12);
    let mm = |vv: f64| vv / (s * 1.12); // head-frame size of a feature v mm thick
    for i in 0..12 {
        // ruff
        let aa = 2.0 * PI * (i as f64 + 0.5) / 12.0;
        let u = v(aa.cos(), 0.0, aa.sin());
        ops.push(add(h.cone((u * 0.62 + v(0.0, -0.35, 0.0)).0, (u * 1.02 + v(0.0, -0.95, 0.0)).0, 0.38, mm(cfg.pick(0.28, 0.42))), 0.06));
    }
    ops.push(add(h.ell([0.0, 0.0, 0.05], [0.92, 0.95, 0.85]), 0.1));
    ops.push(add(h.ell([0.0, 0.8, -0.04], [0.55, 0.62, 0.48]), 0.2)); // muzzle
    if fdm {
        // mouth shut: open jaws would fall under 1 mm
        ops.push(add(h.ell([0.0, 0.5, -0.45], [0.5, 0.72, 0.42]), 0.12));
    } else {
        ops.push(add(h.ell_r([0.0, 0.45, -0.74], [0.46, 0.85, 0.32], rot(-20.0, 0.0, 0.0)), 0.15)); // dropped jaw
        ops.push(sub(h.ell_r([0.0, 1.1, -0.53], [0.4, 0.75, 0.18], rot(-11.0, 0.0, 0.0)), 0.04)); // gape
        for sx in [-1.0, 1.0] {
            ops.push(add(h.cone([sx * 0.27, 1.02, -0.3], [sx * 0.25, 1.05, -0.68], 0.17, 0.1), 0.02));
        }
    }
    ops.push(add(h.ell_r([0.0, 1.16, 0.16], [mm(0.3), mm(cfg.pick(0.29, 0.45)), 0.42], rot(38.0, 0.0, 0.0)), 0.12)); // nose leaf
    let et = mm(cfg.pick(0.5, 0.75)); // half thickness of an ear
    for sx in [-1.0, 1.0] {
        ops.push(add(h.ell_r([sx * 0.46, 0.64, 0.52], [0.42, 0.34, 0.2], rot(0.0, -sx * 22.0, 0.0)), cfg.pick(0.08, 0.25))); // brow
        if !fdm {
            // on FDM the socket would undercut the brow to a thin rim
            ops.push(sub(h.sphere([sx * 0.56, 0.84, 0.2], 0.3), 0.06)); // socket
        }
        ops.push(add(h.sphere([sx * 0.52, 0.7, 0.2], 0.27), 0.0)); // eye
        let re = rot(-8.0, sx * 26.0, -sx * 22.0);
        let ec = v(sx * 0.78, -0.12, 1.3);
        ops.push(add(h.ell_r(ec.0, [0.62, et, 1.08], re), 0.12)); // ear
        ops.push(add(h.cone((ec + re * v(0.0, 0.0, 0.6)).0, (ec + re * v(0.0, -0.05, 0.98)).0, 0.4, mm(cfg.pick(0.31, 0.55))), 0.1));
        ops.push(sub(h.ell_r((ec + re * v(0.0, et + 0.02, 0.0)).0, [0.36, mm(0.26), 0.75], re), 0.05)); // its cup
    }
    ops
}

/// Rotation of a bat flying outward at bearing a (deg) and climbing by `climb` (deg).
fn fly_frame(a: f64, climb: f64, roll: f64) -> M3 {
    let (a, e) = (a.to_radians(), climb.to_radians());
    let rad = v(a.cos(), a.sin(), 0.0);
    let fwd = rad * e.cos() + v(0.0, 0.0, e.sin());
    let up_ = -rad * e.sin() + v(0.0, 0.0, e.cos());
    M3([fwd.cross(up_), fwd, up_]) * rot(0.0, roll, 0.0)
}

/// Centre line of the stalagmite at height z above the base top.
fn axis(z: f64) -> V3 {
    v(0.35 * (z * 0.3).sin(), 0.4 * (z * 0.22 + 0.6).sin() - 0.2, 0.0)
}

/// Dropped torch: a knotted stick with a cord-bound, charred head and a last lick of flame.
fn torch_ops(cfg: &Cfg, a: V3, b: V3) -> Vec<Op> {
    let (a, b) = (a, b);
    let d = (b - a).unit();
    let mut ops = vec![add(Cone(a, b, 0.5, 0.6), 0.1), add(Sphere(a + d * 1.6, 0.66), 0.2)];
    for i in 0..4 {
        ops.push(add(Sphere(b + d * (0.2 + 0.5 * i as f64), 0.95 - 0.06 * (i as f64 - 1.0).abs()), 0.05));
    }
    let up_ = v(0.0, 0.0, 1.0);
    let e = b + d * 1.5;
    for (off, hgt, r) in [(0.0, 2.7, 0.85), (-0.9, 1.5, 0.7), (0.7, 1.3, 0.6)] {
        let p = e + d * off;
        let q = p + up_ * hgt * 0.55 - d * 0.35;
        ops.push(add(Cone(p, q, r, r * 0.75), 0.3));
        ops.push(add(Cone(q, p + up_ * hgt + d * 0.15, r * 0.75, cfg.pick(0.3, 0.5)), 0.2));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let d = DIAM;
    let (_, h, r_top) = base_dims(d);
    let hh = cfg.vox(0.08);
    let rock = Arc::new(crust(SEED, 0.2, 0.06, 1.0));
    let stone = || {
        let rock = rock.clone();
        move |p| rock(p)
    };
    let mut f = Field::new(v(-r_top - 0.2, -r_top - 0.2, h - 0.7), v(r_top + 0.2, r_top + 0.2, h + 32.0), hh);
    // cave floor
    let mut ops = vec![
        add(stalagmite(0.0, 0.0, h, STONE, 1.0, SEED), 0.0),
        add(stalagmite(4.7, 5.2, h, 5.0, 0.5, SEED + 1), 0.3),
        add(stalagmite(-5.6, 3.4, h, 3.4, 0.42, SEED + 2), 0.3),
        add(Displace(Ellipsoid(v(-1.6, 7.6, h + 0.2), v(2.6, 1.9, 1.1), M3::ID), stone(), 0.25), 0.4),
    ]; // guano
    let mut rng = Rng::new(SEED);
    for _ in 0..14 {
        // droppings and pebbles
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(6.0, 10.3));
        let q = rng.uniform(0.35, 0.7);
        ops.push(add(Displace(Ellipsoid(v(rr * a.cos(), rr * a.sin(), h + 0.2), v(q * 1.25, q, q * 0.8), M3::ID), stone(), 0.1), 0.12));
    }
    ops.extend(small_skull(cfg, v(6.3, -6.4, h + 1.0), 30.0, -10.0, 0.0, 0.72, false, None));
    ops.extend(torch_ops(cfg, v(-9.2, -2.6, h + 0.6), v(-6.6, -5.6, h + 0.75)));
    f.apply_ops(&ops);
    // the swarm
    for (j, (a, z, climb, roll, beat, s)) in BATS.iter().copied().enumerate() {
        let m = fly_frame(a, climb, roll);
        let rad = v(a.to_radians().cos(), a.to_radians().sin(), 0.0);
        let hold = axis(z) + rad * (stone_r(z, STONE) + 0.25) + v(0.0, 0.0, h + z);
        f.apply_ops(&bat_ops(cfg, hold + m.0[1] * 2.75 * s, m, s, beat, SEED + 10 * j as u64, 0.0));
    }
    let m = fly_frame(-82.0, 58.0, -6.0); // the leader, off the tip
    f.apply_ops(&bat_ops(cfg, axis(STONE) + v(0.0, 0.0, h + STONE + 0.3) + m.0[1] * 2.7, m, 1.0, 26.0, SEED + 200, 0.0));
    // a bat crawling over the floor on its wrists
    let m = fly_frame(-70.0, 14.0, 0.0);
    f.apply_ops(&bat_ops(cfg, v(0.6, -7.2, h + 1.35), m, 0.72, -12.0, SEED + 300, 0.7));
    f.map(|p, d| d.max(h - 0.6 - p[2]).max(p[0].hypot(p[1]) - (r_top - 0.25)));
    let mut mm = f.to_solid()?;
    if !cfg.draft {
        mm = mm.simplify(0.008); // merges the flat faces: a third of the triangles, under 0.01 mm off
    }
    let top = mm.bounding_box().map_or(0.0, |b| b.max()[2]) - h;
    let m = textured_base(d, Style::Rocky, SEED, cfg)?.union(&mm);
    Ok(Built { info: vec![("head_top", top)], ..m.into() })
}
