//! Treetop Platform House (3x3). Pieces: platform, roof.
use crate::geom::{linspace, modulo, v, M3};
use crate::kits::forest::{collar, knot, socket_cut, spigot, tree_lantern, RT};
use crate::kits::village::{arange, bx, chain, cone, cyl, cyl_y, cylinder, diff, hull, rod, section, sphere, union, CLEAR, G, T};
use crate::kits::village_organic::{bark_trunk, leaf_plate, living_wall};
use crate::kits::village_props::{pin_r, PIN_H, SOCKET_EXTRA};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// house wall center on the platform
const HC: [f64; 2] = [0.0, 4.0];
/// trunk axis on the platform
const TP: [f64; 2] = [0.0, 15.0];
/// platform floor thickness
const FT: f64 = 3.0;
/// trunk module height
const SEC: f64 = 36.0;
/// platform deck radius
const R_DECK: f64 = 37.8;
/// connector pin pair distance from the platform center (side pairs on y = HC[1])
const CONN: f64 = 33.0;
/// connector pin offset either side of the bridge axis
const PIN_OFF: f64 = 6.0;
/// house wall outer radius
const RW: f64 = 28.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(316);
    let [cx, cy] = HC;
    let [tx, ty] = TP;
    // wall top
    let z_w = FT + 34.0;
    // trunk top joint
    let z_t = 2.0 * SEC;
    // deck: disc with plank seams, hatch over the top stair tread, connector pin sockets
    let deck = cyl(0.0, 0.0, 0.0, R_DECK, FT, cfg.seg(160));
    let seams = arange(-36.4, 37.0, 2.8)
        .into_iter()
        .map(|v_| bx(-40.0, 40.0, v_ - 0.17, v_ + 0.17, FT - 0.3, FT + 1.0))
        .collect::<Vec<_>>();
    let (ha0, ha1) = (160.0, 205.0);
    let arc = {
        let mut list = Vec::new();
        for (r, aa) in [(16.5, linspace(ha0, ha1, 12).collect::<Vec<_>>()), (9.8, linspace(ha1, ha0, 12).collect::<Vec<_>>())] {
            for a in aa.iter().copied() {
                list.push([tx + r * a.to_radians().cos(), ty + r * a.to_radians().sin()]);
            }
        }
        list
    };
    let hatch = Manifold::extrude(&section(&arc), FT + 2.0).translate(0.0, 0.0, -1.0);
    let pr = pin_r(cfg) + CLEAR;
    let mut holes: Vec<Manifold> = Vec::new();
    for ([px, py], a) in connectors() {
        let (tx_, ty_) = (-a.to_radians().sin(), a.to_radians().cos());
        for s in [-1, 1] {
            holes.push(cyl(
                px + s as f64 * PIN_OFF * tx_,
                py + s as f64 * PIN_OFF * ty_,
                FT - PIN_H - SOCKET_EXTRA,
                pr,
                PIN_H + SOCKET_EXTRA + 1.0,
                cfg.seg(24),
            ));
        }
    }
    let deck = diff(&deck, &[seams, vec![hatch], holes].concat());
    // hatch frame: a rim of poles round the opening, and the lid lying open beside it
    let hrim = union(
        &[17.4]
            .into_iter()
            .map(|r| {
                chain(
                    &linspace(ha0 - 4.0, ha1 + 4.0, 10)
                        .map(|a| v(tx + r * a.to_radians().cos(), ty + r * a.to_radians().sin(), FT + 0.1))
                        .collect::<Vec<_>>(),
                    &[cfg.pick(0.6, 0.6)],
                    cfg.seg(12),
                )
            })
            .collect::<Vec<_>>(),
    );
    // living-branch rim round the deck edge, broken where the bridge plates sit
    let gaps = connectors().into_iter().map(|(_, a)| modulo(a, 360.0)).collect::<Vec<_>>();
    let mut gaps = gaps;
    gaps.sort_by(f64::total_cmp);
    let mut rim: Vec<Manifold> = Vec::new();
    for (i, g) in gaps.iter().copied().enumerate() {
        let a0 = g + 17.0;
        let a1 = gaps[(i + 1) % gaps.len()] - 17.0 + (if i == gaps.len() - 1 { 360.0 } else { 0.0 });
        rim.push(ring_arc(cfg, [0.0, 0.0], R_DECK - 1.2, FT + 0.2, 1.1, a0, a1, 4.0));
        for a in [a0, a1] {
            rim.push(sphere(1.5, cfg.seg(16)).scale(1.0, 1.0, 0.8).translate(
                (R_DECK - 1.2) * a.to_radians().cos(),
                (R_DECK - 1.2) * a.to_radians().sin(),
                FT + 0.3,
            ));
        }
    }
    // trunk through the house to the next joint
    let trunk = bark_trunk(cfg, tx, ty, 0.0, z_t, &(|_: f64| RT), &mut rng, 14, Some([FT + 0.3, z_t - 3.4]));
    let tknots =
        [[14.0, 20.0], [22.0, 150.0]].into_iter().map(|[z, a]| knot(cfg, tx, ty, z, a, &mut rng, RT)).collect::<Vec<_>>();
    let trunk = union(&[vec![trunk, collar(cfg, tx, ty, z_t), spigot(cfg, tx, ty, z_t)], tknots].concat());
    // curved living-wood walls
    let s = cfg.seg(160);
    let wall = &cyl(cx, cy, FT - 0.3, RW, z_w - FT + 0.3, s) - &cyl(cx, cy, FT - 1.0, RW - T, 100.0, s);
    let (a_door, a_win) = (-90.0, [-15.0, 195.0]);
    let z_win = FT + 20.0;
    // leave the shoots out of the doorway and round the two windows
    let in_opening = |a: f64, z: f64| -> bool {
        let u_ = RW * (a - a_door).to_radians().sin();
        if (a - a_door).to_radians().cos() > 0.0 && u_.hypot((z - (FT + 24.0)).max(0.0)) < 8.3 {
            return true;
        }
        a_win.into_iter().any(|w| ((modulo(a - w + 180.0, 360.0) - 180.0).to_radians() * RW).hypot(z - z_win) < 5.2)
    };
    let ribs = vec![living_wall(cfg, HC, RW, FT + 0.6, z_w - 1.5, 16, 32.0, 1.0, 0.4, Some(&in_opening))];
    let top_band = ring_arc(cfg, HC, RW + 0.2, z_w - 1.3, 1.0, 0.0, 360.0, 5.0);
    // door: arched 14 x 31 mm at the front, with a living-wood arch frame
    let (dw, dh) = (7.0, 31.0);
    let zc = FT + dh - dw;
    let door_cut = union(&[
        bx(cx - dw, cx + dw, cy - RW - 6.0, cy - RW + 8.0, FT - 1.0, zc),
        cyl_y(cx, zc, dw, cy - RW - 6.0, cy - RW + 8.0, cfg.seg(48)),
    ]);
    let fr = 8.3;
    let fpts = [
        vec![[-fr, FT + 0.3], [-fr, zc]],
        linspace(0.2, PI - 0.2, 9).map(|t| [-fr * t.cos(), zc + fr * t.sin()]).collect::<Vec<_>>(),
        vec![[fr, zc], [fr, FT + 0.3]],
    ]
    .concat();
    let frame = chain(
        &fpts.iter().copied().map(|[u_, z]| v(cx + u_, cy - (RW.powi(2) - u_.powi(2)).sqrt() - 0.1, z)).collect::<Vec<_>>(),
        &[1.25],
        cfg.seg(16),
    );
    // round windows with raised rings and cross mullions
    let (mut win_cuts, mut win_parts) = (Vec::new(), Vec::new());
    for a in a_win {
        win_cuts.push(radial_cyl(cfg, HC, a, z_win, 3.4, RW - 4.0, RW + 3.0, None));
        let ring = &radial_cyl(cfg, HC, a, z_win, 4.6, RW - 1.0, RW + 0.8, Some(cfg.seg(40)))
            - &radial_cyl(cfg, HC, a, z_win, 3.4, RW - 2.0, RW + 2.0, Some(cfg.seg(40)));
        let mw = cfg.pick(0.5, 0.5);
        let mull = union(&[
            bx(RW - 2.2, RW - 0.4, -mw, mw, z_win - 3.6, z_win + 3.6),
            bx(RW - 2.2, RW - 0.4, -3.6, 3.6, z_win - mw, z_win + mw),
        ])
        .rotate(0.0, 0.0, a)
        .translate(cx, cy, 0.0);
        win_parts.extend([ring, mull]);
    }
    let walls = diff(&union(&[vec![wall], ribs, vec![top_band]].concat()), &[vec![door_cut], win_cuts].concat());
    let walls = union(&[vec![walls, frame], win_parts].concat());
    // lantern on a bracket beside the door
    let (lx, ly) = (cx - 11.5, cy - (RW.powi(2) - 11.5_f64.powi(2)).sqrt() - 3.2);
    let lz = FT + 29.0;
    let lan = union(&[
        rod(v(lx, cy - (RW.powi(2) - 11.5_f64.powi(2)).sqrt() + 0.8, lz), v(lx, ly, lz), cfg.r_haft(0.5), cfg.seg(24)),
        tree_lantern(cfg, lx, ly, lz),
    ]);
    // furnishings (kept clear of a 25 mm circle in front of the trunk)
    let bed_a = 129.0;
    let bed = union(&[
        sphere(1.0, cfg.seg(28)).scale(5.4, 2.7, 1.3).rotate(0.0, 0.0, bed_a).translate(16.0, 17.0, FT + 0.7),
        sphere(1.0, cfg.seg(20)).scale(1.6, 2.2, 0.9).rotate(0.0, 0.0, bed_a).translate(
            16.0 + 3.6 * bed_a.to_radians().cos(),
            17.0 + 3.6 * bed_a.to_radians().sin(),
            FT + 1.7,
        ),
    ]);
    let (sx, sy) = (-18.0, -2.0);
    let table = union(&[
        cone(sx, sy, FT - 0.2, 3.0, 2.6, 7.0, cfg.seg(32)),
        cone(sx, sy, FT + 6.6, 2.6, 4.5, 1.9, cfg.seg(32)),
        cyl(sx, sy, FT + 8.5, 4.5, 1.0, cfg.seg(32)),
        cone(sx + 1.4, sy + 0.6, FT + 9.4, 1.0, 1.6, 1.0, cfg.seg(20)),
    ]);
    let chest = union(&[
        bx(-3.0, 3.0, -2.0, 2.0, FT - 0.1, FT + 3.4),
        hull(&[bx(-3.0, 3.0, -2.0, 2.0, FT + 3.39, FT + 3.5), bx(-3.0, 3.0, -0.8, 0.8, FT + 4.6, FT + 4.7)]),
        bx(-0.6, 0.6, -2.3, -1.9, FT + 1.8, FT + 3.4),
    ])
    .rotate(0.0, 0.0, 79.0)
    .translate(20.0, 0.0, 0.0);
    let platform = union(&[vec![deck, hrim, trunk, walls, lan, bed, table, chest], rim].concat());
    let platform = diff(&platform, &[socket_cut(cfg, tx, ty, 0.0)]);
    let hb = 1.5 * G - 0.15;
    let platform = &platform ^ &bx(-hb, hb, -hb, hb, -1.0, 300.0);
    // roof: oblique cone of leaf shingles, lip inside the wall, collar round the trunk
    // eave top edge
    let z_e = z_w + 2.5;
    // collar top
    let z_a = z_w + 32.0;
    let (re, ra) = (RW + 2.5, 11.5);
    let outer =
        hull(&[cyl(cx, cy, z_w, RW, 0.01, s), cyl(cx, cy, z_e, re, 0.8, s), cyl(tx, ty, z_a - 0.8, ra, 0.8, cfg.seg(96))]);
    let inner = hull(&[cyl(cx, cy, z_w - 0.01, RW - T - CLEAR - 1.6, 0.02, s), cyl(tx, ty, z_w + 29.0, 10.6, 0.01, cfg.seg(96))]);
    let hole_r = RT + 0.4 + CLEAR + 0.2;
    let hole = cyl(tx, ty, z_w - 5.0, hole_r, 50.0, cfg.seg(64));
    let lip = &cyl(cx, cy, z_w - 2.5, RW - T - CLEAR, 2.51, s) - &cyl(cx, cy, z_w - 3.0, RW - T - CLEAR - 1.6, 4.0, s);
    let mut leaves: Vec<Manifold> = Vec::new();
    let lt = cfg.pick(1.0, 1.2);
    let rows = 10;
    for j in 0..rows {
        let t = 0.08 + j as f64 / rows as f64 * 0.86;
        let n = (2.0 * PI * ((1.0 - t) * re + t * ra) / 3.3) as i64;
        for i in 0..n {
            let phi = 2.0 * PI * (i as f64 + 0.5 * modulo(j as f64, 2.0)) / n as f64;
            let e = v(cx + re * phi.cos(), cy + re * phi.sin(), z_e + 0.8);
            let a = v(tx + ra * phi.cos(), ty + ra * phi.sin(), z_a);
            let p = e + (a - e) * t;
            let sdir = (a - e) / (a - e).len();
            let u_ = v(-phi.sin(), phi.cos(), 0.0);
            let nrm = u_.cross(sdir);
            let nrm = if nrm[2] > 0.0 { nrm } else { -nrm };
            let r = M3([sdir, u_, nrm]);
            leaves.push(leaf_plate(cfg, r, p + nrm * 0.05, 2.3, 1.45, lt));
        }
    }
    let band = ring_arc(cfg, [tx, ty], hole_r + 0.85, z_a + 0.3, 0.8, 0.0, 360.0, 6.0);
    let roof = diff(&union(&[vec![outer, lip], leaves].concat()), &[inner, hole]);
    let roof = union(&[roof, band]);
    Ok(Built { pieces: vec![("platform", platform), ("roof", roof)], info: Vec::new() })
}

