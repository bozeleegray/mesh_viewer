//! Mountain Stone Town (#167): Hot Spring Bathhouse (#184), key `mtn_bathhouse`.
//!
//! A dry-stone bathhouse built against living rock, 2x3 squares, two prints:
//!
//!     walls - rubble walls laid in stone inside and out, with a laid arch, a worn doorstep and two lanterns at the door.
//!             At the back the mountain comes through the wall: a crag of bedded rock, seen from outside too. The spring
//!             breaks from a cleft in it and falls from basin to basin down travertine terraces, with fluted dripstone
//!             under every rim, into the bath, a pool inside a kerb of fitted stones. A macaque and its young soak in the
//!             warm corner, the old one with a folded towel on its head. Benches, towels, robes on pegs, a wash
//!             stool, a staved bucket and a ladle; a dwarf has left helmet and axe behind. Steam rises from two floor
//!             grates. Outside on the right the overflow has built a cone of flowstone against the wall.
//!     roof  - removable 45-degree roof of heavy, uneven stone slabs held down by poles and boulders, a louvred steam
//!             vent on the ridge, and the bath's sign, steam over a bowl, on the front gable.
//!
//! Second detail pass: rock, terraces, water and animals are signed-distance fields; the first build had box-shaped
//! pools, blank inner walls and steam in lumps.
//!
//! Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::mountain::{drystone_texture, drystone_window, stone};
use crate::kits::village::{
    arange, at, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, hull_points, minmax, on_face, place, prism, prism_on, rod,
    section, sign, solid, sphere, union, Opening, FLOOR, T,
};
use crate::kits::village_walls::{floor_flags, gable_roof, opening_cut, shell};
use crate::noise::{Noise2, Noise3};
use crate::rng::Rng;
use crate::sdf::{add, smax, smin, sub, Cone, Cuboid, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const W: f64 = 44.0;
const DP: f64 = 70.0;
const HW: f64 = 36.0;
/// inner wall faces
const YI: f64 = 32.6;
/// inner wall faces
const XI: f64 = 19.6;
const DOOR: Opening = Opening { kind: "arch_door", u: 0.0, z0: 2.0, w: 14.0, h: 31.0, shutters: true, leaf: "", carve: false };
const WIN: Opening = Opening { kind: "window", u: 0.0, z0: 18.0, w: 6.0, h: 8.0, shutters: true, leaf: "", carve: false };
/// water level of the bath
const ZW: f64 = 5.6;
/// top of its kerb
const ZK: f64 = 7.0;
/// center line of the kerb: x = +/-PX, y = PY0 .. PY1
const PX: f64 = 14.0;
/// center line of the kerb: x = +/-PX, y = PY0 .. PY1
const PY0: f64 = -6.5;
/// the spring's cleft
const XS: f64 = -2.0;
/// the spring's cleft
const ZS: f64 = 23.5;
const BASINS: [[f64; 5]; 4] =
    [[1.0, 13.6, 5.6, 4.0, 8.6], [-10.2, 17.2, 6.0, 5.0, 10.6], [8.6, 18.2, 6.6, 5.2, 12.4], [-2.0, 21.4, 7.6, 5.6, 15.4]];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 184;
    let mut rng = Rng::new(seed as u64);
    let walls = vec![
        wall_shell(cfg, &mut rng, seed),
        spring(cfg, seed),
        overflow(cfg),
        interior(cfg, &mut Rng::new((seed + 3) as u64)),
        macaque(cfg, [8.6, 6.6], 1.0, 14.0, true, 4),
        macaque(cfg, [3.0, 5.4], 0.7, -24.0, false, 9),
    ];
    Ok(Built { pieces: vec![("walls", union(&walls)), ("roof", roof(cfg, seed))], info: Vec::new() })
}

