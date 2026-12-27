//! Mountain Stone Town (#167): Forge Hall (`mtn_forge_hall`, #172).
//!
//! A large stone smithy with twin hearths, 3x2 squares. Two prints:
//!
//!     hall  - thick dry-stone walls with big corner quoins on a flagstone floor; a large arched
//!             double door with a dressed voussoir ring and a carved chevron lintel in the front,
//!             two small windows each side of it and two high in the back wall. Inside, a forge
//!             hearth at each end: a waist-high stone hearth table with a firepot of coals, set
//!             against a chimney breast with an arched fire recess and a corbelled smoke hood, and
//!             a foot bellows feeding the firepot. Each hearth has its own anvil on a stone block and
//!             a stone quench trough. A tool rack with hanging tongs and hammers on the back wall,
//!             a coal bin and a stack of bar iron complete the room; the middle of the floor is left
//!             clear for figures.
//!     roof  - removable 45-degree slate roof with dry-stone gables, dressed ridge stones and the two
//!             stone chimney stacks that continue the breasts, dropping in on a locating lip
//!
//! Frame: front = -Y, x along the front, z up. The west half is built and mirrored to the east.
use crate::geom::{linspace, modulo, v};
use crate::kits::mountain::{drystone_texture, drystone_walls, foot_bellows, ridge_stones, rune_band, stone, stone_chimney};
use crate::kits::village::{bx, cone, cyl, cyl_x, diff, hull, on_face, prism, rod, sphere, union, Opening, CLEAR, FLOOR, T};
use crate::kits::village_props::anvil;
use crate::kits::village_walls::{floor_flags, gable_roof};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// 70.0 x 40.8 outer walls
const W: f64 = 70.0;
/// 70.0 x 40.8 outer walls
const D: f64 = 40.8;
/// wall height: the arched door is 36 mm tall
const HW: f64 = 42.0;
/// inner face of the west wall
const XI: f64 = -32.6;
/// hearth table east face
const TX1: f64 = -16.6;
/// hearth table half-width
const TY: f64 = 7.2;
/// hearth table top
const ZT: f64 = 11.0;
/// firepot center
const FPX: f64 = -21.0;
/// chimney breast face
const BX1: f64 = -24.6;
/// breast half-width
const BY: f64 = 6.4;
/// breast top, clear of the roof's locating lip
const ZTB: f64 = 38.5;
/// inner faces of the front and back walls
const YI1: f64 = 18.0;
/// inner faces of the front and back walls
const YI0: f64 = -18.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 172;
    let mut rng = Rng::new(seed as u64);
    let qseed = seed + 11;
    let (dw, dh) = (18.0, 36.0);
    let door = Opening { kind: "arch_door", u: 0.0, z0: FLOOR, w: dw, h: dh, leaf: "both", ..Opening::default() };
    let faces = vec![
        (
            "front",
            vec![
                Opening { kind: "window", u: -25.0, z0: 15.0, w: 6.0, h: 8.5, ..Opening::default() },
                door,
                Opening { kind: "window", u: 25.0, z0: 15.0, w: 6.0, h: 8.5, ..Opening::default() },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -16.0, z0: 22.0, w: 6.0, h: 8.0, ..Opening::default() },
                Opening { kind: "window", u: 16.0, z0: 22.0, w: 6.0, h: 8.0, ..Opening::default() },
            ],
        ),
    ];
    let body = drystone_walls(cfg, W, D, HW, &faces, &mut rng, qseed, T, FLOOR, "kit");
    let body = &body - &floor_flags(W, D, FLOOR, &mut rng, T, 5.0);
    // keystone with a carved chevron band over the arch, threshold slab and worn step outside
    let ztop = FLOOR + dh;
    let key = stone(-2.6, 2.6, ztop - 1.2, ztop + 3.0, 1.3, 0.3);
    let mut lint = stone(-dw / 2.0 - 2.4, dw / 2.0 + 2.4, ztop + 2.2, HW - 0.4, 0.9, 0.3);
    if !cfg.fdm {
        lint = diff(&lint, &[rune_band(cfg, -dw / 2.0 - 1.8, dw / 2.0 + 1.8, ztop + 2.4, HW - 0.6, -0.9, 2.8)]);
    }
    let mut step = stone(-dw / 2.0 - 2.5, dw / 2.0 + 2.5, 0.0, FLOOR, 2.8, T);
    if !cfg.fdm {
        step = diff(&step, &[bx(-dw / 2.0 - 3.0, dw / 2.0 + 3.0, -1.6 - 0.17, -1.6 + 0.17, FLOOR - 0.3, FLOOR + 1.0)]);
    }
    let body = &body + &on_face(&union(&[lint, key, step]), "front", W, D);
    // twin hearths: build the west one, mirror it to the east wall
    let west = union(&[
        hearth(cfg, &mut Rng::new((seed + 3) as u64)),
        anvil_block(cfg, XI + 20.0, -3.0, 10.0),
        quench_trough(cfg, XI + 17.0, XI + 28.0, YI1 - 5.6, YI1 - 0.05),
    ]);
    let east = union(&[
        hearth(cfg, &mut Rng::new((seed + 13) as u64)),
        anvil_block(cfg, XI + 20.0, -3.0, -15.0),
        quench_trough(cfg, XI + 17.0, XI + 28.0, YI1 - 5.6, YI1 - 0.05),
    ])
    .mirror([1.0, 0.0, 0.0]);
    let furn = vec![
        tool_rack(cfg),
        coal_bin(cfg, XI + 0.2, XI + 11.0, YI0 + 0.2, YI0 + 8.0, &mut Rng::new((seed + 7) as u64)),
        bar_stack(cfg, -XI - 14.0, -XI - 1.0, YI0 + 0.2, &mut Rng::new((seed + 8) as u64)),
    ];
    let hall = union(&[vec![body, west, east], furn].concat());
    // removable slate roof: dry-stone gables, ridge stones, two chimney stacks
    let (roof, info) =
        gable_roof(cfg, W, D, HW, &mut Rng::new((seed + 1) as u64), 45.0, "slate", 2.6, 2.0, T, "none", None, None, 3.0, None);
    let (r_und, r_top) = (info.ridge_under, info.ridge_top);
    let tri = vec![[-D / 2.0, HW], [D / 2.0, HW], [0.0, r_und + 0.2]];
    let mut gst: Vec<Manifold> = Vec::new();
    for s in [-1, 1] {
        let xo = s as f64 * W / 2.0;
        let st = drystone_texture(
            D,
            HW,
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
    let ridge = ridge_stones(cfg, -W / 2.0 - 2.0, W / 2.0 + 2.0, r_top + 0.4, 6.0, 0.35, false, 0);
    let cx0 = XI + CLEAR;
    let mut chims: Vec<Manifold> = Vec::new();
    for [s, sd] in [[1, 30], [-1, 31]] {
        let c = stone_chimney(
            cx0,
            BX1 - CLEAR,
            -BY + 0.6,
            BY - 0.6,
            HW - 3.0,
            r_top - 5.0,
            r_top + 6.5,
            &mut Rng::new((seed + sd) as u64),
            5.0,
        );
        chims.push(if s > 0 { c.clone() } else { c.mirror([1.0, 0.0, 0.0]) });
    }
    let roof = union(&[vec![roof, ridge], chims, gst].concat());
    Ok(Built { pieces: vec![("hall", hall), ("roof", roof)], info: Vec::new() })
}

/// Forge hearth against the west wall: a dry-stone hearth table with a dressed cap slab and a
/// firepot of coals; behind it a chimney breast with an arched fire recess over the table, a
/// corbelled smoke hood above the recess, and a foot bellows whose nozzle enters the table's
/// back face at the firepot.
fn hearth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    // hearth table: plain core, dry-stone faces, cap slab with a 45-degree chamfered underside
    let core = bx(XI - 0.1, TX1, -TY, TY, FLOOR - 0.3, ZT - 1.2);
    let tex = vec![
        drystone_texture(2.0 * TY, FLOOR, ZT - 1.6, rng, 0, true, 31, 3.6, 2.4, 0.45, [0.2, 0.5], [2.0, 3.0], [2.4, 4.6])
            .rotate(0.0, 0.0, 90.0)
            .translate(TX1, 0.0, 0.0),
        drystone_texture(TX1 - XI, FLOOR, ZT - 1.6, rng, 1, true, 31, 3.6, 2.4, 0.45, [0.2, 0.5], [2.0, 3.0], [2.4, 4.6])
            .translate((XI + TX1) / 2.0, -TY, 0.0),
        drystone_texture(TX1 - XI, FLOOR, ZT - 1.6, rng, 1, true, 31, 3.6, 2.4, 0.45, [0.2, 0.5], [2.0, 3.0], [2.4, 4.6])
            .rotate(0.0, 0.0, 180.0)
            .translate((XI + TX1) / 2.0, TY, 0.0),
    ];
    let tex = tex.iter().map(|t| t ^ &bx(XI, TX1 + 2.0, -TY - 2.0, TY + 2.0, 0.0, ZT)).collect::<Vec<_>>();
    let o = 0.8;
    let cap = hull(&[
        bx(XI - 0.1, TX1, -TY, TY, ZT - 1.2 - o, ZT - 1.2 - o + 0.01),
        bx(XI - 0.1, TX1 + o, -TY - o, TY + o, ZT - 1.2, ZT),
    ]);
    let pot = cone(FPX, 0.0, ZT - 1.6, 3.2, 3.8, 3.0, cfg.seg(48));
    let mut table = diff(&union(&[vec![core, cap], tex].concat()), &[pot]);
    // joints between the cap slabs
    if !cfg.fdm {
        table = diff(&table, &[bx(XI + 6.0 - 0.17, XI + 6.0 + 0.17, -TY - 2.0, TY + 2.0, ZT - 1.0, ZT + 1.0)]);
    }
    out.push(table);
    let mut crng = Rng::new(rng.integers(0, 1 << 30) as u64);
    // a low mound of fuel filling the firepot, with coals half bedded on its surface
    let mound = sphere(1.0, 32).scale(3.4, 3.4, 1.5).translate(FPX, 0.0, ZT - 1.6);
    out.push(&mound ^ &bx(FPX - 4.0, FPX + 4.0, -4.0, 4.0, ZT - 1.7, ZT + 2.0));
    for _ in 0..16 {
        let (a, rr) = (crng.uniform(0.0, 2.0 * PI), crng.uniform(0.0, 2.6));
        let r = crng.uniform(0.6, 0.95);
        let zs = ZT - 1.6 + 1.5 * (1.0 - (rr / 3.4).powi(2)).max(0.0).sqrt();
        out.push(sphere(r, 12).translate(FPX + rr * a.cos(), rr * a.sin(), zs));
    }
    // chimney breast with an arched recess over the table, the throat rising behind it
    let breast = bx(XI - 0.1, BX1, -BY, BY, ZT - 0.3, ZTB);
    let (rw, rh) = (7.6, 11.0);
    // arch springing
    let zr = ZT + rh - rw / 2.0;
    let recess = &bx(BX1 - 5.0, BX1 + 1.0, -rw / 2.0, rw / 2.0, ZT - 0.2, zr)
        + &cyl_x(0.0, zr, rw / 2.0, BX1 - 5.0, BX1 + 1.0, cfg.seg(48));
    let throat = bx(BX1 - 4.6, BX1 - 1.6, -1.8, 1.8, ZT + 2.0, ZTB + 1.0);
    let breast = diff(&breast, &[recess, throat]);
    let btex = drystone_texture(2.0 * BY, ZT, ZTB, rng, 0, true, 33, 3.6, 2.4, 0.45, [0.2, 0.5], [2.0, 3.2], [2.4, 4.6]);
    let btex = btex.rotate(0.0, 0.0, 90.0).translate(BX1, 0.0, 0.0);
    // smoke hood springs above the voussoir ring
    let zh = ZT + rh + 2.6;
    let btex = diff(
        &btex,
        &[
            bx(BX1 - 1.0, BX1 + 2.0, -rw / 2.0 - 1.8, rw / 2.0 + 1.8, ZT - 1.0, zr + rw / 2.0 + 2.0),
            bx(BX1 - 1.0, BX1 + 6.0, -BY - 1.0, BY + 1.0, zh - 0.2, zh + 6.4),
        ],
    );
    let mut ring = &(&cyl_x(0.0, zr, rw / 2.0 + 1.8, BX1 - 0.1, BX1 + 0.7, cfg.seg(48))
        - &cyl_x(0.0, zr, rw / 2.0, BX1 - 1.0, BX1 + 2.0, cfg.seg(48)))
        - &bx(BX1 - 1.0, BX1 + 2.0, -10.0, 10.0, 0.0, zr);
    if !cfg.fdm {
        ring = diff(
            &ring,
            &[-60.0, -30.0, 0.0, 30.0, 60.0]
                .into_iter()
                .map(|a| bx(-0.2, 0.2, -0.2, 0.2, 0.0, rw / 2.0 + 2.4).rotate(a, 0.0, 0.0).translate(BX1 + 0.5, 0.0, zr))
                .collect::<Vec<_>>(),
        );
    }
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                BX1 - 0.1,
                BX1 + 0.7,
                (s * rw / 2.0).min(s * (rw / 2.0 + 1.8)),
                (s * rw / 2.0).max(s * (rw / 2.0 + 1.8)),
                ZT - 0.2,
                zr,
            )
        })
        .collect::<Vec<_>>();
    // corbelled hood: a 45-degree underside rising off the breast face, a carved band on its face
    let hp = 3.6;
    let mut hood =
        hull(&[bx(BX1 - 0.1, BX1, -BY, BY, zh, zh + 6.0), bx(BX1 - 0.1, BX1 + hp, -BY - 0.6, BY + 0.6, zh + hp, zh + 6.0)]);
    if !cfg.fdm {
        let rb = rune_band(cfg, -BY + 0.2, BY + 0.2, zh + hp + 0.1, zh + 5.9, 0.0, 2.6);
        hood = &hood - &rb.rotate(0.0, 0.0, 90.0).translate(BX1 + hp, 0.0, 0.0);
    }
    out.extend([breast, btex, ring, hood]);
    out.extend(jambs);
    // coals glowing in the recess, a poker leaning on the breast
    for k in 0..4 {
        out.push(sphere(0.8, 12).translate(BX1 - 3.0 + 0.9 * k as f64, -1.4 + 1.3 * modulo(k as f64, 3.0), ZT - 0.2));
    }
    out.push(rod(v(TX1 - 0.4, -TY - 0.6, FLOOR + 0.2), v(BX1 + 0.8, -BY - 0.8, ZT + 11.0), cfg.r_haft(0.45), 12));
    // foot bellows between the table and the back wall, nozzle into the table's back face
    // built along +X with the nozzle tip at x = +2; turned so it points -Y, the body runs from
    // y = 0.4 to 9 and the nozzle tip reaches y = -2, then moved so the nozzle buries in the table
    let bl = foot_bellows(cfg, -9.0, -0.4, 0.0, FLOOR - 0.3);
    out.push(bl.rotate(0.0, 0.0, -90.0).translate(FPX, TY + 0.6, 0.0));
    union(&out)
}

