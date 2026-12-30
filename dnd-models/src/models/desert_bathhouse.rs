//! Domed Bathhouse (2x2). Pieces: base (plate, walls, rooms), roof (flat roof with the domes).
//!
//! Detail pass (#2699): a young hippo has taken the plunge pool, its chin on the rim and a folded towel on its head. The
//! attendant scrubs its back with a broom. The guest who was there first has drawn his feet up on the bench. In the cool room
//! four huge slippers stand in a row.
use crate::geom::{modulo, rot, v, V3};
use crate::kits::desert::{
    adobe, bench, civic_vigas, crbox, dome_cavity, door, drum_dome, pointed_lattice, roof_lid, rring_lip, star_skylights, water,
};
use crate::kits::place::{two_bone, Local};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, jar, solid, sphere, union, G, T};
use crate::kits::village_terrain::ripple_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// sand plate top
const PH: f64 = 2.0;
/// floor slab thickness above the plate
const FL: f64 = 1.6;
const BH_ZT: f64 = 40.0;
const BH_HX: f64 = 23.0;
const BH_HY: f64 = 22.0;
const BH_R: f64 = 5.0;
/// partition center line (cool room in front, hot room behind)
const BH_YP: f64 = -4.0;
/// water of the plunge pool; rim of the pool; upper of its two steps
const Z_WATER: f64 = PH + FL + 3.8;
const Z_RIM: f64 = PH + FL + 5.0;
const Z_STEP: f64 = PH + FL + 3.7;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(279);
    let hp = G - 0.2;
    let zf = PH + FL;
    let zb = BH_ZT - 4.0;
    let (hx, hy) = (BH_HX, BH_HY);
    // beam ends 0.2 mm off the integer grid: at u = -18, -12 ... their flanks (r 1.2) were tangent to the
    // resin head-joint faces (u = j +- 0.2) at the beam axis height, leaving non-manifold edges (#511)
    let front = vec![door(cfg, 0.0, zf, 14.0, 32.0, 1.4), (None, civic_vigas(cfg, &[-17.8, -11.8, 12.2, 18.2], zb))];
    // cool room lattice windows on both sides (world y = -12): left face u = 12, right face u = -12
    let left =
        vec![pointed_lattice(cfg, 12.0, zf + 13.0, 7.0, 12.0, T), (None, civic_vigas(cfg, &[-15.8, -7.8, 0.2, 8.2, 16.2], zb))];
    let right =
        vec![pointed_lattice(cfg, -12.0, zf + 13.0, 7.0, 12.0, T), (None, civic_vigas(cfg, &[-15.8, -7.8, 0.2, 8.2, 16.2], zb))];
    // back: blind furnace stoke hole with glowing coals; small round steam vent high up
    let stoke = pointed_shape(cfg, -6.0, PH, 7.0, 9.0, -3.0, 1.2, 0.0, None);
    let coals = union(
        &[[-1.8, 0.0], [0.0, 0.0], [1.8, 0.0], [-0.9, 0.9], [0.9, 0.9]]
            .into_iter()
            .map(|[dx, dz]| sphere(1.0, cfg.seg(12)).scale(1.1, 0.8, 0.7).translate(-6.0 + dx, 0.5, PH + 0.6 + dz))
            .collect::<Vec<_>>(),
    );
    let stoke_frame = &pointed_shape(cfg, -6.0, PH, 7.0, 9.0, -0.8, 0.2, 1.2, None)
        - &pointed_shape(cfg, -6.0, PH - 1.0, 7.0, 10.0, -2.0, 1.0, 0.0, None);
    let vent = cyl_y(10.0, zb - 5.0, 1.6, -3.0, T + 3.0, cfg.seg(24));
    let back =
        vec![(Some(stoke), union(&[coals, stoke_frame])), (Some(vent), civic_vigas(cfg, &[-15.8, -7.8, 0.2, 8.2, 16.2], zb))];
    let shell = adobe(cfg, hx, hy, BH_R, BH_ZT, &vec![("front", front), ("left", left), ("right", right), ("back", back)]);
    let (interior, tiles) = bath_interior(cfg, &mut rng);
    let lip = rring_lip(cfg, hx - T, hy - T, BH_R - T, BH_ZT, 1.2, 0.5, 0.0, 0.0);
    // woodpile against the back wall by the stoke hole (logs on a chocked stack)
    let mut logs: Vec<Manifold> = Vec::new();
    for (row, n) in [4, 3, 2].into_iter().enumerate() {
        for j in 0..n {
            let x = 8.0 + 2.1 * j as f64 + 1.05 * row as f64;
            logs.push(cyl_y(x, PH + 0.9 + 1.8 * row as f64, 1.1, hy + 0.2, hy + 2.9, cfg.seg(16)));
        }
    }
    let keep = &crbox(cfg, hx + 1.6, hy + 1.6, BH_R + 1.6, 0.0, 10.0, 0.0) + &bx(6.0, 18.0, hy, hp, 0.0, 10.0);
    let plate = ripple_plate(cfg, hp, &mut rng, &keep, 12.0);
    let guests: Vec<Manifold> = [hippo(cfg), duckling(cfg), attendant(cfg), guest(cfg)].iter().chain(&slippers(cfg)).map(|ops| sculpted(cfg, ops)).collect();
    let base = union(&[vec![plate, diff(&shell, &tiles), interior, lip], logs, guests].concat());
    // roof: hollow hot-room dome with star skylights, small solid cool-room dome, chimney
    let (roof, z1) = roof_lid(cfg, hx, hy, BH_R, BH_ZT, false);
    let hot_y = 7.0;
    // R 12.2, so the 0.8 mm drum molding clears the parapet (y 20.4) and the cool-room dome's molding
    // (y -6.4) by 0.4 mm instead of touching both, which pinches the mesh there (#507, #511)
    let (big, _) = drum_dome(cfg, 0.0, hot_y, z1, 12.2, 2.5, 1.0, 0, 1.0);
    let (small, _) = drum_dome(cfg, 0.0, -13.2, z1, 6.0, 1.8, 1.0, 0, 0.7);
    let ch = union(&[
        crbox(cfg, 3.0, 2.6, 1.2, z1, z1 + 8.0, 0.0).translate(-17.5, 16.0, 0.0),
        hull(&[crbox(cfg, 3.0, 2.6, 1.2, z1 + 7.0, z1 + 7.01, 0.0), crbox(cfg, 3.8, 3.4, 1.6, z1 + 7.8, z1 + 8.8, 0.0)])
            .translate(-17.5, 16.0, 0.0),
    ]);
    let ch = diff(&ch, &[crbox(cfg, 1.4, 1.1, 0.5, z1 + 3.0, z1 + 12.0, 0.0).translate(-17.5, 16.0, 0.0)]);
    let roof = union(&[roof, big, small, ch]);
    let roof = diff(
        &roof,
        &[vec![dome_cavity(cfg, 0.0, hot_y, BH_ZT, 9.5)], star_skylights(0.0, hot_y, BH_ZT, 35.0, 1.8, 5, 22.0, 0.3)].concat(),
    );
    Ok(Built { pieces: vec![("base", base), ("roof", roof)], info: Vec::new() })
}