/// Polygon in face coordinates (x, z) extruded from y0 to y1.
fn wedge(poly: &[[f64; 2]], y0: f64, y1: f64) -> Manifold {
    let a = poly
        .iter()
        .copied()
        .zip([poly[1..].to_vec(), poly[..1].to_vec()].concat())
        .map(|(p, q)| p[0] * q[1] - q[0] * p[1])
        .sum::<f64>();
    let m = Manifold::extrude(
        &section(&(if a > 0.0 { poly.to_vec() } else { poly.iter().rev().cloned().collect::<Vec<_>>() })),
        y1 - y0,
    );
    m.rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Jambs of alternating long and short stones, eight voussoirs and a proud keystone, each its own block; face-local.
fn door_arch(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (r, zs) = (DOOR.w / 2.0, FLOOR + DOOR.h - DOOR.w / 2.0);
    let g = cfg.pick(0.22, 0.3);
    // bed behind the joints
    let mut parts = vec![&bx(-r - 4.4, r + 4.4, -0.35, 0.3, 0.0, zs) - &bx(-r, r, -1.0, 1.0, FLOOR, 60.0)];
    parts.push(
        &(&cyl_y(0.0, zs, r + 3.0, -0.35, 0.3, cfg.seg(48)) - &cyl_y(0.0, zs, r, -2.0, 2.0, cfg.seg(48)))
            - &bx(-20.0, 20.0, -2.0, 2.0, zs - 20.0, zs),
    );
    let n = 6;
    let ch = zs / n as f64;
    for i in 0..n {
        for s in [-1, 1] {
            let w = (if (i + i64::from(s > 0)).rem_euclid(2) != 0 { 4.4 } else { 2.9 }) + rng.uniform(-0.2, 0.2);
            let [xa, xb] = minmax(s as f64 * r, s as f64 * (r + w));
            parts.push(stone(xa, xb, i as f64 * ch + g, (i as f64 + 1.0) * ch - g, rng.uniform(1.0, 1.35), 0.3));
        }
    }
    let n = 9;
    for i in 0..n {
        let [a0, a1] = [0.0, 1.0].map(|k| PI * (i as f64 + k) / n as f64);
        let key = i == n / 2;
        let (ro, p) = (r + (if key { 2.85 } else { rng.uniform(2.3, 2.7) }), if key { 2.1 } else { rng.uniform(1.0, 1.4) });
        let ring = |rad: f64, inset: f64| -> Vec<[f64; 2]> {
            let da = inset / rad;
            linspace(a0 + da, a1 - da, 5).map(|a| [rad * a.cos(), zs + rad * a.sin()]).collect::<Vec<_>>()
        };
        let lo = wedge(&[ring(r, g), ring(ro, g).iter().rev().cloned().collect::<Vec<_>>()].concat(), -p + 0.35, 0.3);
        let hi = wedge(
            &[ring(r + 0.3, g + 0.35), ring(ro - 0.35, g + 0.35).iter().rev().cloned().collect::<Vec<_>>()].concat(),
            -p,
            -p + 0.02,
        );
        parts.push(&hull(&[lo, hi]) - &cyl_y(0.0, zs, r, -5.0, 5.0, cfg.seg(96)));
    }
    union(&parts)
}

fn ell(cfg: &Cfg, c: V3, r: [f64; 3]) -> Manifold {
    at(&sphere(1.0, cfg.seg(28)).scale(r[0], r[1], r[2]), c)
}

/// Iron wall lantern on a bracket, face-local; its foot tapers into the wall and prints without support.
fn lantern(cfg: &Cfg, x: f64, z: f64) -> Manifold {
    let c = -1.5;
    let cage = hull(&[bx(x - 1.3, x + 1.3, c - 1.1, c + 1.1, z, z + 3.4), bx(x - 0.5, x + 0.5, -0.2, 0.2, z - 2.6, z - 2.5)]);
    let panes = vec![
        bx(x - 0.8, x + 0.8, c - 2.0, c - 0.75, z + 0.7, z + 2.8),
        bx(x - 2.0, x - 0.95, c - 0.6, c + 0.6, z + 0.7, z + 2.8),
        bx(x + 0.95, x + 2.0, c - 0.6, c + 0.6, z + 0.7, z + 2.8),
    ];
    let flame = ell(cfg, v(x, c - 0.75, z + 1.6), [0.45, 0.35, 0.85]);
    let hood =
        hull(&[bx(x - 1.7, x + 1.7, c - 1.0, 0.2, z + 3.3, z + 3.8), bx(x - 0.5, x + 0.5, c - 0.4, 0.2, z + 5.2, z + 5.3)]);
    union(&[diff(&cage, &panes), flame, hood])
}

fn wall_shell(cfg: &Cfg, rng: &mut Rng, seed: i64) -> Manifold {
    let s = shell(W, DP, HW, T, FLOOR, 0.0);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    for (i, (face, l)) in [("front", W), ("right", DP), ("back", W), ("left", DP)].into_iter().enumerate() {
        let mut tex =
            drystone_texture(l, 0.0, HW, rng, (i % 2) as i64, true, seed + 11, 9.0, 5.5, 0.5, [0.3, 0.8], [2.2, 4.4], [3.5, 9.0]);
        let inner = drystone_texture(
            l - 2.0 * T,
            FLOOR - 0.2,
            HW - 3.5,
            rng,
            0,
            false,
            0,
            9.0,
            5.5,
            0.5,
            [0.25, 0.6],
            [2.4, 4.6],
            [3.5, 9.0],
        );
        let [ow, od] = if matches!(face, "front" | "back") { [0.0, -2.0 * YI] } else { [-2.0 * XI, 0.0] };
        let mut inner = on_face(
            &inner,
            match face {
                "front" => "back",
                "back" => "front",
                "left" => "right",
                "right" => "left",
                _ => unreachable!(),
            },
            if ow != 0.0 { 2.0 * -XI } else { 0.0 },
            if od != 0.0 { 2.0 * -YI } else { 0.0 },
        );
        if face == "front" {
            let r = DOOR.w / 2.0;
            let zs = FLOOR + DOOR.h - r;
            tex = diff(
                &tex,
                &[
                    bx(-r - 4.6, r + 4.6, -4.0, 0.5, -1.0, zs),
                    cyl_y(0.0, zs, r + 3.5, -4.0, 0.5, cfg.seg(48)),
                    bx(-2.3, 2.3, -4.0, 0.5, zs, HW - 0.6),
                    bx(-13.6, -10.4, -4.0, 0.1, 19.0, 29.0),
                    bx(10.4, 13.6, -4.0, 0.1, 19.0, 29.0),
                ],
            );
            for m in [door_arch(cfg, rng), lantern(cfg, -13.4, 21.0), lantern(cfg, 13.4, 21.0)] {
                adds.push(on_face(&m, face, W, DP));
            }
            cuts.push(on_face(&opening_cut(cfg, &DOOR, T), face, W, DP));
            inner = diff(&inner, &[bx(-r - 1.2, r + 1.2, -YI - 1.0, -YI + 3.0, 0.0, HW)]);
        }
        if matches!(face, "left" | "right") {
            tex = diff(&tex, &[bx(-6.7, 6.7, -3.0, 0.5, 16.0, 29.4)]);
            adds.push(on_face(&drystone_window(cfg, &WIN, T), face, W, DP));
            cuts.push(on_face(&opening_cut(cfg, &WIN, T), face, W, DP));
            let sx = if face == "right" { 1 } else { -1 };
            let [xa, xb] = minmax(sx as f64 * (XI - 2.0), sx as f64 * (XI + 0.1));
            inner = diff(&inner, &[bx(xa - 0.5, xb + 0.5, -3.4, 3.4, WIN.z0 - 0.4, WIN.z0 + WIN.h + 0.4)]);
            let sill = [WIN.z0 - 1.6, WIN.z0 + WIN.h].into_iter().map(|z| bx(xa, xb, -4.4, 4.4, z, z + 1.6)).collect::<Vec<_>>();
            inner = &diff(&inner, &sill)
                + &(&(&union(&sill) ^ &bx(-XI - 0.1, XI + 0.1, -9.0, 9.0, 0.0, 40.0))
                    ^ &bx(
                        minmax(sx as f64 * (XI - 0.9), sx as f64 * (XI + 0.1))[0],
                        minmax(sx as f64 * (XI - 0.9), sx as f64 * (XI + 0.1))[1],
                        -9.0,
                        9.0,
                        0.0,
                        40.0,
                    ));
        }
        adds.extend([on_face(&tex, face, W, DP), inner]);
    }
    let mut body = union(&[vec![diff(&s, &cuts)], adds].concat());
    // stones near the wall head stay clear of the roof's eaves, which fall away from the wall top (#1649)
    for sx in [-1.0, 1.0] {
        body = &body
            - &prism_on(
                &[[sx * 21.99, HW - 0.15], [sx * 21.99, HW + 2.0], [sx * 26.0, HW + 2.0], [sx * 26.0, HW - 4.2]],
                -40.0,
                40.0,
                M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)]),
                V3::splat(0.0),
            );
    }
    // doorstep, worn hollow in the middle
    let step = hull(&[
        bx(-8.6, 8.6, -DP / 2.0 - 2.9, -DP / 2.0 + 0.2, 0.0, 1.0),
        bx(-8.2, 8.2, -DP / 2.0 - 2.5, -DP / 2.0 + 0.2, 1.0, 1.5),
    ]);
    let step = &step - &cyl_y(0.0, 1.5 + 17.5, 18.0, -DP / 2.0 - 5.0, -DP / 2.0 + 0.05, cfg.seg(160));
    &(&body + &step) - &floor_flags(W, DP, FLOOR, rng, T, 5.0)
}

/// y of the crag's face beside the spring at height z.
fn face_y(z: f64) -> f64 {
    23.8 + 0.17 * z
}

