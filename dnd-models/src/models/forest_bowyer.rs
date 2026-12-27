//! Bowyer and Fletcher (2x2). Pieces: base, roof.
use crate::geom::{linspace, modulo, v, V3};
use crate::kits::forest::{crafts_plate, shingle_frame, small_toadstool};
use crate::kits::village::{arange, at, bx, chain, cone, cyl, cyl_y, diff, hull, make_room, rod, sphere, union, CLEAR, G, T};
use crate::kits::village_organic::{leaf, leaf_plate};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// moss plate height (top surface)
const PH: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(332);
    let hp = G - 0.2;
    // wall center
    let (cx, cy) = (0.0, 4.0);
    // wall outer radius
    let rw = 18.0;
    let ri = rw - T;
    // wall top
    let z_w = PH + 33.0;
    let s = cfg.seg(144);
    let c = [cx, cy];
    // curved living-wood wall
    let wall = &cyl(cx, cy, PH - 0.3, rw, z_w - PH + 0.3, s) - &cyl(cx, cy, PH, ri, 100.0, s);
    let (a_door, a_win) = (-90.0, [-35.0, 215.0]);
    let z_win = PH + 19.0;
    let mut ribs: Vec<Manifold> = Vec::new();
    for i in 0..16 {
        let a = 360.0 * i as f64 / 16.0 + 5.0;
        if (modulo(a - a_door + 180.0, 360.0) - 180.0).abs() < 24.0
            || a_win.into_iter().any(|w| (modulo(a - w + 180.0, 360.0) - 180.0).abs() < 12.0)
        {
            continue;
        }
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(PH + 0.6, z_w - 1.5, 9) {
            let aa = (a + 2.4 * (z * 0.17 + i as f64).sin()).to_radians();
            pts.push(v(cx + (rw + 0.15) * aa.cos(), cy + (rw + 0.15) * aa.sin(), z));
        }
        ribs.push(chain(&pts, &[1.05], cfg.seg(16)));
        let ar = a.to_radians();
        ribs.push(sphere(1.0, cfg.seg(16)).scale(2.0, 2.0, 1.2).translate(
            cx + (rw + 0.6) * ar.cos(),
            cy + (rw + 0.6) * ar.sin(),
            PH + 0.4,
        ));
    }
    let band = ring_arc(cfg, c, rw + 0.2, z_w - 1.3, 1.0, 0.0, 360.0, 5.0);
    let (dw, dh) = (6.5, 31.0);
    let zc = PH + dh - dw;
    let door_cut = union(&[
        bx(cx - dw, cx + dw, cy - rw - 6.0, cy - rw + 8.0, PH, zc),
        cyl_y(cx, zc, dw, cy - rw - 6.0, cy - rw + 8.0, cfg.seg(48)),
    ]);
    let fr = 7.8;
    let fpts = [
        vec![[-fr, PH + 0.3], [-fr, zc]],
        linspace(0.2, PI - 0.2, 9).map(|t| [-fr * t.cos(), zc + fr * t.sin()]).collect::<Vec<_>>(),
        vec![[fr, zc], [fr, PH + 0.3]],
    ]
    .concat();
    let frame = chain(
        &fpts.iter().copied().map(|[u_, z]| v(cx + u_, cy - (rw.powi(2) - u_.powi(2)).sqrt() - 0.1, z)).collect::<Vec<_>>(),
        &[1.25],
        cfg.seg(16),
    );
    let (mut win_cuts, mut win_parts) = (Vec::new(), Vec::new());
    let mw = 0.5;
    for a in a_win {
        win_cuts.push(radial(cfg, c, a, z_win, 3.4, ri - 2.0, rw + 3.0, None));
        let ring = &radial(cfg, c, a, z_win, 4.6, rw - 1.0, rw + 0.8, Some(cfg.seg(40)))
            - &radial(cfg, c, a, z_win, 3.4, rw - 2.0, rw + 2.0, Some(cfg.seg(40)));
        let mull = union(&[
            bx(rw - 2.2, rw - 0.4, -mw, mw, z_win - 3.6, z_win + 3.6),
            bx(rw - 2.2, rw - 0.4, -3.6, 3.6, z_win - mw, z_win + mw),
        ])
        .rotate(0.0, 0.0, a)
        .translate(cx, cy, 0.0);
        win_parts.extend([ring, mull]);
    }
    let walls = diff(&union(&[vec![wall], ribs, vec![band]].concat()), &[vec![door_cut], win_cuts].concat());
    let walls = union(&[vec![walls, frame], win_parts].concat());
    // plank floor inside
    let floor = diff(
        &cyl(cx, cy, PH - 0.3, ri + 0.2, 0.9, s),
        &arange(cy - ri + 2.8, cy + ri, 2.8)
            .into_iter()
            .map(|v_| bx(-30.0, 30.0, v_ - 0.17, v_ + 0.17, PH + 0.35, PH + 1.0))
            .collect::<Vec<_>>(),
    );
    let zf = PH + 0.6;
    // workbench along the back wall with a stave, arrows and a glue pot
    let zt = zf + 9.4;
    let mut bench = vec![bx(-8.0, 8.0, 10.8, 15.2, zt - 1.2, zt)];
    for sx in [-1.0, 1.0] {
        for y in [11.6, 14.4] {
            bench.push(cyl(sx * 7.0, y, zf - 0.2, 0.9, zt - zf, cfg.seg(16)));
        }
    }
    bench.push(rod(v(-7.0, 13.0, zf + 3.0), v(7.0, 13.0, zf + 3.0), 0.7, cfg.seg(24)));
    bench.push(bow(cfg, [-6.5, 12.0, zt + 0.55], [6.5, 12.0, zt + 0.55], [0.0, -1.4, 0.0], false));
    bench.extend([
        arrow(cfg, [-5.0, 14.2, zt + 0.5], [3.6, 14.6, zt + 0.5]),
        arrow(cfg, [-4.0, 13.6, zt + 0.5], [4.8, 13.4, zt + 0.5]),
    ]);
    let pot = &cyl(6.2, 14.1, zt - 0.1, 1.2, 1.9, cfg.seg(20)) - &cyl(6.2, 14.1, zt + 1.0, 0.6, 2.0, cfg.seg(16));
    bench.push(pot);
    // bow rail on the left inner wall and three strung bows leaning on it
    let zr = PH + 24.0;
    let mut rack = vec![ring_arc(cfg, c, ri - 0.4, zr, 0.8, 145.0, 205.0, 6.0)];
    for a in [157.0_f64, 174.0, 191.0] {
        let ar = a.to_radians();
        let foot = [cx + 11.8 * ar.cos(), cy + 11.8 * ar.sin(), zf + 0.4];
        let top = [cx + (ri - 0.6) * ar.cos(), cy + (ri - 0.6) * ar.sin(), zr + 2.5];
        rack.push(bow(cfg, foot, top, [-2.4 * ar.sin(), 2.4 * ar.cos(), 0.0], true));
    }
    // barrel of arrows, front right inside
    let (bx_, by) = (cx + 11.3 * (-22.0_f64).to_radians().cos(), cy + 11.3 * (-22.0_f64).to_radians().sin());
    let barrel = union(
        &[
            vec![cyl(bx_, by, zf - 0.2, 2.8, 8.6, cfg.seg(32))],
            [zf + 1.2, zf + 6.4].into_iter().map(|z| cyl(bx_, by, z, 3.1, 0.8, cfg.seg(32))).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let barrel = &barrel - &cyl(bx_, by, zf + 6.4, 2.1, 5.0, cfg.seg(24));
    let mut arrows: Vec<Manifold> = Vec::new();
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + 0.3;
        let (ox, oy) = (1.1 * a.cos(), 1.1 * a.sin());
        arrows.push(arrow(
            cfg,
            [bx_ + ox * 2.4, by + oy * 2.4, zf + 19.0 + 0.6 * k as f64],
            [bx_ + ox * 0.5, by + oy * 0.5, zf + 5.0],
        ));
    }
    // feather bins, back right inside
    let bins = vec![
        feather_bin(cfg, 9.6, 8.2, 6.0, 4.6, 4.4, &mut rng, 35.0, 14.0),
        feather_bin(cfg, -9.2, -2.6, 5.4, 4.8, 3.6, &mut rng, -70.0, 10.0),
    ];
    // outside: stave drying rack (front left) and an archery target (front right)
    let (big_a, b) = (v(-21.5, -12.5, 0.0), v(-12.0, -21.0, 0.0));
    let zr2 = PH + 15.0;
    let mut outside: Vec<Manifold> = Vec::new();
    for p in [big_a, b] {
        outside.push(chain(&[v(p[0], p[1], PH - 0.2), v(p[0] + 0.3, p[1], zr2 - 2.0)], &[1.2, 1.0], cfg.seg(16)));
        for sgn in [-1.0, 1.0] {
            let q = (b - big_a) / (b - big_a).len() * sgn;
            outside.push(chain(
                &[v(p[0] + 0.3, p[1], zr2 - 2.0), v(p[0] + 0.3 + q[0] * 1.2, p[1] + q[1] * 1.2, zr2 + 1.3)],
                &[1.0, cfg.r_haft(0.6)],
                cfg.seg(12),
            ));
        }
    }
    outside.push(rod(v(big_a[0], big_a[1], zr2), v(b[0], b[1], zr2), 0.8, cfg.seg(24)));
    let dir_ab = (b - big_a) / (b - big_a).len();
    let mut nrm = v(dir_ab[1], -dir_ab[0], 0.0);
    if nrm.dot((big_a + b) / 2.0 - v(c[0], c[1], 0.0)) < 0.0 {
        nrm = -nrm;
    }
    for t in [0.2, 0.4, 0.6, 0.8] {
        let big_p = big_a + (b - big_a) * t;
        let foot = [big_p[0] + nrm[0] * 5.0, big_p[1] + nrm[1] * 5.0, PH + 0.2];
        let top = [big_p[0] - nrm[0] * 0.6, big_p[1] - nrm[1] * 0.6, zr2 + 4.0];
        outside.push(bow(cfg, foot, top, [dir_ab[0] * 1.0, dir_ab[1] * 1.0, 0.0], false));
    }
    let (tx, ty, tz) = (16.5, -18.0, PH + 9.0);
    let face = cyl_y(0.0, 0.0, 5.2, -1.2, 1.2, cfg.seg(48));
    let rings = [1.6, 3.2, 4.8]
        .into_iter()
        .map(|r| &cyl_y(0.0, 0.0, r + 0.45, -1.6, -1.0, cfg.seg(48)) - &cyl_y(0.0, 0.0, r - 0.45, -2.0, 0.0, cfg.seg(48)))
        .collect::<Vec<_>>();
    let bull = cyl_y(0.0, 0.0, 0.9, -1.6, -1.0, cfg.seg(16));
    let stuck = vec![arrow(cfg, [-1.4, -6.0, 1.6], [-0.6, -0.2, 0.4]), arrow(cfg, [2.3, -5.6, -1.0], [1.8, -0.2, -2.6])];
    let target = union(&[vec![face, bull], rings, stuck].concat()).rotate(-14.0, 0.0, 30.0).translate(tx, ty, tz);
    let legs = [60.0_f64, 150.0, 290.0]
        .into_iter()
        .map(|a| {
            rod(
                v(tx + 4.2 * a.to_radians().cos(), ty + 4.2 * a.to_radians().sin(), PH - 0.2),
                v(tx + 0.6 * a.to_radians().cos(), ty + 0.6 * a.to_radians().sin(), tz + 1.0),
                0.75,
                cfg.seg(24),
            )
        })
        .collect::<Vec<_>>();
    outside.push(target);
    outside.extend(legs);
    let shrooms = vec![
        small_toadstool(cfg, -20.5, 20.0, PH - 0.2, 2.4, 1.6),
        small_toadstool(cfg, -22.4, 17.8, PH - 0.2, 1.6, 1.1),
        small_toadstool(cfg, 21.6, 20.6, PH - 0.2, 2.0, 1.4),
    ];
    let plate = crafts_plate(cfg, hp, hp, &mut rng, &[[cx, cy, rw + 1.6], [tx, ty, 5.5], [-17.0, -17.0, 6.5]], &[], 26.0, 18.0);
    let base = union(&[vec![plate, walls, floor, barrel], bench, rack, arrows, bins, outside, shrooms].concat());
    let base = &base ^ &bx(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, -1.0, 200.0);
    // roof: cone of leaf shingles, lip inside the wall, curled-twig finial
    let z_e = z_w + 2.5;
    let z_a = z_w + 27.0;
    let (re, ra) = (rw + 2.5, 2.4);
    let outer =
        hull(&[cyl(cx, cy, z_w, rw, 0.01, s), cyl(cx, cy, z_e, re, 0.8, s), cyl(cx, cy, z_a - 0.8, ra, 0.8, cfg.seg(32))]);
    let r_in = ri - CLEAR - 1.6;
    let inner = hull(&[cyl(cx, cy, z_w - 0.01, r_in, 0.02, s), cyl(cx, cy, z_w + 21.0, 0.6, 0.01, cfg.seg(16))]);
    let lip = &cyl(cx, cy, z_w - 2.5, ri - CLEAR, 2.55, s) - &cyl(cx, cy, z_w - 3.0, r_in, 4.0, s);
    let mut leaves: Vec<Manifold> = Vec::new();
    let lt = cfg.pick(1.0, 1.2);
    for j in 0..10 {
        let t = 0.05 + j as f64 / 10.0 * 0.86;
        let n = ((2.0 * PI * ((1.0 - t) * re + t * ra) / 3.3) as i64).max(6);
        for i in 0..n {
            let phi = 2.0 * PI * (i as f64 + 0.5 * modulo(j as f64, 2.0)) / n as f64;
            let e = v(cx + re * phi.cos(), cy + re * phi.sin(), z_e + 0.8);
            let a = v(cx + ra * phi.cos(), cy + ra * phi.sin(), z_a);
            let (big_r, nn) = shingle_frame(a - e, [-phi.sin(), phi.cos(), 0.0], 12.0);
            leaves.push(leaf_plate(cfg, big_r, e + (a - e) * t + nn * 0.25, 2.4, 1.5, lt));
        }
    }
    let twig = chain(
        &[v(cx, cy, z_a - 1.0), v(cx + 0.6, cy, z_a + 3.0), v(cx + 2.4, cy - 0.4, z_a + 5.0), v(cx + 3.6, cy - 1.6, z_a + 4.2)],
        &[1.5, 1.1, 0.8, cfg.r_haft(0.55)],
        cfg.seg(16),
    );
    let tl =
        [60.0, 150.0, 240.0].into_iter().map(|a| leaf(cfg, v(cx + 2.0, cy - 0.2, z_a + 4.6), a, 30.0, 2.2)).collect::<Vec<_>>();
    let roof = diff(&union(&[vec![outer, lip.translate(0.0, 0.0, 0.05)], leaves].concat()), &[inner]);
    let roof = union(&[vec![roof, twig], tl].concat());
    let mut pieces = vec![("base", base), ("roof", roof)];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Rod ring of radius r following the circle (c, R) at height z from angle a0 to a1 (degrees).
fn ring_arc(cfg: &Cfg, c: [f64; 2], big_r: f64, z: f64, r: f64, a0: f64, a1: f64, step: f64) -> Manifold {
    let n = (((a1 - a0).abs() / step) as i64 + 1).max(2) as usize;
    chain(
        &linspace(a0, a1, n)
            .map(|a| v(c[0] + big_r * a.to_radians().cos(), c[1] + big_r * a.to_radians().sin(), z))
            .collect::<Vec<_>>(),
        &[r],
        cfg.seg(16),
    )
}

/// Cylinder of radius r on the ray from c at angle a (degrees), from radius r0 to r1, axis at height z.
fn radial(cfg: &Cfg, c: [f64; 2], a: f64, z: f64, r: f64, r0: f64, r1: f64, seg: Option<usize>) -> Manifold {
    let ar = a.to_radians();
    rod(
        v(c[0] + r0 * ar.cos(), c[1] + r0 * ar.sin(), z),
        v(c[0] + r1 * ar.cos(), c[1] + r1 * ar.sin(), z),
        r,
        seg.unwrap_or(cfg.seg(32)),
    )
}

/// Bow stave from tip p0 to tip p1, bowed by the vector bulge at mid-length, thickest at a wrapped grip;
/// strung bows carry a straight string between the tips.
fn bow(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3], bulge: [f64; 3], strung: bool) -> Manifold {
    let [p0, p1, b] = [p0, p1, bulge].map(|v_| V3(v_));
    let ts = linspace(0.0, 1.0, 9).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| p0 + (p1 - p0) * t + b * (PI * t).sin()).collect::<Vec<_>>();
    let rr = ts.iter().copied().map(|t| cfg.r_haft(0.5) + 0.4 * (PI * t).sin()).collect::<Vec<_>>();
    let stave = chain(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), &rr, cfg.seg(12));
    let mut d = pts[5] - pts[3];
    d = d / d.len();
    let grip = rod(pts[4] - d * 1.5, pts[4] + d * 1.5, 1.2, cfg.seg(16));
    let mut parts = vec![stave, grip];
    if strung {
        parts.push(rod(p0, p1, cfg.r_haft(0.3), cfg.seg(8)));
    }
    union(&parts)
}