fn bath_interior(cfg: &Cfg, rng: &mut Rng) -> (Manifold, Vec<Manifold>) {
    let zf = PH + FL;
    let (hix, hiy) = (BH_HX - T, BH_HY - T);
    let mut parts: Vec<Manifold> = Vec::new();
    // partition with a pointed doorway, tied into the side walls
    let part = bx(-hix - 0.4, hix + 0.4, BH_YP - T / 2.0, BH_YP + T / 2.0, zf - 0.1, BH_ZT - 0.3);
    let part = diff(&part, &[pointed_shape(cfg, 0.0, zf - 0.3, 12.0, 30.3, BH_YP - 3.0, BH_YP + 3.0, 0.0, None)]);
    parts.push(part);
    // --- hot room (behind): plunge pool with steps, benches, hot-stone basin, floor tiles
    let (px0, px1, py0, py1) = (1.0, hix, 8.0, hiy);
    let pool_h = 5.0;
    let wt = 1.6;
    let pool = &bx(px0, px1 + 0.3, py0, py1 + 0.3, zf - 0.1, zf + pool_h)
        - &bx(px0 + wt, px1 - wt + 2.0, py0 + wt, py1 - wt + 2.0, zf + 0.6, zf + 9.0);
    let water_ = bx(px0 + wt - 0.05, px1, py0 + wt - 0.05, py1, zf + 0.5, zf + pool_h - 1.2);
    parts.extend([pool, water_, water(cfg, px0 + wt, px1, py0 + wt, py1, zf + pool_h - 1.2, rng, 3)]);
    for (_, [h, dy]) in [[1.8, 4.2], [3.6, 2.1]].into_iter().enumerate() {
        parts.push(bench(7.0, 14.0, py0 - dy, py0 + 0.1, zf, h + 0.1));
    }
    parts.push(bench(-hix - 0.2, -hix + 4.0, BH_YP + T / 2.0 - 0.2, hiy + 0.2, zf, 6.0));
    // hot-stone basin on a pedestal, heaped with rounded stones
    let (bx_, by) = (-9.0, 6.0);
    let sg = cfg.seg(32);
    parts.extend([cone(bx_, by, zf - 0.1, 2.0, 1.4, 4.0, sg), cone(bx_, by, zf + 3.8, 1.6, 3.0, 1.4, sg)]);
    parts.push(&cyl(bx_, by, zf + 5.2, 3.0, 1.2, sg) - &cyl(bx_, by, zf + 5.6, 2.2, 3.0, sg));
    for j in 0..7 {
        let a = 2.0 * PI * j as f64 / 7.0;
        let rr = if j != 0 { 1.0 } else { 0.0 };
        parts.push(sphere(1.0, cfg.seg(12)).scale(1.0, 0.9, 0.75).translate(
            bx_ + rr * 1.2 * a.cos(),
            by + rr * 1.2 * a.sin(),
            zf + 6.0 + (if !(j != 0) { 0.6 } else { 0.0 }),
        ));
    }
    // water jug and a bucket by the pool
    parts.push(jar(cfg, -1.5, 15.5, zf - 0.1, 1.92, 5.44, false));
    let b = &cone(-5.0, 16.5, zf - 0.1, 1.8, 2.0, 2.6, sg) - &cyl(-5.0, 16.5, zf + 0.6, 2.0 - cfg.pick(0.7, 1.1), 3.0, sg);
    parts.push(b);
    // --- cool room (front): benches, fountain basin, folded towels, wall pegs
    parts.push(bench(-hix - 0.2, -hix + 4.0, -hiy - 0.2, BH_YP - T / 2.0 + 0.2, zf, 6.0));
    parts.push(bench(hix - 4.0, hix + 0.2, -hiy - 0.2, BH_YP - T / 2.0 + 0.2, zf, 6.0));
    let (fx, fy) = (-9.0, -12.0);
    let basin = &cyl(fx, fy, zf - 0.1, 3.8, 3.6, sg) - &cyl(fx, fy, zf + 0.6, 3.8 - cfg.pick(1.0, 1.2), 4.0, sg);
    let spout = union(&[
        cyl(fx, fy, zf, 0.9, 6.0, sg),
        cone(fx, fy, zf + 5.0, 0.9, 2.2, 1.6, sg),
        cyl(fx, fy, zf + 6.59, 2.2, 0.6, sg),
        sphere(0.9, sg).translate(fx, fy, zf + 7.0),
    ]);
    parts.extend([basin, cyl(fx, fy, zf + 0.5, 3.0, 1.9, sg), spout]);
    // folded towels on the right bench
    for k in 0..3 {
        let y = -17.0 + 4.0 * k as f64;
        parts.push(hull(&[
            bx(hix - 3.6, hix - 0.6, y, y + 3.0, zf + 5.8, zf + 5.81),
            bx(
                hix - 3.4,
                hix - 0.8,
                y + 0.2,
                y + 2.8,
                zf + 7.0 + 0.3 * modulo(k as f64, 2.0),
                zf + 7.01 + 0.3 * modulo(k as f64, 2.0),
            ),
        ]));
    }
    // floor tiles (hot room) and pavers (cool room): shallow grooves
    let gw = cfg.pick(0.4, 0.6);
    let mut tiles: Vec<Manifold> = Vec::new();
    for v_ in arange(-hix + 4.0, hix, 4.0) {
        tiles.push(bx(v_ - gw / 2.0, v_ + gw / 2.0, -hiy, hiy, zf - 0.3, zf + 0.1));
    }
    for v_ in arange(-hiy + 4.0, hiy, 4.0) {
        tiles.push(bx(-hix, hix, v_ - gw / 2.0, v_ + gw / 2.0, zf - 0.3, zf + 0.1));
    }
    (union(&parts), tiles)
}

