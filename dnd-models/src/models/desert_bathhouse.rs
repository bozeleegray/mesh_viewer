//! Domed Bathhouse (2x2). Pieces: base (plate, walls, rooms), roof (flat roof with the domes).
use crate::geom::modulo;
use crate::kits::desert::{
    adobe, bench, civic_vigas, crbox, dome_cavity, door, drum_dome, pointed_lattice, roof_lid, rring_lip, star_skylights, water,
};
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, hull, jar, sphere, union, G, T};
use crate::kits::village_terrain::ripple_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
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
    let base = union(&[vec![plate, diff(&shell, &tiles), interior, lip], logs].concat());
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
