//! Japan-Inspired Village (#230): Stone Lantern Garden (#249, `jp_lantern_garden`, 2x2).
//!
//! A garden scene on one plate: a kidney-shaped pond edged with stones, crossed by a gently arched stone
//! slab bridge on two stone piers, with lily pads and ripple rings on the water; raked gravel (straight
//! rake lines with rings raked round the features); a rock group; a line of stepping stones from the
//! front edge to the bridge; two stone lanterns of different styles (a tall hexagonal pedestal lantern
//! and a low three-legged lantern with a wide umbrella roof standing over the pond edge); and a
//! cloud-pruned pine with a leaning, twisting trunk and foliage pads. One piece, solid scenery.
//! Original design; not a copy of a specific garden.
use crate::geom::{linspace, v, V3};
use crate::kits::japan::{hexr, lantern_pedestal, rock, PH};
use crate::kits::village::{arange, at, bevel_plate, bx, cone, cyl, diff, hull, prism, rod, section, sphere, union};
use crate::kits::village_terrain::{rake_cuts, rake_spec};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half size
const HP: f64 = 25.1;
/// pond center and semi-axes
const PCX: f64 = 7.0;
/// pond center and semi-axes
const PA: f64 = 13.5;
/// pond center and semi-axes
const PCY: f64 = 4.0;
/// pond center and semi-axes
const PB: f64 = 8.5;
/// water surface
const ZW: f64 = 2.0;
/// pedestal lantern
const LA: [f64; 2] = [-14.0, -11.0];
const PINE: [f64; 2] = [-15.5, 12.5];
/// umbrella lantern (straddles the pond edge)
const LB: [f64; 2] = [19.0, -7.5];
const ROCKS: [[f64; 6]; 4] = [
    [-3.0, 18.5, 3.6, 2.8, 4.2, 20.0],
    [2.6, 20.0, 2.4, 2.0, 2.6, 70.0],
    [-21.0, -1.0, 2.6, 2.2, 3.0, 130.0],
    [-7.5, 20.6, 1.8, 1.5, 1.8, 10.0],
];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(249);
    let mut parts = vec![
        plate(cfg, &mut rng),
        edging(cfg, &mut rng),
        bridge(cfg),
        stepping(&mut rng),
        lantern_pedestal(cfg, LA[0], LA[1]),
        lantern_umbrella(cfg, LB[0], LB[1]),
        pine(cfg, PINE[0], PINE[1], &mut rng),
    ];
    for [x, y, rx, ry, h, yaw] in ROCKS.iter().copied() {
        parts.push(rock(cfg, x, y, PH, rx, ry, h, &mut rng, yaw));
    }
    Ok(Built { pieces: vec![("garden", union(&parts))], info: Vec::new() })
}

fn pond_pts(n: i64, grow: f64) -> Vec<[f64; 2]> {
    let mut pts: Vec<[f64; 2]> = Vec::new();
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let r = 1.0 + 0.1 * (2.0 * t + 1.0).sin() + 0.06 * (3.0 * t + 2.2).sin();
        pts.push([PCX + (PA * r + grow) * t.cos(), PCY + (PB * r + grow) * t.sin()]);
    }
    pts
}

fn pond_solid(z0: f64, z1: f64, grow: f64) -> Manifold {
    Manifold::extrude(&section(&pond_pts(72, grow)), z1 - z0).translate(0.0, 0.0, z0)
}

