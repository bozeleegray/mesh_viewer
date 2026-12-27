//! Mountain Stone Town (#167): Ore Smelter (`mtn_smelter`, #171).
//!
//! A stone smelting furnace with a bellows house, 2x2 squares. Two prints:
//!
//!     works  - gravel yard plate carrying everything fixed: the tapering dry-stone furnace stack
//!              (east), the dry-stone bellows house (west) with a pair of treadle bellows feeding a
//!              clay tuyere through the shared gap into the stack, the tap arch with a stone spout
//!              and runner to an ingot-mold bed in front, and a slag heap in the back corner
//!     roof   - the bellows house's removable 45-degree slate roof with dry-stone gables and ridge
//!              stones, dropping in on a locating lip
//!
//! Frame: front = -Y, x along the front, z up. Everything stays inside the 50.8 mm footprint.
use crate::geom::{linspace, modulo, v};
use crate::kits::mountain::{
    drystone_texture, drystone_walls, foot_bellows, gravel_plate, ridge_stones, rune_band, stone, HALF, PLATE,
};
use crate::kits::village::{bx, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, prism, rod, sphere, union, Opening, FLOOR, T};
use crate::kits::village_walls::{door_leaf, floor_flags, gable_roof};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const HW: f64 = 23.6;
const HD: f64 = 28.4;
const HH: f64 = 36.0;
/// west edge clears the roof's gable overhang
const HX: f64 = -11.4;
/// west edge clears the roof's gable overhang
const HY: f64 = 8.2;
/// tuyere (blast pipe) line
const TUY_Y: f64 = 13.0;
/// tuyere (blast pipe) line
const TUY_Z: f64 = 6.0;
/// east wall outer face
const HX1: f64 = 0.4;
const FZ: f64 = 70.0;
const S0: f64 = 10.8;
const S1: f64 = 6.6;
const FX: f64 = 13.4;
const FY: f64 = 4.6;
/// west face of the stack at its foot
const FX0: f64 = 2.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 171;
    let mut rng = Rng::new(seed as u64);
    let qseed = seed + 11;
    // bellows house shell (built at the origin, then moved)
    let door = Opening { kind: "door", u: -2.0, z0: FLOOR, w: 11.0, h: 30.5, ..Opening::default() };
    let faces = vec![
        ("front", vec![door.clone()]),
        ("left", vec![Opening { kind: "window", u: -3.0, z0: 15.0, w: 6.0, h: 8.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: -4.0, z0: 17.0, w: 5.5, h: 7.0, ..Opening::default() }]),
    ];
    let house = drystone_walls(cfg, HW, HD, HH, &faces, &mut rng, qseed, T, FLOOR, "kit");
    let house = &house - &floor_flags(HW, HD, FLOOR, &mut rng, T, 4.6);
    let (u_, dw, ztop) = (door.u, door.w, door.z0 + door.h);
    let mut lint = stone(u_ - dw / 2.0 - 3.2, u_ + dw / 2.0 + 3.2, ztop, ztop + 3.4, 1.2, 0.3);
    if !cfg.fdm {
        lint = diff(&lint, &[rune_band(cfg, u_ - dw / 2.0 - 2.6, u_ + dw / 2.0 + 2.6, ztop + 0.2, ztop + 3.2, -1.2, 2.8)]);
    }
    let step = stone(u_ - dw / 2.0 - 2.0, u_ + dw / 2.0 + 2.0, 0.0, FLOOR, 2.6, T);
    let house = &house + &on_face(&union(&[lint, step]), "front", HW, HD);
    let house = house.translate(HX, HY, 0.0);
    // door leaf swung open into the room against the west jamb
    let yin = HY - HD / 2.0 + T;
    let leaf = door_leaf(cfg, -(dw - 1.2), 0.0, FLOOR - 0.2, FLOOR + 30.0).rotate(0.0, 0.0, -90.0).translate(
        HX + u_ - dw / 2.0 + 1.1,
        yin,
        0.0,
    );
    let house = &house + &leaf;
    // pipe hole
    let house = diff(&house, &[cyl_x(TUY_Y, TUY_Z, 1.5, HX1 - T - 1.0, HX1 + 1.0, cfg.seg(32))]);
    let (stack, yf, _) = furnace_stack(cfg, &mut Rng::new((seed + 3) as u64));
    let (moulds, bed) = spout_and_moulds(yf);
    let heap = slag_heap(cfg, &mut Rng::new((seed + 5) as u64));
    // clay tuyere pipe across the gap, with a collar where it meets the stack
    let pipe = cyl_x(TUY_Y, TUY_Z, 1.5, HX1 - T - 0.6, FX0 + 2.0, cfg.seg(32));
    let collar = cyl_x(TUY_Y, TUY_Z, 2.3, FX0 - 1.4, FX0 - 0.2, cfg.seg(32));
    let pipe_hole = cyl_x(TUY_Y, TUY_Z, cfg.pick(0.6, 0.7), HX1 - T - 3.5, FX0 + 3.0, 16);
    // yard: gravel plate, a heap of ore by the bellows house's front-west corner, a rake
    let yard_holes = vec![
        [HX - HW / 2.0, HX1, HY - HD / 2.0 - 3.5, HY + HD / 2.0],
        [FX - S0 - 1.0, FX + S0 + 1.0, FY - S0 - 6.0, FY + S0 + 1.0],
        [bed[0], bed[1] + 6.0, bed[2], bed[3]],
    ];
    let plate = gravel_plate(cfg, &mut Rng::new((seed + 6) as u64), &yard_holes);
    let mut ore: Vec<Manifold> = Vec::new();
    let mut orng = Rng::new((seed + 7) as u64);
    let (ox, oy) = (HX - HW / 2.0 + 4.0, -HALF + 5.0);
    for _ in 0..16 {
        let (a, rr) = (orng.uniform(0.0, 2.0 * PI), orng.uniform(0.0, 3.6).powf(1.0));
        let r = orng.uniform(1.0, 1.7);
        ore.push(sphere(r, 12).scale(1.15, 1.0, 0.75).rotate(0.0, 0.0, orng.uniform(0.0, 180.0)).translate(
            ox + rr * a.cos() * 1.3,
            oy + rr * a.sin(),
            PLATE + (3.4 - rr).max(0.0),
        ));
    }
    // a long-handled rake leaning on the stack's front
    let rake = vec![
        rod(v(FX - S0 - 3.5, yf - 3.0, PLATE + 0.3), v(FX - S0 + 0.4, yf + 0.3, PLATE + 26.0), cfg.r_haft(0.5), 12),
        bx(FX - S0 - 6.2, FX - S0 - 1.0, yf - 3.8, yf - 2.6, PLATE - 0.2, PLATE + 1.2),
    ];
    let ore = vec![&union(&ore) ^ &bx(-HALF + 0.3, HALF, -HALF + 0.3, HALF, 0.0, 20.0)];
    let works = union(
        &[
            vec![plate, house, stack, moulds, heap, pipe, collar, bellows_interior(cfg, &mut Rng::new((seed + 8) as u64))],
            ore,
            rake,
        ]
        .concat(),
    );
    let works = diff(&works, &[pipe_hole]);
    // removable slate roof: dry-stone gables and ridge stones
    let (roof, info) =
        gable_roof(cfg, HW, HD, HH, &mut Rng::new((seed + 1) as u64), 45.0, "slate", 2.0, 1.4, T, "none", None, None, 3.0, None);
    let (r_und, r_top) = (info.ridge_under, info.ridge_top);
    let tri = vec![[-HD / 2.0, HH], [HD / 2.0, HH], [0.0, r_und + 0.2]];
    let mut gst: Vec<Manifold> = Vec::new();
    for s in [-1, 1] {
        let xo = s as f64 * HW / 2.0;
        let st = drystone_texture(
            HD,
            HH,
            r_und,
            &mut Rng::new((seed + 20 + s) as u64),
            0,
            false,
            0,
            9.0,
            5.5,
            0.5,
            [0.3, 0.7],
            [2.2, 4.4],
            [3.5, 9.0],
        );
        let st = st.rotate(0.0, 0.0, if s < 0 { -90.0 } else { 90.0 }).translate(xo, 0.0, 0.0);
        gst.push(&st ^ &prism(&tri, xo - 1.2, xo + 1.2));
    }
    let ridge = ridge_stones(cfg, -HW / 2.0 - 1.4, HW / 2.0 + 1.4, r_top + 0.4, 6.0, 0.35, false, 0);
    // smoke louvre on the ridge: a small stone vent hood
    let vx = -4.0;
    let vent = bx(vx - 2.6, vx + 2.6, -2.2, 2.2, r_top - 1.0, r_top + 4.6);
    let vcap = hull(&[
        bx(vx - 2.6, vx + 2.6, -2.2, 2.2, r_top + 4.0, r_top + 4.01),
        bx(vx - 3.4, vx + 3.4, -3.0, 3.0, r_top + 4.8, r_top + 6.0),
    ]);
    let vents = vec![bx(vx - 1.6, vx + 1.6, -3.0, 3.0, r_top + 1.6, r_top + 3.4)];
    let vent = diff(&union(&[vent, vcap]), &[vents, vec![bx(vx - 1.0, vx + 1.0, -1.2, 1.2, r_top - 2.0, r_top + 3.4)]].concat());
    let roof = union(&[vec![roof, ridge, diff(&vent, &[])], gst].concat()).translate(HX, HY, 0.0);
    Ok(Built { pieces: vec![("works", works), ("roof", roof)], info: Vec::new() })
}