/// The crag with the spring, the terraces and the bath as one field.
fn spring(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new((seed + 5) as u64);
    let (xi, floor, zw, zk) = (XI, FLOOR, ZW, ZK);
    let (px, py0, xs, zs) = (PX, PY0, XS, ZS);
    let (fy, basins) = (face_y(ZS), BASINS);
    use crate::sdf::Prim;
    /// Bedded rock on one face: blocks that stand in or out by their own amount.
    struct Bedding {
        warp: Noise2,
        tilt: f64,
        edges: Vec<f64>,
        joints: Vec<(Vec<f64>, Vec<f64>)>,
        w: f64,
    }
    impl Bedding {
        fn new(rng: &mut Rng, seed: u64, tilt: f64, bed: (f64, f64), block: (f64, f64), w: f64) -> Bedding {
            fn edges(from: f64, steps: &[f64]) -> Vec<f64> {
                let mut e = vec![from];
                steps.iter().for_each(|s| e.push(e[e.len() - 1] + s));
                e
            }
            let beds = edges(-8.0, &rng.uniforms(bed.0, bed.1, 18));
            let joints = (1..beds.len()).map(|_| {
                let from = -24.0 - rng.uniform(0.0, 4.0);
                let at = edges(from, &rng.uniforms(block.0, block.1, 18));
                let (off, all) = (rng.uniforms(-1.0, 1.0, at.len()), rng.uniform(-0.3, 0.3));
                (at, off.iter().map(|o| o + all).collect())
            });
            let joints = joints.collect();
            Bedding { warp: Noise2::new(13.0, seed), tilt, edges: beds, joints, w }
        }
        /// How far the block at (x, z) stands out, and the depth (0 to 1) of the joint there.
        fn at(&self, x: f64, z: f64) -> (f64, f64) {
            let cell = |e: &[f64], t: f64| (e.partition_point(|&q| q < t).max(1) - 1).min(e.len() - 2);
            let zz = z + 1.2 * self.warp.at(x, 0.0) + self.tilt * x;
            let lay = cell(&self.edges, zz);
            let dz = (zz - self.edges[lay]).min(self.edges[lay + 1] - zz);
            let (joints, off) = &self.joints[lay];
            let i = cell(joints, x);
            let gap = (x - joints[i]).min(joints[i + 1] - x);
            (off[i], (1.0 - dz / self.w).clamp(0.0, 1.0).max(0.85 * (1.0 - gap / self.w).clamp(0.0, 1.0)))
        }
    }
    /// Signed distance (roughly, mm) to a basin's lobed outline, and the angle round it.
    fn basin(p: V3, [cx, cy, rx, ry, _]: [f64; 5], k: f64) -> (f64, f64) {
        let (dx, dy) = ((p[0] - cx) / rx, (p[1] - cy) / ry);
        let a = dy.atan2(dx);
        let q = dx.hypot(dy) / (1.0 + 0.06 * (3.0 * a + 1.9 * k).sin() + 0.035 * (5.0 * a + k).sin());
        ((q - 1.0) * rx.min(ry), a)
    }

    let seed = seed as u64;
    let mut f = Field::new(v(-xi - 0.3, -12.8, floor - 0.6), v(xi + 0.3, 38.0, 31.0), cfg.vox(cfg.pick(0.23, 0.28)));
    let (small, large) = (Noise3::new(1.6, seed + 1), Noise3::new(4.2, seed + 2));
    let front = Bedding::new(&mut rng, seed + 3, 0.15, (2.0, 6.4), (4.0, 13.0), cfg.pick(0.45, 0.6));
    let rear = Bedding::new(&mut rng, seed + 7, 0.32, (3.4, 6.4), (6.0, 15.0), cfg.pick(0.45, 0.6));
    let (crest, chop, drops) = (Noise2::new(5.0, seed + 4), Noise2::new(2.6, 5), Noise3::new(1.1, seed + 6));
    let cleft = Ellipsoid(v(xs, fy - 0.4, zs), v(2.9, 3.2, 3.4), rot(0.0, 12.0, 0.0));
    // boulders and rubble where the rock meets the walls
    let rubble =
        [(-17.4, 21.0, 3.0), (17.6, 22.6, 2.9), (-18.0, 15.6, 2.2), (18.0, 16.6, 2.3), (17.8, 11.8, 1.5), (-18.0, 11.0, 1.4)]
            .map(|(x, y, r)| Ellipsoid(v(x, y, floor + 0.4 * r), v(r, r * 0.95, 1.25 * r), M3::ID));
    let (lam, amp) = (cfg.pick(2.0, 2.8), cfg.pick(0.17, 0.22));
    let (pleat, fluting, lip) = (cfg.pick(1.7, 2.6), cfg.pick(0.36, 0.42), cfg.pick(0.72, 0.85));
    let (pitch, streaks) = (cfg.pick(1.15, 1.7), cfg.pick(0.22, 0.26));
    let zb = basins[basins.len() - 1][4];
    f.map(|p, _| {
        let [x, y, z] = p.0;
        let fine = 0.22 * small.at(p) + 0.45 * large.at(p);
        let ((o0, c0), (o1, c1)) = (front.at(x, z), rear.at(x, z));
        // crag: battered front face, a crest highest over the spring, and a back that swells out through the wall
        let top = 29.0 - 0.018 * (x - xs).powi(2) + 1.5 * crest.at(x, y);
        let face = 23.8 + 0.17 * z - 0.010 * (x - xs).powi(2);
        let back = 37.2 - 4.0 * (((x + 1.0 - 0.15 * z).abs() / 17.5).powi(4) + (z.max(0.0) / (27.0 - 0.35 * x)).powi(5));
        let back = (back + 0.6 * o1 + 1.5 * fine - 0.9 * c1).min(37.8);
        let rock = smax(face - y - 0.95 * o0 - 1.5 * fine + 0.75 * c0, y - back, 0.6);
        let rock = smax(rock, 0.8 * (z - (top + 0.6 * o0).min(31.0)), 0.8);
        let rock = smax(rock, -(cleft.at(p) + 0.5 * fine), 0.5);
        let mut d = rubble.iter().fold(rock, |d, r| smin(d, r.at(p) - 0.8 * fine, 0.3));
        // the bath: water with rings running out from the foot of the terraces
        let r = (x - 1.0).hypot(y - 9.5);
        let wave = amp * (2.0 * PI * (r - 0.3 * (0.7 * x).sin()) / lam).sin() * (-r / 13.0).exp() + 0.07 * chop.at(x, y);
        d = d.min((0.9 * (z - zw - wave)).max(x.abs() - px).max(py0 - y).max(y - 24.0));
        // terraces, lowest first: each a column of dripstone that spreads downwards, a rolled rim, still water inside
        for (k, &b) in basins.iter().enumerate() {
            let (k, zt) = (k as f64, b[4]);
            let (q, a) = basin(p, b, k);
            let nf = ((b[2] + b[3]) * PI / pleat).round();
            let low = ((zt - z) / 1.6).clamp(0.0, 1.0);
            let folds = (nf * a + 0.9 * (4.0 * a + k).sin()).cos();
            let sag = 0.55 * (1.15 * (zt - z) + 1.4 * (3.0 * a + k).sin()).sin() * low; // curtains step out as they fall
            let col = (q - 0.17 * (zt - z) - fluting * folds * low - 0.5 * sag - 0.3 * fine).max(z - zt);
            let rim = q.hypot(0.9 * (z - zt + 0.15)) - lip - 0.07 * folds;
            d = smin(d, smin(col, rim, 0.5), 0.25);
            let rr = (x - b[0] - 0.3 * b[2]).hypot(y - b[1] - 0.4 * b[3]);
            let still = zt - 0.45 + 0.6 * amp * (2.0 * PI * rr / (0.85 * lam)).sin() * (-rr / 5.0).exp();
            d = smax(d, -(q + 0.55).max(still - z).max(z - zt - 4.0), 0.2);
        }
        // the spring: a sheet from the cleft into the top basin, streaked, standing on the rock behind it
        let t = ((zs - 1.0 - z) / (zs - 1.0 - zb)).clamp(0.0, 1.0);
        let xw = x + 0.4 * (0.5 * z).sin();
        let streak = streaks * (2.0 * PI * xw / pitch + 1.5 * (0.4 * z).sin()).sin() + 0.3 * drops.at(v(xw / 0.7, 0.0, z / 5.0));
        let sheet = smax(fy - 1.2 - 3.0 * t.sqrt() - y - streak, (x - xs).abs() - 1.8 - 0.9 * t, 0.6);
        let sheet = smax(sheet, (z - zs + 1.0 - 0.1 * (3.0 * y).sin()).max(y - fy - 4.0), 0.4);
        smin(d, sheet.max(zb - 1.5 - z), 0.2)
    });
    let mut ops = Vec::new();
    for _ in 0..22 {
        // foam at the plunge
        let s = rng.uniform(0.6, 1.05);
        let c = v(xs + rng.uniform(-2.7, 2.7), fy - 4.4 + rng.uniform(-0.7, 0.6), zb - 0.3 + rng.uniform(-0.2, 0.4));
        ops.push(add(Ellipsoid(c, v(s, s, 0.85 * s), M3::ID), 0.15));
    }
    // spill tongues over the rims, from each basin into the next one down
    for (a, b) in [
        (v(-7.0, 18.9, 15.1), v(-8.4, 17.6, 10.4)),
        (v(4.0, 18.2, 15.1), v(5.4, 17.2, 12.2)),
        (v(4.6, 14.6, 12.2), v(3.4, 13.6, 8.4)),
        (v(-6.0, 13.8, 10.4), v(-4.2, 12.0, 5.8)),
        (v(0.4, 10.0, 8.4), v(0.2, 8.0, 5.8)),
        (v(11.4, 13.4, 12.2), v(11.9, 11.2, 5.8)),
    ] {
        let e = v(a[1] - b[1], b[0] - a[0], 0.0) / (b[0] - a[0]).hypot(b[1] - a[1]);
        for o in [-1.1, 0.0, 1.1] {
            let (lo, hi) = (b + e * (o * 1.2), a + e * o - v(0.0, 0.0, 0.15 * f64::abs(o)));
            let mid = v(0.35 * hi[0] + 0.65 * lo[0], 0.35 * hi[1] + 0.65 * lo[1], hi[2] - 0.35 * (hi[2] - lo[2]));
            ops.push(add(Cone(hi, mid, 0.55, 0.65), 0.35));
            ops.push(add(Cone(mid, lo, 0.65, 0.8), 0.35));
        }
    }
    // kerb: two courses of fitted stones round the bath, broken joints, worn edges
    let path = [((-px, 14.0), (-px, py0)), ((-px, py0), (px, py0)), ((px, py0), (px, 14.0))];
    for (course, (za, zb, wd)) in [(floor - 0.5, floor + 2.7, 1.45), (floor + 2.5, zk, 1.7)].into_iter().enumerate() {
        for ((ax, ay), (bx, by)) in path {
            let (l, ang) = ((bx - ax).hypot(by - ay), (by - ay).atan2(bx - ax).to_degrees());
            let n = ((l / 4.4).round() as usize).max(3) + course;
            let over = if ay == by { 1.2 } else { 0.0 };
            let mut cuts: Vec<f64> = linspace(-over, l + over, n + 1).collect();
            for (c, o) in cuts[1..n].iter_mut().zip(rng.uniforms(-0.7, 0.7, n - 1)) {
                *c += o;
            }
            for c in cuts.windows(2) {
                let (m, h) = ((c[0] + c[1]) / 2.0 / l, (c[1] - c[0]) / 2.0 - 0.12);
                let zt = zb + if course > 0 { rng.uniform(-0.25, 0.3) } else { 0.0 };
                let half = v(h, wd + rng.uniform(-0.12, 0.12), (zt - za) / 2.0);
                let turn = rot(0.0, rng.uniform(-1.5, 1.5), ang + rng.uniform(-2.0, 2.0));
                ops.push(add(Cuboid(v(ax + (bx - ax) * m, ay + (by - ay) * m, (za + zt) / 2.0), half, 0.55, turn), 0.0));
            }
        }
    }
    // the step, two slabs
    ops.push(add(Cuboid(v(-2.85, py0 - 3.3, floor + 1.0), v(2.55, 1.9, 1.6), 0.45, M3::ID), 0.0));
    ops.push(add(Cuboid(v(2.8, py0 - 3.3, floor + 1.0), v(2.8, 1.9, 1.5), 0.45, M3::ID), 0.0));
    ops.push(sub(Ellipsoid(v(0.0, py0 - 3.3, floor + 4.85), v(4.6, 2.4, 2.6), M3::ID), 0.4));
    f.apply_ops(&ops);
    f.map(|p, d| d.max(p[0].abs() - xi - 0.15).max(floor - 0.4 - p[2]));
    f.fill_voids();
    solid(f).simplify(0.012)
}

