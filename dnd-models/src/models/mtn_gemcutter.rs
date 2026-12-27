//! Mountain Stone Town (#167): Gem Cutter's Shop (#185), key `mtn_gemcutter`.
//!
//! A small dry-stone workshop on a 2x2 footprint with its ridge along X and its long face to the front:
//! barred windows, an iron-bound plank door standing open against the front wall under a runed
//! lintel, and a flagged apron in front. Inside, an L-shaped stone counter with a treadle-less
//! lapidary wheel in a water trough, a tray of gems, scales, a strongbox, a stool and a jar shelf. Detail pass:
//! a hanging gem sign, ore crates, a split geode and a tool rail.
//! Two prints: `walls` (apron, walls, door, interior) and `roof` (removable stone-slab gable roof).
//!
//! Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
use crate::geom::{modulo, v};
use crate::kits::mountain::{band_cut, drystone_walls, slate_roof, stone};
use crate::kits::village::{
    arange, bx, cyl, cyl_x, cyl_y, diff, hull, make_room, on_face, rod, sphere, union, Opening, FLOOR, G, T,
};
use crate::kits::village_walls::{door_leaf, floor_flags};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const W: f64 = 42.0;
const DP: f64 = 38.0;
const HW: f64 = 36.0;
const DOOR: Opening = Opening { kind: "door", u: -10.0, z0: 2.0, w: 12.0, h: 31.0, shutters: true, leaf: "", carve: false };
const YC: f64 = 4.0;
const CHIMNEY: [f64; 4] = [10.0, 15.0, 4.0, 9.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 185;
    let mut rng = Rng::new(seed as u64);
    let body = drystone_walls(cfg, W, DP, HW, &faces(), &mut rng, seed + 11, T, FLOOR, "drystone");
    let bars = {
        let mut list = Vec::new();
        for &(f, ref ops) in &faces() {
            for o in ops {
                if o.kind == "window" {
                    list.push(window_bars(cfg, o, f));
                }
            }
        }
        list
    };
    let shell = union(&[vec![body], bars, vec![on_face(&door_assembly(cfg), "front", W, DP)]].concat()).translate(0.0, YC, 0.0);
    let shell = &shell - &floor_flags(W, DP, FLOOR, &mut rng, T, 5.0).translate(0.0, YC, 0.0);
    let top = FLOOR + 11.0;
    let mut r2 = Rng::new((seed + 3) as u64);
    let inner = union(&[
        counter(cfg, top),
        wheel(cfg, top),
        gems_and_tray(cfg, top, &mut r2),
        scales(cfg, top),
        strongbox(cfg, -12.0, 16.0),
        stool(cfg, 10.0, 12.0),
        shelf(cfg),
    ]);
    let mut r5 = Rng::new((seed + 5) as u64);
    let extra = union(&[
        shop_sign(cfg),
        ore_crate(cfg, 14.5, -20.5, &mut r5),
        geode(cfg, 7.0, -21.0, &mut r5),
        tool_rail(cfg),
        ore_crate(cfg, -14.0, -6.0, &mut r5),
    ]);
    let walls = union(&[shell, inner, apron(&mut Rng::new((seed + 4) as u64)), extra]);
    let roof = slate_roof(cfg, W, DP, HW, seed, 45.0, Some(CHIMNEY), 2.4, 2.0, Some(4.6), false, "slab");
    let mut pieces = vec![("walls", walls), ("roof", roof.translate(0.0, YC, 0.0))];
    make_room(&mut pieces, "walls", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn faces() -> Vec<(&'static str, Vec<Opening>)> {
    vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: -10.0, z0: 2.0, w: 12.0, h: 31.0, shutters: true, leaf: "", carve: false },
                Opening { kind: "window", u: 14.0, z0: 16.0, w: 6.0, h: 9.0, shutters: true, leaf: "", carve: false },
            ],
        ),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 16.0, w: 7.0, h: 9.0, shutters: true, leaf: "", carve: false }]),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 16.0, w: 7.0, h: 9.0, shutters: true, leaf: "", carve: false }]),
        ("back", vec![]),
    ]
}