// ---------------------------------------------------------------- a hippo has taken the pool
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// Back of the hippo: center and radii of the ellipsoid; most of it is under water.
const BACK: [[f64; 3]; 2] = [[13.0, 14.2, 7.6], [6.4, 4.2, 4.6]];

/// Height of the back at (x, y).
fn back(x: f64, y: f64) -> f64 {
    let [c, r] = BACK;
    c[2] + r[2] * (1.0 - ((x - c[0]) / r[0]).powi(2) - ((y - c[1]) / r[1]).powi(2)).max(0.0).sqrt()
}

/// The hippo in the pool along X, its chin on the left rim: eyes shut, a folded towel between its ears, suds on its back.
fn hippo(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(V3(BACK[0]), V3(BACK[1]), rot(0.0, 0.0, 0.0)), 0.0),
        add(Ellipsoid(v(16.0, 14.3, 7.4), v(3.7, 3.9, 4.3), rot(0.0, 0.0, 0.0)), 0.5),
        add(Ellipsoid(v(9.3, 13.6, 7.6), v(3.2, 4.0, 4.2), rot(0.0, 0.0, 0.0)), 0.6),
        add(Cone(v(9.0, 13.4, 8.8), v(6.6, 12.8, 9.6), 3.0, 2.4), 0.6),
    ];
    // head, face toward -y of its frame
    let h = Local::new(v(6.0, 12.6, 9.6), rot(0.0, 0.0, -90.0), 1.0);
    let g = cfg.pick(0.16, 0.24);
    o.extend([
        add(h.ell([0.0, 0.2, 0.6], [2.3, 2.6, 2.0]), 0.4),
        add(h.cone([0.0, -0.5, 0.5], [0.0, -2.6, 0.3], 1.7, 1.7), 0.4),
        add(h.ell([0.0, -2.6, -0.9], [2.3, 1.9, 0.9]), 0.2),
        add(h.ell([0.0, -3.2, 0.1], [2.9, 1.7, 1.5]), 0.35),
        // contented mouth
        sub(
            h.vine(&[[-2.72, -3.2, 0.5], [-1.9, -4.35, -0.35], [0.0, -4.75, -0.55], [1.9, -4.35, -0.35], [2.72, -3.2, 0.5]], &[g; 5]),
            0.04,
        ),
        // towel, folded once
        add(h.cuboid([0.0, 0.2, 2.75], [1.15, 1.4, 0.4], 0.2), 0.05),
        add(h.cuboid([0.0, 0.25, 3.35], [1.05, 1.3, 0.38], 0.2), 0.03),
    ]);
    for s in [-1.0, 1.0] {
        // nostril on its bump
        o.push(add(h.sphere([1.2 * s, -3.5, 1.25], 0.6), 0.2));
        o.push(sub(h.sphere([1.25 * s, -3.95, 1.65], cfg.pick(0.22, 0.28)), 0.05));
        // tooth over the lip
        o.push(add(h.cone([1.2 * s, -4.45, -0.6], [1.25 * s, -4.55, 0.1], cfg.r_feature(0.32), cfg.tip(0.2)), 0.03));
        // shut eye, high on the head
        o.push(add(h.sphere([1.35 * s, -0.6, 2.1], 0.75), 0.12));
        if !cfg.fdm {
            o.push(sub(h.vine(&[[0.9 * s, -1.2, 2.0], [1.4 * s, -1.34, 2.2], [1.95 * s, -1.05, 2.0]], &[0.13; 3]), 0.03));
        }
        // round ear
        o.push(add(h.cone([1.7 * s, 1.1, 2.0], [2.3 * s, 1.2, 3.2], 0.6, 0.6), 0.12));
        o.push(sub(h.sphere([2.45 * s, 0.6, 3.25], 0.35), 0.05));
    }
    // suds round the broom
    for (x, y, r) in [
        (11.0, 13.4, 0.7),
        (10.6, 14.6, 0.5),
        (11.6, 14.8, 0.8),
        (12.8, 15.2, 0.6),
        (13.9, 15.0, 0.85),
        (15.1, 14.4, 0.6),
        (15.3, 13.2, 0.75),
        (14.4, 12.2, 0.55),
        (11.8, 12.3, 0.6),
    ] {
        o.push(add(Sphere(v(x, y, back(x, y) + 0.15), r), 0.05));
    }
    o
}

