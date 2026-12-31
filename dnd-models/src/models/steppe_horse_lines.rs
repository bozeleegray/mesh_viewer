//! Horse Lines (3x1), one print: a rope line on four posts over three standings, hay, trough and saddle rack behind it.
//!
//! Detail pass (#2718): a boy has tied up his hobby horse in the middle standing and brushes it; a foal stretches its neck to get
//! to know it. In the right standing his little sister sits on a saddled ram and gives the order to charge.
use crate::geom::{rot, v, M3, V3};
use crate::kits::folk::{face, two_bone, Local, Mouth};
use crate::kits::steppe::{cloud_scroll, frame, grass_plate, horse_relief, GP};
use crate::kits::steppe_camp::{bucket, horses_clip, horses_lashing, horses_ring, horses_rope, post, rack_saddle, sag};
use crate::kits::village::{bx, cyl, cyl_x, revolve, rod, solid, sphere, union, G};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(168);
    let (hx, hy) = (1.5 * G, G / 2.0);
    // rope line
    let (yl, zl) = (-1.0, GP + 30.0);
    // posts
    let px = [-33.0, -12.7, 12.7, 33.0];
    // standing centers
    let xs = [-22.85, 0.0, 22.85];
    let rr = cfg.pick(0.7, 0.8);
    // ground: three standings of trampled earth with hoof prints in front of the line
    let trampled = xs.into_iter().map(|x| [x, -6.0, if x == 0.0 { 9.0 } else { 8.0 }, 5.2]).collect::<Vec<_>>();
    let mut prints: Vec<[f64; 4]> = Vec::new();
    for x in xs {
        prints.extend([[x - 3.2, -10.6, x - 3.0, -4.2], [x + 3.0, -10.2, x + 3.4, -3.8]]);
    }
    // under the line and posts
    // saddle rack
    // trough, bucket
    // hay
    let keep = union(
        &[
            vec![
                bx(-35.0, 35.0, -2.8, 0.8, -1.0, 60.0),
                bx(-12.8, 12.8, 2.0, 12.5, -1.0, 60.0),
                bx(16.4, 32.6, 3.5, 11.5, -1.0, 60.0),
                bx(12.6, 17.2, 6.0, 11.0, -1.0, 60.0),
                bx(-34.0, -16.5, 2.0, 12.0, -1.0, 60.0),
            ],
            xs.into_iter().map(|x| cyl(x, 2.2, -1.0, 2.4, 60.0, 16)).collect::<Vec<_>>(),
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        list.push(cyl(sx * 35.6, sy * 10.0 + yl, -1.0, 2.2, 60.0, 16));
                    }
                }
                list
            },
            [-1.0, 1.0].into_iter().map(|sx| cyl(sx * 12.7, -11.0, -1.0, 2.2, 60.0, 16)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let plate = grass_plate(cfg, hx, hy, &mut rng, &keep, 16, 2, &trampled, &prints);
    let mut parts = vec![plate];
    // posts: knobbed end posts with lashed rope and guy ropes, forked middle posts carrying the line
    for x in px {
        if f64::abs(x) > 20.0 {
            parts.push(post(cfg, x, yl, GP, zl + 2.6 - GP, 1.5, true));
            parts.push(horses_lashing(cfg, x, yl, zl, 1.5 * 0.95, 2));
            let sx = if x > 0.0 { 1 } else { -1 };
            parts.push(horses_rope(
                &[
                    v(x - sx as f64 * 1.2, yl - 0.6, zl - 0.6),
                    v(x - sx as f64 * 1.4, yl - 1.2, zl - 3.4),
                    v(x - sx as f64 * 1.0, yl - 1.4, zl - 5.8),
                ],
                rr * 0.8,
                false,
            ));
            // guy rope to a peg
            for sy in [-1.0, 1.0] {
                let pg = [sx as f64 * 35.6, yl + sy * 10.0];
                let pr = cfg.r_haft(0.6);
                parts.extend([
                    rod(v(pg[0], pg[1], GP - 0.6), v(pg[0] + sx as f64 * 0.7, pg[1] + sy * 0.7, GP + 2.4), pr, 10),
                    sphere(pr * 1.5, 10).scale(1.0, 1.0, 0.7).translate(pg[0] + sx as f64 * 0.75, pg[1] + sy * 0.75, GP + 2.5),
                ]);
                parts.push(horses_rope(
                    &[v(x + sx as f64 * 0.4, yl + sy * 0.8, zl + 1.6), v(pg[0] + sx as f64 * 0.55, pg[1] + sy * 0.55, GP + 1.9)],
                    cfg.pick(0.42, 0.55),
                    false,
                ));
            }
        } else {
            parts.push(post(cfg, x, yl, GP, zl - 1.4 - GP, 1.3, false));
            let tr = cfg.r_haft(0.6);
            for sy in [-1.0, 1.0] {
                parts.push(rod(v(x, yl, zl - 1.8), v(x, yl + sy * 1.75, zl + 1.6), tr, 10));
                parts.push(sphere(tr, 10).translate(x, yl + sy * 1.75, zl + 1.6));
            }
            parts.push(horses_lashing(cfg, x, yl, zl - 3.2, 1.3 * 0.95, 2));
        }
    }
    // the line: sagging between posts
    for (xa, xb) in px.windows(2).map(|w| (w[0], w[1])) {
        parts.push(horses_rope(&sag([xa, yl, zl], [xb, yl, zl], 0.9, 12), rr, false));
    }
    // standings: lead rope with a halter ring and a marker board each; bail poles on stakes between
    let zline = |x: f64| -> f64 {
        for (xa, xb) in px.windows(2).map(|w| (w[0], w[1])) {
            if xa <= x && x <= xb {
                let t = (x - xa) / (xb - xa);
                return zl - 4.0 * 0.9 * t * (1.0 - t);
            }
        }
        zl
    };
    for x in xs {
        parts.push(lead(cfg, x - 2.6, yl, zline(x - 2.6)));
        parts.push(tag(cfg, x + 3.0, yl, zline(x + 3.0)));
    }
    let bp = cfg.r_haft(0.7);
    for sx in [-1.0, 1.0] {
        let x = sx * 12.7;
        parts.push(post(cfg, x, -11.0, GP, 11.6, 0.9, false));
        parts.push(rod(v(x, yl - 0.4, GP + 15.0), v(x, -11.0, GP + 11.0), bp, 12));
        parts.push(horses_lashing(cfg, x, yl, GP + 15.0, 1.3 * 0.95, 2));
        parts.push(horses_lashing(cfg, x, -11.0, GP + 10.6, 0.9 * 0.95, 1));
    }
    // feed and water behind the line, a saddle rack between them
    for x in xs {
        parts.push(hay(cfg, x, 2.2, GP, 1.9, &mut rng, 0.55));
    }
    parts.extend([hay(cfg, -27.6, 6.8, GP, 4.4, &mut rng, 0.6), hay(cfg, -19.8, 8.6, GP, 2.6, &mut rng, 0.6)]);
    parts.push(log_trough(cfg, 18.0, 31.0, 7.4, GP, &mut rng, 3.0));
    parts.push(bucket(cfg, 14.9, 8.6, GP, 1.6, 3.0));
    let zr = GP + 9.5;
    let rrr = cfg.r_haft(0.8);
    let mut rack = vec![cyl_x(7.2, zr, rrr, -12.4, 12.4, 16)];
    let lr = cfg.r_haft(0.6);
    for x in [-11.2, 11.2] {
        for sy in [-1.0, 1.0] {
            rack.push(rod(v(x, 7.2, zr + 0.4), v(x, 7.2 + sy * 3.0, GP - 0.4), lr, 10));
        }
        rack.push(rod(v(x, 7.2 - 1.9, GP + 3.2), v(x, 7.2 + 1.9, GP + 3.2), lr, 10));
        rack.push(horses_ring(rrr + 0.25, cfg.pick(0.35, 0.5), "x").translate(x, 7.2, zr));
    }
    for x in [-6.8, 0.0, 6.8] {
        rack.push(rack_saddle(cfg, x, 7.2, zr + rrr - 0.5, 0.0, 3.6));
    }
    parts.extend(rack);
    // they draw no random numbers, so everything else stays as it was
    parts.extend([hobby_horse(cfg), groom(cfg), foal(cfg), ram(cfg), rider(cfg)].map(|o| sculpted(cfg, &o)));
    Ok(Built { pieces: vec![("base", horses_clip(&union(&parts), hx, hy))], info: Vec::new() })
}

