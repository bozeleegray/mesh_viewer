//! Brass Foundry (#1610), 3x2. Pieces: works, roof.
//!
//! The furnace stands outside against the right end with its two chimneys, its mouth opens into the hall. There the crucible hangs
//! tilted in its gantry and pours a gear.
use crate::geom::v;
use crate::kits::capital::bell;
use crate::kits::cog::{brick_joints, gauge, pipe, plate, rivet, street, valve, Gear, GROUND, SINK};
use crate::kits::cog_house::{chimney, outline, riser, vent, Head, Storey, GEAR, SEAT};
use crate::kits::cog_works::{heap, lattice, shovel, shutters, strut};
use crate::kits::eth::curl;
use crate::kits::infernal::{flame, inner, outer, tool_board};
use crate::kits::underdark::{ball, filled, frustum, inset, lathe, seat_plate};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, diff, hull, union};
use crate::kits::cog::upright;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Outer faces of the walls (x0, x1, y0, y1), floor and wall head.
const R: [f64; 4] = [-34.5, 23.5, -14.0, 21.5];
const F: f64 = 3.4;
const W: f64 = 40.0;
/// The furnace block (x0, x1, y0, y1) and its height; the chimneys on it, half their width, their heights.
const FURNACE: [f64; 4] = [23.0, 36.6, -6.0, 14.0];
const FH: f64 = 27.0;
const STACKS: [[f64; 2]; 2] = [[30.4, -1.0], [30.4, 9.0]];
const A: f64 = 3.4;
const TOPS: [f64; 2] = [86.0, 80.0];
/// Saw-tooth roof: teeth, their width (and rise), their foot.
const TEETH: usize = 4;
const TOOTH: f64 = 14.5;
const FOOT: f64 = W + 2.0;
/// Axis of the crucible: its middle x, y and z, its tilt in degrees; the inner side of its posts lies this far from x.
const POT: [f64; 4] = [6.0, 8.0, F + 17.0, 40.0];
const REACH: f64 = 6.4;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(1610);
    filled(vec![("works", works(cfg, &mut rng)), ("roof", roof(cfg))])
}