/// A duckling in the back left corner of the pool.
fn duckling(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(4.5, 17.8, Z_WATER), rot(0.0, 0.0, -25.0), 1.0);
    vec![
        add(k.ell([0.0, 0.0, 0.3], [0.95, 1.3, 0.9]), 0.0),
        add(k.cone([0.0, 0.8, 0.6], [0.0, 1.4, 1.1], 0.5, cfg.r_feature(0.3)), 0.15),
        add(k.sphere([0.0, -0.8, 1.75], 0.75), 0.15),
        add(k.cone([0.0, -1.3, 1.65], [0.0, -1.75, 1.55], 0.35, cfg.r_feature(0.3)), 0.04),
    ]
}

/// Head of a person, face toward -y: nose, ears, brows and eyes; `wide` opens the eyes.
fn face(cfg: &Cfg, h: &Local, wide: bool) -> Vec<Op> {
    let thin = cfg.r_feature(0.32);
    let mut o = vec![
        add(h.ell([0.0, 0.0, 0.0], [1.65, 1.8, 1.95]), 0.15),
        add(h.ell([0.0, -0.5, -1.1], [1.15, 1.2, 1.0]), 0.25),
        add(h.cone([0.0, -1.7, 0.3], [0.0, -2.05, -0.25], 0.32, 0.42), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.ell([1.65 * s, 0.05, -0.2], [0.4, 0.45, 0.65]), 0.06));
        let (r, lift) = if wide { (cfg.pick(0.45, 0.52), 0.2) } else { (0.36, 0.0) };
        o.push(add(h.sphere([0.68 * s, -1.4, 0.3], r), 0.04));
        if wide && !cfg.fdm {
            o.push(sub(h.sphere([0.7 * s, -1.88, 0.3], 0.17), 0.02));
        }
        o.push(add(h.cone([0.35 * s, -1.6, 0.95 + lift], [1.15 * s, -1.25, 0.8 + lift], thin, thin), 0.05));
    }
    o
}