fn plate(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let plate = bevel_plate(-HP, HP, -HP, HP, PH, 0.6);
    // pond basin and water surface
    let plate = &plate - &pond_solid(ZW, PH + 1.0, 0.0);
    let [gw, pitch, dep] = rake_spec(cfg);
    let keep = vec![[LA[0], LA[1], 5.2], [PINE[0], PINE[1], 4.2], [-1.0, 19.0, 7.5], [-21.0, -1.0, 4.0]];
    // FDM: the straight lines stop short of the line raked round the pond, which would leave slivers between them
    // pond, stepping-stone strip
    let clear = vec![pond_solid(PH - 1.0, PH + 1.0, cfg.pick(2.2, 4.6)), bx(-3.4, 3.4, -HP, -6.0, PH - 1.0, PH + 1.0)];
    let mut cuts = rake_cuts(cfg, -HP + 1.6, HP - 1.6, &arange(-HP + 2.0, HP - 1.6, pitch), PH, &keep, &clear, 2);
    // one rake line following the pond edge
    let edge =
        &pond_solid(PH - dep, PH + 0.1, 2.2 + 0.6 + gw / 2.0) - &pond_solid(PH - dep - 0.1, PH + 0.2, 2.2 + 0.6 - gw / 2.0);
    cuts.push(edge);
    let plate = diff(&plate, &cuts);
    // ripple rings and lily pads on the water
    let [rw, rh] = cfg.choose([0.75, 0.2], [1.1, 0.3]);
    let mut deco: Vec<Manifold> = Vec::new();
    for [cx, cy, r0] in [[PCX + 6.0, PCY + 2.0, 1.6], [PCX - 6.5, PCY - 1.5, 1.2]] {
        for k in 0..2 {
            let r = r0 + k as f64 * cfg.pick(1.5, 2.2);
            deco.push(&cyl(cx, cy, ZW - 0.1, r + rw / 2.0, rh + 0.1, 40) - &cyl(cx, cy, ZW - 0.2, r - rw / 2.0, rh + 0.4, 40));
        }
    }
    for [cx, cy, r] in [[PCX + 9.0, PCY - 3.5, 1.5], [PCX + 10.6, PCY - 1.6, 1.1], [PCX - 3.5, PCY + 5.0, 1.3]] {
        let pad = cyl(cx, cy, ZW - 0.1, r, cfg.pick(0.4, 0.5), 24);
        let notch = Manifold::extrude(&section(&[[0.0, 0.0], [r + 0.5, -0.45], [r + 0.5, 0.45]]), 2.0).translate(0.0, 0.0, -0.5);
        deco.push(&pad - &notch.rotate(0.0, 0.0, rng.uniform(0.0, 360.0)).translate(cx, cy, ZW - 0.5));
    }
    let pond = pond_solid(ZW - 0.2, ZW + 1.0, 0.01);
    let deco = deco.iter().map(|d_| d_ ^ &pond).collect::<Vec<_>>();
    union(&[vec![plate], deco].concat())
}

/// Stones set round the pond rim, half over the water, leaving the bridge landings clear.
fn edging(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let pts = pond_pts(34, 0.4);
    let mut out: Vec<Manifold> = Vec::new();
    for (_, [x, y]) in pts.iter().copied().enumerate() {
        if (x - PCX).abs() < 4.6 {
            continue;
        }
        if (x - LB[0]).hypot(y - LB[1]) < 4.0 {
            continue;
        }
        if rng.unit() < 0.18 {
            continue;
        }
        let s = rng.uniform(1.2, 2.0);
        out.push({
            let ry_a = s * rng.uniform(0.7, 1.0);
            let h_a = rng.uniform(1.4, 2.2);
            let yaw_a = rng.uniform(0.0, 180.0);
            rock(cfg, x, y, ZW + 0.2, s, ry_a, h_a, rng, yaw_a)
        });
    }
    union(&out)
}

