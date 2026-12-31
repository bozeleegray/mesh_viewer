//! Horn-Bow Maker (#177, 2x2): a felt tent in the back left corner with two bows drying on curved forms, a glue pot, a stock
//! rack and two finished bows; outside a straw target, split staves, a hewing stump and a heap of horns. Base and roof.
//!
//! Detail pass (#2742): a yak has come to get its horns back. One is on its head again, tied on with sinew; on the other side
//! there is only the stump. The bowyer kneels behind his target, the missing horn behind his back, and peeps out on exactly
//! the side where the yak stands.
use crate::geom::{linspace, rot, v, M3, V3};
use crate::kits::folk::{face, spline, two_bone, Local, Mouth};
use crate::kits::forest::{coil_target, PH};
use crate::kits::place::facing;
use crate::kits::sheep;
use crate::kits::steppe_folk::{sleeve, sleeve_on};
use crate::kits::steppe::{grass_plate, GP};
use crate::kits::steppe_camp::{
    bow, felt_roof, felt_rug, hearth_ring, horses_clip, horses_ring, horses_rope, loft, roof_profile, tent,
};
use crate::kits::village::{at, bx, cone, cyl, cyl_x, cylinder, flat_rod, hull, make_room, rod, section, solid, sphere, union, G, T};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Ring, Sphere, Tube};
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
    // they draw no random numbers, so everything else stays as it was
    let callers = [yak(cfg), hider(cfg)].map(|o| sculpted(cfg, &o)).to_vec();
    let base = horses_clip(&union(&[vec![plate, tent_], outside, callers].concat()), hp, hp);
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

// ---------------------------------------------------------------- the owner of the horns
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Middle of the front of the target's boss; it is 6.5 in radius, 3.6 thick and leans back.
const TARGET: [f64; 3] = [18.2, -14.6, 11.9];
/// Middle of the yak's head and of the bowyer's.
const YAK_HEAD: [f64; 3] = [8.2, -16.7, GP + 10.9];
const MAN_HEAD: [f64; 3] = [10.8, -9.2, GP + 13.9];

/// Horn of the yak on side s, in the frame of its head: out, up and in again, ridged toward the root. The root is at
/// [1.2 * s, 0.3, 0.9].
fn yak_horn(cfg: &Cfg, h: &Local, s: f64) -> Vec<Op> {
    let line = [[1.2, 0.3, 0.9], [2.9, 0.2, 1.2], [4.0, -0.1, 2.6], [4.0, -0.5, 4.4], [3.3, -0.8, 5.8]];
    let p = spline(&line.map(|q| h.p(q[0] * s, q[1], q[2])), 6);
    let n = p.len() - 1;
    let rs: Vec<f64> = (0..=n).map(|i| cfg.r_feature(0.9 - 0.55 * (i as f64 / n as f64).powf(1.3))).collect();
    let mut o = vec![add(Tube::new(&p, &rs, true), 0.05)];
    for i in (4..n / 2 + 3).step_by(cfg.choose(2, 4)) {
        o.push(add(Ring(p[i], (p[i + 1] - p[i]).unit(), rs[i] - 0.08, cfg.pick(0.2, 0.3)), 0.05));
    }
    o
}