/// Turn a part built along +Z from the origin so +Z points along d, and move its origin to p0.
fn orient(m: &Manifold, p0: V3, d: V3) -> Manifold {
    let d = d / d.len();
    let th = d[2].min(1.0).max(-1.0).acos().to_degrees();
    let ph = d[1].atan2(d[0]).to_degrees();
    at(&m.rotate(0.0, th, ph), p0)
}

/// Arrow from nock p0 to point p1: shaft, a conical head and three vanes near the nock.
fn arrow(cfg: &Cfg, p0: [f64; 3], p1: [f64; 3]) -> Manifold {
    let (p0, p1) = (V3(p0), V3(p1));
    let l = (p1 - p0).len();
    let sr = cfg.r_haft(0.35);
    let vt = cfg.fdm_min(0.7, 1.0);
    let mut parts =
        vec![cyl(0.0, 0.0, 0.0, sr, l - 1.6, cfg.seg(8)), cone(0.0, 0.0, l - 1.8, 0.85, cfg.pick(0.3, 0.5), 1.8, cfg.seg(12))];
    for k in 0..3 {
        parts.push(bx(sr * 0.4, sr + 0.9, -vt / 2.0, vt / 2.0, 0.5, 3.3).rotate(0.0, 0.0, 120.0 * k as f64));
    }
    orient(&union(&parts), p0, p1 - p0)
}