/// Arched stone slab across the pond along Y at x = PCX, on two stone piers.
fn bridge(cfg: &Cfg) -> Manifold {
    let (y0, y1) = (PCY - PB - 3.6, PCY + PB + 3.6);
    let n = 30;
    let ys = linspace(y0, y1, n).collect::<Vec<_>>();
    let u_ = ys.iter().copied().map(|x| x - y0).map(|x| x / (y1 - y0)).collect::<Vec<_>>();
    let top = u_.iter().copied().map(|x| PI * x).map(|x| x.sin()).map(|x| 1.9 * x).map(|x| (PH + 0.6) + x).collect::<Vec<_>>();
    let mut bot = top.iter().copied().map(|x| x - 1.6).collect::<Vec<_>>();
    bot[0] = PH - 0.6;
    let last = bot.len() - 1;
    bot[last] = PH - 0.6;
    let poly = [
        ys.iter().copied().zip(bot.iter().copied()).map(|(y, z)| [y, z]).collect::<Vec<_>>(),
        ys.iter().rev().cloned().zip(top.iter().rev().cloned()).map(|(y, z)| [y, z]).collect::<Vec<_>>(),
    ]
    .concat();
    let hw = 2.5;
    let slab = prism(&poly, PCX - hw, PCX + hw);
    // joint between the two slab halves and chisel marks along the edges
    let g = cfg.pick(0.35, 0.6);
    let slab = &slab - &bx(PCX - hw - 0.1, PCX + hw + 0.1, PCY - g / 2.0, PCY + g / 2.0, PH + 2.2, PH + 4.0);
    let mut piers: Vec<Manifold> = Vec::new();
    for f in [0.33, 0.67] {
        let y = y0 + f * (y1 - y0);
        let zt = PH + 0.6 + 1.9 * (PI * f).sin() - 1.5;
        piers.push(bx(PCX - hw - 0.4, PCX + hw + 0.4, y - 1.3, y + 1.3, ZW - 0.2, zt));
        piers.push(bx(PCX - hw - 0.7, PCX + hw + 0.7, y - 1.6, y + 1.6, ZW - 0.2, ZW + 0.5));
    }
    // landing stones under each end
    let lands = [y0 + 1.2, y1 - 1.2]
        .into_iter()
        .map(|yy| bx(PCX - hw - 0.8, PCX + hw + 0.8, yy - 1.6, yy + 1.6, PH - 0.3, PH + 0.3))
        .collect::<Vec<_>>();
    union(&[vec![slab], piers, lands].concat())
}

/// Flat stepping stones from the front edge to the bridge landing.
fn stepping(rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let pts = vec![[-0.5, -21.5], [1.4, -17.4], [3.0, -13.4], [5.2, -9.8]];
    for [x, y] in pts.iter().copied() {
        let r = rng.uniform(1.6, 2.0);
        let s = cone(0.0, 0.0, PH - 0.3, r, r - 0.25, 0.75, 20).scale(rng.uniform(1.0, 1.25), 1.0, 1.0);
        out.push(s.rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(x, y, 0.0));
    }
    union(&out)
}

/// Low three-legged lantern: curved legs straddling the pond edge, round firebox platform,
/// hexagonal firebox, wide round umbrella roof and a knob.
fn lantern_umbrella(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let zl = ZW - 0.2;
    let mut parts: Vec<Manifold> = Vec::new();
    let zt = PH + 5.6;
    let rl = cfg.r_haft(0.75);
    for k in 0..3 {
        let a = (90.0 + 120.0 * k as f64).to_radians();
        let foot = v(x + 4.2 * a.cos(), y + 4.2 * a.sin(), if k == 0 { PH - 0.3 } else { zl });
        let knee = v(x + 3.4 * a.cos(), y + 3.4 * a.sin(), PH + 2.4);
        let top = v(x + 2.0 * a.cos(), y + 2.0 * a.sin(), zt);
        parts.extend([
            rod(foot, knee, rl, 10),
            rod(knee, top, rl, 10),
            at(&sphere(rl, 10), knee),
            cyl(foot[0], foot[1], foot[2], 1.0, 0.7, 12),
        ]);
    }
    // FDM: 1.2 mm platform
    parts.push(cyl(x, y, zt - cfg.pick(0.4, 0.7), 2.9, cfg.pick(0.9, 1.2), cfg.seg(32)));
    let mut z = zt + 0.5;
    let fb = hexr(x, y, z, cfg.pick(1.9, 2.3), 3.0, None);
    let ww = cfg.pick(1.1, 1.2);
    // FDM: recessed windows, not slots through
    let wy = if cfg.fdm { -(2.0 - 0.8) } else { 0.0 };
    let win = [0.0, 120.0, 240.0]
        .into_iter()
        .map(|a| bx(-ww / 2.0, ww / 2.0, -3.0, wy, z + 0.6, z + 2.4).rotate(0.0, 0.0, a).translate(x, y, 0.0))
        .collect::<Vec<_>>();
    parts.push(diff(&fb, &win));
    z += 3.0;
    let rr = 5.6;
    let mut roof = union(&[
        cyl(x, y, z, rr, cfg.pick(1.0, 1.4), cfg.seg(48)),
        cone(x, y, z + cfg.pick(1.0, 1.4) - 0.01, rr, 1.2, 2.2, cfg.seg(48)),
    ]);
    // six ribs on the roof (FDM: 0.8 mm radius, two extrusion lines wide)
    for k in 0..6 {
        let a = (60.0 * k as f64).to_radians();
        let p0 = [x + 1.3 * a.cos(), y + 1.3 * a.sin(), z + 2.7];
        let p1 = [x + (rr - 0.4) * a.cos(), y + (rr - 0.4) * a.sin(), z + 0.85];
        roof = union(&[roof.clone(), rod(V3(p0), V3(p1), cfg.pick(0.35, 0.8), 8)]);
    }
    parts.push(roof);
    parts.extend([cyl(x, y, z + 2.7, 0.6, 0.6, 12), sphere(0.9, 16).translate(x, y, z + 3.9)]);
    union(&parts)
}

