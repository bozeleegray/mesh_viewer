//! Parts first modeled for the Underdark City.
use crate::geom::{interp, v, V3};
use crate::kits::village::*;
use crate::kits::village_walls::pointed_shape;
use crate::mesh::fill_voids;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Field, Func, Op, Prim};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// ground plate top
pub const PH: f64 = 2.0;
pub const SEAT_D: f64 = 3.0;
pub const SEAT_C: f64 = 1.8;

/// Place a solid built at the front (-Y side) of the origin onto a round wall about (x, y).
pub fn turn(m: &Manifold, x: f64, y: f64, ang: f64) -> Manifold {
    m.rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn ball(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, s: [f64; 3], seg: usize) -> Manifold {
    sphere(r, cfg.seg(seg)).scale(s[0], s[1], s[2]).translate(x, y, z)
}

pub fn lathe(cfg: &Cfg, prof: &[[f64; 2]], x: f64, y: f64, z: f64, seg: usize) -> Manifold {
    revolve(&section(prof), cfg.seg(seg)).translate(x, y, z)
}

pub fn polar(x: f64, y: f64, r: f64, ang: f64) -> [f64; 2] {
    let a = ang.to_radians();
    [x + r * a.sin(), y - r * a.cos()]
}

/// Mesh an op list [(op, prim, k), ...].
pub fn rock(cfg: &Cfg, ops: &[Op], h: f64) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(h), 0.8))
}