/// The yak in front of the tent, seen from its right side: hair down to its knees, the head turned to the target.
fn yak(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(0.7, -19.4, GP), rot(0.0, 0.0, 110.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.6, 8.4], [3.0, 5.4, 3.4]), 0.0),
        add(k.ell([0.0, -2.4, 10.4], [2.3, 2.8, 3.3]), 0.5), // hump
        add(k.ell([0.0, 3.8, 8.7], [2.7, 2.6, 3.0]), 0.5),
        // the hair under the belly closes the space between the legs
        add(k.cuboid([0.0, 0.6, 5.4], [2.6, 4.6, 2.2], 0.9), 0.4),
        add(k.cone([0.0, -3.6, 9.6], [0.0, -7.4, 10.7], 2.5, 1.7), 0.5),
        // tail like a horse's
        add(k.vine(&[[0.0, 5.6, 10.4], [0.2, 7.0, 9.4], [0.4, 7.4, 6.4], [0.3, 7.1, 3.2]], &[0.7, 0.95, 1.35, 0.6]), 0.15),
    ];
    let ahead = k.dir(0.0, -1.0, 0.0);
    let tip = cfg.r_feature(0.4);
    for s in [-1.0, 1.0] {
        for (y, bend) in [(-2.9, -0.2), (4.0, 0.4)] {
            let leg = [k.p(1.6 * s, y, 5.0), k.p(1.65 * s, y + bend, 2.6), k.p(1.65 * s, y, 0.4)];
            o.extend(sheep::leg(cfg, leg, 1.4, ahead));
        }
        // long locks down the flanks, of uneven length
        for (i, y) in linspace(-3.7, 5.3, cfg.choose(10, 7)).enumerate() {
            let low = 3.0 + 0.55 * (2.3 * i as f64).sin();
            // the body is narrower at both ends
            let x = 2.95 - 0.045 * (y - 0.7) * (y - 0.7);
            o.push(add(k.vine(&[[0.8 * x * s, y, 9.4], [(x + 0.25) * s, y + 0.1, 6.4], [(x + 0.2) * s, y + 0.45, low]], &[0.8, 0.85, tip]), 0.1));
        }
        // crease in front of the thigh
        if !cfg.fdm {
            o.push(sub(k.vine(&[[2.5 * s, 2.2, 10.6], [3.05 * s, 1.9, 9.2], [3.2 * s, 2.3, 8.0]], &[0.16]), 0.12));
        }
    }
    // beard of hair on the chest
    for (i, x) in linspace(-1.8, 1.8, cfg.choose(5, 3)).enumerate() {
        let low = 3.6 + 0.4 * (i % 2) as f64;
        o.push(add(k.vine(&[[x, -4.4, 8.6], [x, -5.3, 6.4], [0.9 * x, -5.0, low]], &[0.8, 0.8, tip]), 0.1));
    }
    if !cfg.fdm {
        for x in [-0.6, 0.1, 0.8] {
            o.push(sub(k.vine(&[[x, 7.95, 8.8], [x + 0.1, 8.7, 6.4], [0.3 + 0.5 * x, 7.9, 4.0]], &[0.15]), 0.05));
        }
    }
    let look = V3(MAN_HEAD) - v(0.3, 1.1, 1.3) - V3(YAK_HEAD);
    o.extend(yak_head(cfg, &Local::new(V3(YAK_HEAD), facing(look, v(0.0, 0.0, 1.0)), 1.0)));
    o
}

/// Head of the yak: a horn tied on its left like a bandage for toothache, a stump on its right, a mop of hair over the eyes.
fn yak_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.65, 1.9, 1.75]), 0.3),
        add(h.cone([0.0, -0.9, -0.2], [0.0, -3.1, -0.95], 1.35, 1.0), 0.3),
        add(h.ell([0.0, -3.5, -0.95], [1.15, 0.85, 0.95]), 0.15),
        add(h.cone([0.0, -0.4, -1.1], [0.0, -2.9, -1.6], 0.9, 0.65), 0.15), // lower jaw
    ];
    let mouth = [[-1.05, -2.7, -1.45], [-0.75, -3.85, -1.45], [0.0, -4.3, -1.4], [0.75, -3.85, -1.45], [1.05, -2.7, -1.45]];
    o.push(sub(h.vine(&mouth, &[cfg.pick(0.14, 0.22)]), 0.03));
    for s in [-1.0, 1.0] {
        o.push(sub(h.sphere([0.55 * s, -4.3, -0.7], cfg.pick(0.24, 0.3)), 0.05));
        o.push(add(h.sphere([1.2 * s, -1.25, 0.3], 0.45), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([1.42 * s, -1.65, 0.34], 0.15), 0.02));
        }
        // ears that hang under the horns
        o.push(add(h.ell_r([2.2 * s, 0.6, -0.1], [1.2, cfg.pick(0.42, 0.52), 0.6], rot(0.0, 24.0 * s, 0.0)), 0.1));
    }
    // the stump, sawn off flat
    o.push(add(h.disc([-0.9, 0.3, 0.8], [-2.5, 0.25, 1.15], 0.95, 0.85, 0.1), 0.05));
    if !cfg.fdm {
        let end = h.p(-2.5, 0.25, 1.15);
        o.push(sub(Ring(end, h.dir(-1.6, -0.05, 0.35), 0.42, 0.12), 0.02));
    }
    // the other horn, sinew round its root and under the jaw, knotted on top
    o.extend(yak_horn(cfg, h, 1.0));
    let cord = cfg.pick(0.32, 0.45);
    for x in cfg.choose(vec![1.55, 1.95, 2.35], vec![1.7, 2.4]) {
        o.push(add(Ring(h.p(x, 0.28, 0.98), h.dir(1.7, -0.1, 0.25), 0.88, cord), 0.04));
    }
    let round: Vec<[f64; 3]> = linspace(0.0, 360.0, 17)
        .map(|a: f64| {
            let (n, c) = a.to_radians().sin_cos();
            [1.72 * n, 0.1, 1.82 * c - 0.05 - if c < 0.0 { 0.12 } else { 0.0 }]
        })
        .collect();
    o.push(add(h.tube(&round, &[cord]), 0.04));
    let knot = [0.45, 0.1, 1.9];
    o.push(add(h.sphere(knot, 0.62), 0.05));
    for e in [[1.1, 0.9, 2.5], [-0.3, 1.0, 2.6]] {
        o.push(add(h.cone(knot, e, cord, cord), 0.04));
    }
    // mop between the horns
    for (x, low) in cfg.choose(vec![(-1.0, 0.1), (-0.5, -0.45), (0.0, -0.1), (0.5, -0.55), (1.0, 0.0)], vec![(-0.8, 0.0), (0.0, -0.4), (0.8, 0.0)]) {
        let lock = [[0.7 * x, -0.2, 1.65], [x, -1.35, 1.2], [1.05 * x, -1.95, low]];
        o.push(add(h.vine(&lock, &[0.5, 0.52, cfg.r_feature(0.32)]), 0.07));
    }
    o
}