fn s_at(z: f64) -> f64 {
    S0 + (S1 - S0) * z / FZ
}

/// Tapering square stack of dry-laid courses: each course steps in a little (corbelled
/// inwards, so it prints without supports), its stones proud of a plain core with staggered
/// vertical joints and large corner blocks. Three iron binding bands, a corbelled cap course
/// round an open throat, an arched tap hole on the front (with a spout) and the tuyere
/// pipe collar on the west face.
fn furnace_stack(cfg: &Cfg, rng: &mut Rng) -> (Manifold, f64, f64) {
    let mut parts: Vec<Manifold> = Vec::new();
    let mut z = 0.0;
    let mut k = 0;
    while z < FZ - 0.5 {
        let mut ch = rng.uniform(3.4, 4.6).min(FZ - z);
        if FZ - z - ch < 2.0 {
            ch = FZ - z;
        }
        // course size at its top: inner core
        let s = s_at(z + ch);
        let core = bx(FX - s, FX + s, FY - s, FY + s, z, z + ch);
        parts.push(core);
        let gap = 0.45;
        let p = 0.55;
        for side in 0..4 {
            let mut x = -s - rng.uniform(0.0, 3.0) + modulo(k as f64, 2.0) * 2.0;
            while x < s {
                let ln = rng.uniform(3.2, 6.8);
                let (xa, xb) = (x.max(-s - p), (x + ln).min(s + p));
                if xb - xa > 1.6 {
                    let pp = p + rng.uniform(-0.2, 0.15);
                    let st = stone(
                        xa + gap / 2.0,
                        xb - gap / 2.0,
                        z + gap / 2.0 + rng.uniform(0.0, 0.25),
                        z + ch - gap / 2.0 - rng.uniform(0.0, 0.2),
                        pp,
                        1.0,
                    );
                    // face-local (x along face, y into face) -> world, face 'side' of the stack
                    let st = st.translate(0.0, -s, 0.0).rotate(0.0, 0.0, 90.0 * side as f64).translate(FX, FY, 0.0);
                    parts.push(st);
                }
                x += ln;
            }
        }
        z += ch;
        k += 1;
    }
    let stack = union(&parts);
    // binding bands: flat iron straps round the stack
    let mut bands: Vec<Manifold> = Vec::new();
    let bt = cfg.fdm_min(1.0, 1.2);
    for zb in [16.0, 38.0, 58.0] {
        let s = s_at(zb) + 0.95;
        let ring = &bx(FX - s, FX + s, FY - s, FY + s, zb, zb + bt)
            - &bx(FX - s + 1.6, FX + s - 1.6, FY - s + 1.6, FY + s - 1.6, zb - 1.0, zb + 2.0);
        bands.push(ring);
        // rivet heads at the corners
        if !cfg.fdm {
            for sx in [-1.0, 1.0] {
                for sy in [-1.0, 1.0] {
                    bands.push(sphere(0.5, 12).translate(FX + sx * (s - 0.9), FY + sy * (s + 0.05), zb + bt / 2.0));
                    bands.push(sphere(0.5, 12).translate(FX + sx * (s + 0.05), FY + sy * (s - 0.9), zb + bt / 2.0));
                }
            }
        }
    }
    // cap: corbelled course on a 45-degree underside, and the open throat
    let o = 1.4;
    let cap = hull(&[
        bx(FX - S1, FX + S1, FY - S1, FY + S1, FZ - o, FZ - o + 0.01),
        bx(FX - S1 - o, FX + S1 + o, FY - S1 - o, FY + S1 + o, FZ, FZ + 2.2),
    ]);
    let throat = bx(FX - S1 + 2.4, FX + S1 - 2.4, FY - S1 + 2.4, FY + S1 - 2.4, FZ - 9.0, FZ + 3.0);
    let mut stack = union(&[vec![stack, cap], bands].concat());
    // rune band carved on the cap course front
    if !cfg.fdm {
        let rb = rune_band(cfg, -S1 - o + 0.4, S1 + o - 0.4, FZ + 0.1, FZ + 2.1, 0.0, 2.6);
        stack = &stack - &rb.translate(FX, FY - S1 - o, 0.0);
    }
    // glowing charge in the throat: a few lumps sitting on the throat floor
    let charge = [[-1.0, -0.6], [0.9, 0.4], [-0.2, 1.1]]
        .into_iter()
        .map(|[dx, dy]| sphere(1.0, 16).scale(1.4, 1.2, 0.9).translate(FX + dx, FY + dy, FZ - 9.0 + 0.4))
        .collect::<Vec<_>>();
    // tap arch on the front face, low down, with a brick-red clay bung half drawn
    let (tw, th) = (6.0, 8.0);
    let yf = FY - S0 - 1.0;
    let tap = &bx(FX - tw / 2.0, FX + tw / 2.0, yf - 1.0, FY - S0 + 4.5, PLATE, PLATE + th - tw / 2.0)
        + &cyl_y(FX, PLATE + th - tw / 2.0, tw / 2.0, yf - 1.0, FY - S0 + 4.5, cfg.seg(48));
    // dressed voussoir ring round the tap arch
    let zc = PLATE + th - tw / 2.0;
    let ring = &(&cyl_y(FX, zc, tw / 2.0 + 2.0, yf - 0.6, FY - S0 + 1.0, cfg.seg(48))
        - &cyl_y(FX, zc, tw / 2.0, yf - 2.0, FY - S0 + 2.0, cfg.seg(48)))
        - &bx(FX - 10.0, FX + 10.0, yf - 2.0, FY, -5.0, zc);
    let vjoints = if cfg.fdm {
        Vec::new()
    } else {
        [-60.0, -30.0, 0.0, 30.0, 60.0]
            .into_iter()
            .map(|a| bx(-0.2, 0.2, yf - 1.0, FY, tw / 2.0 - 0.2, tw / 2.0 + 2.4).rotate(0.0, a, 0.0).translate(FX, 0.0, zc))
            .collect::<Vec<_>>()
    };
    let ring = diff(&ring, &vjoints);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            bx(
                FX + sx * tw / 2.0 + (if sx > 0.0 { 0.0 } else { -2.0 }),
                FX + sx * tw / 2.0 + (if sx > 0.0 { 2.0 } else { 0.0 }),
                yf - 0.6,
                FY - S0 + 1.0,
                PLATE,
                zc,
            )
        })
        .collect::<Vec<_>>();
    // no eye; it leaves a 0.15 mm skin to the stack's back face, and the pipe collar covers it anyway (#506, #511)
    let stack = diff(&union(&[vec![stack, ring], jambs].concat()), &[throat, tap]);
    let stack = union(&[vec![stack], charge].concat());
    (stack, yf, zc)
}