/// Tapered limb: hull of two spheres of radius ra at a and rb at b.
fn taper(a: V3, b: V3, ra: f64, rb: f64, seg: usize) -> Manifold {
    hull(&[at(&sphere(ra, seg), a), at(&sphere(rb, seg), b)])
}

/// Cloud-pruned foliage pad (detail pass #550): a lobed dome (a center lobe and a ring of smaller
/// lobes, so the outline scallops like a clipped pine pad) over an underside that tapers at 45 degrees
/// to the branch, so the pad prints without supports. Needle tufts (flattened grains) on the top.
fn cloud_pad(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(24);
    let mut lobes = vec![sphere(1.0, s).scale(rx * 0.62, ry * 0.62, h).translate(x, y, z)];
    let n = 6;
    let a0 = rng.uniform(0.0, 2.0 * PI);
    for k in 0..n {
        let a = a0 + 2.0 * PI * k as f64 / n as f64 + rng.uniform(-0.25, 0.25);
        let f = rng.uniform(0.4, 0.48);
        let lr = rng.uniform(0.48, 0.58);
        lobes.push(sphere(1.0, s).scale(rx * lr, ry * lr, h * rng.uniform(0.75, 0.95)).translate(
            x + f * rx * a.cos(),
            y + f * ry * a.sin(),
            z,
        ));
    }
    // whole lobes: their lower halves round off the rim
    let top = union(&lobes);
    // underside: a shallow rounded bowl (lower half-ellipsoid, 0.45 of the reach deep), vertical at the
    // rim and flattening only round the branch, which enters at its lowest point
    let dz = 0.45 * rx.max(ry);
    let mut under = vec![
        &sphere(1.0, s).scale(rx * 0.9, ry * 0.9, dz).translate(x, y, z)
            ^ &bx(x - 2.0 * rx, x + 2.0 * rx, y - 2.0 * ry, y + 2.0 * ry, z - dz - 1.0, z),
    ];
    // needle tufts over the underside, so it reads as foliage, not a funnel
    let tr = cfg.pick(0.7, 0.9);
    for _ in 0..(rx * ry * 0.5) as i64 {
        let (a, t) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.15, 0.85));
        if cfg.fdm {
            continue;
        }
        let px = x + t * 0.9 * rx * a.cos();
        let py = y + t * 0.9 * ry * a.sin();
        let pz = z - dz * (1.0 - t * t).max(0.0).sqrt();
        under.push(
            sphere(tr, 10).scale(rng.uniform(1.1, 1.5), 0.9, 0.85).rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(px, py, pz),
        );
    }
    let under = union(&under);
    let mut tufts: Vec<Manifold> = Vec::new();
    let tr = cfg.pick(0.75, 1.0);
    for _ in 0..(rx * ry * 0.45) as i64 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 0.7).sqrt());
        let (tx, ty) = (x + r * rx * a.cos(), y + r * ry * a.sin());
        let tz = z + h * 0.62 * (1.0 - r * r).max(0.0).sqrt();
        tufts.push(
            sphere(tr, 10)
                .scale(rng.uniform(1.0, 1.6), rng.uniform(0.8, 1.1), cfg.pick(0.8, 1.0))
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(tx, ty, tz),
        );
    }
    union(&[vec![top, under], tufts].concat())
}

