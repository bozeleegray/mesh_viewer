//!
use crate::geom::{linspace, v};
use crate::kits::forest::{coil_target, PH};
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bow, felt_roof, felt_rug, hearth_ring, horses_clip, horses_ring, horses_rope, loft, roof_profile, tent,
};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cylinder, flat_rod, hull, make_room, rod, section, sphere, union, G, T};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(177);
    let hp = G;
    let (cx, cy) = (-5.0, 5.0);
    let z = GP;
    let ri = 18.4 - T;
    let inside = vec![
        bow_form(cfg, -9.6, -0.5, z, 90.0, 12.6),
        bow_form(cfg, 9.6, -0.5, z, 90.0, 12.6),
        glue_hearth(cfg, 0.0, 0.6, z, &mut rng),
        stock_rack(cfg, 12.0, z, &mut rng),
        felt_rug(cfg, -4.0, 4.0, -12.6, -5.2, z, true),
        wall_bow(cfg, 20.0, ri, z + 20.0, 12.0),
        wall_bow(cfg, 160.0, ri, z + 20.0, 12.0),
    ];
    let (tent_, keep, ri, zt) = tent(cfg, cx, cy, &inside, 18.4, 33.5, 12.0, 30.2);
    let target = coil_target(cfg, 18.2, -14.6, -90.0).translate(0.0, 0.0, GP - PH);
    let horns = [[-20.0, 0.4, -0.6, 0.0], [150.0, 0.6, 3.4, 0.0], [60.0, 0.4, 1.0, 1.2]]
        .into_iter()
        .map(|[a, dx, dy, dz]| horn(cfg, 2.9, 1.0, 165.0).rotate(0.0, 0.0, a).translate(-21.6 + dx, -20.6 + dy, GP + dz))
        .collect::<Vec<_>>();
    let outside =
        [vec![target, stave_stack(cfg, 20.4, 13.4, GP, &mut rng, 15.0), hewing_stump(cfg, -14.6, -20.4, GP, &mut rng)], horns]
            .concat();
    let keep = union(&[
        keep,
        bx(11.0, 25.4, -22.5, -4.0, -1.0, 40.0),
        bx(16.0, 24.8, 4.6, 22.4, -1.0, 40.0),
        bx(-25.4, -9.6, -25.4, -15.0, -1.0, 40.0),
    ]);
    let plate = grass_plate(cfg, hp, hp, &mut rng, &keep, 14, 3, &[[-4.4, -19.6, 4.6, 2.6]], &[[1.4, -23.4, 9.8, -16.8]]);
    let base = horses_clip(&union(&[vec![plate, tent_], outside].concat()), hp, hp);
    let prof = roof_profile(ri, zt, 5.0, [55.0, 45.0], None);
    let (roof, _, _) = felt_roof(cfg, ri, ri + T, zt, &prof, 2.0, 1.4, 8, 20, 8, true);
    let mut pieces = vec![("base", base), ("roof", horses_clip(&roof.translate(cx, cy, 0.0), hp, hp))];
    make_room(&mut pieces, "base", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Bow drying in a curved form: a board on two feet whose top edge has the bow's reflexed curve, the
/// bow (belly, bent limbs, upturned tips) laid along it and held by five pegged clamps.
fn bow_form(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, l: f64) -> Manifold {
    let top = |s: f64| -> f64 { z + 5.5 + 1.9 * (PI * s.abs() / (0.72 * l / 2.0)).cos() };
    let ss = linspace(-l / 2.0, l / 2.0, 33).collect::<Vec<_>>();
    // half-width of the form board
    let w = cfg.pick(1.1, 1.2);
    let poly = [vec![[-l / 2.0, z + 1.4], [l / 2.0, z + 1.4]], ss.iter().rev().cloned().map(|s| [s, top(s)]).collect::<Vec<_>>()]
        .concat();
    let mut board = Manifold::extrude(&section(&poly), 2.0 * w).rotate(90.0, 0.0, 0.0).translate(0.0, w, 0.0);
    // peg holes through the board
    if !cfg.fdm {
        board = &board
            - &union(
                &[-1.8, 0.0, 1.8]
                    .into_iter()
                    .map(|s| cylinder(6.0, 0.55, 0.55, 14).rotate(90.0, 0.0, 0.0).translate(s, 3.0, z + 3.6))
                    .collect::<Vec<_>>(),
            );
    }
    let mut parts = [
        vec![board],
        [-l / 2.0 + 1.4, l / 2.0 - 1.4]
            .into_iter()
            .map(|s| bx(s - 0.9, s + 0.9, -2.6, 2.6, z - 0.1, z + 1.7))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let (hh, hw) = (cfg.pick(0.5, 0.6), cfg.pick(0.7, 0.8));
    let pts = ss.iter().copied().map(|s| v(s, 0.0, top(s) + hh * 0.7)).collect::<Vec<_>>();
    for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
        let d = q - p;
        parts.push(flat_rod(cfg, p, q, hw, hh, v(-d[2], 0.0, d[0])));
    }
    // stiff tips with a string nock
    for (sx, e) in [(-1.0, pts[0]), (1.0, pts[pts.len() - 1])] {
        let tip = e + v(sx * 1.0, 0.0, 1.6);
        parts.extend([rod(e, tip, cfg.pick(0.5, 0.6), 10), at(&sphere(cfg.pick(0.62, 0.75), 10), tip)]);
    }
    // clamps: a bar over the bow, pegged on both sides
    for s in [-5.0, -2.6, 0.0, 2.6, 5.0] {
        let zc = top(s);
        parts.push(bx(s - 0.5, s + 0.5, -w - 0.7, w + 0.7, zc + 0.1, zc + 1.5));
        for sy in [-1.0, 1.0] {
            parts.push(cyl(s, sy * (w + 0.35), zc - 1.9, 0.5, 4.0, 10));
        }
    }
    union(&parts).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

/// Hearth with a glue pot on three trivet stones, its rim lipped, a brush standing in it and a drip.
fn glue_hearth(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![hearth_ring(cfg, x, y, z, 2.7, rng, 8)];
    for a in [30.0_f64, 150.0, 270.0] {
        parts.push(sphere(0.8, 12).translate(x + 1.2 * a.to_radians().cos(), y + 1.2 * a.to_radians().sin(), z + 0.7));
    }
    let zp = z + 1.1;
    // starts 0.2 mm into the embers: at their exact height the pot would only touch them along a line
    let mut pot = loft(
        cfg,
        &[[-0.2, 1.05, 1.05], [1.2, 1.9, 1.9], [2.3, 1.75, 1.75], [3.0, 1.35, 1.35], [3.5, 1.65, 1.65], [4.0, 1.7, 1.7]],
        28,
    );
    if !cfg.fdm {
        pot = &pot - &cyl(0.0, 0.0, 3.3, 1.05, 2.0, 20);
    }
    parts.push(pot.translate(x, y, zp));
    // lug handles
    for sx in [-1.0, 1.0] {
        parts.push(horses_ring(0.75, cfg.pick(0.36, 0.52), "y").translate(x + sx * 1.9, y, zp + 2.0));
    }
    // brush
    parts.push(rod(v(x + 0.2, y, zp + 3.0), v(x + 1.6, y + 1.0, zp + 8.0), cfg.r_haft(0.45), 10));
    parts.push(sphere(cfg.pick(0.6, 0.7), 10).translate(x + 1.6, y + 1.0, zp + 8.0));
    // drip
    parts.push(sphere(1.0, 10).scale(0.45, 0.4, 1.0).translate(x - 0.5, y - 1.6, zp + 2.8));
    union(&parts)
}

/// Curved horn lying on z = 0: a tapered arc of radius R, r0 thick at the butt, ridged toward the butt.
fn horn(cfg: &Cfg, big_r: f64, r0: f64, sweep: f64) -> Manifold {
    let n = 14;
    let r1 = cfg.pick(0.35, 0.52);
    let mut sph: Vec<Manifold> = Vec::new();
    for i in 0..n + 1 {
        let f = i as f64 / n as f64;
        let a = (sweep * f).to_radians();
        let mut r = r0 + (r1 - r0) * f;
        if i % 2 == 0 && (0.0 < f && f < 0.65) {
            r *= 1.16;
        }
        let rr = big_r * (1.0 - 0.25 * f);
        sph.push(sphere(r, 12).translate(rr * a.cos(), rr * a.sin(), r0 * 0.8 + 0.5 * f));
    }
    &union(&sph.windows(2).map(|w| (&w[0], &w[1])).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
        ^ &bx(-3.0 * big_r, 3.0 * big_r, -3.0 * big_r, 3.0 * big_r, -0.15, 9.0)
}

/// Hank of sinew hung over a rail: a knot, a binding and a brush of strands.
fn sinew(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, rng: &mut Rng) -> Manifold {
    let sr = cfg.pick(0.4, 0.55);
    // runs up into the rail, not just touching its underside
    let mut parts =
        vec![horses_ring(1.0, sr, "x").translate(x, y, z), cyl(x, y, z - 2.6, 0.85, 1.0, 12), cyl(x, y, z - 1.8, 0.65, 1.35, 12)];
    for k in 0..6 {
        let a = 2.0 * PI * k as f64 / 6.0;
        parts.push(rod(
            v(x + 0.4 * a.cos(), y + 0.4 * a.sin(), z - 2.0),
            v(x + 0.85 * a.cos(), y + 0.7 * a.sin(), z - l + rng.uniform(-0.5, 0.6)),
            sr,
            8,
        ));
    }
    parts.push(cone(x, y, z - l + 1.0, 0.75, 0.5, l - 3.0, 10));
    union(&parts)
}

/// Stock rack across the tent: two posts, a low shelf with wood staves, a shelf with horns and a top
/// rail with hanks of sinew.
fn stock_rack(cfg: &Cfg, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let (x, d) = (8.4, 1.7);
    let pr = cfg.r_haft(0.75);
    let mut parts: Vec<Manifold> = Vec::new();
    for sx in [-1.0, 1.0] {
        parts.extend([
            cyl(sx * x, y, z - 0.2, pr, 22.4, 14),
            sphere(1.1, 14).translate(sx * x, y, z + 22.4),
            bx(sx * x - 0.8, sx * x + 0.8, y - d - 0.8, y + d, z - 0.1, z + 1.0),
        ]);
    }
    parts.push(cyl_x(y, z + 20.6, cfg.r_haft(0.6), -x, x, 14));
    let st = cfg.pick(0.9, 1.2);
    for zs in [z + 3.0, z + 8.6] {
        parts.push(bx(-x - 0.6, x + 0.6, y - d, y + d, zs, zs + st));
        // brackets at 45 degrees under the shelf ends
        for sx in [-1.0, 1.0] {
            parts.push(hull(&[
                bx(sx * x - 0.5, sx * x + 0.5, y - d, y + d, zs, zs + 0.1),
                bx(sx * x - 0.5, sx * x + 0.5, y - 0.2, y + 0.2, zs - 1.6, zs - 1.5),
            ]));
        }
    }
    // split staves with square section
    let zs = z + 3.0 + st;
    for (_, [dy, dz, l]) in
        [[-1.0, 0.0, 13.6], [0.05, 0.0, 12.6], [1.1, 0.0, 14.0], [-0.45, 0.95, 12.8], [0.55, 0.95, 13.4]].into_iter().enumerate()
    {
        let x0 = -l / 2.0 + rng.uniform(-0.6, 0.6);
        parts.push(bx(x0, x0 + l, y + dy - 0.5, y + dy + 0.5, zs + dz - 0.1, zs + dz + 0.95));
    }
    let zs = z + 8.6 + st;
    for [xh, a] in [[-5.6, 20.0], [-1.4, -10.0], [2.6, 15.0], [6.2, -5.0]] {
        parts.push(horn(cfg, 2.0, 0.8, 165.0).rotate(0.0, 0.0, a).translate(xh, y - 0.9, zs));
    }
    for [xh, l] in [[-6.0, 6.6], [-3.0, 7.4], [0.0, 6.2], [3.0, 7.2], [6.0, 6.8]] {
        parts.push(sinew(cfg, xh, y, z + 20.6, l, rng));
    }
    union(&parts)
}

/// Finished strung bow hung upright on the lattice at angle a (degrees).
fn wall_bow(cfg: &Cfg, a: f64, ri: f64, zc: f64, l: f64) -> Manifold {
    let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
    let r = ri - cfg.pick(0.95, 1.2);
    bow(cfg, v(c * r, s * r, zc), v(0.0, 0.0, 1.0), v(-s * 1.0, c * 1.0, 0.0), l)
}

/// Split bow staves seasoning on two bolsters, stacked in three layers along Y with cut end faces.
fn stave_stack(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, l: f64) -> Manifold {
    let mut parts = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(x - 3.4, x + 3.4, y + s * l * 0.3 - 0.8, y + s * l * 0.3 + 0.8, z - 0.2, z + 1.4))
        .collect::<Vec<_>>();
    for (j, n) in [4, 3, 2].into_iter().enumerate() {
        for k in 0..n {
            let xs = x + (k as f64 - (n as f64 - 1.0) / 2.0) * 1.5;
            let tri = section(&[[-0.85, 0.0], [0.85, 0.0], [0.7, 0.9], [0.0, 1.35], [-0.7, 0.9]]);
            let lk = l + rng.uniform(-1.6, 1.0);
            let m = Manifold::extrude(&tri, lk).translate(0.0, 0.0, -lk / 2.0).rotate(90.0, 0.0, 0.0);
            parts.push(m.translate(xs, y + rng.uniform(-0.6, 0.6), z + 1.3 + j as f64 * 1.1));
        }
    }
    let tie = cfg.pick(0.4, 0.55);
    // binding cords
    for s in [-1.0, 1.0] {
        let yy = y + s * l * 0.3;
        parts.push(horses_rope(
            &[
                v(x - 3.2, yy, z + 1.3),
                v(x - 2.9, yy, z + 2.5),
                v(x - 1.2, yy, z + 4.8),
                v(x + 1.2, yy, z + 4.8),
                v(x + 2.9, yy, z + 2.5),
                v(x + 3.2, yy, z + 1.3),
            ],
            tie,
            false,
        ));
    }
    union(&parts)
}

/// Stump with an adze bitten into its top, a half-hewn stave leaning on it and chips round its foot.
fn hewing_stump(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut parts = vec![cone(x, y, z - 0.2, 2.7, 2.4, 4.8, cfg.seg(28))];
    if !cfg.fdm {
        parts[0] = &parts[0]
            - &union(
                &[0.8, 1.5]
                    .into_iter()
                    .map(|r| &cyl(x, y, z + 4.35, r + 0.14, 1.0, 24) - &cyl(x, y, z + 4.0, r - 0.14, 2.0, 24))
                    .collect::<Vec<_>>(),
            );
    }
    let zt = z + 4.6;
    let hr = cfg.r_haft(0.5);
    parts.extend([
        rod(v(x + 0.2, y, zt + 2.0), v(x - 4.2, y - 0.8, zt + 4.4), hr, 10),
        hull(&[
            bx(x - 0.4, x + 0.8, y - 0.7, y + 0.7, zt + 1.4, zt + 2.8),
            bx(x + 0.5, x + 0.5 + cfg.pick(0.6, 1.1), y - 1.0, y + 1.0, zt - 0.4, zt - 0.3),
        ]),
    ]);
    parts.push(rod(v(x + 1.0, y + 4.2, z - 0.1), v(x + 0.4, y + 1.6, zt + 4.0), 0.75, 6));
    for _ in 0..9 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(3.2, 4.4));
        let cw = cfg.pick(0.45, 0.6);
        parts.push(bx(-0.8, 0.8, -cw, cw, -0.2, cfg.fdm_min(0.45, 0.7)).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            x + r * a.cos(),
            y + r * a.sin(),
            z,
        ));
    }
    union(&parts)
}