/// Stone spout from the tap arch, a runner channel down to a mold bed with six ingot
/// molds (three cast ingots still in them), and a short stack of finished ingots.
fn spout_and_moulds(yf: f64) -> (Manifold, [f64; 4]) {
    let mut out: Vec<Manifold> = Vec::new();
    // spout slab leaving the tap, its runner groove continuing down the bed
    let (sy0, sy1) = (yf - 5.0, FY - S0 + 2.0);
    let spout = bx(FX - 2.6, FX + 2.6, sy0, sy1, PLATE - 0.2, PLATE + 1.6);
    let out_cut = vec![bx(FX - 1.0, FX + 1.0, sy0 - 1.0, sy1 + 1.0, PLATE + 0.8, PLATE + 3.0)];
    // mold bed
    let (bx0, bx1) = (FX - 9.5, FX + 9.5);
    let (by0, by1) = (-HALF + 0.4, sy0 + 0.2);
    let bh = PLATE + 2.6;
    let bed =
        hull(&[bx(bx0, bx1, by0, by1, PLATE - 0.2, bh - 0.5), bx(bx0 + 0.5, bx1 - 0.5, by0 + 0.5, by1 - 0.5, bh - 0.01, bh)]);
    let mut cuts: Vec<Manifold> = Vec::new();
    // runner: along the bed's center, then side channels to each mold
    cuts.push(bx(FX - 0.9, FX + 0.9, by0 + 2.0, by1 + 1.0, bh - 0.9, bh + 1.0));
    let (mw, ml) = (3.0, 7.0);
    let centers = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for y in [by1 - 5.0, by1 - 9.4, by1 - 13.8] {
                list.push([FX + sx * 5.2, y]);
            }
        }
        list
    };
    let centers = centers.iter().copied().filter(|&[_, y]| y - mw / 2.0 > by0 + 0.9).map(|[x, y]| [x, y]).collect::<Vec<_>>();
    let mut ingots: Vec<Manifold> = Vec::new();
    for (i, [x, y]) in centers.iter().copied().enumerate() {
        let (xa, xb) = (x - ml / 2.0, x + ml / 2.0);
        cuts.push(bx(xa, xb, y - mw / 2.0, y + mw / 2.0, bh - 1.4, bh + 1.0));
        // feeder
        cuts.push(bx(FX.min(x), FX.max(x), y - 0.5, y + 0.5, bh - 0.7, bh + 1.0));
        // a cast ingot sitting in this mold, domed top
        if i % 2 == 0 {
            ingots.push(hull(&[
                bx(xa + 0.4, xb - 0.4, y - mw / 2.0 + 0.4, y + mw / 2.0 - 0.4, bh - 1.4, bh - 0.8),
                bx(xa + 0.9, xb - 0.9, y - mw / 2.0 + 0.8, y + mw / 2.0 - 0.8, bh - 0.3, bh - 0.29),
            ]));
        }
    }
    let bed = diff(&bed, &cuts);
    out.extend([diff(&spout, &out_cut), bed]);
    out.extend(ingots);
    // finished ingots stacked crosswise beside the bed (east), two layers
    let (ix, iy) = (bx0 - 4.4, by0 + 4.6);
    for layer in 0..3 {
        for k in 0..2 - i64::from(layer == 2) {
            let mut g: Manifold;
            if layer % 2 == 0 {
                g = hull(&[bx(-3.4, 3.4, -1.3, 1.3, 0.0, 0.1), bx(-2.9, 2.9, -0.9, 0.9, 1.3, 1.4)]);
                g = g.translate(
                    ix,
                    iy - 1.5 + 3.0 * k as f64 + (layer == 2) as i64 as f64 * 1.5,
                    PLATE - 0.1 + layer as f64 * 1.35,
                );
            } else {
                g = hull(&[bx(-1.3, 1.3, -3.4, 3.4, 0.0, 0.1), bx(-0.9, 0.9, -2.9, 2.9, 1.3, 1.4)]);
                g = g.translate(ix - 1.5 + 3.0 * k as f64, iy, PLATE - 0.1 + layer as f64 * 1.35);
            }
            out.push(g);
        }
    }
    (union(&out), [bx0, bx1, by0, by1])
}