fn works(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut s = Storey::new(R, [GROUND - 0.5, F, W]);
    let inn = s.inn();
    let [front, back, left, right] = &mut s.faces;
    // front: wide door, a window, a train of gears
    front.door(cfg, [-10.0, F, 15.0, 31.0], Head::Flat).window(cfg, [10.0, 13.0, 10.0, 15.0], Head::Round, false);
    front.add([riser(cfg, 1.4, 8.0, 35.0), plate(cfg, -25.8, -20.0, 14.0, 22.0), gauge(cfg, -22.9, -0.4, 18.0, 2.3, 60.0)]);
    let big = Gear { c: [20.4, 27.4], n: 14, a: 8.0 };
    front.add([big.solid(cfg, GEAR), big.next(-82.0, 8, 0.4).solid(cfg, GEAR)]);
    // rear: the great wheel between two pipes
    back.porthole(cfg, -20.0, 22.0, 4.4).porthole(cfg, 20.0, 22.0, 4.4);
    let great = Gear { c: [0.0, 26.0], n: 18, a: 0.0 };
    back.add([great.solid(cfg, GEAR), great.next(-90.0, 8, 0.4).solid(cfg, GEAR), riser(cfg, -11.6, 8.0, 36.0), riser(cfg, 11.6, 8.0, 36.0)]);
    left.window(cfg, [0.0, 13.0, 9.0, 14.0], Head::Flat, false).add([shutters(cfg, [0.0, 13.0, 9.0, 14.0]), plate(cfg, -5.0, 5.0, 31.0, 35.4)]);
    right.add([plate(cfg, -13.4, 13.4, 31.0, 36.4), gauge(cfg, -6.0, -0.4, 33.7, 2.1, 100.0), gauge(cfg, 6.0, -0.4, 33.7, 2.1, 40.0)]);

    // furnace: a brick block with iron bands, drawn in to the chimneys
    let f = FURNACE;
    let (lx, ly) = (f[1] - f[0], f[3] - f[2]);
    let sides = [("front", lx), ("back", lx), ("right", ly)];
    let joints: Vec<Manifold> = sides.iter().map(|(n, l)| outer(&brick_joints(cfg, *l, F, FH - 1.0), n, f)).collect();
    let mut hot = vec![
        diff(&bx(f[0], f[1], f[2], f[3], GROUND - 0.5, FH), &joints),
        frustum(&f, FH - 0.01, &[f[0], f[1] - 2.4, f[2] + 2.4, f[3] - 2.4], FH + 2.4),
    ];
    for (n, l) in sides {
        for z in [4.0, 14.0, FH - 3.0] {
            hot.push(outer(&plate(cfg, -l / 2.0, l / 2.0, z, z + 2.4), n, f));
        }
    }
    // ash door and draft wheel on the end of the block
    let ash = [0.0, 7.6, 6.0, 5.0];
    hot.push(outer(&union(&[outline(cfg, ash, Head::Round, 0.0, -1.2, SINK), cyl_y(2.0, 10.0, 0.8, -1.9, 0.0, 16), valve(cfg, v(0.0, -0.4, 19.6), 2.2, 0.9)]), "right", f));
    hot.push(chimney(cfg, STACKS[0], A, FH - 2.0, TOPS[0], 0.0));
    hot.push(chimney(cfg, STACKS[1], A, FH - 2.0, TOPS[1], 0.0));
    for (p, top) in STACKS.iter().zip(TOPS) {
        for z in [44.0, 58.0, top - 8.0] {
            let r = [p[0] - A, p[0] + A, p[1] - A, p[1] + A];
            hot.extend(crate::kits::cog_house::FACES.map(|n| outer(&plate(cfg, -A - 0.5, A + 0.5, z, z + 1.8), n, r)));
        }
        hot.push(curl(cfg, v(p[0] - 2.0, p[1], top + 4.4), 8.0, 180.0, 1.3));
    }
    // both stacks held together by a tie
    hot.push(bx(29.6, 31.2, STACKS[0][1], STACKS[1][1], 50.0, 51.8));

    // its mouth in the hall
    let mouth = [0.0, F + 2.6, 8.0, 12.0];
    let put = |m: Manifold| inner(&m, "right", inn);
    let ring = &outline(cfg, mouth, Head::Round, 1.6, -1.0, SINK) - &outline(cfg, mouth, Head::Round, 0.0, -4.0, 4.0);
    let studs: Vec<Manifold> = [[-4.8, 9.0], [4.8, 9.0], [-4.8, 14.0], [4.8, 14.0], [0.0, 18.8]].map(|[x, z]| rivet(cfg, x, -1.0, z, 0.55)).to_vec();
    let cut = put(outline(cfg, mouth, Head::Round, 0.0, -4.0, 8.0));
    let lip = put(hull(&[bx(-4.6, 4.6, -3.4, SINK, F + 1.6, F + 2.6), bx(-4.6, 4.6, -0.1, SINK, F - 1.6, F - 1.5)]));
    let fire = flame(cfg, inn[1] + 4.2, 3.75, F + 2.4, 7.0, 2.2, rng, 3);

    let shell = diff(&union(&[vec![s.solid(cfg)], hot].concat()), &[cut]);
    let fit = &union(&hall(cfg, inn, rng)) ^ &s.space();
    let mut out = vec![shell, put(union(&[vec![ring], studs].concat())), lip, fire, fit];

    let keep = [[R[0] - 0.8, FURNACE[1] + 0.8, FURNACE[2] - 0.8, R[3] + 0.8], [R[0] - 0.8, R[1] + 0.8, R[2] - 0.8, R[3] + 0.8]];
    out.push(street(cfg, 3.0, 2.0, &[], &keep, rng));
    out.push(bx(-25.0, -6.0, R[2] - 4.0, R[2] + 0.5, GROUND - 0.5, F - 0.4));
    out.push(bell_stand(cfg).translate(12.0, -20.4, GROUND));
    // ingots, stacked crosswise
    for k in 0..3 {
        for i in 0..3 {
            let (a, b) = (-2.6 + 2.6 * i as f64, 1.5 * k as f64);
            let bar = hull(&[bx(-3.8, 3.8, a - 1.1, a + 1.1, b - 0.1, b), bx(-3.4, 3.4, a - 0.75, a + 0.75, b + 1.5, b + 1.51)]);
            out.push(bar.rotate(0.0, 0.0, if k % 2 == 0 { 0.0 } else { 90.0 }).translate(-30.6, -20.0, GROUND));
        }
    }
    out.push(vent(cfg, 32.0, -20.0, 7.0));
    out.push(vent(cfg, 31.0, 20.4, 0.0));
    &union(&out) ^ &bx(-37.9, 37.9, -25.2, 25.2, 0.0, 130.0)
}