/// Lead rope knotted on the line and hanging, a halter ring on its end and a short tail.
fn lead(cfg: &Cfg, x: f64, y: f64, zl: f64) -> Manifold {
    let rr = cfg.pick(0.42, 0.55);
    let mut parts = vec![sphere(rr * 2.0, 12).scale(1.0, 1.0, 1.3).translate(x, y, zl - 0.5)];
    let pts = vec![v(x, y, zl - 0.5), v(x + 0.4, y - 0.3, zl - 4.0), v(x + 0.3, y - 0.5, zl - 7.4)];
    parts.push(horses_rope(&pts, rr, false));
    parts.push(horses_ring(1.15, rr, "y").translate(x + 0.3, y - 0.5, zl - 7.4 - 1.0));
    parts.push(horses_rope(&[v(x, y, zl - 0.5), v(x - 0.5, y - 0.2, zl - 3.2)], rr, false));
    union(&parts)
}

/// Standing marker: a painted board with a horse relief hung under the line on two cords.
fn tag(cfg: &Cfg, x: f64, y: f64, zl: f64) -> Manifold {
    let bt = cfg.pick(0.9, 1.2);
    let (w, h) = (5.6, 4.4);
    let zt = zl - 1.6;
    let cr = cfg.pick(0.32, 0.5);
    let mut parts = vec![bx(x - w / 2.0, x + w / 2.0, y - bt / 2.0, y + bt / 2.0, zt - h, zt)];
    for sx in [-1.0, 1.0] {
        parts.push(rod(v(x + sx * 1.8, y, zt - 0.3), v(x + sx * 0.5, y, zl), cr, 8));
    }
    // painted border (resin) and a horse on both faces
    let fb = 0.35;
    let win = bx(
        x - w / 2.0 + 0.3 + fb * 1.6,
        x + w / 2.0 - 0.3 - fb * 1.6,
        y - 2.0,
        y + 2.0,
        zt - h + 0.3 + fb * 1.6,
        zt - 0.3 - fb * 1.6,
    );
    for s in [-1.0, 1.0] {
        let yf = y + s * bt / 2.0;
        if !cfg.fdm {
            parts.push(
                &bx(
                    x - w / 2.0 + 0.3,
                    x + w / 2.0 - 0.3,
                    yf.min(yf + s * fb) - 0.05,
                    yf.max(yf + s * fb) + 0.05,
                    zt - h + 0.3,
                    zt - 0.3,
                ) - &win,
            );
        }
        let fr = frame(v(x, yf, zt - h / 2.0), v(-s, 0.0, 0.0), v(0.0, 0.0, 1.0));
        // FDM: the horse's legs would print as blobs
        parts.push(if cfg.fdm { cloud_scroll(cfg, &fr, 4.6, None) } else { horse_relief(cfg, &fr, 3.9, None) });
    }
    union(&parts)
}