/// Three vertical iron bars and a flat cross bar, mid-wall, embedded in sill and lintel.
fn window_bars(cfg: &Cfg, o: &Opening, face: &str) -> Manifold {
    let (u_, z0, w, h) = (o.u, o.z0, o.w, o.h);
    let b = cfg.fdm_min(0.8, 1.1);
    let ym = T / 2.0;
    let mut parts: Vec<Manifold> = Vec::new();
    for k in [-1.0, 0.0, 1.0] {
        let x = u_ + k * w / 3.0;
        parts.push(bx(x - b / 2.0, x + b / 2.0, ym - b / 2.0, ym + b / 2.0, z0 - 0.5, z0 + h + 0.5));
    }
    // at the kit transom height, so they fuse cleanly
    let zm = z0 + h * 0.55;
    parts.push(bx(u_ - w / 2.0 - 0.5, u_ + w / 2.0 + 0.5, ym - b / 2.0, ym + b / 2.0, zm - b / 2.0, zm + b / 2.0));
    on_face(&union(&parts), face, W, DP)
}

/// Open plank door leaf with iron bands, rivets and a lock plate, plus the runed lintel.
fn door_assembly(cfg: &Cfg) -> Manifold {
    let (u_, w, z0, h) = (DOOR.u, DOOR.w, DOOR.z0, DOOR.h);
    // leaf lies against the wall right of the door
    let (x0, x1) = (u_ + w / 2.0, u_ + w / 2.0 + 12.0);
    let z1 = z0 + h;
    let y0 = cfg.pick(-1.0, -1.3);
    let leaf = door_leaf(cfg, x0, x1, z0, z1);
    let bh = cfg.fdm_min(1.0, 1.2);
    let mut parts = vec![leaf];
    for dz in [8.5, 13.0, 17.5, 22.0] {
        let z = z0 + dz;
        parts.push(bx(x0 + 0.4, x1 - 0.4, y0 - 0.5, y0 + 0.3, z, z + bh));
        if !cfg.fdm {
            let mut x = x0 + 1.0;
            while x < x1 - 0.9 {
                parts.push(sphere(0.5, 12).translate(x, y0 - 0.5, z + bh / 2.0));
                x += 2.4;
            }
        }
    }
    let (xk, zk) = (x1 - 2.2, z0 + 15.3);
    let mut plate = bx(xk - 1.2, xk + 1.2, y0 - 0.4, y0 + 0.1, zk - 1.6, zk + 1.6);
    if !cfg.fdm {
        plate = diff(
            &plate,
            &[
                cyl_y(xk, zk + 0.35, 0.35, y0 - 1.0, y0 - 0.1, 16),
                bx(xk - 0.15, xk + 0.15, y0 - 1.0, y0 - 0.1, zk - 0.7, zk + 0.35),
            ],
        );
    }
    parts.push(plate);
    // runed lintel stone over the door
    let (lx0, lx1) = (u_ - w / 2.0 - 3.4, u_ + w / 2.0 + 3.4);
    let zt = z0 + h;
    let mut lint = stone(lx0, lx1, zt, HW - 0.1, 1.3, 0.3);
    if cfg.fdm {
        lint = diff(&lint, &[bx(lx0 + 1.2, lx1 - 1.2, -3.0, -1.3 + 0.45, zt + 0.7, HW - 0.8)]);
    } else {
        lint = diff(&lint, &[band_cut(cfg, lx0 + 0.6, lx1 - 0.6, zt + 0.1, HW - 0.3, -1.3, 3.0)]);
    }
    parts.push(lint);
    union(&parts)
}