/// Platform connector pin pairs [(center (x, y), direction angle)] for the Sky Bridge.
fn connectors() -> Vec<([f64; 2], f64)> {
    vec![([0.0, -CONN], -90.0), ([CONN, HC[1]], 0.0), ([-CONN, HC[1]], 180.0)]
}

/// Rod ring of radius r following the circle (c, R) at height z from angle a0 to a1 (degrees).
fn ring_arc(cfg: &Cfg, c: [f64; 2], big_r: f64, z: f64, r: f64, a0: f64, a1: f64, step: f64) -> Manifold {
    let n = (((a1 - a0).abs() / step) as i64).max(2) as usize;
    let pts = linspace(a0, a1, n + 1)
        .map(|a| v(c[0] + big_r * a.to_radians().cos(), c[1] + big_r * a.to_radians().sin(), z))
        .collect::<Vec<_>>();
    chain(&pts, &[r], cfg.seg(16))
}

/// Cylinder of radius r on the ray from center c at angle a (degrees), from radius r0 to r1, axis at
/// height z.
fn radial_cyl(cfg: &Cfg, c: [f64; 2], a: f64, z: f64, r: f64, r0: f64, r1: f64, seg: Option<usize>) -> Manifold {
    cylinder(r1 - r0, r, r, seg.unwrap_or(cfg.seg(32)))
        .rotate(0.0, 90.0, 0.0)
        .translate(r0, 0.0, z)
        .rotate(0.0, 0.0, a)
        .translate(c[0], c[1], 0.0)
}