/// Heap of hay: a flattened dome with loose tufts on top and straws lying over it and round its foot.
fn hay(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, h: f64) -> Manifold {
    let s = sphere(1.0, cfg.seg(32));
    let ry = r * 0.85;
    let mut parts = vec![s.scale(r, ry, r * h).translate(x, y, z)];
    for _ in 0..5 {
        let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.2, 0.55));
        parts.push(s.scale(r * 0.42, r * 0.36, r * h * 0.55).translate(
            x + a.cos() * r * f,
            y + a.sin() * ry * f,
            z + r * h * 0.66,
        ));
    }
    let sr = cfg.pick(0.3, 0.55);
    let surf = |f: f64, a: f64| -> [f64; 3] {
        [x + a.cos() * r * f, y + a.sin() * ry * f, z + r * h * (1.0 - f * f).max(0.0).sqrt() - sr * 0.45]
    };
    for _ in 0..(r * 5.0) as i64 {
        let (a, f) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.25, 0.85));
        let (p, q) = (surf(f, a), surf((f + rng.uniform(-0.2, 0.2)).max(0.15).min(0.9), a + rng.uniform(-0.45, 0.45)));
        if (V3(q) - V3(p)).len() > 0.6 {
            parts.push(rod(V3(p), V3(q), sr, 6));
        }
    }
    // straws dropped round the heap
    for _ in 0..(r * 2.0) as i64 {
        let (a, b) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.0 * PI));
        let f = rng.uniform(0.95, 1.2);
        let p = [x + a.cos() * r * f, y + a.sin() * ry * f, z + sr * 0.4];
        let l = rng.uniform(1.2, 2.0);
        parts.push(rod(V3(p), v(p[0] + b.cos() * l, p[1] + b.sin() * l, z + sr * 0.4), sr, 6));
    }
    &union(&parts) ^ &bx(x - 2.0 * r, x + 2.0 * r, y - 2.0 * r, y + 2.0 * r, z - 0.6, z + 3.0 * r)
}

