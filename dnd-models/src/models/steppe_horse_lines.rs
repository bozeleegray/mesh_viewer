//!
use crate::geom::{v, V3};
use crate::kits::steppe::{cloud_scroll, frame, grass_plate, horse_relief, GP};
use crate::kits::steppe_camp::{bucket, horses_clip, horses_lashing, horses_ring, horses_rope, post, rack_saddle, sag};
use crate::kits::village::{bx, cyl, cyl_x, revolve, rod, sphere, union, G};
use crate::rng::Rng;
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