/// Anvil on a squat dressed stone block, scaled up to suit the hall.
fn anvil_block(cfg: &Cfg, x: f64, y: f64, rot: f64) -> Manifold {
    let s = 1.35;
    let bh = 5.6;
    let mut block = hull(&[bx(-3.6, 3.6, -2.6, 2.6, 0.0, bh - 0.6), bx(-3.2, 3.2, -2.2, 2.2, bh, bh + 0.01)]);
    if !cfg.fdm {
        block = diff(
            &block,
            &[1.8, 3.6]
                .into_iter()
                .map(|z| &bx(-4.0, 4.0, -3.0, 3.0, z - 0.17, z + 0.17) - &bx(-3.2, 3.2, -2.2, 2.2, -1.0, 9.0))
                .collect::<Vec<_>>(),
        );
    }
    let a = anvil(cfg, 0.0, 0.0, 0.0).scale(s, s, s).translate(0.0, 0.0, bh - 0.05);
    union(&[block, a]).rotate(0.0, 0.0, rot).translate(x, y, FLOOR - 0.3)
}

/// Stone quench trough: a chamfered block hollowed to a water surface 1 mm below the rim,
/// ripple rings on the water and a pair of tongs resting across the rim.
fn quench_trough(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64) -> Manifold {
    let zt = FLOOR + 7.0;
    let rim = cfg.fdm_min(1.2, 1.5);
    let body = hull(&[bx(x0, x1, y0, y1, FLOOR - 0.3, zt - 0.5), bx(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, zt, zt + 0.01)]);
    let water = bx(x0 + rim, x1 - rim, y0 + rim, y1 - rim, zt - 1.0, zt + 1.0);
    let mut trough = diff(&body, &[water]);
    if !cfg.fdm {
        let (cx, cy) = ((x0 + x1) / 2.0 + 1.5, (y0 + y1) / 2.0);
        trough = diff(
            &trough,
            &[0.9, 1.7]
                .into_iter()
                .map(|r| &cyl(cx, cy, zt - 1.25, r, 0.5, cfg.seg(40)) - &cyl(cx, cy, zt - 2.0, r - 0.3, 2.0, cfg.seg(40)))
                .collect::<Vec<_>>(),
        );
        trough = diff(
            &trough,
            &[FLOOR + 3.0]
                .into_iter()
                .map(|z| bx(x0 - 1.0, x1 + 1.0, y0 - 1.0, y0 + 0.17, z - 0.17, z + 0.17))
                .collect::<Vec<_>>(),
        );
    }
    let rr = cfg.r_haft(0.45);
    let xm = (x0 + x1) / 2.0 - 2.0;
    let tongs = vec![
        rod(v(xm - 1.0, y0 - 0.6, zt + rr), v(xm + 1.4, y1 + 0.6, zt + rr), rr, 12),
        rod(v(xm + 1.0, y0 - 0.6, zt + rr), v(xm - 0.8, y1 + 0.6, zt + 2.2 * rr), rr, 12),
    ];
    union(&[vec![trough], tongs].concat())
}