/// Outside, right: a stone spout through the wall and the flowstone its hot water has laid down below it.
fn overflow(cfg: &Cfg) -> Manifold {
    let (yc, zc, x0) = (-13.0, 10.5, W / 2.0);
    let mut f = Field::new(v(x0 - 0.6, yc - 8.5, -0.6), v(x0 + 3.4, yc + 8.5, zc + 3.0), cfg.vox(cfg.pick(0.2, 0.26)));
    let flute = cfg.pick(0.24, 0.28);
    f.map(|p, _| {
        let [x, y, z] = p.0;
        let (u, fall) = (y - yc, ((zc - z) / zc).clamp(0.0, 1.0));
        let half = 1.2 + 5.4 * fall.powf(1.5);
        let (a, foot) = ((u / half).clamp(-1.0, 1.0), (4.0 * fall).min(1.0));
        let swell = (0.95 + 1.45 * fall.powf(1.3)) * (1.0 - a * a).max(0.0).sqrt();
        let out = swell + 0.42 * (1.7 * (zc - z) + 0.9 * (3.0 * a).cos()).sin() * foot;
        let fl = flute * (2.0 * PI * a * 2.5 + 0.6 * z.sin()).cos();
        let d = (x - x0 - 0.75 * out - 0.45 - fl * foot).max(u.abs() - half).max(z - zc);
        (0.8 * d).max(-z).max(x - x0 - 2.9)
    });
    f.apply_ops(&[
        add(Cuboid(v(x0 + 0.6, yc, zc + 0.4), v(1.5, 1.7, 1.3), 0.4, M3::ID), 0.2),
        sub(Cone(v(x0 + 0.2, yc, zc + 1.7), v(x0 + 3.0, yc, zc + 1.2), 0.75, 0.75), 0.15),
    ]);
    f.map(|p, d| d.max(-p[2]).max(x0 - 0.4 - p[0]));
    f.fill_voids();
    solid(f).simplify(0.01)
}

/// Heavy door curtain on a rod inside the doorway, drawn aside and tied back.
fn curtain(cfg: &Cfg) -> Manifold {
    let (y, zr) = (-YI + 1.1, FLOOR + 29.4);
    let mut parts = vec![cyl_x(y, zr, cfg.pick(0.55, 0.7), -10.4, 10.4, 20)];
    for x in [-10.2, 10.2] {
        parts.push(bx(x - 0.7, x + 0.7, -YI - 0.1, y + 0.6, zr - 0.8, zr + 0.8));
    }
    let n = 5;
    for i in 0..n {
        let (x0, xm, x1) = (-9.2 + 1.1 * i as f64, -9.6 + 0.62 * i as f64, -9.6 + 1.0 * i as f64);
        let dy = 0.35 * modulo(i as f64, 2.0);
        parts.push(chain(
            &[
                v(x0, y + dy, zr),
                v(0.6 * x0 + 0.4 * xm, y + dy, FLOOR + 22.0),
                v(xm, y + dy, FLOOR + 14.0),
                v(0.5 * (xm + x1), y + dy + 0.2, FLOOR + 7.0),
                v(x1, y + dy, FLOOR + 0.6),
            ],
            &[0.68, 0.72, 0.6, 0.78, 0.85],
            cfg.seg(18),
        ));
        parts.push(cyl_x(y, zr, 0.95, x0 - 0.4, x0 + 0.4, 20));
    }
    parts.push(chain(
        &[v(-10.4, y + 0.3, FLOOR + 14.3), v(-8.4, y + 1.1, FLOOR + 13.8), v(-6.6, y + 0.4, FLOOR + 14.2)],
        &[cfg.pick(0.5, 0.6)],
        16,
    ));
    parts.push(bx(-10.6, -6.4, -YI - 0.1, y + 0.2, FLOOR + 13.5, FLOOR + 14.9));
    union(&parts)
}