/// Heap of glassy slag lumps and broken cakes in the back-east corner, tipped against the
/// stack's back face.
fn slag_heap(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut lumps: Vec<Manifold> = Vec::new();
    let (cx, cy) = (FX + 3.0, HALF - 4.2);
    for _ in 0..34 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = rng.uniform(0.0, 1.0).powf(0.6) * 5.5;
        let (x, y) = (cx + rr * a.cos() * 1.25, cy + rr * a.sin() * 0.7);
        let hz = (6.5 * (1.0 - rr / 6.2)).max(0.0) + PLATE;
        let r = rng.uniform(1.2, 2.4);
        let st = sphere(1.0, 14).scale(r * rng.uniform(0.9, 1.4), r * rng.uniform(0.8, 1.2), r * rng.uniform(0.6, 0.9));
        let st = st.rotate(rng.uniform(-30.0, 30.0), rng.uniform(-30.0, 30.0), rng.uniform(0.0, 180.0));
        lumps.push(st.translate(x, y, hz - r * 0.5));
    }
    // broken furnace bottoms (slag cakes): flat discs leaning on the heap
    for [x, y, tilt] in [[cx - 6.2, cy + 1.0, 25.0], [cx + 5.6, cy - 1.0, -30.0]] {
        let disc = cone(0.0, 0.0, -0.8, 2.8, 2.4, 1.6, cfg.seg(32)).rotate(tilt, 0.0, 0.0).rotate(
            0.0,
            0.0,
            if x > cx { 90.0 } else { -90.0 },
        );
        lumps.push(disc.translate(x, y, PLATE + 1.6));
    }
    let heap = &union(&lumps) ^ &bx(-HALF + 0.2, HALF - 0.2, -HALF + 0.2, HALF - 0.2, PLATE - 0.3, 50.0);
    heap
}