/// Hollowed log trough resting on two chocks, water standing in it, end grain rings on its ends.
fn log_trough(cfg: &Cfg, x0: f64, x1: f64, y: f64, z: f64, rng: &mut Rng, r: f64) -> Manifold {
    let sg = cfg.seg(40);
    let zc = z + r + 0.9;
    // cut at the axis: square rim, no overhanging lip
    let top = zc;
    let w = cfg.pick(0.9, 1.4);
    let log = &cyl_x(y, zc, r, x0, x1, sg) ^ &bx(x0 - 1.0, x1 + 1.0, y - r - 1.0, y + r + 1.0, z - 0.4, top);
    let zw = top - 0.6;
    let we = cfg.pick(1.2, 1.6);
    let hollow = &cyl_x(y, zc, r - w, x0 + we, x1 - we, sg) ^ &bx(x0, x1, y - r, y + r, zw, top + 1.0);
    let log = &log - &hollow;
    let mut parts = vec![log.clone()];
    // adze marks along the outside and end grain rings
    if !cfg.fdm {
        let mut cuts: Vec<Manifold> = Vec::new();
        for k in 0..((x1 - x0) / 2.4) as i64 {
            let xx = x0 + 1.4 + k as f64 * 2.4 + rng.uniform(-0.3, 0.3);
            for s in [-1.0, 1.0] {
                cuts.push(bx(-0.15, 0.15, -0.5, 0.5, -1.2, 1.2).rotate(0.0, 0.0, 20.0 * s).translate(
                    xx,
                    y + s * r * 0.92,
                    zc - 0.6,
                ));
            }
        }
        for xe in [x0, x1] {
            for rr in [0.9, 1.7, 2.4] {
                cuts.push(horses_ring(rr, 0.15, "x").translate(xe, y, zc));
            }
        }
        parts[0] = &log - &union(&cuts);
    }
    // chock blocks with wedges at their sides
    for xx in [x0 + 2.0, x1 - 2.0] {
        parts.push(bx(xx - 1.0, xx + 1.0, y - r + 0.4, y + r - 0.4, z - 0.3, z + 1.9));
        for s in [-1.0, 1.0] {
            parts.push(bx(xx - 0.8, xx + 0.8, y + s * (r - 0.6) - 0.8, y + s * (r - 0.6) + 0.8, z - 0.3, z + 2.6));
        }
    }
    // ripple rings on the water
    if !cfg.fdm {
        let xm = (x0 + x1) / 2.0 + rng.uniform(-2.0, 2.0);
        let hw = ((r - w).powi(2) - (zw - zc).powi(2)).max(0.0).sqrt();
        for rr in [0.8, 1.5] {
            let ring_ = revolve(&CrossSection::circle(0.18, 6 as i32).translate(rr, 0.0), 24).translate(xm, y, zw);
            parts.push(&ring_ ^ &bx(x0 + 1.3, x1 - 1.3, y - hw + 0.1, y + hw - 0.1, zw - 0.1, zw + 0.3));
        }
    }
    union(&parts)
}

// ---------------------------------------------------------------- the riders of tomorrow
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The frame of the ground.
fn world() -> Local {
    Local::new(v(0.0, 0.0, 0.0), M3::ID, 1.0)
}

/// Middle of the halter ring that hangs over the standing at x (`lead`).
fn halter_ring(x: f64) -> V3 {
    v(x - 2.3, -1.5, GP + 20.75)
}

/// Head of the hobby horse, looking along the line to the right.
fn hobby_head() -> Local {
    Local::new(v(-2.3, -4.2, GP + 10.8), rot(0.0, 0.0, 90.0), 1.0)
}