/// The attendant, one foot on the upper step and one on the rim, facing +Y: he leans over the pool and scrubs with a broom.
fn attendant(cfg: &Cfg) -> Vec<Op> {
    // x to his left, which is -X; z from the step
    let k = Local::new(v(11.5, 6.6, Z_STEP), rot(0.0, 0.0, 180.0), 1.0);
    let rim = Z_RIM - Z_STEP;
    let mut o = vec![
        // bare back and belly
        add(k.ell([0.0, -0.2, 11.8], [2.3, 1.9, 1.7]), 0.0),
        add(k.cone([0.0, -0.5, 12.2], [0.0, -1.7, 16.2], 1.9, 1.9), 0.5),
        add(k.ell([0.0, -1.7, 16.5], [2.7, 1.8, 2.1]), 0.4),
        add(k.cone([0.0, -2.0, 17.6], [0.0, -3.0, 20.2], 1.05, 0.95), 0.3),
        // cloth round his hips, its rolled edge and its knot
        add(k.cone([0.0, -0.2, 11.0], [0.0, -0.5, 7.6], 2.2, 2.4), 0.3),
        add(k.ell([0.0, -0.3, 12.5], [2.35, 2.05, 0.5]), 0.06),
        add(k.ell([-1.9, -1.4, 12.2], [0.6, 0.6, 0.8]), 0.1),
    ];
    for (hip, ankle, turn) in [([-1.1, -0.2, 11.0], [-1.4, 0.2, 0.9], 10.0), ([1.1, -0.2, 11.0], [1.4, -1.7, rim + 0.9], -10.0)] {
        let (hip, ankle) = (k.at(V3(hip)), k.at(V3(ankle)));
        let (knee, _) = two_bone(hip, ankle, 5.6, 5.4, k.dir(0.0, -1.0, 0.1));
        // the cloth over the thigh, the bare shin
        o.push(add(Cone(hip, knee, 1.75, 1.6), 0.35));
        o.push(add(Cone(knee, knee.lerp(ankle, 0.4), 1.1, 1.15), 0.1));
        o.push(add(Cone(knee, ankle, 1.0, 0.7), 0.15));
        let f = Local::new(ankle, rot(0.0, 0.0, 180.0 + turn), 1.0);
        o.push(add(f.cone([0.0, 0.2, -0.4], [0.0, -1.0, -0.55], 0.7, 0.6), 0.2));
    }

    // broom: handle, head and bristles on the back of the hippo
    let (low, top) = ([-1.5, -7.0, 5.4], [1.2, -4.8, 17.6]);
    let on = |t: f64| k.at(V3(low).lerp(V3(top), t));
    o.push(add(Cone(on(0.0), on(1.0), cfg.r_haft(0.5), cfg.r_haft(0.5)), 0.0));
    o.push(add(k.cuboid([-1.5, -7.0, 5.7], [1.6, 0.75, 0.45], 0.15), 0.08));
    o.push(add(k.cuboid([-1.5, -7.0, 4.95], [1.5, 0.65, 0.65], 0.1), 0.0));
    if !cfg.fdm {
        for x in [-0.9, -0.3, 0.3, 0.9] {
            for y in [-0.7, 0.7] {
                o.push(sub(k.cone([-1.5 + x, -7.0 + y, 3.8], [-1.5 + x, -7.0 + y, 5.2], 0.14, 0.14), 0.02));
            }
        }
    }

    // both hands on the handle, the right one below
    for (s, t) in [(-1.0, 0.5), (1.0, 0.86)] {
        let (shoulder, hand) = (k.p(2.8 * s, -2.0, 17.6), on(t));
        let wrist = hand.lerp(shoulder, 0.9 / (hand - shoulder).len());
        let (elbow, _) = two_bone(shoulder, wrist, 4.3, 4.1, k.dir(s, 0.3, -0.7));
        o.push(add(Sphere(shoulder, 1.25), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.15, 0.9), 0.2));
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.35), 0.9, 0.95), 0.15));
        o.push(add(Cone(elbow, wrist, 0.8, 0.6), 0.15));
        o.push(add(Sphere(hand, 0.95), 0.15));
        if !cfg.fdm {
            // the fingers round the handle
            let axis = (on(1.0) - on(0.0)).unit();
            for d in [-0.32, 0.0, 0.32] {
                o.push(sub(crate::sdf::Ring(hand + axis * d, axis, 0.98, 0.1), 0.03));
            }
        }
    }

    // head bent over the work, a cloth wound round it
    let h = Local::new(k.p(0.0, -3.5, 21.6), rot(14.0, 0.0, 180.0), 1.0);
    o.extend(face(cfg, &h, false));
    // the mustache of the Bath Attendant (`bath_attendant`)
    for s in [-1.0, 1.0] {
        let points = [[0.1 * s, -1.85, -0.65], [0.8 * s, -1.65, -0.8], [1.35 * s, -1.35, -0.45]];
        o.push(add(h.vine(&points, &[0.4, 0.38, cfg.r_feature(0.34)]), 0.04));
    }
    o.push(add(h.ell([0.0, 0.25, 1.5], [2.0, 2.0, 1.1]), 0.05));
    o.push(add(h.vine(&[[-1.9, 0.3, 1.0], [-1.0, -1.45, 1.35], [0.9, -1.4, 1.8], [1.9, 0.3, 1.9]], &[0.5; 4]), 0.05));
    o.push(add(h.vine(&[[0.4, 1.9, 1.2], [0.6, 2.4, 0.0], [0.5, 2.1, -1.4]], &[0.6, 0.55, 0.45]), 0.1));
    o
}