fn bellows_interior(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z = FLOOR;
    let mut out: Vec<Manifold> = Vec::new();
    // inner face of the east wall
    let xi1 = HX1 - T;
    // inner face of the back wall
    let yi1 = HY + HD / 2.0 - T;
    // clay tuyere block against the east wall, taking both nozzles; the pipe runs on through the wall
    let blk = bx(xi1 - 2.6, xi1 + 0.1, TUY_Y - 1.0, yi1 + 0.1, z - 0.3, z + 6.2);
    out.push(blk);
    // pair of foot bellows on a low plank stand
    let stand = bx(xi1 - 17.6, xi1 - 2.4, TUY_Y - 0.6, yi1 - 0.3, z - 0.3, z + 1.4);
    out.push(stand);
    for yc in [TUY_Y + 2.4, yi1 - 3.0] {
        out.push(foot_bellows(cfg, xi1 - 17.0, xi1 - 5.0, yc, z + 1.4));
    }
    // handrail for the operator: a post by the stand and a rail into the back wall
    let rr = cfg.r_haft(0.7);
    let (px, py) = (xi1 - 19.0, TUY_Y - 1.4);
    out.push(cyl(px, py, z - 0.3, cfg.fdm_min(0.9, 1.0), 22.0, 16));
    out.push(rod(v(px, py, z + 21.0), v(px, yi1 + 0.2, z + 21.0), rr, 16));
    // charcoal basket by the door and a heap of ore lumps in the front corner
    let (bx_, by) = (HX - HW / 2.0 + T + 3.4, yi1 - 3.4);
    let bsk = cone(bx_, by, z - 0.3, 2.6, 3.0, 5.8, cfg.seg(40));
    // FDM: rim 1.0 mm, not 0.6 (#506)
    let bsk = diff(&bsk, &[cyl(bx_, by, z + 4.2, cfg.pick(2.3, 1.9), 3.0, cfg.seg(40))]);
    let weave = if cfg.fdm {
        Vec::new()
    } else {
        [z + 1.2, z + 2.6]
            .into_iter()
            .map(|zz| &cyl(bx_, by, zz, 3.2, 0.35, cfg.seg(40)) - &cyl(bx_, by, zz - 1.0, 2.55, 3.0, cfg.seg(40)))
            .collect::<Vec<_>>()
    };
    let bsk = diff(&bsk, &weave);
    let mut coal = linspace(0.0, 6.0, 5)
        .map(|a| sphere(0.75, 10).translate(bx_ + 1.2 * a.cos(), by + 1.2 * a.sin(), z + 4.4))
        .collect::<Vec<_>>();
    coal.push(sphere(0.9, 10).translate(bx_, by, z + 4.6));
    out.push(bsk);
    out.extend(coal);
    let (ox, oy) = (xi1 - 3.2, HY - HD / 2.0 + T + 3.6);
    for _ in 0..10 {
        let (a, rr2) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 2.4));
        let r = rng.uniform(0.9, 1.5);
        out.push(sphere(r, 12).scale(1.1, 1.0, 0.8).translate(ox + rr2 * a.cos(), oy + rr2 * a.sin(), z + (2.6 - rr2).max(0.2)));
    }
    // a shovel leaning in the corner
    out.push(rod(v(ox + 3.0 - 0.6, oy - 2.2, z + 0.2), v(ox + 3.0 - 0.6, oy + 1.6, z + 16.0), cfg.r_haft(0.5), 12));
    // FDM blade 1.1 mm
    out.push(bx(ox + 2.4 - 1.4, ox + 2.4 + 1.4, oy - cfg.pick(2.9, 3.3), oy - 2.2, z - 0.3, z + 3.2));
    union(&out)
}