/// A plume of steam as a field: three strands wound into one swelling column that sways, leans with the draught
/// and thins out to a hooked tip.
fn steam(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, seed: i64, r: f64, drift: [f64; 2]) -> Manifold {
    let ph = seed as f64 * 1.7;
    let m = 2.4 * r + 0.4 * h;
    let mut f = Field::new(v(-m, -m, -0.6), v(m, m, h + 1.0), cfg.vox(cfg.pick(0.17, 0.22)));
    let thin = cfg.pick(0.36, 0.5);
    f.map(|p, _| {
        let u = (p[2] / h).clamp(0.0, 1.0);
        let sway = 0.55 * r * (1.25 * PI * u).sin() + 0.5 * r * (5.2 * u + ph).sin() * u;
        let lean = sway + 0.30 * h * u.powf(2.2);
        let dx = p[0] - drift[0] * lean - 0.35 * r * (4.4 * u + ph).sin() * u;
        let dy = p[1] - drift[1] * lean - 0.35 * r * (4.4 * u + ph).cos() * u;
        let swell = (PI * (1.25 * u + 0.05).clamp(0.0, 1.0)).sin().max(0.0).powf(1.3);
        let radius = r * (0.62 + 0.62 * swell) * (1.0 - u).powf(0.45) + if u < 1.0 { thin } else { 0.0 };
        let a = dy.atan2(dx) - 5.4 * u - ph;
        let lobe = (1.5 * a).cos().abs().powf(0.8);
        ((dx.hypot(dy) - radius * (0.70 + 0.36 * lobe)) * 0.72).max(-0.4 - p[2]).max(p[2] - h)
    });
    f.fill_voids();
    at(&solid(f).simplify(0.01), v(x, y, z))
}

/// Round floor grate with a dressed kerb of eight stones and steam coming through it.
fn grate(cfg: &Cfg, x: f64, y: f64, h: f64, seed: i64) -> Manifold {
    let ring = &cone(x, y, FLOOR - 0.2, 3.1, 2.9, 1.15, cfg.seg(48)) - &cyl(x, y, FLOOR - 1.0, 1.9, 4.0, cfg.seg(40));
    let g = cfg.pick(0.15, 0.25);
    let ring = diff(
        &ring,
        &(0..8)
            .map(|k| bx(-g, g, 1.5, 4.0, FLOOR + 0.35, FLOOR + 2.0).rotate(0.0, 0.0, 45.0 * k as f64 + 20.0).translate(x, y, 0.0))
            .collect::<Vec<_>>(),
    );
    let b = cfg.pick(0.35, 0.5);
    let bars = [-1.25, 0.0, 1.25]
        .into_iter()
        .map(|o| bx(x - 2.1, x + 2.1, y + o - b, y + o + b, FLOOR - 0.2, FLOOR + 0.7))
        .collect::<Vec<_>>();
    union(&[vec![ring], bars, vec![steam(cfg, x, y, FLOOR + 0.6, h, seed, 1.45, [-0.25 * sign(x), 0.5])]].concat())
}

/// Thick, slightly uneven slab on two rough blocks against the side wall s.
fn bench(s: f64, y0: f64, y1: f64) -> (Manifold, f64) {
    let [xa, xb] = minmax(s * (XI + 0.1), s * (XI - 4.0));
    let zt = FLOOR + 5.2;
    let slab = hull(&[bx(xa, xb, y0 + 0.2, y1, zt - 1.3, zt - 0.3), bx(xa + 0.25, xb - 0.25, y0 + 0.5, y1 - 0.4, zt - 1.6, zt)]);
    let legs = [y0 + 2.4, y1 - 2.4]
        .into_iter()
        .map(|y| {
            hull(&[
                bx(xa, xb, y - 1.3, y + 1.3, FLOOR - 0.2, FLOOR + 1.2),
                bx(xa + 0.5, xb - 0.5, y - 1.0, y + 1.0, zt - 1.7, zt - 1.2),
            ])
        })
        .collect::<Vec<_>>();
    (union(&[vec![slab], legs].concat()), zt)
}

/// Stack of folded towels, each a rounded fold open on one side.
fn towels(cfg: &Cfg, x: f64, y: f64, z: f64, n: i64, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let h = 0.95;
    for i in 0..n {
        let (w, l) = (1.75 - 0.08 * i as f64, 1.35 - 0.05 * i as f64);
        let mut fold = hull(&[cyl_y(-w + h / 2.0, h / 2.0, h / 2.0, -l, l, cfg.seg(20)), bx(w - 0.3, w, -l, l, 0.0, h)]);
        if !cfg.fdm {
            fold = &fold
                - &(&bx(-w + h * 0.6, w + 1.0, -l - 1.0, l + 1.0, h / 2.0 - 0.12, h / 2.0 + 0.12)
                    - &bx(-w, w - 0.35, -l + 0.35, l - 0.35, 0.0, h));
        }
        out.push(fold.rotate(0.0, 0.0, rng.uniform(-9.0, 9.0)).translate(x, y, z - 0.08 + i as f64 * (h - 0.06)));
    }
    union(&out)
}