/// New bell on its test frame, on the origin.
fn bell_stand(cfg: &Cfg) -> Manifold {
    let mut out = vec![bx(-7.4, 7.4, -0.8, 0.8, 14.6, 16.6), bell(cfg, 0.0, 0.0, 13.6, 4.4, 8.6), cyl(0.0, 0.0, 13.4, 1.0, 1.6, 20)];
    for s in [-1.0, 1.0] {
        out.push(bx(6.6 * s - 0.8, 6.6 * s + 0.8, -0.8, 0.8, -0.4, 16.0));
        out.push(hull(&[bx(6.6 * s - 0.8, 6.6 * s + 0.8, -3.0, 3.0, -0.4, 0.8), bx(6.6 * s - 0.8, 6.6 * s + 0.8, -0.8, 0.8, 3.0, 3.1)]));
        out.push(strut([6.6 * s, 11.6], [3.2 * s, 15.2], 0.6, -0.6, 0.6));
        out.push(rivet(cfg, 6.6 * s, -0.8, 15.6, 0.55));
    }
    // striker on a cord
    out.push(chain(&[v(5.6, 0.0, 15.0), v(5.0, 0.0, 6.4)], &[cfg.pick(0.5, 0.6), 0.9], 12));
    union(&out)
}

fn hall(cfg: &Cfg, inn: [f64; 4], rng: &mut Rng) -> Vec<Manifold> {
    let z = F;
    let [px, py, pz, tilt] = POT;
    // gantry: two trestles, a girder across their heads
    let mut out = Vec::new();
    for s in [-1.0, 1.0] {
        let (a, b) = ((px + s * REACH).min(px + s * (REACH + 1.8)), (px + s * REACH).max(px + s * (REACH + 1.8)));
        let side = |p: [f64; 2], q: [f64; 2]| {
            // drawn in the plane (-y, z), then turned into the trestle
            strut([-p[0], p[1]], [-q[0], q[1]], 0.9, a, b).rotate(0.0, 0.0, -90.0)
        };
        out.extend([side([py - 6.0, z - 0.4], [py, z + 27.0]), side([py + 6.0, z - 0.4], [py, z + 27.0]), side([py - 4.4, z + 7.0], [py + 4.4, z + 7.0])]);
        out.push(bx(a, b, py - 1.2, py + 1.2, pz - 2.0, z + 32.0));
        out.push(cyl_x(py, pz, 2.2, a, b, cfg.seg(32)));
        out.push(bx(a, b, py - 7.4, py + 7.4, z - 0.4, z + 0.8));
    }
    out.push(lattice(cfg, px - REACH - 1.8, px + REACH + 1.8, z + 26.4, z + 32.0, py - 0.9, py + 0.9));
    // crucible on its trunnions, a toothed quadrant to tilt it
    let pot = lathe(cfg, &[[0.0, -5.6], [3.0, -5.6], [4.0, -4.2], [4.8, 4.0], [5.2, 4.4], [5.2, 5.4], [4.0, 5.4], [3.8, 4.2], [0.0, 4.2]], 0.0, 0.0, 0.0, 48);
    let lip = hull(&[bx(-1.6, 1.6, -5.4, -4.4, 3.0, 5.4), bx(-0.9, 0.9, -6.6, -6.0, 4.6, 5.4)]);
    let band = lathe(cfg, &[[0.0, -1.0], [4.4, -1.0], [5.2, -0.2], [5.2, 1.4], [0.0, 1.4]], 0.0, 0.0, 0.0, 48);
    let quad = Gear { c: [0.0, 0.0], n: 10, a: 0.0 }.solid(cfg, 1.0).scale(0.8, 0.9, 0.8).rotate(0.0, 0.0, 90.0).translate(REACH - 0.5, 0.0, 0.0);
    let hung = union(&[pot, lip, band, quad]).rotate(tilt, 0.0, 0.0);
    out.push(union(&[hung, cyl_x(0.0, 0.0, 1.2, -REACH - 0.5, REACH + 0.5, 24)]).translate(px, py, pz));
    // the stream, and the gear in its mold
    let (st, ct) = tilt.to_radians().sin_cos();
    let (ly, lz) = (py - 6.2 * ct - 5.0 * st, pz - 6.2 * st + 5.0 * ct);
    let my = ly - 1.0;
    out.push(chain(&[v(px, ly + 0.8, lz + 0.2), v(px, ly - 0.6, lz - 1.6), v(px, my, z + 2.0)], &[0.8, 0.9, 1.0], 16));
    let mold = &bx(px - 5.9, px + 5.9, my - 5.9, my + 5.9, z - 0.4, z + 2.4) - &cyl(px, my, z + 1.4, 5.2, 3.0, cfg.seg(48));
    out.push(mold);
    out.push(Gear { c: [0.0, 0.0], n: 8, a: 22.5 }.solid(cfg, 0.8).rotate(-90.0, 0.0, 0.0).translate(px, my, z + 1.3));
    // the finished giant gear against the rear wall
    let xc = (inn[0] + inn[1]) / 2.0;
    out.push(inner(&Gear { c: [-20.0 - xc, z + 10.6], n: 20, a: 0.0 }.solid(cfg, 2.4), "back", inn));
    // half a bell mold, the bell that came out of it, another one behind
    let half = bx(-31.0, -21.6, 3.6, 8.4, z - 0.4, z + 9.2);
    out.push(&half - &bell(cfg, -26.3, 3.6, z + 8.0, 3.4, 6.4));
    out.extend([[-28.0, -5.6, 3.7], [-28.6, 11.8, 2.4]].map(|[x, y, r]| bell(cfg, x, y, z + 1.9 * r, r, 1.8 * r)));
    out.push(inner(&tool_board(cfg, 13.0, z + 25.0), "left", inn));
    // coke for the furnace, with its shovel
    out.push(heap(cfg, [16.4, -7.6], [4.4, 3.4], z, 4.2, 1.6, rng));
    out.push(shovel(cfg, v(10.6, -9.4, z + 0.3), v(8.0, -11.6, z + 14.0)));
    // water butt and test gears on a bench under the window
    out.push(crate::kits::village_base::barrel(cfg, 17.6, 15.6, z - 0.3, 2.9, 6.6));
    out.push(ball(cfg, 17.6, 15.6, z + 5.6, 2.4, [1.0, 1.0, 0.5], 24));
    out
}