/// L-shaped stone counter (runs A and B) with a chamfered wooden top slab on run A.
fn counter(cfg: &Cfg, top: f64) -> Manifold {
    let zs = top - 1.2;
    let a = bx(-6.0, 18.8, 2.0, 8.0, FLOOR - 0.3, zs);
    let b = bx(14.6, 18.8, 8.0, 17.0, FLOOR - 0.3, zs);
    let jw = cfg.pick(0.25, 0.45);
    let mut joints = [0.0, 6.0, 12.0]
        .into_iter()
        .map(|x| bx(x - jw / 2.0, x + jw / 2.0, 1.65, 2.35, FLOOR + 0.6, zs + 0.01))
        .collect::<Vec<_>>();
    for y in [11.0, 14.0] {
        joints.push(bx(14.25, 14.95, y - jw / 2.0, y + jw / 2.0, FLOOR + 0.6, zs + 0.01));
    }
    let stone = diff(&(&a + &b), &joints);
    let slab = hull(&[bx(-6.0, 18.8, 2.0, 8.0, top - 1.2, top - 1.19), bx(-6.0, 18.8, 1.2, 8.0, top - 0.4, top)]);
    let slab_b = bx(14.6, 18.8, 8.0, 17.0, zs - 0.01, top);
    union(&[stone, slab, slab_b])
}

fn wheel(cfg: &Cfg, top: f64) -> Manifold {
    let (cx, cy) = (10.0, 5.0);
    let zc = top + 4.6;
    let th = cfg.fdm_min(1.0, 1.3);
    let ra = cfg.pick(0.6, 0.7);
    let rr = cfg.fdm_min(0.45, 0.6);
    let mut wh = cyl_y(cx, zc, 4.0, cy - th / 2.0, cy + th / 2.0, cfg.seg(64));
    if !cfg.fdm {
        let ring = &cyl_y(cx, zc, 4.2, cy - 0.2, cy + 0.2, cfg.seg(64)) - &cyl_y(cx, zc, 3.7, cy - 1.0, cy + 1.0, cfg.seg(64));
        wh = &wh - &ring;
    }
    let mut parts = vec![wh, cyl_y(cx, zc, ra, cy - 3.0, cy + 3.0, 20)];
    for yy in [cy - 1.6, cy + 1.6] {
        for s in [-1.0, 1.0] {
            parts.push(rod(v(cx + s * 2.4, yy, top - 0.2), v(cx, yy, zc), rr, cfg.seg(24)));
        }
    }
    // crank on the +Y end
    let ya = cy + 2.6;
    parts.push(rod(v(cx, ya, zc), v(cx, ya, zc + 2.4), rr, cfg.seg(24)));
    parts.push(sphere(0.8, 16).translate(cx, ya, zc + 2.4));
    // water trough
    let wt = cfg.fdm_min(0.8, 1.2);
    let tr = bx(cx - 3.5, cx + 3.5, cy - 2.0, cy + 2.0, top - 0.2, top + 1.6);
    let tr = &tr - &bx(cx - 3.5 + wt, cx + 3.5 - wt, cy - 2.0 + wt, cy + 2.0 - wt, top + 0.8, top + 2.0);
    parts.push(tr);
    union(&parts)
}

fn gem(x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let g = sphere(r, 6).scale(1.0, 1.0, rng.uniform(0.85, 1.15));
    let g = {
        let q = [rng.uniform(0.0, 360.0), rng.uniform(0.0, 360.0), rng.uniform(0.0, 360.0)];
        g.rotate(q[0], q[1], q[2])
    };
    g.translate(x, y, z + r * 0.4)
}

fn gems_and_tray(cfg: &Cfg, top: f64, rng: &mut Rng) -> Manifold {
    let rim = cfg.pick(0.8, 1.0);
    let tray =
        &bx(-4.0, 2.0, 3.0, 7.0, top - 0.1, top + 1.2) - &bx(-4.0 + rim, 2.0 - rim, 3.0 + rim, 7.0 - rim, top + 0.5, top + 2.0);
    let mut parts = vec![tray];
    let gmin = cfg.pick(0.5, 0.6);
    for [x, y] in [[-2.4, 4.5], [-0.6, 4.5], [-2.0, 5.7], [0.0, 5.6]] {
        parts.push({
            let r_a = gmin.max(rng.uniform(0.5, 0.65));
            gem(x, y, top + 0.5, r_a, rng)
        });
    }
    for [x, y] in [[3.0, 3.6], [4.4, 5.5], [3.2, 6.8]] {
        parts.push({
            let r_a = gmin.max(rng.uniform(0.5, 0.8));
            gem(x, y, top, r_a, rng)
        });
    }
    union(&parts)
}