/// The guest on the bench along the left wall, facing the hippo: knees drawn up, arms round them, a towel round his body.
fn guest(cfg: &Cfg) -> Vec<Op> {
    // x to his left, which is +Y; z from the bench
    let k = Local::new(v(-18.6, 13.0, PH + FL + 6.0), rot(0.0, 0.0, 90.0), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.3], [2.4, 2.1, 1.7]), 0.0),
        add(k.cone([0.0, 0.0, 1.8], [0.0, -0.1, 6.0], 2.1, 2.1), 0.4),
        add(k.ell([0.0, -0.2, 7.2], [2.5, 1.8, 1.8]), 0.4),
        // rolled edge of the towel
        add(k.ell([0.0, -0.15, 6.2], [2.5, 2.2, 0.5]), 0.06),
        add(k.cone([0.0, -0.2, 8.2], [0.0, -0.7, 10.6], 1.0, 0.95), 0.3),
    ];
    for s in [-1.0, 1.0] {
        let (hip, ankle) = (k.p(1.1 * s, -0.2, 1.6), k.p(1.0 * s, -1.4, 0.8));
        let (knee, _) = two_bone(hip, ankle, 5.2, 5.0, k.dir(0.1 * s, -0.6, 1.0));
        o.push(add(Cone(hip, knee, 1.5, 1.2), 0.3));
        o.push(add(Cone(knee, ankle, 1.05, 0.75), 0.2));
        o.push(add(k.cone([1.0 * s, -1.4, 0.4], [1.1 * s, -2.7, 0.35], 0.7, 0.6), 0.2));
        // arm round the knees
        let (shoulder, wrist) = (k.p(2.5 * s, -0.3, 7.9), k.p(1.2 * s, -5.0, 4.6));
        let (elbow, _) = two_bone(shoulder, wrist, 4.3, 4.1, k.dir(s, 0.0, -0.5));
        o.push(add(Sphere(shoulder, 1.2), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.1, 0.85), 0.2));
        o.push(add(Cone(elbow, wrist, 0.85, 0.6), 0.15));
        o.push(add(Cone(wrist, k.p(0.2 * s, -5.3, 4.5), 0.7, 0.6), 0.12));
    }
    let h = Local::new(k.p(0.0, -1.0, 11.9), rot(0.0, 0.0, 90.0), 1.0);
    o.extend(face(cfg, &h, true));
    // open mouth, wet hair round a bald crown
    o.push(sub(h.ell([0.0, -1.75, -1.15], [0.36, 0.45, 0.42]), 0.05));
    o.push(add(h.ell([0.0, 0.7, -0.1], [1.85, 1.4, 1.1]), 0.05));
    o
}