/// The hobby horse: a stick in a heap of earth, a stuffed head with button eyes and a mane of wool, and the rope to the ring.
fn hobby_horse(cfg: &Cfg) -> Vec<Op> {
    let h = hobby_head();
    let stick = cfg.r_haft(0.6);
    let rope = cfg.pick(0.48, 0.58);
    let mut o = vec![
        add(Cone(v(-2.3, -5.0, GP - 0.6), v(-2.3, -4.8, GP + 9.0), stick, stick), 0.0),
        add(world().ell([-2.3, -5.0, GP], [2.0, 1.8, 0.9]), 0.2),
        // stuffed neck, tied to the stick
        add(h.cone([0.0, 0.5, -3.4], [0.0, 0.1, 0.2], 1.3, 1.5), 0.0),
        add(Ring(h.p(0.0, 0.5, -3.9), h.dir(0.0, 0.0, 1.0), 0.75, rope), 0.1),
        add(h.ell([0.0, -0.5, 0.6], [1.3, 1.9, 1.45]), 0.3),
        add(h.cone([0.0, -1.2, 0.4], [0.0, -3.6, -0.5], 1.2, 0.95), 0.3),
        // halter
        add(Ring(h.p(0.0, -2.5, 0.0), h.dir(0.0, -0.94, -0.34), 1.05, cfg.pick(0.35, 0.45)), 0.03),
    ];
    for (y, z) in [(-0.9, 2.2), (0.3, 2.2), (1.3, 1.5), (1.7, 0.4), (1.8, -0.8), (1.8, -2.0)] {
        o.push(add(h.sphere([0.0, y, z], 0.72), 0.08));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([0.7 * s, 0.3, 1.6], [0.95 * s, 0.3, 3.2], 0.55, cfg.r_feature(0.34)), 0.08));
        // a button for an eye
        o.push(add(h.ell([1.2 * s, -0.9, 1.0], [0.4, 0.6, 0.6]), 0.03));
        if !cfg.fdm {
            for d in [-0.2, 0.2] {
                o.push(sub(h.sphere([1.62 * s, -0.9 + d, 1.0 + d], 0.12), 0.02));
            }
        }
    }
    let ring = halter_ring(0.0);
    let knot = h.p(-0.75, -2.5, 0.8);
    o.push(add(world().vine(&[(ring - v(0.0, 0.0, 1.1)).0, (ring + v(0.2, -0.7, -4.2)).0, (knot + v(-0.2, 0.7, 2.0)).0, knot.0], &[rope]), 0.05));
    o.push(add(Sphere(knot, 0.75), 0.05));
    o
}

/// Child's head with a felt hat: broad brim turned up, a knob on top. The frame as in `folk::face`.
fn hatted(cfg: &Cfg, h: &Local, look: (f64, f64)) -> Vec<Op> {
    let mut o = face(cfg, h, Mouth::Shut, look, (0.1, 0.42), 0.0);
    o.push(add(h.ell([0.0, 0.2, 1.3], [1.95, 2.1, 1.5]), 0.05));
    o.push(add(Ring(h.p(0.0, 0.2, 1.3), h.dir(0.0, -0.12, 1.0), 2.0, cfg.pick(0.62, 0.7)), 0.05));
    o.push(add(h.cone([0.0, 0.2, 2.2], [0.0, 0.3, 3.7], 1.4, 0.55), 0.2));
    o.push(add(h.sphere([0.0, 0.3, 4.2], 0.7), 0.05));
    o
}

/// The boy to the left of his horse, facing it (+X): his left hand on the stick, the brush in the right one on its neck.
fn groom(cfg: &Cfg) -> Vec<Op> {
    // x to his left, which is +Y
    let k = Local::new(v(-7.0, -5.6, GP), rot(0.0, 0.0, 90.0), 1.0);
    let mut o = vec![
        // coat with a wide hem and a sash
        add(k.cone([0.0, 0.0, 7.6], [0.0, 0.1, 3.4], 1.5, 2.1), 0.0),
        add(k.ell([0.0, 0.0, 7.7], [1.9, 1.4, 1.6]), 0.3),
        add(Ring(k.p(0.0, 0.0, 5.7), k.dir(0.0, 0.0, 1.0), 1.65, cfg.pick(0.42, 0.52)), 0.05),
        add(k.cone([0.0, 0.0, 8.8], [0.0, -0.2, 10.2], 0.85, 0.8), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([0.85 * s, 0.0, 3.6], [0.95 * s, 0.1, 0.8], 0.95, 0.8), 0.15));
        o.push(add(k.cone([0.95 * s, 0.1, 0.45], [1.05 * s, -1.3, 0.4], 0.75, 0.65), 0.15));
    }
    // hobby horse: the stick at world (-2.3, -4.8), the neck above it
    let brush = v(-3.6, -4.9, GP + 8.6);
    let hold = v(-2.5, -4.7, GP + 5.4);
    for (s, hand) in [(-1.0, brush + v(-0.9, -0.2, 0.0)), (1.0, hold)] {
        let shoulder = k.p(1.7 * s, 0.0, 8.3);
        let (elbow, wrist) = two_bone(shoulder, hand, 2.7, 2.6, k.dir(0.7 * s, 0.1, -1.0));
        o.push(add(Sphere(shoulder, 0.95), 0.2));
        o.push(add(Cone(shoulder, elbow, 0.9, 0.8), 0.15));
        o.push(add(Cone(elbow, wrist, 0.8, 0.72), 0.12));
        o.push(add(Sphere(hand, 0.8), 0.1));
    }
    let b = Local::new(brush, k.r, 1.0);
    o.push(add(b.cuboid([0.0, 0.35, 0.0], [0.65, 0.4, 1.3], 0.15), 0.05));
    o.push(add(b.cuboid([0.0, -0.35, 0.0], [0.5, 0.6, 1.1], 0.1), 0.0));
    o.extend(hatted(cfg, &Local::new(k.p(0.0, -0.3, 11.8), k.r * rot(4.0, 0.0, 0.0), 0.8), (0.0, 0.0)));
    o
}