/// Dwarf's iron cap on the bench: riveted brow band, crest and nose guard, cheek plates.
fn helmet(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let dome = &ell(cfg, v(x, y, z + 1.3), [1.9, 2.1, 2.3]) ^ &bx(-60.0, 60.0, -60.0, 60.0, z + 1.2, z + 9.0);
    let band = cyl(x, y, z - 0.1, 2.15, 1.7, cfg.seg(48));
    let crest = &cyl_x(0.0, 0.0, 1.0, -0.35, 0.35, cfg.seg(48)).scale(cfg.pick(1.0, 1.5), 2.35, 2.55).translate(x, y, z + 1.3)
        ^ &bx(-60.0, 60.0, -60.0, 60.0, z + 1.0, z + 9.0);
    let nose = bx(x - 0.45, x + 0.45, y - 2.5, y - 1.8, z - 0.1, z + 1.8);
    let rivets = arange(0.0, 6.28, PI / 5.0)
        .into_iter()
        .map(|x| x + 0.3)
        .map(|a| ell(cfg, v(x + 2.15 * a.cos(), y + 2.15 * a.sin(), z + 0.85), [0.32, 0.32, 0.32]))
        .collect::<Vec<_>>();
    let horns = [-1.0, 1.0]
        .into_iter()
        .map(|q| {
            chain(
                &[v(x + q * 1.7, y, z + 1.7), v(x + q * 2.7, y, z + 2.1), v(x + q * 3.0, y, z + 3.4)],
                &[0.75, 0.65, cfg.pick(0.35, 0.5)],
                16,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![dome, band, crest, nose], rivets, horns].concat())
}

/// Double-bitted axe leaning on side wall s, head up.
fn axe(cfg: &Cfg, y: f64, s: f64) -> Manifold {
    let (a, b) = (v(s * (XI - 2.2), y, FLOOR - 0.1), v(s * (XI - 0.55), y + 0.8, FLOOR + 17.5));
    let haft = rod(a, b, cfg.r_haft(0.55), 16);
    let c = a + (b - a) * 0.87;
    let t = cfg.pick(0.45, 0.6);
    let mut parts = vec![haft, ell(cfg, b, [0.75, 0.75, 0.75]), at(&bx(-0.85, 0.85, -0.9, 0.9, -1.3, 1.3), c)];
    for q in [-1.0, 1.0] {
        let blade = hull(
            &[
                vec![bx(-0.8, 0.8, -0.1, 0.1, -1.0, 1.0)],
                linspace(-2.7, 2.7, 9)
                    .map(|h| bx(-t / 2.0 - 0.05, t / 2.0 + 0.05, -0.1, 0.1, -0.1, 0.1).translate(0.0, q * (3.5 - 0.1 * h * h), h))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
        let blade =
            diff(&blade, &[-2.75, 2.75].into_iter().map(|z| cyl_x(q * 1.75, z, 1.2, -3.0, 3.0, cfg.seg(48))).collect::<Vec<_>>());
        parts.push(at(&blade, c));
    }
    for k in 0..3 {
        let g = a + (b - a) * (0.18 + 0.05 * k as f64);
        parts.push(ell(cfg, g, [0.75, 0.75, 0.4]));
    }
    union(&parts)
}

/// Bath robe hanging by its collar from a peg on side wall s: pleats that spread towards the hem, a belt.
fn robe(cfg: &Cfg, x: f64, y: f64, zr: f64, s: f64, l: f64, rng: &mut Rng) -> Manifold {
    let mut parts: Vec<Manifold> = Vec::new();
    let n = 5;
    for i in 0..n {
        let u_ = (i as f64 - (n as f64 - 1.0) / 2.0) / ((n as f64 - 1.0) / 2.0);
        let (top, low) = (
            v(x - s * 0.55, y + 0.75 * u_, zr - 0.4),
            v(
                x - s * (0.5 + 0.25 * modulo(i as f64, 2.0)),
                y + 2.0 * u_ + rng.uniform(-0.15, 0.15),
                zr - l + 0.35 * u_.abs() + rng.uniform(0.0, 0.4),
            ),
        );
        parts.push(chain(&[top, top * 0.55 + low * 0.45, low], &[0.6, 0.66, 0.74], cfg.seg(18)));
    }
    // sleeves
    for q in [-1.0, 1.0] {
        parts.push(chain(
            &[
                v(x - s * 0.7, y + q * 1.0, zr - 0.7),
                v(x - s * 1.0, y + q * 1.75, zr - 3.2),
                v(x - s * 1.1, y + q * 1.8, zr - 5.0),
            ],
            &[0.6, 0.66, 0.78],
            cfg.seg(18),
        ));
    }
    parts.push(chain(
        &[v(x - s * 1.35, y - 1.3, zr - 5.3), v(x - s * 1.45, y, zr - 5.6), v(x - s * 1.35, y + 1.3, zr - 5.3)],
        &[cfg.pick(0.4, 0.55)],
        14,
    ));
    parts.push(rod(v(x, y, zr - 0.1), v(x - s * 2.1, y, zr + 0.5), cfg.r_haft(0.5), 14));
    parts.push(ell(cfg, v(x - s * 1.0, y, zr + 0.1), [0.75, 0.9, 0.5]));
    union(&parts)
}

/// Staved bucket with two hoops and a bail lying on its rim.
fn staved(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let w = cfg.fdm_min(0.75, 1.1);
    let b = cone(x, y, z - 0.2, r * 0.86, r, h + 0.2, cfg.seg(48));
    let n = 12;
    let b = diff(
        &b,
        &(0..n)
            .map(|k| {
                bx(-0.13, 0.13, r * 0.86 - cfg.pick(0.05, -0.1), r + 1.0, 0.2, h + 1.0)
                    .rotate(0.0, 0.0, 360.0 * k as f64 / n as f64)
                    .translate(x, y, z)
            })
            .collect::<Vec<_>>(),
    );
    let b = &b - &cyl(x, y, z + 0.72 * h, r - w, h, cfg.seg(40));
    let hoops = [0.18, 0.66]
        .into_iter()
        .map(|q| {
            &cyl(x, y, z + q * h, r * (0.86 + 0.14 * q) + 0.2, cfg.pick(0.5, 0.7), cfg.seg(48))
                - &cyl(x, y, z + q * h - 1.0, r * 0.8, 4.0, 24)
        })
        .collect::<Vec<_>>();
    union(&[vec![b], hoops.iter().map(|q| q - &cyl(x, y, z + 0.6, r - w, h, 32)).collect::<Vec<_>>()].concat())
}

fn interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut parts = vec![curtain(cfg), grate(cfg, -12.6, -28.2, 11.0, 3), grate(cfg, 12.6, -28.2, 9.0, 8)];
    let (lb, zt) = bench(-1.0, -24.0, -11.0);
    let (rb, _) = bench(1.0, -24.0, -11.0);
    parts.extend([
        lb,
        rb,
        towels(cfg, -17.5, -21.4, zt, 4, rng),
        towels(cfg, -17.4, -17.6, zt, 2, rng),
        helmet(cfg, 17.0, -20.6, zt),
    ]);
    // a tunic folded beside the helmet, its belt rolled on top
    parts.extend([
        towels(cfg, 17.6, -15.6, zt, 2, rng),
        &cyl(17.6, -15.6, zt + 1.6, 1.0, 1.0, 28) - &cyl(17.6, -15.6, zt + 2.1, 0.45, 2.0, 20),
    ]);
    parts.push(axe(cfg, -7.6, 1.0));
    // boots under the edge of the right bench
    for y in [-18.9, -16.6] {
        parts.push(
            &union(&[
                hull(&[
                    ell(cfg, v(14.0, y, FLOOR + 0.75), [1.2, 0.8, 0.85]),
                    ell(cfg, v(16.2, y, FLOOR + 0.75), [0.9, 0.75, 0.85]),
                ]),
                &cone(16.2, y, FLOOR + 0.3, 0.85, 0.98, 3.0, 24) - &cyl(16.2, y, FLOOR + 2.4, 0.5, 2.0, 20),
            ]) ^ &bx(-60.0, 60.0, -60.0, 60.0, FLOOR - 0.3, 60.0),
        );
    }
    // peg rail with robes on the left wall, over the walkway
    let zr = FLOOR + 17.5;
    parts.push(bx(-XI - 0.1, -XI + 0.9, -12.4, -4.6, zr - 0.8, zr + 0.8));
    for [y, l] in [[-10.6, 11.0], [-6.2, 9.6]] {
        parts.push(robe(cfg, -XI + 0.7, y, zr, -1.0, l, rng));
    }
    // wash place on the right walkway: stool, bucket, ladle on the kerb
    let mut st = vec![cyl(17.7, 1.6, FLOOR + 2.4, 1.6, 0.9, cfg.seg(36))];
    for a in [0.4, 2.5, 4.6] {
        st.push(rod(
            v(17.7 + 1.35 * f64::cos(a), 1.6 + 1.35 * f64::sin(a), FLOOR - 0.1),
            v(17.7 + 0.8 * f64::cos(a), 1.6 + 0.8 * f64::sin(a), FLOOR + 2.6),
            cfg.pick(0.45, 0.55),
            14,
        ));
    }
    parts.extend(st);
    parts.extend([staved(cfg, 17.8, 6.2, FLOOR, 1.7, 3.6), staved(cfg, -17.7, 4.4, FLOOR, 1.75, 3.0)]);
    let (lx, ly, lz) = (-13.6, -2.2, ZK + 0.35);
    parts.extend([
        &(&ell(cfg, v(lx, ly, lz + 0.35), [1.25, 1.25, 1.05]) - &ell(cfg, v(lx, ly, lz + 1.1), [0.8, 0.8, 0.75]))
            ^ &bx(-60.0, 60.0, -60.0, 60.0, lz - 1.0, lz + 1.0),
        rod(v(lx - 0.2, ly - 1.0, lz + 0.5), v(lx - 0.6, ly - 5.4, lz + 0.35), cfg.r_haft(0.45), 14),
    ]);
    union(&parts)
}

/// Snow macaque up to its chest in the water: heart-shaped bare face, eyes shut, thick ruff, arms folded in front.
fn macaque(cfg: &Cfg, at_: [f64; 2], s: f64, yaw: f64, towel: bool, seed: i64) -> Manifold {
    let [px, py] = at_;
    let zw = ZW;
    let ell = |c: V3, r: V3| Ellipsoid(c, r, M3::ID);
    let mut f = Field::new(v(-4.4, -4.6, -1.0), v(4.4, 4.2, 9.2), cfg.vox(0.16) / s.max(0.8));
    let mut fur = vec![
        add(ell(v(0.0, 0.6, 0.6), v(3.2, 2.7, 3.6)), 0.0),
        add(ell(v(0.0, 0.3, 3.2), v(2.5, 2.0, 1.6)), 0.8),
        add(ell(v(0.0, -0.1, 5.4), v(2.15, 1.95, 2.0)), 0.7),
        add(ell(v(-1.6, -0.3, 4.7), v(0.9, 1.0, 1.3)), 0.5),
        add(ell(v(1.6, -0.3, 4.7), v(0.9, 1.0, 1.3)), 0.5),
    ];
    for q in [-1.0, 1.0] {
        fur.push(add(Cone(v(q * 2.4, 0.2, 2.7), v(q * 2.7, -1.9, 0.9), 1.05, 0.85), 0.5));
        fur.push(add(Cone(v(q * 2.7, -1.9, 0.9), v(q * 0.5, -3.0, 0.75), 0.85, 0.62), 0.3));
    }
    f.apply_ops(&fur);
    let (noise, depth) = (Noise3::new(1.6, seed as u64), cfg.pick(0.13, 0.16));
    f.map(|p, d| {
        let (a, z) = (p[0].atan2(-p[1] - 0.2), p[2]);
        let lock =
            (13.0 * a + 2.2 * (1.7 * z).sin() + 1.5 * noise.at(p)).sin() * (0.6 + 0.4 * (2.3 * z + 3.0 * (2.0 * a).sin()).sin());
        d - depth * lock
    });
    let mut face = vec![
        sub(ell(v(0.0, -2.3, 5.4), v(1.6, 0.75, 1.6)), 0.15),
        add(ell(v(-0.5, -1.6, 5.65), v(0.9, 0.8, 0.85)), 0.1),
        add(ell(v(0.5, -1.6, 5.65), v(0.9, 0.8, 0.85)), 0.1),
        add(ell(v(0.0, -1.7, 5.0), v(1.0, 0.85, 1.0)), 0.3),
        add(ell(v(0.0, -2.3, 4.72), v(0.82, 0.72, 0.62)), 0.3),
        add(Cone(v(-0.8, -2.15, 6.15), v(0.8, -2.15, 6.15), 0.2, 0.2), 0.3),
    ];
    for q in [-1.0, 1.0] {
        face.push(add(ell(v(q * 0.56, -2.3, 5.62), v(0.4, 0.26, 0.3)), 0.06));
        face.push(add(ell(v(q * 2.05, -0.2, 5.6), v(0.35, 0.5, 0.6)), 0.1));
        if !cfg.fdm {
            face.push(sub(Cone(v(q * 0.24, -2.6, 5.52), v(q * 0.56, -2.62, 5.42), 0.13, 0.13), 0.03));
            face.push(sub(Cone(v(q * 0.56, -2.62, 5.42), v(q * 0.9, -2.45, 5.52), 0.13, 0.13), 0.03));
            face.push(sub(ell(v(q * 0.18, -3.0, 5.05), v(0.12, 0.2, 0.12)), 0.03));
        }
    }
    if !cfg.fdm {
        face.push(sub(Cone(v(-0.45, -2.88, 4.55), v(0.45, -2.88, 4.55), 0.12, 0.12), 0.03));
    }
    f.apply_ops(&face);
    if towel {
        let r = rot(4.0, 0.0, 8.0);
        f.apply_ops(&[
            add(Cuboid(v(0.0, -0.1, 7.25), v(1.75, 1.25, 0.42), 0.3, r), 0.1),
            add(Cuboid(v(0.05, -0.05, 7.85), v(1.65, 1.15, 0.4), 0.3, r), 0.0),
        ]);
    }
    f.map(|p, d| d.max(-0.8 - p[2]));
    f.fill_voids();
    let mut parts = vec![solid(f).simplify(0.008)];
    if !cfg.fdm {
        for (r, w, h) in [(4.7, 0.75 / s, 0.32), (6.1, 0.75 / s, 0.22)] {
            parts.push(&cyl(0.0, -0.4, -0.3, r, 0.3 + h, cfg.seg(48)) - &cyl(0.0, -0.4, -1.0, r - w, 3.0, cfg.seg(48)));
        }
    }
    crate::kits::village::at(&union(&parts).scale(s, s, s).rotate(0.0, 0.0, yaw), v(px, py, zw))
}

/// Bath sign for the front gable, face-local at z = 0: a round slab with three curls of steam over a bowl.
fn bathhouse_sign(cfg: &Cfg) -> Manifold {
    let rd = 5.0;
    let disc = &cyl_y(0.0, 0.0, rd, -1.1, 0.4, cfg.seg(72))
        + &(&cyl_y(0.0, 0.0, rd, -1.7, 0.4, cfg.seg(72)) - &cyl_y(0.0, 0.0, rd - 0.9, -3.0, 1.0, cfg.seg(72)));
    let r = cfg.pick(0.4, 0.55);
    let lines = [[-1.9, 2.4], [0.0, 3.4], [1.9, 2.4]]
        .into_iter()
        .map(|[x, h]| {
            chain(&linspace(-0.4, h, 18).map(|z| v(x + 0.42 * (1.75 * (z + 0.4)).sin(), -1.15, z)).collect::<Vec<_>>(), &[r], 14)
        })
        .collect::<Vec<_>>();
    let bowl = &(&cyl_y(0.0, -0.9, 3.1, -1.6, 0.0, cfg.seg(48)) ^ &bx(-5.0, 5.0, -3.0, 1.0, -5.0, -1.1))
        + &bx(-1.3, 1.3, -1.6, 0.0, -4.1, -3.4);
    union(&[vec![disc, bowl], lines].concat())
}

/// Uneven stone slabs in slope coordinates (a up the slope, b off it, e along the ridge): every slab has its own
/// width, thickness, tilt and crooked butt, and laps the row below.
fn slabs(cfg: &Cfg, length: f64, slope: f64, rng: &mut Rng) -> Manifold {
    let (mut out, row, _) = (Vec::new(), 5.3, 0);
    let n = (slope / row).round_ties_even() as i64;
    let row = slope / n as f64;
    for k in 0..n {
        let (a0, a1) = (k as f64 * row, ((k as f64 + 1.0) * row + 1.3).min(slope));
        let mut e = -length / 2.0;
        let mut first = true;
        while e < length / 2.0 - 0.1 {
            let mut w = rng.uniform(4.6, 9.2) * (if first && k % 2 != 0 { 0.6 } else { 1.0 });
            if length / 2.0 - e - w < 3.6 {
                w = length / 2.0 - e;
            }
            let g = cfg.pick(0.22, 0.32);
            let (ea, eb) = (e + g * (!first) as i64 as f64, e + w - g * (e + w < length / 2.0 - 0.1) as i64 as f64);
            let (t, tw) = (rng.uniform(1.35, 2.05), rng.uniform(-0.2, 0.2));
            let [s0, s1] = if k == 0 { [0.0, 0.0] } else { [rng.uniform(-0.55, 0.35), rng.uniform(-0.55, 0.35)] };
            let lim = (0.2 * (eb - ea)).min(0.9);
            let c = vec![lim * rng.uniform(0.3, 1.0), lim * rng.uniform(0.3, 1.0)];
            let mut pts: Vec<V3> = Vec::new();
            for [ee, s, tt] in [[ea, s0, t - tw], [eb, s1, t + tw]] {
                let sg = if ee == ea { 1 } else { -1 };
                let cc = if sg > 0 { c[0] } else { c[1] };
                pts.extend([
                    v(a0 + s + cc, -0.3, ee),
                    v(a0 + s + cc, tt - 0.4, ee),
                    v(a0 + s + cc + 0.4, tt, ee + 0.3 * sg as f64),
                    v(a0 + s, -0.3, ee + sg as f64 * cc),
                    v(a0 + s, tt - 0.4, ee + sg as f64 * cc),
                    v(a0 + s + 0.4, tt, ee + sg as f64 * (cc + 0.1)),
                    v(a1, -0.3, ee),
                    v(a1, 0.55, ee + 0.2 * sg as f64),
                    v(a1, 0.3, ee),
                ]);
            }
            out.push(hull_points(&pts));
            e += w;
            first = false;
        }
    }
    union(&out)
}

/// Angular boulder: the hull of points scattered over an ellipsoid.
fn rock(c: V3, r: V3, rng: &mut Rng, n: f64) -> Manifold {
    let dirs: Vec<V3> = (0..n as usize).map(|_| rng.normal3(0.0, 1.0).unit()).collect();
    hull_points(&dirs.iter().map(|&p| v(p[0] * r[0], p[1] * r[1], p[2] * r[2]) * rng.uniform(0.9, 1.0) + c).collect::<Vec<_>>())
}

/// Louvred stone vent astride the ridge: four piers, sloping louvres in the openings, a slab cap weighted with stones.
fn steam_vent(cfg: &Cfg, z: f64, rng: &mut Rng) -> Manifold {
    let (h, ht) = (3.6, 6.6);
    let core = bx(-h, h, -h, h, z - 5.5, z + ht);
    let (mut cuts, mut slats) = (Vec::new(), Vec::new());
    for a in [0.0, 90.0, 180.0, 270.0] {
        cuts.push(bx(-h + 1.4, h - 1.4, -h - 1.0, -h + 1.4, z + 2.0, z + ht - 0.8).rotate(0.0, 0.0, a));
        for q in [2.0, 3.5, 5.0] {
            slats.push(
                prism(
                    &[[-h + 0.2, z + q], [-h + 0.2, z + q + 0.45], [-h + 1.6, z + q + 1.7], [-h + 1.6, z + q - 0.1]],
                    -h + 1.2,
                    h - 1.2,
                )
                .rotate(0.0, 0.0, a),
            );
        }
    }
    let band = hull(&[
        bx(-h - 0.05, h + 0.05, -h - 0.05, h + 0.05, z + ht - 1.0, z + ht - 0.99),
        bx(-h - 0.9, h + 0.9, -h - 0.9, h + 0.9, z + ht - 0.1, z + ht),
    ]);
    let cap = hull(&[
        bx(-h - 1.1, h + 0.9, -h - 1.0, h + 1.1, z + ht - 0.05, z + ht + 0.9),
        bx(-h - 0.7, h + 0.6, -h - 0.6, h + 0.7, z + ht, z + ht + 1.5),
    ]);
    let zc = z + ht + 1.5;
    let stones = vec![
        rock(v(-2.4, -2.2, zc + 0.5), v(1.4, 1.2, 1.1), rng, 44.0),
        rock(v(2.5, 2.1, zc + 0.5), v(1.3, 1.5, 1.2), rng, 44.0),
        rock(v(2.4, -2.3, zc + 0.4), v(1.0, 1.1, 0.9), rng, 44.0),
    ];
    let mouth = cone(-0.3, 0.3, zc - 0.3, 2.0, 1.7, 0.9, 32);
    union(
        &[
            vec![diff(&core, &cuts), band, cap, mouth],
            slats,
            stones,
            vec![steam(cfg, -0.3, 0.3, zc + 0.6, 9.0, 21, 1.8, [0.9, 0.35])],
        ]
        .concat(),
    )
}

fn roof(cfg: &Cfg, seed: i64) -> Manifold {
    let mut rng = Rng::new((seed + 9) as u64);
    let (oe, og) = (2.4, 2.0);
    let (r, info) =
        gable_roof(cfg, DP, W, HW, &mut Rng::new((seed + 1) as u64), 45.0, "slate", oe, og, T, "none", None, None, 3.0, None);
    let (r_und, r_top) = (info.ridge_under, info.ridge_top);
    let mut parts = vec![r];
    let tri = vec![[-W / 2.0 + 0.2, HW + 0.2], [W / 2.0 - 0.2, HW + 0.2], [0.0, r_und + 0.2]];
    for s in [-1, 1] {
        let mut tex = drystone_texture(
            W,
            HW,
            r_und,
            &mut Rng::new((seed + 20 + s) as u64),
            0,
            false,
            0,
            9.0,
            5.5,
            0.5,
            [0.3, 0.8],
            [2.2, 4.4],
            [3.5, 9.0],
        );
        if s < 0 {
            tex =
                &(&tex - &cyl_y(0.0, HW + 8.2, 5.3, -5.0, 0.1, cfg.seg(48))) + &bathhouse_sign(cfg).translate(0.0, 0.0, HW + 8.2);
        }
        parts.push(
            &tex.rotate(0.0, 0.0, if s < 0 { -90.0 } else { 90.0 }).translate(s as f64 * DP / 2.0, 0.0, 0.0)
                ^ &prism(&tri, s as f64 * DP / 2.0 - 2.3, s as f64 * DP / 2.0 + 2.3),
        );
    }
    let (xe, ye) = (DP / 2.0 + og, W / 2.0 + oe);
    let c45 = 0.5_f64.sqrt();
    let tv = T / c45;
    let slope = ye / c45;
    for s in [-1, 1] {
        let (dir, n) = (v(0.0, -s as f64 * c45, c45), v(0.0, s as f64 * c45, c45));
        let big_x = dir.cross(n);
        let o = v(0.0, s as f64 * ye, HW - oe + tv);
        parts.push(&place(&slabs(cfg, 2.0 * xe, slope, &mut rng), M3([dir, n, big_x]), o) ^ &bx(-xe, xe, -ye, ye, 0.0, 200.0));
        let at_ = |a: f64, b: f64, e: f64| o + dir * a + n * b + big_x * e;
        // a pole pegged across the slabs, with boulders laid against its upper side
        let rp = cfg.pick(0.75, 0.85);
        for a in [7.0_f64, 19.0] {
            let es = linspace(-xe + 0.8, xe - 0.8, 12).collect::<Vec<_>>();
            let pole = es
                .iter()
                .copied()
                .map(|e| at_(a + 0.25 * (0.21 * e + a).sin(), 1.95 + 0.12 * (0.5 * e).sin(), e))
                .collect::<Vec<_>>();
            parts.push(chain(&pole, &(0..es.len()).map(|i| rp * (1.12 - 0.02 * i as f64)).collect::<Vec<_>>(), cfg.seg(20)));
            for e in arange(-xe + 5.0, xe - 3.0, 13.0) {
                parts.push(rod(at_(a - 0.9, 0.6, e), at_(a - 0.75, 3.3, e), cfg.pick(0.5, 0.65), 14));
            }
            let mut e = -xe + 5.0 + rng.uniform(2.0, 4.0);
            while e < xe - 4.0 {
                let q = rng.uniform(1.6, 2.6);
                if a < 10.0 || e.abs() > 6.5 {
                    parts.push(rock(at_(a + rp + 0.75 * q, 1.2 + 0.7 * q, e), v(q, q * 1.15, q * 0.95), &mut rng, 44.0));
                }
                e += rng.uniform(5.5, 10.5);
            }
        }
    }
    // ridge: saddle stones, each a little different, bedded on a continuous core
    let zr = r_top + 1.0;
    parts.push(prism(&[[-2.4, zr - 2.6], [2.4, zr - 2.6], [0.9, zr + 0.9], [-0.9, zr + 0.9]], -xe, xe));
    let mut x = -xe;
    while x < xe - 0.1 {
        let mut w = rng.uniform(4.8, 7.6);
        if xe - x - w < 3.5 {
            w = xe - x;
        }
        let g = cfg.pick(0.2, 0.3);
        let (h, y) = (rng.uniform(1.5, 2.1), rng.uniform(-0.2, 0.2));
        let (xa, xb) = (x + g * (x > -xe) as i64 as f64, x + w - g * (x + w < xe - 0.1) as i64 as f64);
        parts.push(hull(&[
            bx(xa, xb, y - 3.4, y + 3.4, zr - 3.0, zr - 1.9),
            bx(xa + 0.3, xb - 0.3, y - 1.1, y + 1.1, zr + h - 0.1, zr + h),
            bx(xa, xb, y - 2.0, y + 2.0, zr + h - 1.2, zr + h - 1.1),
        ]));
        x += w;
    }
    let m = union(&parts).rotate(0.0, 0.0, 90.0);
    &m + &steam_vent(cfg, zr + 0.6, &mut rng)
}