/// Molten channel: a swirled glowing surface under drifting plates of dark crust.
pub fn lava(x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![bx(x0, x1, y0, y1, PH - 0.3, z)];
    let p = 3.5;
    for (i, x) in arange(x0 + 0.9, x1, p).into_iter().enumerate() {
        for y in arange(y0 + 0.6 + (if i % 2 != 0 { p / 2.0 } else { 0.0 }), y1, p) {
            let r = rng.uniform(1.6, 1.95);
            let (cx, cy, h) = (x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), rng.uniform(0.5, 0.85));
            let a0 = rng.uniform(0.0, 72.0);
            let pts = (0..6).map(|k| polar(cx, cy, r * rng.uniform(0.78, 1.12), a0 + 60.0 * k as f64)).collect::<Vec<_>>();
            let tl = [rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12)];
            out.push(hull_points(
                &[
                    pts.iter().copied().map(|[a, b]| v(a, b, z - 0.3)).collect::<Vec<_>>(),
                    pts.iter()
                        .copied()
                        .map(|[a, b]| v(cx + (a - cx) * 0.93, cy + (b - cy) * 0.93, z + h + tl[0] * (a - cx) + tl[1] * (b - cy)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ));
        }
    }
    &union(&out) ^ &bx(x0, x1, y0, y1, 0.0, z + 3.0)
}

pub fn inset(r: [f64; 4], g: f64) -> [f64; 4] {
    [r[0] + g, r[1] - g, r[2] + g, r[3] - g]
}

/// Hull of rectangle a = (x0, x1, y0, y1) at z0 and rectangle b at z1.
pub fn frustum(a: &[f64], z0: f64, b: &[f64], z1: f64) -> Manifold {
    hull_points(
        &[
            {
                let mut list = Vec::new();
                for x in a[..2].iter().copied() {
                    for y in a[2..].iter().copied() {
                        list.push(v(x, y, z0));
                    }
                }
                list
            },
            {
                let mut list = Vec::new();
                for x in b[..2].iter().copied() {
                    for y in b[2..].iter().copied() {
                        list.push(v(x, y, z1));
                    }
                }
                list
            },
        ]
        .concat(),
    )
}

/// Room cutter whose top opens at 45 degrees by g: the seat of a lift-off roof.
pub fn seat_hole(inn: [f64; 4], z0: f64, z1: f64, g: f64) -> Vec<Manifold> {
    vec![bx(inn[0], inn[1], inn[2], inn[3], z0, z1 + 5.0), frustum(&inn, z1 - g, &inset(inn, -g - 0.5), z1 + 0.5)]
}

pub fn seat_plate(inn: [f64; 4], z: f64, g: f64) -> Manifold {
    let c = CLEAR;
    frustum(&inset(inn, c), z - g, &inset(inn, -g + c), z + 0.02)
}

/// Pair of wall chains with open cuffs, hanging on a wall whose face is y (outward -Y at ang 0).
pub fn shackles(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, ang: f64) -> Manifold {
    let t = cfg.pick(0.7, 0.8);
    let mut m = vec![
        bx(-2.6, 2.6, -0.8, 0.8, z - 0.9, z + 0.9),
        ball(cfg, -1.8, -0.8, z, 0.7, [1.0, 1.0, 1.0], 12),
        ball(cfg, 1.8, -0.8, z, 0.7, [1.0, 1.0, 1.0], 12),
    ];
    for s in [-1.0, 1.0] {
        let u_ = s * 1.5;
        let k = (l / 1.6) as i64;
        // links lying on the wall, turned in turn
        for i in 0..k {
            let zz = z - 1.4 - 1.6 * i as f64;
            m.push(ball(
                cfg,
                u_ + s * 0.12 * i as f64,
                -0.35,
                zz,
                1.0,
                if i % 2 != 0 { [0.62, 0.9, 1.05] } else { [0.95, 0.75, 1.0] },
                12,
            ));
        }
        let zz = z - 1.6 - 1.6 * k as f64;
        let cu = &cyl_y(0.0, 0.0, 1.7, -t - 0.5, 0.6, 24) - &cyl_y(0.0, 0.0, cfg.pick(0.95, 0.75), -9.0, 9.0, 20);
        m.push(cu.translate(u_ + s * 0.12 * k as f64, 0.0, zz));
    }
    turn(&union(&m), x, y, ang)
}

/// The pieces of a building with their sealed hollows filled, as `village.buildings.filled` leaves them.
pub fn filled(pieces: Vec<(&'static str, Manifold)>) -> Result<Built> {
    let pieces = pieces.into_iter().map(|(name, m)| Ok((name, fill_voids(&m)?))).collect::<Result<_>>()?;
    Ok(Built { pieces, info: Vec::new() })
}

/// A point of the plane at height z.
pub fn up(p: [f64; 2], z: f64) -> V3 {
    v(p[0], p[1], z)
}

/// The second value of a profile [[z, r], ...] at z, straight between its points.
pub fn profile(prof: &[[f64; 2]], z: f64) -> f64 {
    let (zs, rs): (Vec<f64>, Vec<f64>) = prof.iter().map(|&[z, r]| (z, r)).unzip();
    interp(z, &zs, &rs)
}

/// The solid moved in y by `slope` per mm of height, and by `dy`.
pub fn shear(m: &Manifold, slope: f64, dy: f64) -> Manifold {
    m.transform(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, slope, 1.0, 0.0, dy, 0.0])
}

/// Level part of a ground plate: a disc (x, y, r) or a rectangle (x0, x1, y0, y1).
#[derive(Clone, Copy)]
pub enum Area {
    Disc([f64; 3]),
    Rect([f64; 4]),
}

impl Area {
    /// Distance outside the edge
    pub fn dist(&self, x: f64, y: f64) -> f64 {
        match *self {
            Area::Disc([cx, cy, r]) => ((x - cx).powi(2) + (y - cy).powi(2)).sqrt() - r,
            Area::Rect([x0, x1, y0, y1]) => (x0 - x).max(x - x1).max((y0 - y).max(y - y1)),
        }
    }
}

/// Fluted stalagmite as an SDF primitive. prof: [[z, r], ...] rising; the flutes stand up to `amp`
/// outside r, so a room of radius r - WALL keeps its wall. lean: (dx, dy) of the axis at the top.
pub fn spire(x: f64, y: f64, prof: &[[f64; 2]], seed: i64, flutes: f64, amp: f64, lean: [f64; 2]) -> impl Prim {
    let (zs, rs): (Vec<f64>, Vec<f64>) = prof.iter().map(|&[z, r]| (z, r)).unzip();
    let (z0, z1) = (zs[0], zs[zs.len() - 1]);
    let (n1, n2, n3) = (Noise3::new(9.0, seed as u64), Noise3::new(3.0, seed as u64 + 1), Noise3::new(1.7, seed as u64 + 2));
    let r = rs.iter().copied().fold(f64::NEG_INFINITY, f64::max) + 1.4 * amp + 0.3;
    let [lx, ly] = lean;
    let f = move |p: V3| {
        let V3([gx, gy, gz]) = p;
        let t = ((gz - z0) / (z1 - z0)).clamp(0.0, 1.0).powi(2);
        let (dx, dy) = (gx - x - lx * t, gy - y - ly * t);
        let rho = (dx * dx + dy * dy).sqrt();
        let a = dy.atan2(dx);
        let r = interp(gz, &zs, &rs);
        let k = (r / 6.0).clamp(0.25, 1.0); // relief fades out towards the tip
        let wob = n1.at(v(gx, gy, gz * 0.5));
        let fl = 0.7 * (flutes * a / 2.0 + 1.5 * wob).cos().abs().powf(0.8);
        let bed = 0.38 * (0.5 + 0.5 * n2.at(v(gx * 0.25, gy * 0.25, gz * 0.8))) + 0.3 * n3.at(v(gx, gy, gz * 0.35)).abs();
        let d = (rho - r - amp * k * (fl + bed)) * 0.85;
        d.max(z0 - gz).max(gz - z1)
    };
    Func(f, v(x - r + lx.min(0.0), y - r + ly.min(0.0), z0), v(x + r + lx.max(0.0), y + r + ly.max(0.0), z1))
}

/// Ground plate of nx x ny squares. flat: areas kept level at PH. puddles: (x, y, rx, ry) still pools inside a
/// rimstone lip. spires: (x, y, h, r) small stalagmites. ops: extra SDF ops blended in the same mesh (clipped to
/// the plate).
#[allow(clippy::too_many_arguments)]
pub fn cave_plate(
    cfg: &Cfg,
    nx: f64,
    ny: f64,
    seed: i64,
    flat: &[Area],
    puddles: &[[f64; 4]],
    spires: &[[f64; 4]],
    ops: Vec<Op>,
    rough: f64,
    margin: f64,
) -> Manifold {
    let (hx, hy) = (nx * G / 2.0 - margin, ny * G / 2.0 - margin);
    let (n1, n2) = (Noise3::new(7.0, seed as u64), Noise3::new(1.9, seed as u64 + 1));
    let (flat, puddles) = (flat.to_vec(), puddles.to_vec());
    let f = move |p: V3| {
        let V3([gx, gy, gz]) = p;
        let b = rough * (0.55 + 0.7 * n1.at(v(gx, gy, 0.0)) + 0.3 * n2.at(v(gx, gy, 0.0)));
        let m = flat.iter().fold(1.0, |m, f| m * (f.dist(gx, gy) / 2.0).clamp(0.0, 1.0));
        let mut h = PH + b * m;
        for &[px, py, rx, ry] in &puddles {
            let a = (gy - py).atan2(gx - px);
            let q = (((gx - px) / rx).powi(2) + ((gy - py) / ry).powi(2)).sqrt() - 1.0
                + 0.09 * (5.0 * a + px).sin()
                + 0.05 * (9.0 * a).sin();
            let e = q * rx.min(ry);
            let lip = PH + 1.0 - 0.5 * ((e - 0.7).abs() - 0.5).clamp(0.0, 9.0);
            let s = (e / 0.6 + 0.5).clamp(0.0, 1.0);
            h = (PH - 0.55) * (1.0 - s) + h.max(lip) * s;
        }
        let d = (gz - h) * 0.8;
        // 45-degree bevel round the top edge
        let ed = (hx - gx.abs()).min(hy - gy.abs());
        d.max((gz - (PH - 0.8) - ed) * 0.7).max(-ed)
    };
    let mut all = vec![add(Func(f, v(-hx, -hy, -1.0), v(hx, hy, PH + 2.0)), 0.0)];
    all.extend(
        spires.iter().enumerate().map(|(i, &[x, y, h, r])| add(small_spire(x, y, h, r, seed + 10 + i as i64, PH - 0.6), 0.8)),
    );
    all.extend(ops);
    &rock(cfg, &all, 0.3) ^ &bx(-hx, hx, -hy, hy, 0.0, 400.0)
}

/// Small solid stalagmite for a plate: broad foot, blunt tip.
pub fn small_spire(x: f64, y: f64, h: f64, r: f64, seed: i64, z0: f64) -> impl Prim {
    let prof = [[z0, r * 1.45], [z0 + 0.14 * h, r], [z0 + 0.55 * h, r * 0.55], [z0 + h, 0.55]];
    spire(x, y, &prof, seed, 5.0, 0.45, [0.0, 0.0])
}

/// Round room cutter from radius r0 at the floor z0 to r1 at z1, the wall left with shallow ribs.
pub fn room(cfg: &Cfg, x: f64, y: f64, r0: f64, z0: f64, r1: f64, z1: f64, ribs: i64, dep: f64) -> Manifold {
    let k = if cfg.draft { 8 } else { 16 } * ribs;
    let rim = (0..k).map(|i| {
        let a = 2.0 * PI * i as f64 / k as f64;
        let r = r0 - dep * (ribs as f64 * a).cos().clamp(0.0, 1.0).powi(2);
        [r * a.cos(), r * a.sin()]
    });
    let cs = section(&rim.collect::<Vec<_>>());
    Manifold::extrude_with_options(&cs, z1 - z0, 0, 0.0, r1 / r0, r1 / r0).translate(x, y, z0)
}

/// Cutter for the wall top at z of a room of radius r: 45-degree shoulder and a key slot.
pub fn seat_cut(cfg: &Cfg, x: f64, y: f64, r: f64, z: f64, key: f64) -> Manifold {
    let s = 96;
    let k = turn(&bx(-1.5, 1.5, -r - 1.3, -r + 2.0, z - SEAT_D - 0.6, z + 1.0), x, y, key);
    union(&[
        cyl(x, y, z - SEAT_D - 0.6, r, SEAT_D + 2.0, cfg.seg(s as usize)),
        cone(x, y, z - SEAT_C, r, r + SEAT_C, SEAT_C + 0.01, cfg.seg(s as usize)),
        k,
    ])
}

/// Plug that drops into seat_cut: add it under the upper piece's flat underside at z.
/// bore > 0 hollows it with a 45-degree cone of that mouth radius.
pub fn seat_plug(cfg: &Cfg, x: f64, y: f64, r: f64, z: f64, key: f64, bore: f64) -> Manifold {
    let (s, c) = (96, CLEAR);
    let k = turn(&bx(-1.2, 1.2, -r - 0.9, -r + 2.0, z - SEAT_D, z + 0.01), x, y, key);
    let p = union(&[
        cyl(x, y, z - SEAT_D, r - c, SEAT_D + 0.01, cfg.seg(s as usize)),
        cone(x, y, z - SEAT_C, r - c, r - c + SEAT_C, SEAT_C + 0.01, cfg.seg(s as usize)),
        k,
    ]);
    if bore != 0.0 {
        diff(&p, &[cone(x, y, z - SEAT_D - 0.01, bore, 0.05, bore, cfg.seg(s as usize))])
    } else {
        p
    }
}

/// Chamfer the outer lower rim of an upper storey or cap at z (r = nominal outer radius there): no sharp
/// rim on the bed, and a shadow line at the joint.
pub fn foot(cfg: &Cfg, m: &Manifold, x: f64, y: f64, r: f64, z: f64) -> Manifold {
    m ^ &union(&[
        cyl(x, y, z - 10.0, r + 0.1, 10.01, cfg.seg(96)),
        cone(x, y, z, r + 0.1, r + 1.9, 1.8, cfg.seg(96)),
        cyl(x, y, z + 1.79, r + 30.0, 300.0, cfg.seg(96)),
    ])
}

/// Pointed door surround in the plane y = y0 (outer face) running back to y1: three stepped orders,
/// plinth blocks and a crest over the apex. Returns (solid, cutter).
pub fn portal(cfg: &Cfg, w: f64, h: f64, y0: f64, y1: f64, z0: f64, u: f64, crest: &'static str) -> (Manifold, Manifold) {
    let ys = v(y0 + 1.6, y0 + 0.8, y0);
    let mut out =
        ys.0.into_iter()
            .zip([3.6, 2.4, 1.2].into_iter())
            .map(|(y, g)| pointed_shape(cfg, u, z0, w, h, y, y1, g, None))
            .collect::<Vec<_>>();
    for s in [-1.0, 1.0] {
        let x = u + s * (w / 2.0 + 1.9);
        out.push(hull(&[
            bx(x - 1.9, x + 1.9, y0 - 0.5, y1, z0 - 0.5, z0 + 3.0),
            bx(x - 1.9, x + 1.7, y0 + 0.4, y1, z0 + 3.0, z0 + 4.2),
        ]));
    }
    let zt = z0 + h + 3.6;
    if crest == "crescent" {
        let m = crescent(cfg, 2.6, y0 - 0.2, y0 + 3.0, 90.0).translate(u, 0.0, zt + 0.9);
        out.extend([
            m,
            hull(&[
                bx(u - 1.2, u + 1.2, y0 + 0.6, y1, zt - 2.0, zt - 1.0),
                bx(u - 0.8, u + 0.8, y0 + 0.6, y1, zt - 0.6, zt - 0.5),
            ]),
        ]);
    } else if crest == "knob" {
        out.push(hull(&[
            bx(u - 1.6, u + 1.6, y0 + 0.4, y1, zt - 2.6, zt - 1.6),
            bx(u - 0.5, u + 0.5, y0 + 1.0, y1, zt + 2.6, zt + 2.7),
        ]));
    }
    (union(&out), pointed_shape(cfg, u, z0, w, h, y0 - 5.0, y1 + 3.0, 0.0, None))
}

/// Shear a front-face solid back into a tapering wall: y += slope * (z - z0).
pub fn lean_in(m: &Manifold, z0: f64, slope: f64) -> Manifold {
    shear(m, slope, -slope * z0)
}

/// Tall narrow window through a round wall about (x, y): r_out = wall radius at the sill, slope =
/// how much the wall recedes per mm of height. blind > 0: a niche that deep instead of a window.
/// Returns (frame, cutter).
pub fn lancet(
    cfg: &Cfg,
    x: f64,
    y: f64,
    ang: f64,
    z0: f64,
    w: f64,
    h: f64,
    r_out: f64,
    r_in: f64,
    bar: bool,
    proud: f64,
    slope: f64,
    blind: f64,
) -> (Manifold, Manifold) {
    let f = pointed_shape(cfg, 0.0, z0, w, h, -r_out - proud, -r_in, cfg.pick(1.3, 1.6), None);
    // FDM: a thicker sill
    let e = cfg.pick(0.0, 0.7);
    let sill = hull(&[
        bx(-w / 2.0 - 1.8, w / 2.0 + 1.8, -r_out - proud - 0.7, -r_in, z0 - 1.4 - e, z0 + 0.05),
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -r_out + 1.2, -r_in, z0 - 3.4 - e, z0 - 3.3 - e),
    ]);
    let c = pointed_shape(cfg, 0.0, z0, w, h, -r_out - 5.0, if blind != 0.0 { -r_out + blind } else { -r_in + 3.0 }, 0.0, None);
    let mut fr = diff(&union(&[f, sill]), &[c.clone()]);
    if bar {
        let b = cfg.fdm_min(0.9, 1.1);
        let ym = -(r_out + r_in) / 2.0;
        fr = union(&[fr.clone(), bx(-w / 2.0 - 0.3, w / 2.0 + 0.3, ym - 0.6, ym + 0.6, z0 + h * 0.42, z0 + h * 0.42 + b)]);
    }
    (turn(&lean_in(&fr, z0, slope), x, y, ang), turn(&lean_in(&c, z0, slope), x, y, ang))
}