/// The roof: four teeth with their lights toward -X, their slopes at 45 degrees.
fn roof(cfg: &Cfg) -> Manifold {
    let seat = inset(R, 2.4);
    let h = inset(seat, 2.0);
    let (y0, y1) = (R[2], R[3]);
    let mut out = vec![bx(R[0], R[1], y0, y1, W, FOOT), seat_plate(seat, W, SEAT)];
    // fascia, its underside at 45 degrees, with rivets
    for (a, b, s) in [(y0, y0 - 0.9, -1.0), (y1, y1 + 0.9, 1.0)] {
        let (lo, hi) = (a.min(b), a.max(b));
        out.push(hull(&[bx(R[0], R[1], lo, hi, W + 0.9, FOOT + 0.4), bx(R[0], R[1], a.min(a - 0.1 * s), a.max(a - 0.1 * s), W, W + 0.1)]));
        out.extend(arange(R[0] + 2.0, R[1] - 1.0, 4.5).into_iter().map(|x| ball(cfg, x, b, W + 1.6, cfg.pick(0.42, 0.55), [1.0; 3], 12)));
    }
    let mut cuts = vec![bx(h[0], h[1], h[2], h[3], W - 9.0, W)];
    let mut bars = Vec::new();
    let b = cfg.pick(0.45, 0.6);
    for k in 0..TEETH {
        let a = R[0] + TOOTH * k as f64;
        let ridge = FOOT + TOOTH;
        out.push(upright(&[[a, FOOT - 0.5], [a + TOOTH, FOOT - 0.5], [a + TOOTH, FOOT], [a, ridge]], y0, y1));
        // folded seams down the slope, a ridge pipe
        out.extend(arange(y0 + 3.55, y1, 7.1).into_iter().map(|y| strut([a + 0.2, ridge - 0.2], [a + TOOTH - 0.5, FOOT + 0.5], 0.6, y - 0.6, y + 0.6)));
        out.push(cyl_y(a + 0.5, ridge - 0.4, 1.0, y0 - 0.6, y1 + 0.6, 24));
        let t = TOOTH - 2.0 * std::f64::consts::SQRT_2;
        cuts.push(&upright(&[[a + 2.0, W - 1.0], [a + t, W - 1.0], [a + t, FOOT], [a + 2.0, FOOT + t - 2.0]], h[2], h[3]) ^ &bx(h[0], h[1], h[2], h[3], 0.0, 99.0));
        // lights in the upright face
        for y in [-6.0, 1.0, 8.0, 14.8].map(|y| y - 0.6) {
            cuts.push(bx(a - 3.0, a + 3.2, y - 2.5, y + 2.5, FOOT + 1.6, FOOT + 8.4));
            bars.push(bx(a + 0.4, a + 0.4 + 2.0 * b, y - b, y + b, FOOT + 1.2, FOOT + 8.8));
            bars.push(bx(a + 0.4, a + 0.4 + 2.0 * b, y - 3.0, y + 3.0, FOOT + 5.0 - b, FOOT + 5.0 + b));
        }
        // a gear on each gable; they do not mesh, each turns the crank of its lights
        let g = Gear { c: [a + 4.8, FOOT + 4.8], n: 7, a: 12.0 * k as f64 }.solid(cfg, 1.4);
        out.push(g.translate(0.0, y0, 0.0));
        out.push(g.rotate(0.0, 0.0, 180.0).translate(2.0 * (a + 4.8), y1, 0.0));
    }
    // steam pipe along the feet of the teeth on the front
    let zp = FOOT + 0.6;
    out.push(pipe(cfg, &[v(R[0] + 1.5, y0 - 1.0, zp), v(R[1] - 1.5, y0 - 1.0, zp)], 0.8, &[(0, 0.13), (0, 0.38), (0, 0.63), (0, 0.88)]));
    union(&[vec![diff(&union(&out), &cuts)], bars].concat())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_fit() {
        crate::kits::cog_house::check_pieces(build);
    }

    /// The roof lifts off past the chimneys, and its teeth end at the wall.
    #[test]
    fn roof_clears_the_chimneys() {
        assert!((R[0] + TEETH as f64 * TOOTH - R[1]).abs() < 1e-9);
        assert!(STACKS.iter().all(|p| p[0] - A - 0.9 - 0.5 > R[1] + 0.6));
        assert!(FH + 2.4 < W && STACKS[1][1] - STACKS[0][1] > 2.0 * (A + 0.9) + 0.6);
    }

    /// The crucible swings between its posts and stays below the girder.
    #[test]
    fn crucible_has_room() {
        assert!(REACH > 5.2 + 0.5 && POT[2] + 7.0 < F + 26.4);
        assert!(F + 32.0 < W - SEAT - 0.4, "the girder is cut by the space of the hall");
    }
}
