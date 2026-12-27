//! Mountain Stone Town (#167): Stone Cistern (#187, key `mtn_cistern`, 2x2).
//!
//! A round, thick-walled water cistern of dressed stone on a rocky gravel plate, capped by a low,
//! removable stone dome. The drum is coursed ashlar (horizontal joints and staggered vertical joints)
//! with a carved rune band under a projecting coping. Inside: still water a little below the rim, a
//! stone stair of five treads down the inner wall and a stone ledge with a ladle. The dome is a low
//! spherical cap of stepped stone courses on a 45-degree foot flare, with a carved band round its foot
//! and a round capstone with a lifting ring; it seats on a plug in the drum bore (45-degree cavity
//! underneath, so it prints on its plug without supports). In front of the cistern, a separate well head
//! draws from it: a stone curb with water, two posts, a windlass drum with a crank, a rope and a hanging
//! bucket, and a second bucket on the curb. On the right, an overflow spout lets water fall into a
//! stone channel that bends on its way to the front edge of the plate, with a raised sluice board on two
//! posts and moss along its walls. A covered stone duct links the well head curb to the drum; two rings of
//! flagstones pave the drum foot; a stone trough stands at the back left and a stone bench at the back
//! right. The dome courses carry V-shaped radial joints (45-degree flanks pass the wall-thickness check).
//! FDM: the rune band is twelve larger V-cut marks in the drum wall, and the drum joints are V-shaped.
//! Two prints: `walls` and `dome`.
//! Original design; not a copy of a specific building.
use crate::geom::{modulo, v, V3};
use crate::kits::japan::pits;
use crate::kits::village::{
    arange, bx, ccw, cone, cyl, cyl_x, cyl_y, diff, hull, hull_points, make_room, revolve, revolve_part, rod, section, sphere,
    union, CLEAR,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// cistern axis
const CX: f64 = 1.0;
/// cistern axis
const CY: f64 = 5.0;
/// drum outer radius, bore radius
const R0: f64 = 16.5;
/// well head
const WX: f64 = -12.5;
/// well head
const WY: f64 = -15.0;
const HP: f64 = 25.1;
/// plate top
const PH: f64 = 1.4;
/// drum rim (top of the coping)
const ZR: f64 = 13.4;
/// water surface inside
const ZW: f64 = 6.4;
/// drum outer radius, bore radius
const RB: f64 = 13.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(187);
    // no packed-earth pits under or beside the apron, duct, trough and bench (pits cut at their edges leave slivers)
    let keep = union(&[
        cyl(CX, CY, -1.0, R0 + 5.0, 10.0, cfg.seg(96)),
        bx(-23.0, -16.0, 12.0, 23.0, -1.0, 10.0),
        cyl(CX + 21.5 * 0.7071, CY + 21.5 * 0.7071, -1.0, 5.0, 10.0, 32),
        hull(&[cyl(WX, WY, -1.0, 2.5, 10.0, 16), cyl(CX, CY, -1.0, 2.5, 10.0, 16)]),
        hull(&[
            cyl(20.5, 0.0, -1.0, 5.0, 10.0, 16),
            cyl(20.5, -9.0, -1.0, 5.0, 10.0, 16),
            cyl(14.5, -18.0, -1.0, 5.0, 10.0, 16),
            cyl(14.5, -26.0, -1.0, 5.0, 10.0, 16),
        ]),
    ]);
    let plate =
        &bx(-HP, HP, -HP, HP, 0.0, PH) - &(&pits(cfg, -HP + 0.5, HP - 0.5, -HP + 0.5, HP - 0.5, PH, &mut rng, 0.25) - &keep);
    let mut pebbles: Vec<Manifold> = Vec::new();
    for _ in 0..14 {
        let [x, y] = [rng.uniform(-HP + 2.0, HP - 2.0), rng.uniform(-HP + 2.0, HP - 2.0)];
        if (x - CX).hypot(y - CY) < R0 + 4.5
            || (x - WX).hypot(y - WY) < 7.0
            || (x - 17.0).abs() < 6.0 && y > -12.0
            || (x - 15.0).abs() < 5.0 && y <= -12.0
            || x < -15.0 && y > 11.0
        {
            continue;
        }
        pebbles.push(sphere(1.0, 12).scale(rng.uniform(0.8, 1.6), rng.uniform(0.7, 1.3), 0.6).translate(x, y, PH - 0.1));
    }
    let walls = union(
        &[vec![plate, apron(cfg, &mut rng), duct(), drum(cfg, &mut rng), well(cfg), overflow(cfg), trough_bench()], pebbles]
            .concat(),
    );
    let mut pieces = vec![("walls", walls), ("dome", dome(cfg))];
    make_room(&mut pieces, "walls", "dome", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Two rings of flagstones round the drum foot with staggered V-shaped joints (45-degree flanks).
fn apron(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(96);
    let (r1, r2, r3) = (R0 - 0.5, R0 + 1.9, R0 + 3.8);
    let (zt, dep, up) = (PH + 0.5, cfg.pick(0.35, 0.45), 0.8);
    let w = dep + up;
    let ring = &cyl(CX, CY, PH - 0.1, r3, zt - PH + 0.1, sg) - &cyl(CX, CY, PH - 1.0, r1, 3.0, sg);
    let mut cuts =
        vec![revolve(&section(&ccw(&[[r2, zt - dep], [r2 + w, zt + up], [r2 - w, zt + up]])), sg).translate(CX, CY, 0.0)];
    for (ra, rb, n, off) in [(r1, r2, 22, 0.0), (r2, r3, 26, 0.5)] {
        for k in 0..n {
            let a = 2.0 * PI * (k as f64 + off) / n as f64 + rng.uniform(-0.03, 0.03);
            let (c, sn) = (a.cos(), a.sin());
            let mut pts: Vec<V3> = Vec::new();
            for r in [ra - 0.5, rb + 0.5] {
                let (px, py) = (CX + r * c, CY + r * sn);
                pts.extend([v(px, py, zt - dep), v(px - sn * w, py + c * w, zt + up), v(px + sn * w, py - c * w, zt + up)]);
            }
            cuts.push(hull_points(&pts));
        }
    }
    &diff(&ring, &cuts) ^ &bx(-HP, HP, -HP, HP, -1.0, 10.0)
}

/// Covered stone duct from the drum to the well head curb: a core with a row of full-height cover blocks.
fn duct() -> Manifold {
    let (dx, dy) = (CX - WX, CY - WY);
    let l = dx.hypot(dy);
    let ang = dy.atan2(dx).to_degrees();
    // from inside the curb wall to inside the drum wall
    let (s0, s1) = (3.6, l - R0 + 0.6);
    let body = bx(s0, s1, -1.4, 1.4, PH - 0.2, PH + 1.9);
    let slabs = arange(s0 + 0.2, s1 - 1.5, 1.9)
        .into_iter()
        .map(|t| bx(t + 0.2, t + 1.9 - 0.2, -1.8, 1.8, PH - 0.2, PH + 2.5))
        .collect::<Vec<_>>();
    let m = union(&[vec![body], slabs].concat());
    m.rotate(0.0, 0.0, ang).translate(WX, WY, 0.0)
}

fn ring_cut(cfg: &Cfg, r: f64, z: f64, g: f64, dep: f64) -> Manifold {
    &cyl(CX, CY, z - g / 2.0, r + 1.0, g, cfg.seg(96)) - &cyl(CX, CY, z - g / 2.0 - 0.1, r - dep, g + 0.2, cfg.seg(96))
}

fn drum(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(96);
    // coping underside
    let zc = ZR - 1.6;
    let body = cyl(CX, CY, PH - 0.2, R0, zc - PH + 0.2, sg);
    let coping = &cone(CX, CY, zc - 1.0, R0, R0 + 1.0, 1.0, sg) + &cyl(CX, CY, zc, R0 + 1.0, ZR - zc, sg);
    let body = &body + &coping;
    let bore = cyl(CX, CY, ZW - 2.0, RB, 40.0, sg);
    let body = &body - &bore;
    let (g, mut dep) = (cfg.pick(0.4, 0.6), cfg.pick(0.35, 0.45));
    let mut cuts: Vec<Manifold> = Vec::new();
    let zs = arange(PH + 2.2, zc - 3.0, 2.2);
    // FDM: V-shaped joints (45-degree flanks); square-cut 0.6 mm joints leave flanks that measure thin at 1.0 mm
    let (vd, vu) = (0.45, 0.8);
    let vw = vd + vu;
    for z in zs.iter().copied() {
        if cfg.fdm {
            cuts.push(revolve(&section(&ccw(&[[R0 - vd, z], [R0 + vu, z - vw], [R0 + vu, z + vw]])), sg).translate(CX, CY, 0.0));
        } else {
            cuts.push(ring_cut(cfg, R0, z, g, dep));
        }
    }
    let za = [vec![PH], zs].concat();
    for i in 0..za.len() - 1 {
        let n = 18;
        let off = modulo(i as f64, 2.0) * PI / n as f64;
        for k in 0..n {
            let a = 2.0 * PI * k as f64 / n as f64 + off + rng.uniform(-0.04, 0.04);
            let (c, sn) = (a.cos(), a.sin());
            let (x, y) = (CX + R0 * c, CY + R0 * sn);
            if cfg.fdm {
                let mut pts: Vec<V3> = Vec::new();
                for z in [za[i] + 0.2, za[i + 1]] {
                    pts.extend([
                        v(x - c * vd, y - sn * vd, z),
                        v(x + c * vu - sn * vw, y + sn * vu + c * vw, z),
                        v(x + c * vu + sn * vw, y + sn * vu - c * vw, z),
                    ]);
                }
                cuts.push(hull_points(&pts));
            } else {
                cuts.push(
                    bx(-g / 2.0, g / 2.0, -dep, dep, za[i] + g / 2.0, za[i + 1] - g / 2.0)
                        .rotate(0.0, 0.0, a.to_degrees() + 90.0)
                        .translate(x, y, 0.0),
                );
            }
        }
    }
    let mut body = diff(&body, &cuts);
    // carved rune band just under the coping (flat band, then segments of raised marks wrapped round)
    let (zb0, zb1) = (zc - 3.0, zc - 1.0);
    let band = &cyl(CX, CY, zb0, R0 + cfg.pick(0.4, 0.5), zb1 - zb0, sg) - &cyl(CX, CY, zb0 - 1.0, R0 - 0.5, zb1 - zb0 + 2.0, sg);
    let mut marks: Vec<Manifold> = Vec::new();
    for k in 0..24 {
        let a = 2.0 * PI * (k as f64 + 0.5) / 24.0;
        let (x, y) = (CX + (R0 + 0.4) * a.cos(), CY + (R0 + 0.4) * a.sin());
        let mw = cfg.pick(0.5, 0.7);
        let kind = k % 3;
        let m: Manifold;
        if kind == 0 {
            m = bx(-mw / 2.0, mw / 2.0, -0.3, 0.3, zb0 + 0.3, zb1 - 0.3);
        } else if kind == 1 {
            m = bx(-0.9, 0.9, -0.3, 0.3, (zb0 + zb1) / 2.0 - mw / 2.0, (zb0 + zb1) / 2.0 + mw / 2.0);
        } else {
            m = union(&[
                bx(-0.9, 0.9, -0.3, 0.3, zb0 + 0.3, zb0 + 0.3 + mw),
                bx(-mw / 2.0, mw / 2.0, -0.3, 0.3, zb0 + 0.3, zb1 - 0.3),
            ]);
        }
        marks.push(m.rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(x, y, 0.0));
    }
    // FDM variant: no proud band (its 0.5 mm flanks and the strips left beside square-cut strokes
    // measure thin); twelve larger marks cut straight into the drum wall as V-grooves (1.0 mm wide
    // at the surface, 0.5 mm deep, 45-degree flanks)
    if cfg.fdm {
        marks = Vec::new();
        dep = 0.5;
        let up = 0.8;
        let w = dep + up;
        let zm = (zb0 + zb1) / 2.0;
        // p, q: (tangential offset, z) of the stroke ends on the wall at angle a
        let vstroke = |a: f64, p: [f64; 2], q: [f64; 2]| -> Manifold {
            let (nx, ny) = (a.cos(), a.sin());
            let (tx, ty) = (-ny, nx);
            let (dt, dz) = (q[0] - p[0], q[1] - p[1]);
            let l = dt.hypot(dz);
            // stroke direction
            let (dx, dy, dzz) = (tx * dt / l, ty * dt / l, dz / l);
            // n x d
            let (ex, ey, ez) = (ny * dzz, -nx * dzz, nx * dy - ny * dx);
            let mut pts: Vec<V3> = Vec::new();
            for [t, z] in [p, q] {
                let (ox, oy) = (CX + R0 * nx + tx * t, CY + R0 * ny + ty * t);
                pts.extend([
                    v(ox - nx * dep, oy - ny * dep, z),
                    v(ox + nx * up + ex * w, oy + ny * up + ey * w, z + ez * w),
                    v(ox + nx * up - ex * w, oy + ny * up - ey * w, z - ez * w),
                ]);
            }
            hull_points(&pts)
        };
        for k in 0..12 {
            let a = 2.0 * PI * (k as f64 + 0.5) / 12.0;
            let kind = k % 3;
            let strokes: Vec<[[f64; 2]; 2]>;
            if kind == 0 {
                strokes = vec![[[0.0, zb0 + 0.5], [0.0, zb1 - 0.5]], [[-1.4, zm], [1.4, zm]]];
            } else if kind == 1 {
                strokes = vec![[[-1.1, zb0 + 0.5], [-1.1, zb1 - 0.5]], [[1.1, zb0 + 0.5], [1.1, zb1 - 0.5]]];
            } else {
                strokes = vec![[[-1.4, zb0 + 0.6], [1.4, zb0 + 0.6]], [[0.0, zb0 + 0.6], [0.0, zb1 - 0.5]]];
            }
            for [p_, q_] in strokes.iter().copied() {
                marks.push(vstroke(a, p_, q_));
            }
        }
    }
    if cfg.fdm {
        body = diff(&body, &marks);
    } else {
        body = &body + &diff(&band, &marks);
    }
    // interior: water, stair down the inner wall, ledge with a ladle
    let water = cyl(CX, CY, ZW - 2.1, RB + 0.05, 2.1, sg);
    let mut rip: Vec<Manifold> = Vec::new();
    let [rw, rh] = cfg.choose([0.75, 0.2], [1.1, 0.3]);
    for k in 0..2 {
        let r = 2.0 + k as f64 * cfg.pick(1.6, 2.2);
        rip.push(
            &cyl(CX + 3.0, CY - 2.0, ZW - 0.1, r + rw / 2.0, rh + 0.1, 48)
                - &cyl(CX + 3.0, CY - 2.0, ZW - 0.2, r - rw / 2.0, rh + 0.4, 48),
        );
    }
    let mut steps: Vec<Manifold> = Vec::new();
    for k in 0..5 {
        let a0 = (100.0 + 14.0 * k as f64).to_radians();
        let a1 = a0 + 15.0_f64.to_radians();
        let zt = ZW + 1.2 * (k as f64 + 1.0);
        let wedge = revolve_part(
            &section(&ccw(&[[RB - 3.0, ZW - 2.0], [RB + 0.3, ZW - 2.0], [RB + 0.3, zt], [RB - 3.0, zt]])),
            cfg.seg(96),
            (a1 - a0).to_degrees(),
        )
        .rotate(0.0, 0.0, a0.to_degrees())
        .translate(CX, CY, 0.0);
        steps.push(wedge);
    }
    let ledge = revolve_part(
        &section(&ccw(&[[RB - 2.2, ZW - 2.0], [RB + 0.3, ZW - 2.0], [RB + 0.3, ZW + 1.4], [RB - 2.2, ZW + 1.4]])),
        cfg.seg(96),
        50.0,
    )
    .rotate(0.0, 0.0, -60.0)
    .translate(CX, CY, 0.0);
    let a = (-35.0_f64).to_radians();
    let (lx, ly) = (CX + (RB - 1.1) * a.cos(), CY + (RB - 1.1) * a.sin());
    let ladle = &rod(v(lx, ly, ZW + 1.75), v(lx - 3.0 * a.sin(), ly + 3.0 * a.cos(), ZW + 1.75), cfg.r_haft(0.45), 10)
        + &cyl(lx, ly, ZW + 1.35, 0.9, 1.0, 20);
    union(&[vec![body, water, ledge, ladle], rip, steps].concat())
}

fn ring_cut_at(x: f64, y: f64, r: f64, z: f64, g: f64, dep: f64) -> Manifold {
    &cyl(x, y, z - g / 2.0, r + 1.0, g, 48) - &cyl(x, y, z - g / 2.0 - 0.1, r - dep, g + 0.2, 48)
}

fn well(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(48);
    let curb = &cyl(WX, WY, PH - 0.2, 4.2, 5.0, sg) - &cyl(WX, WY, PH + 2.6, 2.8, 4.0, sg);
    let g = cfg.pick(0.4, 0.6);
    let curb = diff(&curb, &[ring_cut_at(WX, WY, 4.2, PH + 2.6, g, cfg.pick(0.35, 0.45))]);
    let water = cyl(WX, WY, PH + 2.5, 2.85, 0.5, sg);
    let posts = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(WX + s * 3.6 - 0.7, WX + s * 3.6 + 0.7, WY - 0.7, WY + 0.7, PH + 3.0, PH + 15.0))
        .collect::<Vec<_>>();
    let caps = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(WX + s * 3.6 - 1.0, WX + s * 3.6 + 1.0, WY - 1.0, WY + 1.0, PH + 15.0, PH + 15.0 + cfg.fdm_min(0.8, 1.2)))
        .collect::<Vec<_>>();
    let drum = cyl_x(WY, PH + 12.0, 1.3, WX - 2.9, WX + 2.9, 32);
    let axle = cyl_x(WY, PH + 12.0, 0.6, WX - 4.4, WX + 5.6, 16);
    let crank = &bx(
        WX + 5.0,
        WX + 5.0 + cfg.fdm_min(0.8, 1.1),
        WY - cfg.fdm_min(0.4, 0.55),
        WY + cfg.fdm_min(0.4, 0.55),
        PH + 9.4,
        PH + 12.4,
    ) + &cyl_y(WX + 6.1, PH + 9.8, cfg.r_haft(0.5), WY - 1.8, WY + 0.2, 12);
    let coils = if !cfg.fdm {
        arange(WX - 1.8, WX + 2.2, 0.9)
            .into_iter()
            .map(|x| cyl_x(WY, PH + 12.0, 1.3 + 0.25, x - 0.3, x + 0.3, 32))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let rope = cyl(WX, WY - 1.3, PH + 6.4, cfg.r_haft(0.45), 5.6, 10);
    let mut bucket = cone(WX, WY - 1.3, PH + 4.2, 1.1, 1.3, 2.4, 24);
    if !cfg.fdm {
        bucket = &bucket - &cyl(WX, WY - 1.3, PH + 5.0, 0.5, 2.0, 20);
    }
    let bail = &rod(v(WX - 0.8, WY - 1.3, PH + 6.2), v(WX, WY - 1.3, PH + 7.2), cfg.r_haft(0.4), 8)
        + &rod(v(WX + 0.8, WY - 1.3, PH + 6.2), v(WX, WY - 1.3, PH + 7.2), cfg.r_haft(0.4), 8);
    // sunk 0.4 mm into the curb rim
    let mut b2 = cone(WX + 3.4, WY - 2.6, PH + 4.4, 1.0, 1.2, 2.35, 24);
    if !cfg.fdm {
        b2 = &b2 - &cyl(WX + 3.4, WY - 2.6, PH + 5.6, 0.45, 2.0, 20);
    }
    union(&[vec![curb, water, drum, axle, crank, rope, bucket, bail, b2], posts, caps, coils].concat())
}

/// Spout on the drum's right side and a stone channel with water running to the front edge.
fn overflow(cfg: &Cfg) -> Manifold {
    let a = (-20.0_f64).to_radians();
    let (sx, sy) = (CX + R0 * a.cos(), CY + R0 * a.sin());
    let zs = ZR - 5.0;
    let (ux, uy) = (a.cos(), a.sin());
    let spout_len = 3.2;
    let tip = [sx + ux * spout_len, sy + uy * spout_len];
    let spout = hull(&[
        bx(-1.4, 1.4, -1.4, 1.4, zs - 1.4, zs).rotate(0.0, 0.0, a.to_degrees()).translate(sx - ux * 1.0, sy - uy * 1.0, 0.0),
        bx(-1.2, 1.2, -1.2, 1.2, zs - 1.0, zs - 0.2).rotate(0.0, 0.0, a.to_degrees()).translate(tip[0], tip[1], 0.0),
    ]);
    let spout = if cfg.fdm {
        spout.clone()
    } else {
        &spout - &hull(&[cyl(sx, sy, zs - 0.6, 0.6, 1.0, 12), cyl(tip[0], tip[1], zs - 0.35, 0.55, 1.0, 12)])
    };
    let brace = hull(&[
        bx(-1.0, 1.0, -1.0, 1.0, zs - 4.6, zs - 1.39).rotate(0.0, 0.0, a.to_degrees()).translate(
            sx - ux * 1.0,
            sy - uy * 1.0,
            0.0,
        ),
        bx(-0.9, 0.9, -0.9, 0.9, zs - 2.4, zs - 1.39).rotate(0.0, 0.0, a.to_degrees()).translate(
            tip[0] - ux * 0.4,
            tip[1] - uy * 0.4,
            0.0,
        ),
    ]);
    let fall = hull(&[
        cyl(tip[0] + ux * 0.6, tip[1] + uy * 0.6, zs - 0.9, cfg.pick(0.5, 0.6), 0.5, 12),
        cyl(tip[0] + ux * 1.0, tip[1] + uy * 1.0, PH + 1.0, cfg.pick(0.8, 0.9), 0.4, 12),
    ]);
    // channel: a basin under the fall, a straight run forward, a bend and a run to the front edge, with
    // a sluice board across the first run and moss along the walls
    let (bx_, by) = (tip[0] + ux * 1.0, tip[1] + uy * 1.0);
    let basin = &cyl(bx_, by, PH - 0.2, 3.0, 2.4, 40) - &cyl(bx_, by, PH + 1.0, 1.9, 3.0, 40);
    let bw = cyl(bx_, by, PH + 0.9, 1.95, 0.4, 40);
    // ends square to the plate edge
    let path = vec![[bx_, by], [bx_, -9.0], [bx_ - 6.0, -18.0], [bx_ - 6.0, -HP - 1.0]];
    let clip = bx(-HP, HP, -HP, HP, -1.0, 10.0);
    let run = |r: f64, z0: f64, z1: f64| -> Manifold {
        union(
            &path
                .windows(2)
                .map(|w| (w[0], w[1]))
                .map(|(p, q)| hull(&[cyl(p[0], p[1], z0, r, z1 - z0, 32), cyl(q[0], q[1], z0, r, z1 - z0, 32)]))
                .collect::<Vec<_>>(),
        )
    };
    let trough = run(1.1, PH + 1.0, PH + 3.0);
    let walls = &run(2.2, PH - 0.2, PH + 2.0) ^ &clip;
    let rw = &(&run(1.15, PH + 0.9, PH + 1.2) ^ &clip) - &cyl(bx_, by, PH - 1.0, 1.9, 4.0, 40);
    let (mut joints, mut moss) = (Vec::new(), Vec::new());
    let mut rng = Rng::new(1871);
    for (p, q) in path.windows(2).map(|w| (w[0], w[1])) {
        let l = (q[0] - p[0]).hypot(q[1] - p[1]);
        let (tx, ty) = ((q[0] - p[0]) / l, (q[1] - p[1]) / l);
        let ang = ty.atan2(tx).to_degrees();
        for t in arange(4.5, l - 2.0, 3.6) {
            joints.push(bx(-0.2, 0.2, -2.4, 2.4, PH + 1.6, PH + 2.2).rotate(0.0, 0.0, ang).translate(
                p[0] + tx * t,
                p[1] + ty * t,
                0.0,
            ));
        }
        for t in arange(2.0, l - 1.0, 2.3) {
            let sd = if rng.unit() < 0.5 { 1 } else { -1 };
            let off = 2.2 + rng.uniform(0.0, 0.5);
            let (mx, my) = (p[0] + tx * t - ty * off * sd as f64, p[1] + ty * t + tx * off * sd as f64);
            if mx.abs() < HP - 1.5 && my.abs() < HP - 1.5 {
                moss.push(sphere(1.0, 12).scale(rng.uniform(1.0, 1.6), rng.uniform(1.0, 1.6), 0.55).translate(mx, my, PH + 0.1));
            }
        }
    }
    let channel = &(&diff(&union(&[basin, walls]), &(if !cfg.fdm { joints } else { Vec::new() })) - &trough)
        - &cyl(bx_, by, PH + 1.0, 1.9, 3.0, 40);
    for k in 0..5 {
        let a2 = 2.0 * PI * k as f64 / 5.0 + 0.4;
        moss.push(sphere(1.0, 12).scale(1.3, 1.1, 0.55).translate(bx_ + 3.1 * a2.cos(), by + 3.1 * a2.sin(), PH + 0.1));
    }
    // sluice: two posts on the channel walls, a crossbar and a raised board on a stem with a knob
    let ys = -5.5;
    let (pw, bt) = (cfg.pick(1.0, 1.2), cfg.pick(0.8, 1.2));
    let posts = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(bx_ + s * 1.65 - pw / 2.0, bx_ + s * 1.65 + pw / 2.0, ys - 0.6, ys + 0.6, PH + 1.9, PH + 5.2))
        .collect::<Vec<_>>();
    let bar = bx(bx_ - 2.15, bx_ + 2.15, ys - 0.6, ys + 0.6, PH + 5.2, PH + 6.0);
    let board = bx(bx_ - 1.7, bx_ + 1.7, ys - bt / 2.0, ys + bt / 2.0, PH + 1.6, PH + 3.6);
    let stem = bx(bx_ - 0.45, bx_ + 0.45, ys - 0.45, ys + 0.45, PH + 3.5, PH + 6.6);
    let knob = cyl(bx_, ys, PH + 6.5, 0.8, 0.8, 16);
    union(&[vec![spout, brace, fall, channel, bw, rw, bar, board, stem, knob], posts, moss].concat())
}