/// Spider web filling a pointed opening (face-local): radial strands and sagging cross strands.
pub fn web_panel(
    cfg: &Cfg,
    w: f64,
    h: f64,
    z0: f64,
    y0: f64,
    y1: f64,
    u: f64,
    spokes: i64,
    rings: i64,
    grow: f64,
    hub: Option<f64>,
) -> Manifold {
    let s = cfg.pick(0.8, 1.1);
    let cz = hub.unwrap_or(z0 + h * 0.5);
    let r = h;
    let mut out = vec![cyl_y(u, cz, s * 1.1, y0, y1, 16)];
    let a = (0..spokes).map(|k| 2.0 * PI * (k as f64 + 0.25) / spokes as f64).collect::<Vec<_>>();
    let bar = |p: [f64; 2], q: [f64; 2]| {
        let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        let an = (q[1] - p[1]).atan2(q[0] - p[0]).to_degrees();
        return bx(-s / 2.0, l + s / 2.0, y0, y1, -s / 2.0, s / 2.0).rotate(0.0, -an, 0.0).translate(p[0], 0.0, p[1]);
    };
    for a_ in a.iter().copied() {
        out.push(bar([u, cz], [u + r * a_.cos(), cz + r * a_.sin()]));
    }
    let r_ = cfg.pick(1.9, 2.9).max(1.9);
    let step = (w * 0.27).max(cfg.pick(2.0, 2.9));
    for k in 0..rings {
        let rr = r_ + k as f64 * step;
        for (a_, b) in a.iter().copied().zip([a[1..].to_vec(), vec![a[0] + 2.0 * PI]].concat().into_iter()) {
            let m = (a_ + b) / 2.0;
            let [p, q] = [a_, b].map(|t| [u + rr * t.cos(), cz + rr * t.sin()]);
            let c = [u + rr * 0.8 * m.cos(), cz + rr * 0.8 * m.sin()];
            out.extend([bar(p, c), bar(c, q)]);
        }
    }
    &union(&out) ^ &pointed_shape(cfg, u, z0 - grow, w, h + grow, y0 - 1.0, y1 + 1.0, grow, None)
}