fn scales(cfg: &Cfg, top: f64) -> Manifold {
    let (x, yc) = (16.6, 12.5);
    let rr = cfg.fdm_min(0.4, 0.6);
    let zb = top + 5.0;
    let mut parts = vec![
        bx(x - 1.0, x + 1.0, yc - 1.0, yc + 1.0, top - 0.1, top + 1.0),
        rod(v(x, yc, top + 0.8), v(x, yc, zb), rr, cfg.seg(24)),
        rod(v(x, yc - 3.0, zb), v(x, yc + 3.0, zb), rr, cfg.seg(24)),
    ];
    for s in [-1.0, 1.0] {
        let y = yc + s * 3.0;
        parts.push(cyl(x, y, top + 1.6, 1.3, 0.5, 24));
        parts.push(rod(v(x, y, top + 1.7), v(x, y, zb + 0.1), rr, cfg.seg(24)));
    }
    union(&parts)
}

fn strongbox(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let z = FLOOR;
    let body = bx(x - 4.0, x + 4.0, y - 2.5, y + 2.5, z - 0.2, z + 4.0);
    let lid = &cyl_x(y, z + 4.0, 2.5, x - 4.0, x + 4.0, 32) ^ &bx(x - 5.0, x + 5.0, y - 3.0, y + 3.0, z + 3.99, z + 8.0);
    let mut parts = vec![body, lid];
    let bw = cfg.fdm_min(0.9, 1.1);
    for dx in [-2.6, 2.6] {
        let band = bx(x + dx - bw / 2.0, x + dx + bw / 2.0, y - 2.8, y + 2.8, z - 0.2, z + 4.0);
        let cap = &cyl_x(y, z + 4.0, 2.8, x + dx - bw / 2.0, x + dx + bw / 2.0, 32)
            ^ &bx(x - 5.0, x + 5.0, y - 3.0, y + 3.0, z + 3.99, z + 8.0);
        parts.extend([band, cap]);
    }
    parts.push(bx(x - 1.0, x + 1.0, y - 2.9, y - 2.3, z + 2.2, z + 4.6));
    union(&parts)
}

fn stool(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let rr = cfg.fdm_min(0.45, 0.6);
    let mut parts = vec![cyl(x, y, FLOOR + 6.4, 2.4, 1.0, 32)];
    for k in 0..3 {
        let a = (90.0 + 120.0 * k as f64).to_radians();
        parts.push(rod(
            v(x + 1.4 * a.cos(), y + 1.4 * a.sin(), FLOOR + 6.8),
            v(x + 2.9 * a.cos(), y + 2.9 * a.sin(), FLOOR - 0.2),
            rr,
            cfg.seg(24),
        ));
    }
    union(&parts)
}

fn shelf(cfg: &Cfg) -> Manifold {
    let yb = 20.6;
    let zs = FLOOR + 16.0;
    let th = cfg.fdm_min(1.0, 1.2);
    let top = bx(-14.0, 4.0, yb - 3.0, yb + 0.2, zs - th, zs);
    let bw = cfg.fdm_min(1.0, 1.2);
    let mut parts = vec![top];
    for xc in [-13.0, 3.0] {
        parts.push(hull(&[
            bx(xc - bw / 2.0, xc + bw / 2.0, yb - 3.0, yb - 2.6, zs - th - 0.1, zs - th + 0.1),
            bx(xc - bw / 2.0, xc + bw / 2.0, yb - 0.2, yb + 0.2, zs - th - 2.8, zs - th),
        ]));
    }
    for x in [-9.5, -5.0, -0.5] {
        parts.push(cyl(x, yb - 1.7, zs - 0.1, 1.2, 2.5, 24));
    }
    union(&parts)
}