/// Leaning, twisting pine (detail pass #550): a trunk tapering from 2.6 to 0.8 mm radius along an
/// S-curve, on four buttress roots; flat bark plates laid in a steep spiral (the twist of the grain);
/// three tapered branches ending in cloud pads and a crown pad.
fn pine(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let n = 14;
    let (mut pts, mut rad) = (Vec::new(), Vec::new());
    for i in 0..n + 1 {
        let f = i as f64 / n as f64;
        pts.push(v(x + 4.6 * f + 2.0 * (3.4 * f).sin(), y - 2.6 * f + 1.6 * (3.0 * f + 1.0).sin() - 1.34, PH - 0.4 + 30.0 * f));
        rad.push(0.8 + 1.8 * (1.0 - f).powf(1.4));
    }
    let mut parts: Vec<Manifold> = Vec::new();
    for i in 0..n {
        parts.push(taper(pts[i as usize], pts[(i + 1) as usize], rad[i as usize], rad[(i + 1) as usize], cfg.seg(20)));
    }
    // buttress roots running out over the gravel
    for k in 0..4 {
        let a = (25.0 + 90.0 * k as f64 + rng.uniform(-15.0, 15.0)).to_radians();
        let l = rng.uniform(2.2, 3.0);
        let b = pts[0] + v(0.0, 0.0, 1.2);
        let e = v(pts[0][0] + (rad[0] + l) * a.cos(), pts[0][1] + (rad[0] + l) * a.sin(), PH - 0.3);
        parts.push(taper(b, e, 1.4, 0.75, 12));
    }
    // bark: long flat plates (thin radially) that join end to end into ridges spiralling up the
    // trunk at about 20 degrees (the twist of the grain), with short breaks between plates
    let [pr, pt, pa] = cfg.choose([0.4, 0.5, 1.6], [0.6, 0.8, 1.6]);
    for i in 0..n - 2 {
        let d = pts[(i + 1) as usize] - pts[i as usize];
        let d = d / d.len();
        let th = d[2].acos().to_degrees();
        let ph = d[1].atan2(d[0]).to_degrees();
        let nr = if rad[i as usize] > 1.4 { 5 } else { 4 };
        for k in 0..nr {
            let a = 0.32 * i as f64 + 2.0 * PI * k as f64 / nr as f64;
            let r = rad[i as usize] * 0.9;
            let pl =
                sphere(1.0, 10).scale(pr, pt, pa).rotate(-20.0, 0.0, 0.0).translate(r, 0.0, 0.0).rotate(0.0, 0.0, a.to_degrees());
            let mid = pts[i as usize] + (pts[(i + 1) as usize] - pts[i as usize]) * 0.5;
            parts.push(at(&pl.rotate(0.0, th, ph), mid));
        }
    }
    let branches = vec![
        (5.0, [-5.5, 3.0, 2.2], [5.0, 3.6, 1.8]),
        (8.0, [6.0, 2.5, 2.6], [5.2, 3.8, 1.8]),
        (11.0, [-3.5, -4.0, 2.0], [4.6, 3.4, 1.7]),
    ];
    for (i, [dx, dy, dz], [rx, ry, h]) in branches.iter().copied() {
        let a = pts[i as usize];
        let mut b = a + v(dx, dy, dz);
        b[0] = b[0].max(-HP + rx + 0.4).min(HP - rx - 0.4);
        b[1] = b[1].max(-HP + ry + 0.4).min(HP - ry - 0.4);
        parts.push(taper(a, b, rad[i as usize] * 0.65, cfg.r_haft(0.55), 12));
        parts.push(cloud_pad(cfg, b[0], b[1], b[2] + 0.2, rx, ry, h, rng));
    }
    let top = pts[pts.len() - 1];
    parts.push(cloud_pad(cfg, top[0], top[1], top[2] - 0.3, 4.4, 3.6, 2.0, rng));
    union(&parts)
}