/// The foal on the other side, facing the hobby horse (-X), its nose on the stuffed one.
fn foal(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(7.9, -4.6, GP), rot(0.0, 0.0, -90.0), 1.0);
    let shin = cfg.pick(0.5, 0.6);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 7.1], [1.6, 2.6, 1.7]), 0.0),
        add(k.ell([0.0, -1.6, 7.2], [1.45, 1.4, 1.75]), 0.3),
        add(k.ell([0.0, 1.6, 7.3], [1.5, 1.4, 1.6]), 0.3),
        add(k.vine(&[[0.0, 2.7, 8.0], [0.2, 3.5, 7.4], [0.2, 3.6, 5.6]], &[0.6, 0.65, 0.5]), 0.1),
        add(k.vine(&[[0.0, -1.8, 7.9], [0.0, -2.8, 9.3], [0.0, -3.2, 10.8]], &[1.4, 1.1, 0.95]), 0.4),
        // short mane that stands up
        add(k.vine(&[[0.0, -0.8, 9.0], [0.0, -1.8, 10.3], [0.0, -2.4, 11.8]], &[0.4, 0.55, 0.5]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        let fore = [[0.8 * s, -1.7, 6.2], [0.85 * s, -1.9, 3.6], [0.95 * s, -1.7, 0.8]];
        let hind = [[0.8 * s, 1.7, 6.4], [0.9 * s, 1.1, 4.3], [0.95 * s, 2.0, 0.8]];
        for (leg, r) in [(fore, 0.95), (hind, 1.15)] {
            o.push(add(k.cone(leg[0], leg[1], r, shin + 0.12), 0.2));
            o.push(add(k.sphere(leg[1], shin + 0.18), 0.05));
            o.push(add(k.cone(leg[1], leg[2], shin + 0.05, shin), 0.08));
            let [x, y, _] = leg[2];
            o.push(add(k.disc([x, y - 0.15, -0.3], [x, y, 0.95], 0.75, 0.58, 0.1), 0.05));
        }
    }
    // the head: up to the forelock, down to the lips
    let h = Local::new(k.p(0.0, -3.1, 11.3), k.r * rot(10.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, -0.2, 0.0], [1.05, 1.3, 1.2]), 0.3),
        add(h.cone([0.0, -0.6, -0.1], [0.0, -2.3, -0.4], 0.95, 0.72), 0.25),
        add(h.cone([0.0, 0.3, 1.0], [0.0, -0.9, 1.0], 0.5, cfg.r_feature(0.36)), 0.1),
    ]);
    for s in [-1.0, 1.0] {
        // ears forward
        o.push(add(h.cone([0.55 * s, 0.4, 0.8], [0.8 * s, -0.1, 2.3], 0.48, cfg.r_feature(0.32)), 0.08));
        o.push(add(h.sphere([0.85 * s, -0.7, 0.3], cfg.pick(0.38, 0.45)), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.38 * s, -2.95, -0.3], 0.18), 0.03));
        }
    }
    o
}

/// The ram in the right standing, facing left (-X); the girl sits at the origin of its frame, 9 mm up.
fn war_ram() -> Local {
    Local::new(v(23.0, -6.8, GP), rot(0.0, 0.0, -90.0), 1.0)
}