fn trough_bench() -> Manifold {
    let wt = 1.2;
    let (x0, x1, y0, y1) = (-22.0, -17.0, 13.0, 22.0);
    let trough = &bx(x0, x1, y0, y1, PH - 0.2, PH + 3.2) - &bx(x0 + wt, x1 - wt, y0 + wt, y1 - wt, PH + 1.2, PH + 4.0);
    let water = bx(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, PH + 1.15, PH + 2.5);
    let a = 45.0_f64.to_radians();
    let (bxc, byc) = (CX + 21.5 * a.cos(), CY + 21.5 * a.sin());
    let legs = [-2.5, 2.5].into_iter().map(|t| bx(t - 0.7, t + 0.7, -1.2, 1.2, PH - 0.2, PH + 2.4)).collect::<Vec<_>>();
    let seat = bx(-3.5, 3.5, -1.3, 1.3, PH + 2.4, PH + 3.4);
    let bench = union(&[legs, vec![seat]].concat()).rotate(0.0, 0.0, a.to_degrees() + 90.0).translate(bxc, byc, 0.0);
    union(&[trough, water, bench])
}

fn dome(cfg: &Cfg) -> Manifold {
    let sg = cfg.seg(96);
    let rp = RB - CLEAR;
    let depth = 3.0;
    let zt = ZR;
    let plug = cyl(CX, CY, zt - depth, rp, depth + 0.01, sg);
    let big_r = R0 + 1.4;
    let flare =
        revolve(&section(&ccw(&[[0.0, zt - 0.01], [rp, zt - 0.01], [big_r, zt + (big_r - rp)], [0.0, zt + (big_r - rp)]])), sg)
            .translate(CX, CY, 0.0);
    let z0 = zt + (big_r - rp);
    let h = 8.5;
    let rho = (big_r * big_r + h * h) / (2.0 * h);
    let cap = &sphere(rho, sg).translate(CX, CY, z0 + h - rho) ^ &cyl(CX, CY, z0 - 0.01, big_r + 0.1, h + 1.0, sg);
    let dome = union(&[plug, flare, cap]);
    // stone courses as terraces: each course inward stands a step proud of the one outside it, so the
    // risers face outward over solid stone (raised bands or cut joints on this low slope leave short
    // side walls that read as thin)
    let st = cfg.pick(0.5, 0.6);
    let mut adds: Vec<Manifold> = Vec::new();
    for (k, rr) in [big_r - 3.4, big_r - 7.2, big_r - 11.0].into_iter().enumerate() {
        adds.push(
            &sphere(rho + st * (k as f64 + 1.0), sg).translate(CX, CY, z0 + h - rho) ^ &cyl(CX, CY, z0 - 1.0, rr, h + 10.0, sg),
        );
    }
    let dome = union(&[vec![dome], adds].concat());
    // V-shaped radial joints in each course (45-degree flanks, so no thin side walls)
    let zc0 = z0 + h - rho;
    let (dep, up) = (cfg.pick(0.45, 0.6), 1.2);
    let w = dep + up;
    let edges = [big_r + 0.6, big_r - 3.4, big_r - 7.2, big_r - 11.0];
    let mut vj: Vec<Manifold> = Vec::new();
    for (k, n) in [22, 16, 11].into_iter().enumerate() {
        let (ro, ri) = (edges[k], edges[k + 1] + 0.25);
        let rs = rho + st * k as f64;
        for i in 0..n {
            let a = 2.0 * PI * (i as f64 + 0.5 * modulo(k as f64, 2.0)) / n as f64;
            let (c, sn) = (a.cos(), a.sin());
            let mut pts: Vec<V3> = Vec::new();
            for r in [ri, ro] {
                let zs = zc0 + (rs * rs - r.min(big_r).powi(2)).max(0.0).sqrt();
                let (px, py) = (CX + r * c, CY + r * sn);
                pts.extend([v(px, py, zs - dep), v(px - sn * w, py + c * w, zs + up), v(px + sn * w, py - c * w, zs + up)]);
            }
            vj.push(hull_points(&pts));
        }
    }
    let dome = diff(&dome, &vj);
    // carved band round the foot, capstone with a lifting ring
    let band = &cyl(CX, CY, z0 - 1.4, big_r + cfg.pick(0.4, 0.5), 1.4, sg) - &cyl(CX, CY, z0 - 2.0, big_r - 1.0, 4.0, sg);
    let ztop = z0 + h + 3.0 * st;
    let capstone = cone(CX, CY, ztop - 1.0, 3.2, 2.6, 1.8, 48);
    let ring = revolve(&section(&ccw(&[[1.0, -0.45], [1.9, -0.45], [1.9, 0.45], [1.0, 0.45]])), 32)
        .rotate(90.0, 0.0, 0.0)
        .translate(CX, CY, ztop + 2.0);
    let ring_post = cyl(CX, CY, ztop + 0.6, 0.7, 0.8, 16);
    // hollow underneath: a 45-degree cone from the plug bottom kept 2.4 mm under the cap
    let rc = (rp - 2.0).min(depth + (big_r - rp) + h - 3.0);
    let cavity = revolve(&section(&ccw(&[[0.0, -0.01], [rc, -0.01], [0.0, rc]])), sg).translate(CX, CY, zt - depth);
    diff(&union(&[dome, band, capstone, ring, ring_post]), &[cavity])
}