/// Plank rack on the back wall between the windows: pegs with hanging tongs and hammers.
fn tool_rack(cfg: &Cfg) -> Manifold {
    let y = YI1;
    let (z0, z1) = (FLOOR + 20.0, FLOOR + 24.0);
    let (x0, x1) = (-9.0, 9.0);
    let mut board = bx(x0, x1, y - 1.2, y + 0.1, z0, z1);
    if !cfg.fdm {
        board = diff(&board, &[bx(x0 - 1.0, x1 + 1.0, y - 1.5, y - 0.9, (z0 + z1) / 2.0 - 0.17, (z0 + z1) / 2.0 + 0.17)]);
    }
    let mut out = vec![board];
    let rr = cfg.r_haft(0.45);
    for (i, x) in linspace(x0 + 2.0, x1 - 2.0, 5).enumerate() {
        // peg
        out.push(rod(v(x, y - 1.0, z0 + 1.6), v(x, y - 2.4, z0 + 2.0), cfg.fdm_min(0.5, 0.6), 12));
        // hammer hanging head down
        if i % 2 == 0 {
            out.push(bx(x - 0.6, x + 0.6, y - 2.4, y - 1.1, z0 - 9.0, z0 + 2.4));
            out.push(bx(x - 1.8, x + 1.8, y - 2.9, y - 1.2, z0 - 10.6, z0 - 8.4));
        } else {
            // tongs: two jaws hanging in a narrow V
            out.push(rod(v(x, y - 2.0, z0 + 2.2), v(x - 0.9, y - 2.0, z0 - 10.0), rr, 12));
            out.push(rod(v(x, y - 2.0, z0 + 2.2), v(x + 0.9, y - 2.0, z0 - 10.0), rr, 12));
        }
    }
    union(&out)
}