/// The ram: tied up like a horse, blanket, saddle and stirrups on its wool, and nothing about it in a hurry.
fn ram(cfg: &Cfg) -> Vec<Op> {
    let k = war_ram();
    let rope = cfg.pick(0.48, 0.58);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 6.2], [2.4, 4.0, 2.5]), 0.0),
        add(k.cone([0.0, -3.0, 7.0], [0.0, -4.8, 8.4], 1.7, 1.35), 0.4),
        add(k.ell([0.0, 4.2, 6.6], [0.75, 0.9, 0.9]), 0.15),
    ];
    // locks of wool, not under the blanket
    for row in 0..5 {
        let y = [-3.4, -2.5, 2.5, 3.3, 4.0][row];
        let ring = (1.0 - (y / 4.6_f64).powi(2)).sqrt();
        for j in 0..9 {
            let a = (40.0 * f64::from(j) + 20.0 * (row % 2) as f64).to_radians();
            o.push(add(k.sphere([2.25 * ring * a.sin(), y, 6.2 + 2.35 * ring * a.cos()], 0.85), 0.1));
        }
    }
    for s in [-1.0, 1.0] {
        for y in [-2.4, 2.5] {
            o.push(add(k.cone([1.25 * s, y, 5.0], [1.3 * s, y, 0.9], 0.95, 0.62), 0.2));
            o.push(add(k.disc([1.3 * s, y - 0.1, -0.3], [1.3 * s, y, 1.0], 0.8, 0.65, 0.1), 0.05));
        }
    }
    // head and horns
    let h = Local::new(k.p(0.0, -5.4, 8.9), k.r * rot(16.0, 0.0, 0.0), 1.0);
    o.extend([
        add(h.ell([0.0, 0.0, 0.0], [1.3, 1.6, 1.4]), 0.3),
        add(h.cone([0.0, -0.8, -0.1], [0.0, -2.5, -0.5], 1.1, 0.8), 0.25),
        add(h.ell([0.0, 0.2, 1.1], [1.1, 1.1, 0.75]), 0.12),
    ]);
    for s in [-1.0, 1.0] {
        let horn = [[0.8 * s, 0.1, 1.2], [1.8 * s, 1.0, 1.7], [2.4 * s, 1.7, 0.5], [2.5 * s, 0.8, -0.8], [2.7 * s, -0.5, -0.7], [3.0 * s, -0.9, 0.3]];
        o.push(add(h.vine(&horn, &[0.8, 0.8, 0.75, 0.65, 0.52, cfg.r_feature(0.4)]), 0.08));
        // eyelids at half mast
        o.push(add(h.sphere([1.05 * s, -0.9, 0.35], 0.42), 0.05));
        if !cfg.fdm {
            o.push(sub(h.vine(&[[1.1 * s, -1.4, 0.3], [1.5 * s, -0.95, 0.35], [1.4 * s, -0.5, 0.3]], &[0.11; 3]), 0.02));
            o.push(sub(h.cone([0.2 * s, -3.25, -0.4], [0.5 * s, -3.05, -0.2], 0.12, 0.12), 0.02));
        }
    }
    // blanket, saddle with pommel and cantle, stirrup leathers
    o.push(add(k.disc([0.0, -1.8, 6.1], [0.0, 1.8, 6.1], 2.8, 2.8, 0.15), 0.03));
    o.push(add(k.ell([0.0, 0.0, 8.9], [1.3, 1.9, 0.55]), 0.1));
    o.push(add(k.cone([0.0, -1.7, 8.8], [0.0, -2.1, 10.4], 0.7, 0.6), 0.12));
    o.push(add(k.ell([0.0, 1.8, 9.4], [1.3, 0.55, 1.2]), 0.12));
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([2.7 * s, -0.5, 6.8], [2.95 * s, -0.7, 4.7], cfg.pick(0.45, 0.52), cfg.pick(0.45, 0.52)), 0.05));
    }
    // the rope from the ring to a collar
    o.push(add(Ring(k.p(0.0, -3.9, 7.7), k.dir(0.0, -0.79, 0.61), 1.65, rope), 0.05));
    let (ring, knot) = (halter_ring(22.85), k.p(-0.6, -3.2, 9.3));
    o.push(add(world().vine(&[(ring - v(0.0, 0.0, 1.1)).0, (ring + v(-0.3, -1.2, -5.0)).0, (knot + v(-0.4, 1.4, 2.6)).0, knot.0], &[rope]), 0.05));
    o.push(add(Sphere(knot, 0.75), 0.05));
    o
}