/// Open plank bin w x d x h standing on the plate at (x, y), heaped with feathers: a mounded core and
/// loose feathers (square-edged elliptic vanes with a raised quill) laid over it.
fn feather_bin(cfg: &Cfg, x: f64, y: f64, w: f64, d_: f64, h: f64, rng: &mut Rng, yaw: f64, n: f64) -> Manifold {
    let wt = cfg.pick(1.0, 1.2);
    let z0 = PH - 0.2;
    let bin = &bx(-w / 2.0, w / 2.0, -d_ / 2.0, d_ / 2.0, 0.0, h)
        - &bx(-w / 2.0 + wt, w / 2.0 - wt, -d_ / 2.0 + wt, d_ / 2.0 - wt, wt, h + 1.0);
    let seams = [h / 3.0, 2.0 * h / 3.0]
        .into_iter()
        .map(|zz| {
            &bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -d_ / 2.0 - 1.0, d_ / 2.0 + 1.0, zz - 0.15, zz + 0.15)
                - &bx(-w / 2.0 + 0.3, w / 2.0 - 0.3, -d_ / 2.0 + 0.3, d_ / 2.0 - 0.3, -1.0, h + 2.0)
        })
        .collect::<Vec<_>>();
    let bin = diff(&bin, &seams);
    let posts = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(bx(sx * w / 2.0 - 0.7, sx * w / 2.0 + 0.7, sy * d_ / 2.0 - 0.7, sy * d_ / 2.0 + 0.7, 0.0, h + 0.3));
            }
        }
        list
    };
    let (a, b, hh) = (w / 2.0 - wt, d_ / 2.0 - wt, 2.0);
    let heap = &sphere(1.0, cfg.seg(24)).scale(a, b, hh).translate(0.0, 0.0, h - 0.6) ^ &bx(-a, a, -b, b, wt, h + hh);
    let ft = cfg.pick(0.7, 1.0);
    let mut feathers: Vec<Manifold> = Vec::new();
    for _ in 0..80 {
        let (ea, eb) = ((a - 1.2).max(0.2), (b - 1.0).max(0.2));
        let (fx, fy) = (rng.uniform(-ea, ea), rng.uniform(-eb, eb));
        let q = 1.0 - (fx / a).powi(2) - (fy / b).powi(2);
        if q < 0.15 {
            continue;
        }
        let l = rng.uniform(1.9, 2.6);
        let vane = cyl(0.0, 0.0, -ft / 2.0, 1.0, ft, cfg.seg(16)).scale(l, l * 0.34, 1.0);
        let quill = rod(v(-l * 1.2, 0.0, 0.0), v(l * 0.9, 0.0, 0.0), cfg.r_haft(0.3), cfg.seg(8));
        feathers.push(union(&[vane, quill]).rotate(0.0, -rng.uniform(8.0, 25.0), rng.uniform(0.0, 180.0)).translate(
            fx,
            fy,
            h - 0.6 + hh * q.sqrt(),
        ));
        if (feathers.len() as f64) >= n {
            break;
        }
    }
    union(&[vec![bin, heap], posts, feathers].concat()).rotate(0.0, 0.0, yaw).translate(x, y, z0)
}