/// Hanging shop sign left of the door: an iron arm out from the front wall with a brace, two short
/// chains and a board (in the YZ plane, read from the side) with a raised faceted gem on both faces.
fn shop_sign(cfg: &Cfg) -> Manifold {
    // outer face of the front wall
    let yw = YC - DP / 2.0;
    let (x, z) = (-19.0, FLOOR + 29.0);
    let rr = cfg.r_haft(0.45);
    let mut parts = vec![
        bx(x - 0.8, x + 0.8, yw - 0.4, yw + 1.2, z - 2.2, z + 0.8),
        rod(v(x, yw - 0.2, z), v(x, yw - 6.2, z), cfg.r_haft(0.55), cfg.seg(24)),
        rod(v(x, yw - 0.2, z - 2.0), v(x, yw - 4.0, z - 0.1), rr, cfg.seg(24)),
    ];
    let bt = cfg.pick(0.9, 1.2);
    let (y0, y1) = (yw - 6.0, yw - 1.4);
    let (zb0, zb1) = (z - 6.6, z - 2.2);
    for y in [y0 + 0.5, y1 - 0.5] {
        parts.push(rod(v(x, y, z - 0.1), v(x, y, zb1 - 0.1), rr, cfg.seg(24)));
    }
    parts.push(bx(x - bt / 2.0, x + bt / 2.0, y0, y1, zb0, zb1));
    let (yc, zc) = ((y0 + y1) / 2.0, (zb0 + zb1) / 2.0);
    let gem = hull(&[
        bx(x - bt / 2.0 - 0.35, x + bt / 2.0 + 0.35, yc - 1.4, yc + 1.4, zc + 0.5, zc + 0.9),
        bx(x - bt / 2.0 - 0.35, x + bt / 2.0 + 0.35, yc - 0.05, yc + 0.05, zc - 1.4, zc - 1.3),
    ]);
    parts.push(gem);
    union(&parts)
}

/// A heap of n rough ore lumps (squashed, randomly turned spheres) around (x, y) resting at z.
fn rough(x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, n: i64) -> Vec<Manifold> {
    let mut out: Vec<Manifold> = Vec::new();
    for _ in 0..n {
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = rng.uniform(0.0, r);
        let s = rng.uniform(0.7, 1.1);
        out.push(sphere(1.0, 10).scale(s * 1.2, s, s * 0.8).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            x + d * a.cos(),
            y + d * a.sin(),
            z + s * 0.5,
        ));
    }
    out
}

/// Open slatted crate of rough ore on the apron.
fn ore_crate(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let w = cfg.pick(0.8, 1.1);
    let mut c = &bx(x - 3.0, x + 3.0, y - 2.2, y + 2.2, FLOOR - 0.1, FLOOR + 3.4)
        - &bx(x - 3.0 + w, x + 3.0 - w, y - 2.2 + w, y + 2.2 - w, FLOOR + 0.8, FLOOR + 5.0);
    if !cfg.fdm {
        c = diff(
            &c,
            &[1.15, 2.3]
                .into_iter()
                .map(|z| {
                    &bx(x - 3.1, x + 3.1, y - 2.3, y + 2.3, FLOOR + z - 0.12, FLOOR + z + 0.12)
                        - &bx(x - 2.9, x + 2.9, y - 2.1, y + 2.1, FLOOR, FLOOR + 5.0)
                })
                .collect::<Vec<_>>(),
        );
    }
    let fill = bx(x - 3.0 + w - 0.05, x + 3.0 - w + 0.05, y - 2.2 + w - 0.05, y + 2.2 - w + 0.05, FLOOR + 0.7, FLOOR + 2.6);
    union(&[vec![c, fill], rough(x, y, FLOOR + 2.4, 1.6, rng, 6)].concat())
}