/// The girl in the saddle, one hand on the pommel, a stick for a saber over her head.
fn rider(cfg: &Cfg) -> Vec<Op> {
    let m = war_ram();
    let k = Local::new(m.p(0.0, 0.2, 9.0), m.r, 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.1, 0.9], [1.5, 1.4, 1.2]), 0.0),
        add(k.cone([0.0, 0.1, 1.2], [0.0, -0.1, 3.8], 1.45, 1.25), 0.3),
        add(k.ell([0.0, -0.1, 4.1], [1.6, 1.2, 1.3]), 0.3),
        add(Ring(k.p(0.0, 0.0, 2.1), k.dir(0.0, 0.0, 1.0), 1.35, cfg.pick(0.38, 0.48)), 0.05),
        add(k.cone([0.0, -0.1, 5.0], [0.0, -0.3, 6.4], 0.75, 0.72), 0.2),
    ];
    for s in [-1.0, 1.0] {
        // over the blanket, the boot in the stirrup
        let (hip, knee, ankle) = ([0.9 * s, 0.0, 0.9], [2.9 * s, -1.5, -0.9], [3.05 * s, -0.8, -4.0]);
        o.push(add(k.cone(hip, knee, 1.05, 0.9), 0.2));
        o.push(add(k.cone(knee, ankle, 0.88, 0.68), 0.12));
        o.push(add(k.cone([3.05 * s, -0.6, -4.3], [3.1 * s, -2.0, -4.2], 0.7, 0.62), 0.12));
        o.push(add(Ring(k.p(3.08 * s, -1.3, -4.1), k.dir(0.0, 1.0, 0.0), 0.95, cfg.pick(0.35, 0.45)), 0.03));
    }
    let (pommel, high) = (k.p(0.3, -2.2, 1.7), k.p(-2.6, -1.4, 7.4));
    for (s, hand) in [(-1.0, high), (1.0, pommel)] {
        let shoulder = k.p(1.5 * s, -0.1, 4.6);
        let (elbow, wrist) = two_bone(shoulder, hand, 2.3, 2.2, k.dir(s, -0.2, -0.5));
        o.push(add(Sphere(shoulder, 0.85), 0.2));
        o.push(add(Cone(shoulder, elbow, 0.8, 0.72), 0.12));
        o.push(add(Cone(elbow, wrist, 0.72, 0.65), 0.1));
        o.push(add(Sphere(hand, 0.75), 0.1));
    }
    // the stick points at the enemy, a twig still on it
    let saber = cfg.r_haft(0.45);
    let tip = high + k.dir(0.1, -1.0, 0.55) * 5.6;
    o.push(add(Cone(high - k.dir(0.1, -1.0, 0.55) * 1.4, tip, saber, saber), 0.0));
    let fork = high.lerp(tip, 0.6);
    o.push(add(Cone(fork, fork + k.dir(-0.4, -0.5, 1.0) * 1.7, saber, cfg.r_feature(0.36)), 0.05));
    let h = Local::new(k.p(0.0, -0.4, 7.6), k.r * rot(-4.0, 0.0, 0.0), 0.72);
    o.extend(hatted(cfg, &h, (0.0, 0.0)));
    for s in [-1.0, 1.0] {
        // braids
        o.push(add(h.vine(&[[1.7 * s, 0.5, -0.6], [2.4 * s, 0.6, -2.2], [2.5 * s, 0.2, -4.2]], &[0.65, 0.6, 0.62]), 0.08));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Every guest is one body inside the tile; what should touch does, and the ropes start at the rings of the line.
    #[test]
    fn the_children_ride() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let [horse, groom, foal, ram, rider] =
                [hobby_horse(cfg), groom(cfg), foal(cfg), ram(cfg), rider(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("hobby horse", &horse), ("groom", &groom), ("foal", &foal), ("ram", &ram), ("rider", &rider)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[1] > -G / 2.0 + 0.1 && b[4] < 0.0 && b[5] < GP + 22.5, "{name} {b:?}, fdm {fdm}");
                if name != "rider" {
                    assert!(b[2] < GP - 0.1 && b[2] > 0.5, "{name} {b:?}, fdm {fdm}");
                }
            }
            for (name, a, b) in [("brush", &groom, &horse), ("noses", &foal, &horse), ("saddle", &rider, &ram)] {
                assert!(!(a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
            assert!((&groom ^ &foal).is_empty() && (&foal ^ &ram).is_empty(), "fdm {fdm}");
            // the lines as in `build`: 0.862 and 0.841 mm of sag over the two leads
            for (x, sag, m) in [(0.0, 0.862, &horse), (22.85, 0.841, &ram)] {
                assert!(!(&lead(cfg, x - 2.6, -1.0, GP + 30.0 - sag) ^ m).is_empty(), "lead at {x}, fdm {fdm}");
            }
            // clear of the poles between the standings
            for x in [-12.7, 12.7] {
                let pole = rod(v(x, -1.4, GP + 15.0), v(x, -11.0, GP + 11.0), 0.8, 12);
                for m in [&groom, &foal, &ram] {
                    assert!((m ^ &pole).is_empty(), "pole at {x}, fdm {fdm}");
                }
            }
        }
    }
}