/// Two pairs of slippers before the bench of the cool room, toes toward the middle of the room: far too wide for a person.
fn slippers(cfg: &Cfg) -> Vec<Vec<Op>> {
    [-17.2, -14.0, -10.6, -7.4]
        .map(|y| {
            let k = Local::new(v(13.0, y, PH + FL), rot(0.0, 0.0, -90.0), 1.0);
            vec![
                add(k.ell([0.0, -0.6, 0.0], [1.4, 1.9, 0.75]), 0.0),
                add(k.ell([0.0, 0.9, 0.0], [1.25, 1.6, 0.75]), 0.4),
                // upper over the toes, open behind
                add(k.ell([0.0, -0.9, 0.4], [1.45, 1.7, 1.35]), 0.1),
                sub(k.ell([0.0, 0.9, 1.35], [0.95, 1.5, 0.75]), 0.08),
                // turned-up point
                add(k.vine(&[[0.0, -2.2, 0.5], [0.0, -3.0, 0.8], [0.0, -3.1, 1.6]], &[0.6, 0.42, cfg.r_feature(0.32)]), 0.12),
            ]
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each part is one body that reaches into what it stands on and stays inside its room; only the broom touches another
    /// part, and the way from the door to the hot room stays free.
    #[test]
    fn the_guests_have_room() {
        let (hix, hiy) = (BH_HX - T, BH_HY - T);
        let zf = PH + FL;
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let mut parts = vec![
                ("hippo", hippo(cfg), Z_WATER),
                ("duckling", duckling(cfg), Z_WATER),
                ("attendant", attendant(cfg), Z_STEP),
                ("guest", guest(cfg), zf + 6.0),
            ];
            parts.extend(slippers(cfg).into_iter().map(|ops| ("slipper", ops, zf)));
            let parts: Vec<_> = parts.into_iter().map(|(name, ops, ground)| (name, sculpted(cfg, &ops), ground)).collect();
            for (i, (name, m, ground)) in parts.iter().enumerate() {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[2] < ground - 0.05 && b[2] > 0.1 && b[5] < BH_ZT - 5.0, "{name} {b:?}, fdm {fdm}");
                // 0.3 mm into a wall at most
                assert!(b[0] > -hix - 0.3 && b[1] > -hiy && b[3] < hix && b[4] < hiy, "{name} {b:?}, fdm {fdm}");
                let y = BH_YP + T / 2.0;
                assert!(b[1] > y || b[4] < y - T, "{name} {b:?} is in the partition, fdm {fdm}");
                assert!((m ^ &bx(-6.0, 6.0, -hiy, 5.0, zf, zf + 30.0)).is_empty(), "{name} in the way, fdm {fdm}");
                for (other, n, _) in &parts[i + 1..] {
                    let scrubs = (*name, *other) == ("hippo", "attendant");
                    assert_eq!((m ^ n).is_empty(), !scrubs, "{name} and {other}, fdm {fdm}");
                }
            }
            // the chin rests on the rim and stays clear of the water jug beside the pool
            let head = &parts[0].1;
            assert!(!(head ^ &bx(1.0, 2.6, 8.0, hiy, zf, Z_RIM)).is_empty(), "chin, fdm {fdm}");
            assert!((head ^ &jar(cfg, -1.5, 15.5, zf - 0.1, 1.92, 5.44, false)).is_empty(), "jug, fdm {fdm}");
        }
    }
}