/// Split geode on the apron: a rough half-shell lying open side up with crystal points inside.
fn geode(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let r = 2.2;
    let w = cfg.pick(0.8, 1.4);
    let sh = &(&sphere(r, cfg.seg(24)) - &sphere(r - w, cfg.seg(24))) ^ &bx(-5.0, 5.0, -5.0, 5.0, -5.0, 0.0);
    let sh = sh.scale(1.0, cfg.pick(0.85, 1.0), 0.9).translate(x, y, FLOOR + 1.9);
    let mut cr: Vec<Manifold> = Vec::new();
    for _ in 0..7 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let d = rng.uniform(0.0, 0.9);
        let h = rng.uniform(0.9, 1.5);
        let b = cfg.pick(0.35, 0.5);
        cr.push(
            hull(&[bx(-b, b, -b, b, 0.0, 0.01), bx(-0.05, 0.05, -0.05, 0.05, h, h + 0.01)])
                .rotate(rng.uniform(-25.0, 25.0), rng.uniform(-25.0, 25.0), 0.0)
                .translate(x + d * a.cos(), y + d * 0.85 * a.sin(), FLOOR + 0.4),
        );
    }
    union(&[vec![sh, cyl(x, y, FLOOR - 0.1, 1.2, 0.7, 16)], cr].concat())
}

/// Tool rail on the left inner wall (x = -W/2 + T): a batten with pegs carrying four chisels and
/// files and a mallet.
fn tool_rail(cfg: &Cfg) -> Manifold {
    let xw = -W / 2.0 + T;
    let z = FLOOR + 17.0;
    let mut parts = vec![bx(xw - 0.3, xw + 1.0, -10.0, 2.0, z - 0.6, z + 0.6)];
    let rr = cfg.r_haft(0.4);
    for (k, y) in [-8.6, -6.6, -4.6, -2.6].into_iter().enumerate() {
        let l = 4.0 + 0.6 * modulo(k as f64, 2.0);
        parts.push(rod(v(xw + 0.9, y, z - 0.3), v(xw + 0.9, y, z - 0.3 - l), rr, cfg.seg(24)));
        // handle
        parts.push(bx(xw + 0.5, xw + 0.5 + cfg.pick(0.9, 1.2), y - 0.6, y + 0.6, z - 1.8, z - 0.2));
    }
    let my = -0.2;
    parts.push(rod(v(xw + 0.9, my, z - 0.2), v(xw + 0.9, my, z - 4.6), cfg.r_haft(0.45), cfg.seg(24)));
    parts.push(cyl_y(xw + 1.1, z - 5.4, 0.9, my - 1.4, my + 1.4, 16));
    union(&parts)
}

/// Flagstone apron in front of the shop, level with the floor, with grooved joints.
fn apron(rng: &mut Rng) -> Manifold {
    let (y0, y1) = (-G + 0.4, YC - DP / 2.0 + 0.01);
    let (x0, x1) = (-G + 0.4, G - 0.4);
    let slab = bx(x0, x1, y0, y1, 0.0, FLOOR);
    let mut g: Vec<Manifold> = Vec::new();
    for y in arange(y1 - 4.6, y0 + 2.0, -4.6) {
        g.push(bx(x0 - 1.0, x1 + 1.0, y - 0.2, y + 0.2, FLOOR - 0.3, FLOOR + 0.1));
    }
    let ys = [arange(y1, y0, -4.6), vec![y0]].concat();
    for (ya, yb) in ys[1..].iter().copied().zip(ys[..ys.len() - 1].iter().copied()) {
        let mut x = x0 + rng.uniform(2.0, 5.0);
        while x < x1 - 2.0 {
            g.push(bx(x - 0.2, x + 0.2, ya, yb, FLOOR - 0.3, FLOOR + 0.1));
            x += rng.uniform(4.0, 7.0);
        }
    }
    diff(&slab, &g)
}