/// The bowyer on his knees behind the target: head past its edge, the right hand on the rim, in the left one the horn, behind
/// his back. Skullcap, thin moustache and the glue brush behind his ear as on the figure `horn_bowyer`.
fn hider(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(16.1, -6.8, GP), rot(0.0, 0.0, -18.0), 1.0);
    let chest = [-1.4, -1.6, 9.3];
    let belt = Local::new(k.p(-0.3, 0.1, 5.3), k.r * rot(14.0, -12.0, 0.0), 1.0);
    let mut o = vec![
        // robe over the knees and the heels
        add(k.ell([0.0, -1.9, 1.7], [2.9, 2.9, 2.1]), 0.0),
        add(k.ell([0.0, 1.2, 2.6], [2.7, 2.3, 2.9]), 0.5),
        add(k.cone([0.0, 0.5, 4.4], [-1.3, -1.4, 8.7], 2.2, 1.95), 0.5),
        add(k.cone([chest[0] - 2.0, chest[1], chest[2]], [chest[0] + 2.0, chest[1], chest[2]], 1.45, 1.45), 0.5),
        // sash with a knot at the hip
        add(Ring(belt.c, belt.dir(0.0, 0.0, 1.0), 2.05, cfg.pick(0.5, 0.6)), 0.08),
        add(belt.sphere([2.35, 0.9, 0.0], 0.75), 0.08),
        add(belt.cone([2.4, 1.0, 0.0], [2.6, 1.6, -2.2], 0.45, 0.5), 0.06),
    ];
    for s in [-1.0, 1.0] {
        // soles of the boots under the hem
        o.push(add(k.cone([1.25 * s, 2.2, 1.0], [1.35 * s, 4.1, 0.9], 0.95, 0.85), 0.15));
        o.push(add(k.cone([1.35 * s, 4.3, 0.9], [1.4 * s, 4.5, 0.1], 0.8, 0.7), 0.12));
    }
    if !cfg.fdm {
        // folds from the belt over the thighs
        for (x, d) in [(-1.7, -0.5), (-0.6, -0.2), (0.7, 0.2), (1.8, 0.5)] {
            o.push(sub(k.vine(&[[x, -1.8, 3.95], [x + d, -3.4, 3.2], [x + 1.3 * d, -4.7, 1.6]], &[0.18]), 0.15));
        }
    }

    // the right hand holds the rim, its fingers come round to the front
    let rim = |z: f64| TARGET[0] - (6.5_f64.powi(2) - (z - TARGET[2]).powi(2)).sqrt();
    let palm = v(rim(10.4) - 0.1, -10.9, 10.4);
    let shoulder = k.p(chest[0] - 2.15, chest[1], chest[2]);
    let wrist = palm + v(0.15, 0.95, 0.0);
    let (elbow, wrist) = two_bone(shoulder, wrist, 3.9, 3.5, v(-0.2, 0.0, -1.0));
    o.extend(sleeve_on(cfg, [shoulder, elbow, wrist]));
    o.push(add(Cone(wrist, palm, 0.62, 0.6), 0.1));
    o.push(add(Ellipsoid(palm, v(0.55, 0.95, 1.0), M3::ID), 0.15));
    let finger = cfg.r_feature(0.31);
    for dz in cfg.choose(vec![-0.9, -0.3, 0.3, 0.9], vec![-0.95, 0.0, 0.95]) {
        let z = palm[2] + dz;
        let x = rim(z) - 0.12;
        o.push(add(Cone(v(x, -11.3, z), v(x - 0.05, -13.0 - 0.3 * (1.0 - dz * dz), z - 0.1), finger, finger), 0.06));
    }
    o.push(add(Cone(palm + v(0.1, 0.1, 0.6), palm + v(1.1, 0.2, 1.5), finger, finger), 0.08));

    // the horn behind his back: the yak's right one, so the mirror image of the one it wears
    let hold = v(15.6, -2.9, GP + 6.6);
    let side = rot(0.0, 0.0, -10.0) * rot(0.0, 30.0, 0.0);
    let h = Local::new(hold - side * v(-2.1, 0.25, 1.05), side, 1.0);
    let axis = h.dir(-1.7, -0.1, 0.3);
    o.extend(sleeve(cfg, 1.0, k.p(chest[0] + 2.15, chest[1], chest[2]), hold, axis, 0.82, v(1.0, 0.3, -0.1), (4.4, 4.1)));
    o.extend(yak_horn(cfg, &h, -1.0));
    // hollow root
    o.push(sub(Sphere(h.p(-0.35, 0.33, 0.78), 0.62), 0.05));

    // the head, face to face with the yak
    let c = V3(MAN_HEAD);
    let toward = V3(YAK_HEAD) - c;
    let l = Local::new(c, facing(v(toward[0], toward[1], 0.35 * toward[2]), v(-0.3, 0.0, 1.0)), 0.85);
    o.push(add(Cone(k.p(chest[0] - 0.4, chest[1] - 0.2, chest[2] + 0.6), l.p(0.0, 0.5, -1.0), 1.3, 1.05), 0.3));
    o.push(add(l.ell([0.0, 0.75, -0.1], [1.92, 1.6, 1.9]), 0.2)); // short hair
    o.extend(face(cfg, &l, Mouth::Purse, (0.0, -0.08), (0.35, 0.42), 0.2));
    let thin = cfg.r_feature(0.26) / l.s;
    for s in [-1.0, 1.0] {
        // eyebrows up under the cap
        o.push(add(l.vine(&[[0.3 * s, -2.02, 0.85], [0.8 * s, -1.9, 1.15], [1.35 * s, -1.6, 0.9]], &[thin]), 0.05));
        o.push(add(l.vine(&[[0.15 * s, -2.25, -0.88], [0.85 * s, -2.05, -0.95], [1.3 * s, -1.75, -2.1]], &[thin]), 0.05));
    }
    o.push(add(l.ell([0.0, 0.3, 1.15], [2.0, 2.1, 1.6]), 0.05));
    o.push(add(Ring(l.p(0.0, 0.3, 1.25), l.dir(0.0, -0.1, 1.0), 2.05 * l.s, cfg.pick(0.38, 0.48)), 0.05));
    o.push(add(l.sphere([0.0, 0.3, 2.9], 0.55), 0.08));
    let shaft = cfg.r_haft(0.36);
    o.push(add(Cone(l.p(-2.1, -1.3, 0.55), l.p(-2.25, 2.5, 0.2), shaft, shaft), 0.05));
    o.push(add(l.cone([-2.25, 2.5, 0.2], [-2.3, 3.6, 0.1], 0.6, 0.5), 0.06));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Yak and bowyer are one body each, stand on the ground clear of each other and of the tent; his hand is on the target.
    #[test]
    fn the_yak_has_not_got_its_horn_yet() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let target = coil_target(cfg, 18.2, -14.6, -90.0).translate(0.0, 0.0, GP - PH);
            let tent = cyl(-5.0, 5.0, 0.0, 19.2, 40.0, 64);
            let staves = stave_stack(cfg, 20.4, 13.4, GP, &mut Rng::new(1), 15.0);
            let stump = hewing_stump(cfg, -14.6, -20.4, GP, &mut Rng::new(1));
            let [yak, man] = [yak(cfg), hider(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("yak", &yak), ("man", &man)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > 0.3 - G && b[1] > 0.3 - G && b[3] < G - 0.3 && b[4] < G - 0.3, "{name} {b:?}, fdm {fdm}");
                assert!(b[2] < GP - 0.2 && b[2] > 0.5, "{name} {b:?}, fdm {fdm}");
            }
            assert!(!(&man ^ &target).is_empty(), "hand on the rim, fdm {fdm}");
            for (name, a, b) in [
                ("yak and man", &yak, &man),
                ("yak and target", &yak, &target),
                ("yak and tent", &yak, &tent),
                ("yak and stump", &yak, &stump),
                ("man and tent", &man, &tent),
                ("man and staves", &man, &staves),
            ] {
                assert!((a ^ b).is_empty(), "{name}, fdm {fdm}");
            }
            // his face stays free of the straw
            let head = bx(MAN_HEAD[0] - 3.0, MAN_HEAD[0] + 3.2, -13.0, -7.0, MAN_HEAD[2] - 2.0, MAN_HEAD[2] + 4.0);
            assert!((&(&man ^ &head) ^ &target).is_empty(), "face, fdm {fdm}");
        }
    }
}