/// Low dry-stone kerbed bin heaped with coal.
fn coal_bin(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, rng: &mut Rng) -> Manifold {
    let kerb = cfg.fdm_min(1.4, 1.6);
    let zk = FLOOR + 3.4;
    let b = diff(&bx(x0, x1, y0, y1, FLOOR - 0.3, zk), &[bx(x0 + kerb, x1 - kerb, y0 + kerb, y1 - kerb, FLOOR + 0.6, zk + 1.0)]);
    let mut lumps: Vec<Manifold> = Vec::new();
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    for _ in 0..26 {
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.0, 1.0).powf(0.7));
        let x = cx + rr * a.cos() * ((x1 - x0) / 2.0 - kerb - 0.6);
        let y = cy + rr * a.sin() * ((y1 - y0) / 2.0 - kerb - 0.6);
        let r = rng.uniform(0.7, 1.1);
        lumps.push(sphere(r, 10).translate(x, y, FLOOR + 0.6 + (1.0 - rr) * 3.6));
    }
    union(&[vec![b], lumps].concat())
}

/// Bundle of square bar iron on two timber bearers against the front wall.
fn bar_stack(cfg: &Cfg, x0: f64, x1: f64, y: f64, rng: &mut Rng) -> Manifold {
    let mut out =
        [x0 + 1.5, x1 - 2.9].into_iter().map(|x| bx(x, x + 1.4, y, y + 6.0, FLOOR - 0.3, FLOOR + 1.0)).collect::<Vec<_>>();
    let bs = cfg.fdm_min(1.0, 1.2);
    for row in 0..2 {
        for k in 0..4 - row {
            let yy = y + 0.6 + row as f64 * (bs / 2.0 + 0.05) + k as f64 * (bs + 0.1);
            out.push(bx(
                x0 + rng.uniform(0.0, 0.8),
                x1 - rng.uniform(0.0, 0.8),
                yy,
                yy + bs,
                FLOOR + 1.0 + row as f64 * (bs - 0.05),
                FLOOR + 1.0 + row as f64 * (bs - 0.05) + bs,
            ));
        }
    }
    union(&out)
}