pub fn crystal(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, tilt: f64, ang: f64, twist: f64) -> Manifold {
    let r = r.max(cfg.pick(0.5, 0.65));
    let m =
        union(&[cone(0.0, 0.0, -1.2, r * 0.82, r, 1.2 + h * 0.7, 6), cone(0.0, 0.0, h * 0.7 - 0.01, r, r * 0.12, h * 0.3, 6)]);
    m.rotate(0.0, 0.0, twist).rotate(tilt, 0.0, 0.0).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Cluster of n leaning hexagonal crystals, the tallest (h) near upright in the middle, on a rough foot.
pub fn crystals(cfg: &Cfg, x: f64, y: f64, z: f64, n: i64, h: f64, rng: &mut Rng, r: f64, spread: f64, tilt: f64) -> Manifold {
    let mut out = vec![
        crystal(cfg, x, y, z, r, h, rng.uniform(0.0, 7.0), rng.uniform(0.0, 360.0), rng.uniform(0.0, 60.0)),
        ball(cfg, x, y, z - 0.3, spread * 0.8, [1.0, 1.0, 0.45], 14),
    ];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..n - 1 {
        let a = a0 + 360.0 * k as f64 / (n - 1) as f64 + rng.uniform(-15.0, 15.0);
        let s = rng.uniform(0.4, 0.75);
        let d = spread * rng.uniform(0.45, 0.8);
        let [px, py] = polar(x, y, d, a);
        out.push(crystal(cfg, px, py, z, r * (0.55 + 0.45 * s), h * s, rng.uniform(0.6, 1.0) * tilt, a, rng.uniform(0.0, 60.0)));
    }
    union(&out)
}

/// Mushroom h tall to the gill rim start, cap radius rc: skirted stalk, 45-degree underside, domed cap.
pub fn toadstool(
    cfg: &Cfg,
    x: f64,
    y: f64,
    z: f64,
    h: f64,
    rc: f64,
    rs: Option<f64>,
    spots: Option<&mut Rng>,
    seg: i64,
) -> Manifold {
    let rs = rs.unwrap_or(rc * 0.3).max(cfg.pick(0.5, 0.6));
    let rc = rc.max(rs + 0.7);
    let zr = h + rc - rs;
    let e = cfg.pick(0.5, 0.9);
    let prof = vec![
        [0.0, -0.6],
        [rs * 1.5, -0.6],
        [rs * 1.15, h * 0.18],
        [rs, h * 0.55],
        [rs, h * 0.7],
        [rs * 1.35, h * 0.72],
        [rs, h * 0.8],
        [rs, h],
        [rc, zr],
        [rc, zr + e],
        [rc * 0.93, zr + (rc * 0.28).max(e + 0.1)],
        [rc * 0.7, zr + rc * 0.52],
        [rc * 0.35, zr + rc * 0.68],
        [0.0, zr + rc * 0.74],
    ];
    let mut m = vec![lathe(cfg, &prof, x, y, z, seg as usize)];
    if let Some(spots) = spots.filter(|_| rc > 2.4) {
        for _ in 0..(3.0 + rc) as i64 {
            let (a, q) = (spots.uniform(0.0, 360.0), spots.uniform(0.2, 0.85));
            let zz = z + zr + interp(q.clone(), &[0.0, 0.35, 0.7, 0.93, 1.0], &[rc * 0.74, rc * 0.68, rc * 0.52, rc * 0.28, 0.5]);
            let [px, py] = polar(x, y, rc * q, a);
            m.push(ball(cfg, px, py, zz - 0.1, rc * spots.uniform(0.1, 0.17) + 0.25, [1.0, 1.0, 0.7], 14));
        }
    }
    union(&m)
}

/// Round fungus on a short neck with a puckered crown.
pub fn puffball(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let m = lathe(
        cfg,
        &[
            [0.0, -0.6],
            [r * 0.62, -0.6],
            [r * 0.6, 0.0],
            [r * 0.93, r * 0.55],
            [r, r * 0.95],
            [r * 0.9, r * 1.4],
            [r * 0.6, r * 1.78],
            [r * 0.25, r * 1.9],
            [0.0, r * 1.9],
        ],
        x,
        y,
        z,
        32,
    );
    let n = cfg.choose(((r * 2.2) as i64).max(5), 4);
    union(
        &[
            vec![m, lathe(cfg, &[[0.0, -0.5], [r * 0.3, -0.5], [r * 0.2, r * 0.18], [0.0, r * 0.2]], x, y, z + r * 1.9, 32)],
            (0..n)
                .map(|k| {
                    let p = polar(x, y, r * 0.93, (360 * k) as f64 / n as f64 + (40 * (k % 2)) as f64);
                    ball(cfg, p[0], p[1], z + r * (1.0 + 0.35 * (k % 2) as f64), 0.35 + r * 0.06, [1.0, 1.0, 1.0], 12)
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Funnel fungus: 45-degree-or-steeper flare, hollow mouth with a wavy lip.
pub fn trumpet(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64) -> Manifold {
    let rs = (r * 0.28).max(cfg.pick(0.5, 0.65));
    let t = cfg.pick(0.8, 1.25);
    let zf = h - (r - rs);
    let m = lathe(
        cfg,
        &[
            [0.0, -0.6],
            [rs * 1.5, -0.6],
            [rs, h * 0.25],
            [rs, zf],
            [r, h],
            [r, h + 0.3],
            [r - t, h + 0.3],
            [rs * 0.5, zf + t * 1.4],
            [0.0, zf + t * 1.4],
        ],
        x,
        y,
        z,
        40,
    );
    let n = 7;
    union(
        &[
            vec![m],
            (0..n)
                .map(|k| {
                    let p = polar(x, y, r - t * 0.55, (360 * k) as f64 / n as f64);
                    ball(cfg, p[0], p[1], z + h + 0.2, t * 0.75, [1.2, 1.2, 0.9], 12)
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Honeycombed cone cap on a thick stalk.
pub fn morel(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64) -> Manifold {
    let zc = h * 0.42;
    let m = union(&[
        cyl(x, y, z - 0.6, r * 0.62, zc + 1.2, cfg.seg(24)),
        lathe(
            cfg,
            &[[0.0, 0.0], [r * 0.6, 0.0], [r, r * 0.45], [r * 0.92, (h - zc) * 0.45], [r * 0.5, (h - zc) * 0.85], [0.0, h - zc]],
            x,
            y,
            z + zc,
            32,
        ),
    ]);
    let mut pits = Vec::new();
    for (i, q) in [0.22, 0.45, 0.67].into_iter().enumerate() {
        let n = ((2.0 * PI * r / cfg.pick(1.7, 2.3) * (1.0 - 0.35 * i as f64)).round_ties_even() as i64).max(4);
        let rr = r * [1.0, 0.95, 0.72][i];
        for k in 0..n {
            let [px, py] = polar(x, y, rr + 0.1, 360.0 * (k as f64 + 0.5 * (i % 2) as f64) / n as f64);
            pits.push(ball(cfg, px, py, z + zc + q * (h - zc), cfg.pick(0.55, 0.65), [1.0, 1.0, 1.25], 10));
        }
    }
    diff(&m, &pits)
}

/// Shelf fungus growing out of a wall surface point (x, y) at height z, facing outward along ang.
pub fn bracket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let m = lathe(
        cfg,
        &[[0.0, -r * 1.05], [0.4, -r * 1.05], [r, cfg.pick(-0.5, -0.9)], [r, 0.1], [r * 0.8, 0.5], [0.0, 0.75]],
        0.0,
        0.0,
        0.0,
        32,
    );
    let m = diff(
        &m,
        &(if r > 1.6 { vec![0.55] } else { Vec::new() })
            .into_iter()
            .map(|q| {
                lathe(
                    cfg,
                    &[[r * q - 0.18, 0.4], [r * q + 0.18, 0.4], [r * q + 0.18, 2.0], [r * q - 0.18, 2.0]],
                    0.0,
                    0.0,
                    0.0,
                    32,
                )
            })
            .collect::<Vec<_>>(),
    );
    turn(&m.scale(1.0, 0.85, 1.0).translate(0.0, 0.0, z), x, y, ang)
}

/// Mixed cluster: toadstools of falling size round the first, with a puffball.
pub fn fungi(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, n: i64, s: f64, spread: f64) -> Manifold {
    let mut out = vec![toadstool(cfg, x, y, z, 5.0 * s, 2.5 * s, None, Some(rng), 32)];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..n - 1 {
        let [px, py] = polar(x, y, spread * s * rng.uniform(0.75, 1.1), a0 + (360 * k) as f64 / (n - 1) as f64);
        let q = rng.uniform(0.4, 0.75) * s;
        out.push(if k % 3 == 2 {
            puffball(cfg, px, py, z, 1.5 * q + 0.3)
        } else {
            toadstool(cfg, px, py, z, 4.6 * q, 2.2 * q, None, None, 32)
        });
    }
    union(&out)
}

/// Crescent moon of radius r centered on (0, 0), horns towards open_ang (90 = up), tips blunted.
pub fn crescent(cfg: &Cfg, r: f64, y0: f64, y1: f64, open_ang: f64) -> Manifold {
    let m = &cyl_y(0.0, 0.0, r, y0, y1, cfg.seg(48)) - &cyl_y(r * 0.45, 0.0, r * 0.62, y0 - 1.0, y1 + 1.0, cfg.seg(48));
    let m = &m - &bx(r * cfg.pick(0.6, 0.4), 2.0 * r, y0 - 2.0, y1 + 2.0, -2.0 * r, 2.0 * r);
    m.rotate(0.0, -open_ang, 0.0)
}

/// Spider relief about (0, 0), about 2 s across the legs, head up.
pub fn spider(cfg: &Cfg, s: f64, y0: f64, y1: f64) -> Manifold {
    let w = (s * 0.13).max(cfg.pick(0.7, 1.05));
    let mut out = vec![
        cyl_y(0.0, -s * 0.28, s * 0.36, y0 - 0.4, y1, cfg.seg(32)),
        cyl_y(0.0, s * 0.22, s * 0.24, y0 - 0.2, y1, cfg.seg(24)),
    ];
    let seg = |p: [f64; 2], q: [f64; 2]| {
        let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        let an = (q[1] - p[1]).atan2(q[0] - p[0]).to_degrees();
        return union(&[
            bx(0.0, l, y0, y1, -w / 2.0, w / 2.0).rotate(0.0, -an, 0.0).translate(p[0], 0.0, p[1]),
            cyl_y(q[0], q[1], w / 2.0, y0, y1, 12),
        ]);
    };
    let legs = vec![
        vec![[0.1, 0.3], [0.62, 0.62], [0.5, 1.05]],
        vec![[0.1, 0.22], [0.85, 0.32], [1.0, 0.62]],
        vec![[0.1, 0.1], [0.85, -0.12], [1.0, -0.5]],
        vec![[0.1, 0.0], [0.62, -0.55], [0.55, -1.05]],
    ];
    for sgn in [-1.0, 1.0] {
        for leg in &legs {
            let [a, b, c] = [0, 1, 2].map(|i: usize| [sgn * leg[i][0] * s, leg[i][1] * s]);
            out.extend([seg(a, b), seg(b, c)]);
        }
    }
    union(&out)
}

/// House emblem: a spider hanging in the horns of a crescent, on a pointed lozenge shield.
pub fn emblem(cfg: &Cfg, r: f64, y0: f64, y1: f64) -> Manifold {
    let sh = vec![
        [0.0, -1.55 * r],
        [1.1 * r, -0.1 * r],
        [0.8 * r, 1.15 * r],
        [0.0, 1.5 * r],
        [-0.8 * r, 1.15 * r],
        [-1.1 * r, -0.1 * r],
    ];
    let plate = |k: f64, ya: f64, yb: f64| {
        let m = Manifold::extrude(&section(&sh.iter().copied().map(|[a, b]| [a * k, b * k]).collect::<Vec<_>>()), yb - ya);
        return m.rotate(90.0, 0.0, 0.0).translate(0.0, yb, 0.0);
    };
    let rim = &plate(1.0, y0 + 0.4, y1) - &plate(0.84, y0 - 1.0, y0 + 1.0);
    union(&[
        rim,
        crescent(cfg, 0.72 * r, y0 + 0.2, y1, 90.0).translate(0.0, 0.0, -0.42 * r),
        spider(cfg, 0.46 * r, y0 + 0.2, y1).translate(0.0, 0.0, 0.42 * r),
    ])
}

/// Round kerb of set stones, logs and a lidded cauldron on three stub feet.
pub fn hearth(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let mut out = vec![cyl(x, y, z - 0.3, r - 0.6, 0.7, cfg.seg(40))];
    let n = 11;
    for k in 0..n {
        let b =
            hull(&[bx(-0.95, 0.95, -r - 0.2, -r + 1.3, z - 0.3, z + 1.2), bx(-0.6, 0.6, -r + 0.2, -r + 1.1, z + 1.7, z + 1.75)]);
        out.push(turn(&b, x, y, (360 * k) as f64 / n as f64));
    }
    out.extend([20.0, 80.0, 140.0].into_iter().map(|a| turn(&cyl_y(0.0, z + 0.9, 0.75, -r + 1.4, r - 1.4, 16), x, y, a)));
    out.push(lathe(
        cfg,
        &[
            [0.0, 1.2],
            [r * 0.36, 1.2],
            [r * 0.6, 2.8],
            [r * 0.62, 4.2],
            [r * 0.5, 5.0],
            [r * 0.6, 5.2],
            [r * 0.6, 5.9],
            [r * 0.3, 6.4],
            [0.6, 6.5],
            [0.6, 7.3],
            [0.0, 7.4],
        ],
        x,
        y,
        z,
        32,
    ));
    union(&out)
}

/// Round pedestal table carved like a stalagmite, laid with a plate, a cup and a loaf.
pub fn table(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let top = cfg.fdm_min(1.2, 1.3);
    let prof = vec![[0.0, -0.3], [2.6, -0.3], [1.6, 1.6], [1.4, h - top - r + 1.4], [r, h - top], [r, h], [0.0, h]];
    union(&[
        lathe(cfg, &prof, x, y, z, 40),
        lathe(cfg, &[[0.0, 0.0], [1.4, 0.0], [1.7, 0.7], [0.0, 0.7]], x - r * 0.35, y, z + h - 0.05, 32),
        lathe(cfg, &[[0.0, 0.0], [0.6, 0.0], [0.8, 1.6], [0.0, 1.6]], x + r * 0.45, y - r * 0.35, z + h - 0.05, 32),
        ball(cfg, x + r * 0.35, y + r * 0.4, z + h + 0.3, 1.2, [1.3, 0.8, 0.7], 20),
    ])
}

pub fn stool(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64) -> Manifold {
    lathe(
        cfg,
        &[
            [0.0, -0.3],
            [r * 0.75, -0.3],
            [r * 0.5, 1.0],
            [r * 0.5, h - r * 0.5 - 0.7],
            [r, h - 0.7],
            [r, h - 0.2],
            [r * 0.7, h],
            [0.0, h],
        ],
        x,
        y,
        z,
        32,
    )
}

/// Carved stone bed: pointed headboard with a crescent, mattress, bolster and a turned-back blanket.
/// Local frame: length along Y, head at +Y.
pub fn bed(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, l: f64, ang: f64) -> Manifold {
    let hb = &pointed_shape(cfg, 0.0, z - 0.3, w + 1.2, 10.8, l / 2.0 - 1.4, l / 2.0, 0.0, None)
        - &pointed_shape(cfg, 0.0, z + 4.4, w - 3.0, (w - 3.0) * 0.87 + 0.4, l / 2.0 - 2.0, l / 2.0 - 0.9, 0.0, None);
    let out = vec![
        hb,
        crescent(cfg, 1.5, l / 2.0 - 1.4, l / 2.0 - 0.5, 90.0).translate(0.0, 0.0, z + 6.5),
        bx(-w / 2.0, w / 2.0, -l / 2.0, l / 2.0 - 0.5, z - 0.3, z + 3.2),
        hull(&[
            bx(-w / 2.0 + 0.5, w / 2.0 - 0.5, -l / 2.0 + 0.9, l / 2.0 - 1.0, z + 3.1, z + 4.0),
            bx(-w / 2.0 + 1.2, w / 2.0 - 1.2, -l / 2.0 + 1.6, l / 2.0 - 1.0, z + 4.6, z + 4.7),
        ]),
        cyl_x(l / 2.0 - 3.2, z + 5.0, 1.3, -w / 2.0 + 1.2, w / 2.0 - 1.2, cfg.seg(24)),
        bx(-w / 2.0 - 0.25, w / 2.0 + 0.25, -l / 2.0 + 0.6, l * 0.12, z + 1.6, z + 4.4),
        hull(&[
            bx(-w / 2.0 - 0.25, w / 2.0 + 0.25, -l / 2.0 + 0.6, l * 0.12, z + 4.3, z + 4.4),
            bx(-w / 2.0 + 0.7, w / 2.0 - 0.7, -l / 2.0 + 1.4, l * 0.12, z + 5.1, z + 5.2),
        ]),
        cyl_x(l * 0.12, z + 4.7, 0.75, -w / 2.0, w / 2.0, 16),
        bx(-w / 2.0 - 0.5, w / 2.0 + 0.5, -l / 2.0 - 0.5, -l / 2.0 + 1.0, z - 0.3, z + 4.6),
    ];
    let g = [-1.0, 1.0]
        .into_iter()
        .flat_map(|s| [0.12, 0.3].into_iter().map(move |q| cyl_y(s * w * q, z + 5.25, 0.3, -l / 2.0 + 1.2, l * 0.08, 8)))
        .collect::<Vec<_>>();
    turn(&diff(&union(&out), &g), x, y, ang)
}

/// Coffered chest with a rounded lid, straps and a lock plate; front towards local -Y.
pub fn chest(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, w: f64, d: f64, h: f64) -> Manifold {
    let lid = &cyl_x(0.0, z + h, d / 2.0, -w / 2.0, w / 2.0, cfg.seg(32)) ^ &bx(-w, w, -d, d, z + h - 0.1, z + h + d * 0.4);
    let b = union(&[bx(-w / 2.0, w / 2.0, -d / 2.0, d / 2.0, z - 0.3, z + h), lid]);
    let b = diff(&b, &[bx(-w, w, -d, -d / 2.0 + 0.3, z + h - 0.2, z + h + 0.15)]);
    let sw = cfg.fdm_min(0.8, 1.1);
    let band = union(&[
        &cyl_x(0.0, z + h, d / 2.0 + 0.35, -w, w, cfg.seg(32)) ^ &bx(-w, w, -d, d, z + h - 0.1, z + h + d * 0.4 + 0.3),
        bx(-w, w, -d / 2.0 - 0.35, d / 2.0 + 0.35, z - 0.3, z + h),
    ]);
    let mut out = [
        vec![b],
        [-w * 0.32, w * 0.32]
            .into_iter()
            .map(|q| &band ^ &bx(q - sw / 2.0, q + sw / 2.0, -9.0, 9.0, z - 1.0, z + 20.0))
            .collect::<Vec<_>>(),
    ]
    .concat();
    out.push(bx(-0.8, 0.8, -d / 2.0 - 0.6, 0.0, z + h - 1.4, z + h + 0.8));
    turn(&union(&out), x, y, ang)
}

pub fn urn(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    lathe(
        cfg,
        &[
            [0.0, -0.2],
            [r * 0.6, -0.2],
            [r, h * 0.42],
            [r * 0.85, h * 0.68],
            [r * 0.5, h * 0.8],
            [r * 0.72, h * 0.92],
            [r * 0.72, h],
            [0.0, h],
        ],
        x,
        y,
        z,
        24,
    )
}

/// Storage niches: a carved block standing against a round room wall (radius r_in), with pointed
/// niches holding urns, bottles and rolled scrolls.
pub fn cabinet(
    cfg: &Cfg,
    x: f64,
    y: f64,
    ang: f64,
    r_in: f64,
    z: f64,
    w: f64,
    h: f64,
    dep: f64,
    rows: i64,
    cols: i64,
) -> Manifold {
    let yb = -r_in - 0.4;
    let ya = yb + dep + r_in - (r_in.powi(2) - (w / 2.0).powi(2)).max(0.1).sqrt();
    let blk = hull(&[
        bx(-w / 2.0, w / 2.0, yb, ya, z - 0.3, z + h - 2.5),
        bx(-w / 2.0 + 2.0, w / 2.0 - 2.0, yb, ya - 1.2, z + h - 0.01, z + h),
    ]);
    let blk = &blk ^ &cyl(0.0, 0.0, z - 1.0, r_in + 0.4, h + 3.0, cfg.seg(96));
    let m = 1.1;
    let (cw, ch) = ((w - m) / cols as f64, (h - 3.4) / rows as f64);
    let mut cuts = Vec::new();
    let mut goods = Vec::new();
    for i in 0..cols {
        for j in 0..rows {
            let (u, zn) = (-w / 2.0 + m / 2.0 + cw * (i as f64 + 0.5), z + 1.0 + ch * j as f64);
            cuts.push(pointed_shape(cfg, u, zn, cw - m, ch - m, ya - dep + 0.9, ya + 2.0, 0.0, Some(48)));
            let k = i + 2 * j;
            let yy = ya - 1.7;
            if k % 3 == 0 {
                goods.push(urn(cfg, u, yy, zn, (cw * 0.32).min(1.4), (ch * 0.55).min(4.2)));
            } else if k % 3 == 1 {
                goods.extend(
                    [[-0.75, 0.0], [0.75, 0.0], [0.0, 1.25]]
                        .into_iter()
                        .map(|[q, r]| cyl_y(u + q, zn + 0.65 + r, 0.75, ya - dep + 0.5, ya - 0.4, 12)),
                );
            } else {
                goods.push(lathe(
                    cfg,
                    &[[0.0, -0.2], [0.95, -0.2], [0.95, 2.0], [0.55, 2.7], [0.55, 3.6], [0.0, 3.6]],
                    u,
                    yy,
                    zn,
                    20,
                ));
            }
        }
    }
    turn(&union(&[vec![diff(&blk, &cuts)], goods].concat()), x, y, ang)
}

/// Woven basket heaped with small mushrooms (fill = 'fungi') or tubers.
pub fn basket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, fill: Option<&'static str>) -> Manifold {
    let n = cfg.choose(5, 3);
    let b = cfg.pick(0.45, 0.65);
    let rows = (0..n)
        .map(|k| {
            cone(
                x,
                y,
                z - 0.2 + k as f64 * h / n as f64,
                r * (0.8 + 0.2 * k as f64 / n as f64),
                r * (0.84 + 0.2 * k as f64 / n as f64) + 0.15,
                h / n as f64 + 0.02,
                cfg.seg(32),
            )
        })
        .collect::<Vec<_>>();
    let m = vec![union(&rows), cyl(x, y, z + h - 0.3, r * 1.04 + 0.3, cfg.pick(0.9, 1.2), cfg.seg(32))];
    let mut m = vec![diff(&union(&m), &[cyl(x, y, z + h - 0.4, r * cfg.pick(0.8, 0.7), 3.0, cfg.seg(32))])];
    m.extend((0..8).map(|k| turn(&bx(-b, b, -r - 0.05, -r + 0.9, z - 0.2, z + h), x, y, (360 * k) as f64 / 8.0)));
    m.push(ball(cfg, x, y, z + h - 0.4, r * 0.82, [1.0, 1.0, cfg.pick(0.45, 0.55)], 20));
    for k in 0..7 {
        let [px, py] = polar(x, y, r * (if k != 0 { 0.52 } else { 0.0 }), (60 * k) as f64 + 10.0);
        let zz = z + h - 0.1 + (if k != 0 { 0.0 } else { 0.8 });
        m.push(if fill == Some("fungi") && !cfg.fdm {
            toadstool(cfg, px, py, zz - 0.5, 0.5, r * 0.36, Some(r * 0.2), None, 16)
        } else {
            ball(cfg, px, py, zz + (if k != 0 { 0.2 } else { -0.3 }), (r * 0.3).max(0.7), [1.0, 1.2, 0.8], 12)
        });
    }
    union(&m)
}

/// Street lamp: a stalagmite post holding a caged crystal between three claws.
pub fn glow_lamp(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let r = cfg.pick(0.8, 0.95);
    let post = lathe(
        cfg,
        &[[0.0, -0.5], [2.3, -0.5], [1.3, 1.2], [r, 3.0], [r, h - 2.4], [2.1, h - 1.1], [2.1, h], [0.0, h]],
        x,
        y,
        z,
        32,
    );
    let c = crystal(cfg, x, y, z + h, 1.1, 4.4, 0.0, 0.0, 0.0);
    let rl = cfg.pick(0.45, 0.55);
    let mut claws = Vec::new();
    for k in 0..3 {
        let p = [1.6, 2.4, 1.3].into_iter().map(|q| polar(x, y, q, (120 * k) as f64 + 30.0)).collect::<Vec<_>>();
        let zs = v(h - 0.4, h + 2.0, h + 4.0);
        let pts = p.iter().copied().zip(zs.0).map(|([a, b], q)| v(a, b, z + q)).collect::<Vec<_>>();
        claws.extend((0..2).map(|i| {
            hull(&[
                {
                    let p = pts[i as usize];
                    ball(cfg, p[0], p[1], p[2], rl, [1.0, 1.0, 1.0], 12)
                },
                {
                    let p = pts[(i + 1) as usize];
                    ball(cfg, p[0], p[1], p[2], rl, [1.0, 1.0, 1.0], 12)
                },
            ])
        }));
    }
    union(&[vec![post, c], claws].concat())
}
