//!
use crate::geom::{linspace, v, V3};
use crate::kits::capital::bookcase;
use crate::kits::infernal::{
    basalt_face, corner_irons, fanged_arch, flags, flame, glyph, hook, horned_mask, iron_chain, lava_plate, pol, square_frustum,
    ZG,
};
use crate::kits::underdark::{ball, shackles};
use crate::kits::village::{
    add2, arange, bx, chain, cone, cyl, cyl_y, diff, hull, hull_points, make_room, minmax, on_face, prism, rod, scale2, sub2,
    union, CLEAR, G, T,
};
use crate::kits::village_arch::{arch_cut, springing, voussoirs};
use crate::kits::village_props::skull;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::{CrossSection, JoinType};

/// half-size of the walls, outside and inside
const W: f64 = 15.0;
/// reach of the stair from the wall
const SW: f64 = 7.9;
/// seams: ground floor / library / platform
const Z1: f64 = 34.4;
/// half-size of the walls, outside and inside
const WI: f64 = 12.6;
const LIP: f64 = 1.6;
/// floor top above its seam
const FL: f64 = 3.6;
/// seams: ground floor / library / platform
const Z2: f64 = 70.4;
/// pillar centers on the platform
const PX: f64 = 12.9;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(235);
    let st = stair_solids();
    let [lo, mid, top] = stair_dress(cfg);
    let mut pieces = vec![
        ("ground", tower_ground(cfg, &mut rng, &st, &lo)),
        ("library", tower_library(cfg, &mut rng, &st, &mid)),
        ("platform", tower_platform(cfg, &mut rng, &st, &top)),
    ];
    make_room(&mut pieces, "library", "platform", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// One step on a corbel: tread zt from a0 to a1 along the wall, underside rising outward at 45 degrees. Built for the
/// back wall (`run` "x") or the left wall ("y").
fn corbel_step(a0: f64, a1: f64, zt: f64, run: &str) -> Manifold {
    let p = vec![[W - 0.3, zt], [W + SW, zt], [W + SW, zt - 2.4], [W - 0.3, zt - 2.4 - SW - 0.3]];
    if run == "x" {
        return prism(&p, a0, a1);
    }
    // back wall -> left wall: x -> y
    prism(&p, a0, a1).rotate(0.0, 0.0, 90.0)
}

/// Outside stair: solid flight up the right wall, corbelled flights along the back and up the left wall.
fn stair_solids() -> Manifold {
    let mut m: Vec<Manifold> = Vec::new();
    let mut zt = ZG;
    let y = -15.3;
    // flight A, solid
    for i in 0..11 {
        zt += 2.4;
        m.push(bx(W - 0.3, W + SW, y + 2.8 * i as f64, W + 0.6, ZG - 0.5, zt));
    }
    // 30.8: corner pier
    zt += 2.4;
    m.push(bx(W - 0.3, W + SW, W - 0.2, W + SW, ZG - 0.5, zt));
    let mut x = 15.2;
    // flight B; the third is the library landing at 38
    for w in [2.8, 2.8, 11.2, 3.3, 3.3, 3.3, 3.3] {
        zt += 2.4;
        m.push(corbel_step(x - w, x + 0.05, zt, "x"));
        x -= w;
    }
    // corner landing on a claw-like corbel
    let mut zt = 50.0;
    let (s, e) = (W + SW, W - 0.3);
    m.push(hull_points(
        &[
            {
                let mut list = Vec::new();
                for a in [e, s] {
                    for b in [e, s] {
                        for z in [zt - 2.4, zt] {
                            list.push(v(-a, b, z));
                        }
                    }
                }
                list
            },
            vec![v(-e, e, zt - 14.4), v(-e, W + 1.0, zt - 14.0), v(-W - 1.0, e, zt - 14.0)],
        ]
        .concat(),
    ));
    let mut y = 17.6;
    // flight C; the last is the platform landing at 74
    for i in 0..10 {
        let w = if i < 9 { 2.6 } else { 9.2 };
        zt += 2.4;
        m.push(corbel_step(y - w, y + 0.05, zt, "y"));
        y -= w;
    }
    union(&m)
}

/// Dress of the stair by piece: claw ribs under the corbels, nosings' posts and chains, arches in the solid flight.
fn stair_dress(cfg: &Cfg) -> [Vec<Manifold>; 3] {
    let (mut lo, mut mid, mut top) = (Vec::new(), Vec::new(), Vec::new());
    let pr = cfg.pick(0.6, 0.8);
    let post = |x: f64, y: f64, z: f64, h: f64| -> Manifold {
        let q = pr + 0.35;
        union(&[
            cyl(x, y, z - 0.4, pr, h + 0.4, 12),
            square_frustum(q, z + h - 1.2, q, z + h - 0.2, x, y),
            square_frustum(q, z + h - 0.21, cfg.pick(0.35, 0.5), z + h + 1.5, x, y),
        ])
    };
    let pts = [
        [0.0, 3.0, 6.0, 9.0]
            .into_iter()
            .map(|i| [W + SW - 1.1, -15.3 + 2.8 * (i + 0.5), ZG + 2.4 * (i + 1.0)])
            .collect::<Vec<_>>(),
        vec![[W + SW - 1.1, W + SW - 1.1, 30.8]],
    ]
    .concat();
    for p in pts.iter().copied() {
        lo.push(post(p[0], p[1], p[2], 5.2));
    }
    for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
        lo.push(iron_chain(cfg, V3(p) + V3([0.0, 0.0, 4.4]), V3(q) + V3([0.0, 0.0, 4.4]), 0.9, None));
    }
    let yo = W + SW - 1.1;
    let pts = vec![[8.6, yo, 38.0], [-0.6, yo, 38.0], [-3.25 - 3.3 * 1.5 - 1.6, yo, 45.2], [-W - SW + 1.1, yo, 50.0]];
    for p in pts.iter().copied() {
        mid.push(post(p[0], p[1], p[2], 5.2));
    }
    for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
        mid.push(iron_chain(cfg, V3(p) + V3([0.0, 0.0, 4.4]), V3(q) + V3([0.0, 0.0, 4.4]), 0.9, None));
    }
    let pts = [0.0, 3.0, 6.0].into_iter().map(|i| [-yo, 17.6 - 2.6 * (i + 0.5), 50.0 + 2.4 * (i + 1.0)]).collect::<Vec<_>>();
    for p in pts.iter().copied() {
        mid.push(post(p[0], p[1], p[2], 5.2));
    }
    for (p, q) in pts.windows(2).map(|w| (w[0], w[1])) {
        mid.push(iron_chain(cfg, V3(p) + V3([0.0, 0.0, 4.4]), V3(q) + V3([0.0, 0.0, 4.4]), 0.9, None));
    }
    let pts = vec![[-yo, -6.8, 74.0], [-yo, -14.0, 74.0]];
    for p in pts.iter().copied() {
        top.push(post(p[0], p[1], p[2], 5.2));
    }
    top.push(iron_chain(cfg, V3(pts[0]) + V3([0.0, 0.0, 4.4]), V3(pts[1]) + V3([0.0, 0.0, 4.4]), 0.9, None));
    // claw ribs under the corbels (above the seam they belong to the library)
    let rib = |a: f64, zt: f64, face: &str| -> Manifold {
        let c = hook(
            cfg,
            &[v(a, W - 0.4, zt - 12.6), v(a, W + 2.6, zt - 9.6), v(a, W + SW - 0.4, zt - 5.6), v(a, W + SW - 0.6, zt - 2.6)],
            1.15,
            0.7,
            7,
            12,
        );
        if face == "x" {
            c.clone()
        } else {
            c.rotate(0.0, 0.0, 90.0)
        }
    };
    mid.extend([rib(-3.25, 40.4 + 7.6, "x"), rib(-9.9, 45.2 + 2.4, "x")]);
    for i in [1.0, 3.0, 5.0, 7.0] {
        mid.push(rib(17.6 - 2.6 * (i + 0.5), 50.0 + 2.4 * (i + 1.0), "y"));
    }
    mid.push(rib(-10.2, 72.4, "y"));
    [lo, mid, top]
}

fn sq_ring(a: f64, b: f64, z0: f64, z1: f64) -> Manifold {
    &bx(-a, a, -a, a, z0, z1) - &bx(-b, b, -b, b, z0 - 1.0, z1 + 1.0)
}

/// Ledge with a 45-degree underside round the inside of the wall top z, and the locating lip on it.
fn sq_lip(z: f64) -> Manifold {
    let led =
        &sq_ring(WI + 0.3, WI - LIP, z - 0.8 - LIP, z) - &square_frustum(WI, z - 0.8 - LIP - 0.001, WI - LIP, z - 0.8, 0.0, 0.0);
    &led + &sq_ring(WI, WI - LIP, z - 0.01, z + 1.8)
}

/// Binding cell in the back half of the ground floor: a barred screen with a hinged gate, wall shackles, a carved
/// binding ring in the floor and what is left of the last guest. Returns (solids, cutters).
fn cell(cfg: &Cfg) -> [Vec<Manifold>; 2] {
    let (y, r) = (1.6, cfg.pick(0.5, 0.65));
    let zt = ZG + 22.0;
    let mut m = [ZG + 0.8, ZG + 11.0, zt]
        .into_iter()
        .map(|z| bx(-WI - 0.2, WI + 0.2, y - 0.75, y + 0.75, z - 0.7, z + 0.7))
        .collect::<Vec<_>>();
    for (_, x) in arange(-11.2, 11.3, 2.24).into_iter().enumerate() {
        m.extend([cyl(x, y, ZG, r, zt - ZG, 12), cone(x, y, zt + 0.5, r + 0.25, cfg.pick(0.35, 0.55), 2.6, 12)]);
    }
    // gate posts
    for x in [-3.36, 5.6] {
        m.push(bx(x - 0.8, x + 0.8, y - 1.05, y + 1.05, ZG, zt + 0.7));
    }
    // lock case
    m.push(bx(3.0, 5.4, y - 1.2, y + 1.0, ZG + 9.4, ZG + 12.6));
    // hinges
    for z in [ZG + 4.5, ZG + 17.0] {
        m.push(bx(-4.6, -2.0, y - 1.05, y + 1.0, z - 0.9, z + 0.9));
    }
    m.extend([shackles(cfg, -6.2, WI + 0.1, ZG + 17.5, 7.0, 0.0), shackles(cfg, 6.2, WI + 0.1, ZG + 17.5, 7.0, 0.0)]);
    m.extend([
        skull(cfg, -9.6, 9.6, ZG + 1.3, 3.2, 35.0),
        chain(&[v(-10.6, 5.2, ZG + 0.5), v(-7.2, 6.6, ZG + 0.5)], &[0.6], 12),
        chain(&[v(-10.2, 6.8, ZG + 0.6), v(-8.0, 4.6, ZG + 0.6)], &[0.6], 12),
    ]);
    let lw = cfg.pick(0.6, 0.8);
    let mut c = [4.4, 2.8]
        .into_iter()
        .map(|q| &cyl(1.5, 7.2, ZG - 0.45, q + lw / 2.0, 1.0, 48) - &cyl(1.5, 7.2, ZG - 1.0, q - lw / 2.0, 3.0, 48))
        .collect::<Vec<_>>();
    for k in 0..8 {
        c.push(bx(-0.4, 0.4, 3.0, 4.2, ZG - 0.45, ZG + 1.0).rotate(0.0, 0.0, 45.0 * k as f64).translate(1.5, 7.2, 0.0));
    }
    [m, c]
}

/// Cutter: staggered block joints on the four inner faces of a square room of half-size h.
fn inner_joints(cfg: &Cfg, h: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let (g, dep) = (cfg.pick(0.35, 0.6), 0.35);
    let mut m: Vec<Manifold> = Vec::new();
    let zs = arange(z0 + 4.4, z1 - 1.0, 4.4);
    for f in 0..4 {
        let mut c =
            zs.iter().copied().map(|z| bx(-h + 0.4, h - 0.4, h - 0.2, h + dep, z - g / 2.0, z + g / 2.0)).collect::<Vec<_>>();
        // FDM: courses only
        for (i, z) in if cfg.fdm { Vec::new() } else { [vec![z0], zs.clone()].concat() }.into_iter().enumerate() {
            for mut x in arange(-h + (if i % 2 != 0 { 3.4 } else { 6.8 }), h - 1.5, 6.8) {
                x += rng.uniform(-0.7, 0.7);
                c.push(bx(x - g / 2.0, x + g / 2.0, h - 0.2, h + dep, z, (z + 4.4).min(z1)));
            }
        }
        m.push(union(&c).rotate(0.0, 0.0, 90.0 * f as f64));
    }
    union(&m)
}

/// Wall torch: claw bracket and flame; wall behind at +Y before the turn.
fn sconce(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, rng: &mut Rng) -> Manifold {
    let b = vec![
        hook(cfg, &[v(0.0, 0.3, -2.6), v(0.0, -2.0, -2.4), v(0.0, -1.9, 0.0)], 0.75, 0.6, 6, 12),
        cone(0.0, -1.9, -0.6, 0.7, 1.25, 1.4, 16),
    ];
    (&union(&b) + &flame(cfg, 0.0, -1.9, 0.7, 3.4, 1.0, rng, 4)).rotate(0.0, 0.0, ang).translate(x, y, z)
}

fn tower_ground(cfg: &Cfg, rng: &mut Rng, stair: &Manifold, dress: &[Manifold]) -> Manifold {
    let w = 2.0 * W;
    let walls = &bx(-W, W, -W, W, 0.0, Z1) - &bx(-WI, WI, -WI, WI, ZG, Z1 + 1.0);
    let door = arch_cut(cfg, "pointed", 0.0, ZG, 10.0, 30.0, T);
    let mut m = vec![
        lava_plate(
            cfg,
            G - 0.2,
            G - 0.2,
            rng,
            5.6,
            &(&bx(-W - 0.8, W + SW, -W - 0.8, W + 0.8, 0.0, 10.0) + &bx(W - 1.0, W + SW, W - 1.0, W + SW, 0.0, 10.0)),
        ),
        walls,
        sq_lip(Z1),
    ];
    m.extend([
        &square_frustum(W + 1.3, 0.5, W + 1.3, ZG + 2.2, 0.0, 0.0) - &bx(-W + 1.0, W - 1.0, -W + 1.0, W - 1.0, -1.0, 9.0),
        &square_frustum(W + 1.3, ZG + 2.19, W, ZG + 3.5, 0.0, 0.0) - &bx(-W + 1.0, W - 1.0, -W + 1.0, W - 1.0, -1.0, 9.0),
    ]);
    let door_f = on_face(&door, "front", w, w);
    let faces = ["front", "left", "back"]
        .into_iter()
        .map(|f| on_face(&basalt_face(cfg, w, ZG + 3.0, Z1, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]), f, w, w))
        .collect::<Vec<_>>();
    m.push(stair ^ &bx(-30.0, 30.0, -30.0, 30.0, 0.0, Z1));
    // right side: the solid flight is faced like the walls, with two sunken arches holding skulls
    let side = basalt_face(cfg, W + SW + 15.3, ZG, 30.8, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[])
        .rotate(0.0, 0.0, 90.0)
        .translate(W + SW - 0.02, (W + SW - 15.3) / 2.0, 0.0);
    let clip = union(
        &[
            (0..11)
                .map(|i| bx(0.0, 30.0, -15.3 + 2.8 * i as f64, 30.0, 0.0, ZG + 2.4 * (i as f64 + 1.0) - 0.5))
                .collect::<Vec<_>>(),
            vec![bx(0.0, 30.0, W, 30.0, 0.0, 30.3)],
        ]
        .concat(),
    );
    let pier = basalt_face(cfg, SW + 0.6, ZG, 30.3, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[])
        .rotate(0.0, 0.0, 180.0)
        .translate(W + SW / 2.0, W + SW - 0.02, 0.0);
    m.extend([&side ^ &clip, pier]);
    m.push(on_face(&basalt_face(cfg, w, ZG, Z1, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]), "right", w, w));
    let m = union(&m);
    // arched recesses in the stair wall
    let (mut niches, mut fill) = (Vec::new(), Vec::new());
    for [y, h] in [[3.0, 11.0], [10.6, 17.5], [18.9, 23.5]] {
        let c = &arch_cut(cfg, "pointed", 0.0, ZG + 2.0, 4.6, h, 4.0).translate(0.0, -0.8, 0.0)
            ^ &bx(-9.0, 9.0, -3.0, 2.6, 0.0, 60.0);
        let put = |q: &Manifold| q.rotate(0.0, 0.0, 90.0).translate(W + SW, y, 0.0);
        niches.push(put(&c));
        fill.extend([
            put(&voussoirs(cfg, "pointed", 0.0, ZG + 2.0, 4.6, h, 1.2, -1.0, 0.4, None, false, false, None)),
            put(&bx(-3.4, 3.4, -1.3, 1.5, ZG + 1.0, ZG + 2.2)),
        ]);
        for k in 0..((h - 2.5) / 4.6).floor() as i64 {
            fill.push(put(&skull(cfg, 0.0, 1.3, ZG + 4.2 + 4.6 * k as f64, 3.5, 0.0)));
            fill.push(put(&bx(-2.5, 2.5, 0.2, 2.8, ZG + 6.4 + 4.6 * k as f64 - 0.5, ZG + 6.4 + 4.6 * k as f64 + 0.4)));
        }
    }
    // the shell and its faces, then cut the door and joints
    let [cs, cc] = cell(cfg);
    let cut = [
        vec![
            &door_f + &bx(-5.0, 5.0, -W - 2.5, -W, ZG, ZG + 21.34),
            inner_joints(cfg, WI, ZG, Z1 - 2.6, rng),
            flags(cfg, -WI + 0.1, WI - 0.1, -WI + 0.1, 0.4, ZG, rng, 4.6, cfg.choose(0x33a7, 0x77c0)),
        ],
        cc,
        niches,
    ]
    .concat();
    let m = diff(&union(&[vec![m], faces].concat()), &cut);
    let mut add = [
        vec![
            on_face(
                &(&fanged_arch(
                    cfg,
                    10.0,
                    30.0,
                    -1.5,
                    0.5,
                    ZG,
                    0.0,
                    &[[24.0, 4.0], [37.0, 6.0], [49.0, 3.2]],
                    false,
                    &[1.4, 2.8],
                )[0] ^ &bx(-20.0, 20.0, -5.0, 5.0, 0.0, Z1)),
                "front",
                w,
                w,
            ),
            corner_irons(cfg, W, ZG, Z1),
        ],
        cs,
        fill,
        dress.to_vec(),
    ]
    .concat();
    // claw buttresses beside the door and up the left wall
    for (f, xs) in [("front", vec![-11.0, 11.0]), ("left", vec![-11.0, 0.0, 11.0])] {
        for x in xs.iter().copied() {
            let mut b = vec![hook(
                cfg,
                &[v(x, -6.6, ZG - 0.6), v(x, -6.2, 12.0), v(x, -0.6, 20.0), v(x, -2.6, 33.2)],
                1.9,
                cfg.pick(0.5, 0.65),
                13,
                16,
            )];
            for q in [-1.0, 1.0] {
                b.push(hook(
                    cfg,
                    &[v(x + q * 0.8, -6.0, ZG + 1.4), v(x + q * 2.2, -8.0, ZG + 2.0), v(x + q * 2.0, -8.6, ZG - 0.3)],
                    0.95,
                    0.55,
                    5,
                    12,
                ));
            }
            b.push(hull_points(&{
                let mut list = Vec::new();
                for q in [-0.8, 0.8] {
                    for [yy, zz] in [[0.2, ZG], [-6.0, ZG], [-5.0, 9.0], [0.2, 21.0]] {
                        list.push(v(x + q, yy, zz));
                    }
                }
                list
            }));
            add.push(on_face(&union(&b), f, w, w));
        }
    }
    for (f, x) in [("left", -5.5), ("left", 5.5), ("back", 6.5), ("back", -1.0)] {
        let nz = if f == "left" { 5 } else { 4 };
        for k in 0..nz {
            let z = ZG + 6.0 + 5.4 * k as f64;
            if f == "back" && z > 17.0 && x < 0.0 {
                continue;
            }
            add.push(on_face(
                &glyph(cfg, (3.0 * k as f64 + 5.0 + x) as i64 as usize, 3.0, 4.0, -1.35, 0.3, None).translate(x, 0.0, z),
                f,
                w,
                w,
            ));
        }
    }
    // entrance hall: sconces and a brazier-lectern corner
    add.extend([sconce(cfg, -WI, -6.0, ZG + 17.0, 90.0, rng), sconce(cfg, WI, -6.0, ZG + 17.0, -90.0, rng)]);
    add.extend([sconce(cfg, -8.8, -WI, ZG + 17.0, 180.0, rng), sconce(cfg, 8.8, -WI, ZG + 17.0, 180.0, rng)]);
    // tusks at the threshold
    for q in [-1.0, 1.0] {
        add.push(hook(
            cfg,
            &[v(q * 8.0, -W - 3.4, ZG - 0.4), v(q * 8.6, -W - 5.4, 6.0), v(q * 6.6, -W - 4.0, 10.5)],
            1.35,
            cfg.pick(0.45, 0.6),
            9,
            14,
        ));
    }
    let hp = G - 0.2;
    &union(&[vec![m], add].concat()) ^ &bx(-hp, hp, -hp, hp, 0.0, 200.0)
}

fn sq_groove(z: f64) -> Manifold {
    sq_ring(WI + CLEAR, WI - LIP - CLEAR, z - 1.0, z + 2.1)
}

fn marks_row(cfg: &Cfg, l: f64, n: usize, k0: f64, z: f64, w: f64, h: f64, proud: f64) -> Manifold {
    union(
        &linspace(-l / 2.0, l / 2.0, n)
            .enumerate()
            .map(|(i, x)| glyph(cfg, (k0 + i as f64) as usize, w, h, -proud, 0.4, None).translate(x, 0.0, z))
            .collect::<Vec<_>>(),
    )
}

/// Bone-footed lectern with an open book.
fn lectern(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let b = vec![
        cone(0.0, 0.0, z - 0.1, 2.2, 1.6, 0.9, 24),
        chain(&[v(0.0, 0.0, z), v(0.3, 0.0, z + 3.0), v(-0.2, 0.0, z + 6.6)], &[1.0, 0.75, 1.0], 14),
    ];
    let mut top = union(&[
        bx(-3.0, 3.0, -2.0, 2.0, -0.5, 0.6),
        bx(-2.7, -0.15, -1.7, 1.7, 0.5, 1.3),
        bx(0.15, 2.7, -1.7, 1.7, 0.5, 1.3),
        bx(-0.3, 0.3, -1.7, 1.7, 0.5, 0.95),
    ]);
    if !cfg.fdm {
        top = diff(&top, &{
            let mut list = Vec::new();
            for q in [-2.6, 0.2] {
                for v_ in [-1.0, -0.4, 0.2, 0.8] {
                    list.push(bx(q + 0.5, q + 2.0, v_, v_ + 0.25, 1.1, 2.0));
                }
            }
            list
        });
    }
    union(&[b, vec![top.rotate(25.0, 0.0, 0.0).translate(0.0, 0.0, z + 7.0)]].concat()).rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

fn tower_library(cfg: &Cfg, rng: &mut Rng, stair: &Manifold, dress: &[Manifold]) -> Manifold {
    let (w, zf) = (2.0 * W, Z1 + FL);
    let mut m = vec![&bx(-W, W, -W, W, Z1, Z2) - &bx(-WI, WI, -WI, WI, zf, Z2 + 1.0), sq_lip(Z2)];
    // string course under the front window, then broken columns
    for f in ["front", "right", "left", "back"] {
        m.push(on_face(&basalt_face(cfg, w, Z1, Z2, rng, [2.8, 4.4], [6.0, 13.0], [0.15, 0.8], &[]), f, w, w));
    }
    m.push(stair ^ &bx(-30.0, 30.0, -30.0, 30.0, Z1, Z2));
    let door =
        &on_face(&arch_cut(cfg, "pointed", -4.0, zf, 10.0, 30.0, T), "back", w, w) + &bx(-1.0, 9.0, W, W + 3.0, zf, zf + 21.34);
    let win = on_face(&arch_cut(cfg, "pointed", 0.0, 48.0, 9.0, 18.0, T), "front", w, w);
    let lan = [-7.0, 0.0, 7.0]
        .into_iter()
        .map(|x| on_face(&arch_cut(cfg, "pointed", x, 45.0, 3.6, 19.0, T), "right", w, w))
        .collect::<Vec<_>>();
    let cut = [
        vec![
            sq_groove(Z1),
            door,
            win,
            if cfg.fdm { Manifold::empty() } else { inner_joints(cfg, WI, zf, Z2 - 2.6, rng) },
            flags(cfg, -WI + 0.1, WI - 0.1, -WI + 0.1, WI - 0.1, zf, rng, 5.0, cfg.choose(0x13c84f2, 0x5b682e)),
        ],
        lan,
    ]
    .concat();
    let m = diff(&union(&m), &cut);
    let mut add = vec![
        on_face(
            &fanged_arch(cfg, 10.0, 30.0, -1.5, 0.5, zf, -4.0, &[[24.0, 4.0], [37.0, 6.0], [49.0, 3.2]], false, &[1.4, 2.8])[0],
            "back",
            w,
            w,
        ),
        corner_irons(cfg, W, Z1, Z2),
    ];
    // front window: tracery of a forked flame, voussoirs, sill with teeth, mask below
    let r = cfg.pick(0.55, 0.7);
    let mut tr = vec![rod(v(0.0, 1.2, 47.8), v(0.0, 1.2, 65.5), r + 0.1, 14)];
    for q in [-1.0, 1.0] {
        tr.extend([
            hook(cfg, &[v(0.0, 1.2, 51.5), v(q * 4.4, 1.2, 54.0), v(q * 1.0, 1.2, 60.5), v(q * 3.4, 1.2, 62.4)], r, r, 9, 12),
            hook(cfg, &[v(0.0, 1.2, 50.2), v(q * 2.8, 1.2, 50.0), v(q * 4.8, 1.2, 53.0)], r, r, 6, 12),
        ]);
    }
    add.push(on_face(
        &union(
            &[
                tr,
                vec![
                    voussoirs(cfg, "pointed", 0.0, 48.0, 9.0, 18.0, 2.0, -1.0, 0.5, None, true, false, None),
                    &hull_points(&{
                        let mut list = Vec::new();
                        for q in [-1.0, 1.0] {
                            for [a, yy, zz] in [[6.8, -1.9, 48.0], [6.8, 0.3, 48.0], [6.8, 0.3, 45.6], [6.8, -1.9, 47.0]] {
                                list.push(v(q * a, yy, zz));
                            }
                        }
                        list
                    }) - &bx(-9.0, 9.0, 0.29, 9.0, 40.0, 60.0),
                ],
                [-1.0, 1.0]
                    .into_iter()
                    .map(|q| {
                        bx(
                            minmax(q * 4.5, q * 6.4)[0],
                            minmax(q * 4.5, q * 6.4)[1],
                            -0.9,
                            0.4,
                            47.9,
                            springing("pointed", 48.0, 9.0, 18.0) + 0.05,
                        )
                    })
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        ),
        "front",
        w,
        w,
    ));
    add.push(on_face(&horned_mask(cfg, 0.92).translate(0.0, -0.5, 40.9), "front", w, w));
    // chains from the mask's sides to iron rings at the corners
    for q in [-1.0, 1.0] {
        add.push(on_face(
            &union(
                &[
                    (0..6)
                        .map(|i| {
                            ball(
                                cfg,
                                q * (5.6 + 1.25 * i as f64),
                                -0.75,
                                41.4 + 2.4 * (i as f64 / 5.0).powi(2),
                                0.95,
                                if i % 2 != 0 { [1.1, 0.75, 0.6] } else { [0.95, 0.75, 1.0] },
                                12,
                            )
                        })
                        .collect::<Vec<_>>(),
                    vec![&cyl_y(q * 12.6, 44.6, 1.9, -1.4, 0.2, 24) - &cyl_y(q * 12.6, 44.6, 0.75, -3.0, 0.0, 16)],
                ]
                .concat(),
            ),
            "front",
            w,
            w,
        ));
        for k in 0..4 {
            add.push(on_face(
                &glyph(cfg, (4 * i64::from(q > 0.0) + k + 2) as usize, 3.0, 4.0, -1.35, 0.3, None).translate(
                    q * 10.4,
                    0.0,
                    48.4 + 5.4 * k as f64,
                ),
                "front",
                w,
                w,
            ));
        }
    }
    // right wall: three lancets with hoods and a frieze
    for x in [-7.0, 0.0, 7.0] {
        add.push(on_face(
            &union(
                &[
                    vec![
                        voussoirs(cfg, "pointed", x, 45.0, 3.6, 19.0, 1.2, -1.0, 0.4, None, false, false, None),
                        bx(x - 3.0, x + 3.0, -1.6, 0.4, 43.9, 45.05),
                        rod(v(x, 1.2, 44.9), v(x, 1.2, 63.6), r, 12),
                    ],
                    [-1.0, 1.0]
                        .into_iter()
                        .map(|q| {
                            bx(minmax(x + q * 1.8, x + q * 2.9)[0], minmax(x + q * 1.8, x + q * 2.9)[1], -0.9, 0.4, 45.0, 61.0)
                        })
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ),
            "right",
            w,
            w,
        ));
    }
    add.push(on_face(&marks_row(cfg, 21.0, 6, 1.0, 37.8, 3.0, 4.2, 1.35), "right", w, w));
    // left wall under the upper flight: marks; back wall above the landing: marks
    add.push(on_face(
        &union(
            &[[-3.0, 37.2], [2.0, 37.2], [7.0, 37.2], [7.0, 43.4], [12.0, 37.2], [12.0, 43.4], [12.0, 49.6], [7.0, 49.6]]
                .into_iter()
                .enumerate()
                .map(|(k, [x, z])| glyph(cfg, k + 3, 3.0, 4.2, -1.35, 0.3, None).translate(x, 0.0, z))
                .collect::<Vec<_>>(),
        ),
        "left",
        w,
        w,
    ));
    add.push(on_face(
        &union(
            &[[5.0, 53.0], [10.6, 56.0], [5.0, 59.4], [10.6, 62.4], [-12.6, 45.0], [-12.6, 51.4], [-12.6, 57.8]]
                .into_iter()
                .enumerate()
                .map(|(k, [x, z])| glyph(cfg, k + 1, 3.0, 4.2, -1.35, 0.3, None).translate(x, 0.0, z))
                .collect::<Vec<_>>(),
        ),
        "back",
        w,
        w,
    ));
    // teeth under the cornice
    for (f, us) in [("front", arange(-13.2, 13.3, 2.4)), ("right", arange(-13.2, 13.3, 2.4)), ("back", arange(-13.2, 13.3, 2.4))]
    {
        add.push(on_face(
            &union(
                &us.iter()
                    .copied()
                    .enumerate()
                    .filter(|&(_, u_)| !(u_.abs() < 3.5 && f == "front") && !((u_ + 4.0).abs() < 3.5 && f == "back"))
                    .map(|(i, u_)| {
                        hull(&[
                            ball(cfg, u_, -0.5, Z2 - 0.9, 0.95, [1.0, 0.9, 0.9], 12),
                            ball(
                                cfg,
                                u_,
                                -0.6,
                                Z2 - (if i % 2 != 0 { 3.4 } else { 2.6 }),
                                cfg.pick(0.35, 0.5),
                                [1.0, 1.0, 1.0],
                                10,
                            ),
                        ])
                    })
                    .collect::<Vec<_>>(),
            ),
            f,
            w,
            w,
        ));
    }
    // shelves hang 3.6 mm above the floor, so that a figure's base slides under them
    let zb = zf + 3.6;
    let mut bc = |a: f64, b: f64, h: f64, n: i64| bookcase(cfg, a, b, WI + 0.1, zb, h, 1.0, 2.6, n, rng);
    // left wall
    add.push(bc(-11.4, 11.4, 22.0, 4).rotate(0.0, 0.0, 90.0));
    // beside the window
    add.extend([bc(-12.2, -5.6, 18.0, 3).rotate(0.0, 0.0, 180.0), bc(5.6, 12.2, 18.0, 3).rotate(0.0, 0.0, 180.0)]);
    // beside the door
    add.push(bc(-12.2, -3.2, 22.0, 4));
    add.extend([
        lectern(cfg, 0.0, -8.6, zf, 180.0),
        skull(cfg, 9.6, -8.0, zf + 1.4, 3.2, 30.0),
        bx(8.2, 11.4, 5.8, 9.4, zf - 0.1, zf + 1.3),
        bx(8.6, 11.2, 6.2, 9.0, zf + 1.2, zf + 2.5).rotate(0.0, 0.0, 0.0),
        bx(8.4, 10.8, 6.0, 9.2, zf + 2.4, zf + 3.5),
    ]);
    let hp = G - 0.2;
    &union(&[vec![m], add, dress.to_vec()].concat()) ^ &bx(-hp, hp, -hp, hp, Z1, 200.0)
}

/// Cutter: two rings, a seven-pointed star, marks between the rings and an eye in the middle, 0.5 mm deep.
fn summoning_circle(cfg: &Cfg, z: f64) -> Manifold {
    let lw = cfg.pick(0.65, 0.75);
    let ring = |r: f64, w: f64| {
        &cyl(0.0, 0.0, z - 0.5, r + w / 2.0, 1.5, cfg.seg(96)) - &cyl(0.0, 0.0, z - 1.0, r - w / 2.0, 3.0, cfg.seg(96))
    };
    // FDM: clear of the star, so no small islands stay between them
    let ri = cfg.pick(7.3, 8.0);
    let mut m = vec![ring(10.2, lw), ring(ri, lw), ring(2.6, lw)];
    let p = (0..7).map(|k| pol(7.3, 90.0 + 360.0 * k as f64 / 7.0)).collect::<Vec<_>>();
    let star = (0..7)
        .map(|k| {
            hull(&[
                cyl(p[k as usize][0], p[k as usize][1], z - 0.5, lw / 2.0, 1.5, 12),
                cyl(p[((k + 2) % 7) as usize][0], p[((k + 2) % 7) as usize][1], z - 0.5, lw / 2.0, 1.5, 12),
            ])
        })
        .collect::<Vec<_>>();
    m.push(&union(&star) - &cyl(0.0, 0.0, z - 1.0, 2.6, 3.0, 48));
    // a round cup at each point of the star
    for q in p.iter().copied() {
        m.push(cyl(q[0], q[1], z - 0.5, cfg.pick(0.95, 1.4), 1.5, 24));
    }
    m.push(if cfg.fdm {
        cyl(0.0, 0.0, z - 0.5, 1.2, 1.5, 32)
    } else {
        &(&cyl(0.0, -1.4, z - 0.5, 2.2, 1.5, 32) ^ &cyl(0.0, 1.4, z - 0.5, 2.2, 1.5, 32)) - &cyl(0.0, 0.0, z - 1.0, 0.4, 3.0, 12)
    });
    // bars, forks and paired dots in turn, midway between the points
    for k in 0..7 {
        let g: Manifold;
        if matches!(k, 0 | 3 | 6) || cfg.fdm {
            g = bx(-0.45, 0.45, ri, 10.2, z - 0.5, z + 1.0);
        } else if k % 2 != 0 {
            g = union(&[-1.0, 1.0].into_iter().map(|q| cyl(q * 0.95, 8.75, z - 0.5, 0.5, 1.5, 16)).collect::<Vec<_>>());
        } else {
            g = &bx(-0.45, 0.45, 7.3, 9.0, z - 0.5, z + 1.0) + &bx(-1.4, 1.4, 8.4, 9.25, z - 0.5, z + 1.0);
        }
        m.push(g.rotate(0.0, 0.0, 360.0 * (k as f64 + 0.5) / 7.0));
    }
    union(&m)
}

/// Horned pillar: spiked foot, twisted square shaft, block head with a ring on each inner side, two horns that sweep
/// out along the parapets and a flame between them.
fn pillar(cfg: &Cfg, sx: f64, sy: f64, z: f64, rng: &mut Rng) -> Manifold {
    let (x, y) = (sx * PX, sy * PX);
    let tw = Manifold::extrude_with_options(
        &CrossSection::square(1.7, 1.7, true).offset(0.55, JoinType::Round, 2.0, 24 as i32),
        15.0,
        30 as i32,
        180.0 * sx * sy,
        1.0,
        1.0,
    )
    .translate(x, y, z + 4.4);
    let mut m = vec![
        square_frustum(2.05, z - 0.2, 2.05, z + 3.0, x, y),
        square_frustum(2.05, z + 2.99, 1.4, z + 4.8, x, y),
        tw,
        cyl(x, y, z + 4.0, 1.45, 16.0, 24),
        square_frustum(1.4, z + 18.6, 2.1, z + 20.0, x, y),
        square_frustum(2.1, z + 19.99, 2.1, z + 22.4, x, y),
    ];
    for d in [[-sx, 0.0], [0.0, -sy]] {
        let [dx, dy] = d;
        m.push(hook(
            cfg,
            &[
                v(x + dx * 1.2, y + dy * 1.2, z + 21.6),
                v(x + dx * 6.4, y + dy * 6.4, z + 22.0),
                v(x + dx * 5.2, y + dy * 5.2, z + 29.5),
            ],
            1.3,
            cfg.pick(0.45, 0.6),
            10,
            14,
        ));
    }
    m.push(flame(cfg, x, y, z + 22.2, 6.0, 1.6, rng, 4));
    for f in 0..4 {
        m.push(
            glyph(cfg, (f as f64 + 2.0 * (sx + sy)) as usize, 2.4, 2.4, -0.35, 0.2, Some(cfg.pick(0.55, 0.92)))
                .translate(0.0, -2.05, z + 0.35)
                .rotate(0.0, 0.0, 90.0 * f as f64)
                .translate(x, y, 0.0),
        );
    }
    union(&m)
}

fn tower_platform(cfg: &Cfg, rng: &mut Rng, stair: &Manifold, dress: &[Manifold]) -> Manifold {
    let zf = Z2 + FL;
    let slab = vec![
        bx(-W, W, -W, W, Z2, zf),
        hull_points(
            &[vec![[-W, -W, Z2], [W, -W, Z2], [W, W, Z2], [-W, W, Z2]], {
                let mut list = Vec::new();
                for c in [Z2 + 1.6, zf] {
                    for a in [-W, W + 1.6] {
                        for b in [-W - 1.6, W + 1.6] {
                            list.push([a, b, c]);
                        }
                    }
                }
                list
            }]
            .concat()
            .into_iter()
            .map(|[x, y, z]| v(x, y, z))
            .collect::<Vec<_>>(),
        ),
    ];
    let m = union(&[slab, vec![stair ^ &bx(-30.0, 30.0, -30.0, 30.0, Z2, 200.0)]].concat());
    let ring_keep = cyl(0.0, 0.0, 0.0, cfg.pick(11.3, 12.4), 200.0, 64);
    let fl = &flags(cfg, -W, W, -W, W, zf, rng, 4.4, cfg.choose(0x7dee6ec84462, 0x122c67e5e4b8d)) - &ring_keep;
    let m = diff(&m, &[sq_groove(Z2), summoning_circle(cfg, zf), fl]);
    let mut add: Vec<Manifold> = Vec::new();
    // parapet with horned merlons on three sides; on the left it leaves the stair head open
    for f in 0..4 {
        let (a, b) = (-PX, PX);
        // left face, local x = -y ... see below
        let span = if f != 3 { vec![[a, b]] } else { vec![[-6.0 + 11.6, PX]] };
        for [s0, s1] in span.iter().copied() {
            let mut p = vec![bx(s0, s1, if f != 3 { -W - 0.6 } else { -W }, -W + 1.4, zf - 0.1, zf + 3.6)];
            let n = (((s1 - s0) / 5.6) as i64).max(1);
            for i in 0..n {
                let x = s0 + (s1 - s0) * (i as f64 + 0.5) / n as f64;
                for q in [-1.0, 1.0] {
                    p.push(hook(
                        cfg,
                        &[
                            v(x + q * 0.7, -W + 0.4, zf + 3.0),
                            v(x + q * 2.9, -W + 0.4, zf + 4.2),
                            v(x + q * 1.7, -W + 0.4, zf + 7.4),
                        ],
                        0.95,
                        cfg.pick(0.4, 0.55),
                        6,
                        12,
                    ));
                }
                p.push(
                    glyph(
                        cfg,
                        (2 * i + f) as usize,
                        2.2,
                        2.4,
                        if f != 3 { -W - 0.95 } else { -W - 0.4 },
                        -W + 0.2,
                        Some(cfg.pick(0.55, 0.75)),
                    )
                    .translate(x, 0.0, zf + 0.6),
                );
            }
            add.push(union(&p).rotate(
                0.0,
                0.0,
                match f {
                    0 => 0.0,
                    1 => 90.0,
                    2 => 180.0,
                    3 => -90.0,
                    _ => unreachable!(),
                },
            ));
        }
    }
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            add.push(pillar(cfg, sx, sy, zf, rng));
        }
    }
    let zc = zf + 20.6;
    for [a, b] in [[[-1.0, -1.0], [1.0, -1.0]], [[1.0, -1.0], [1.0, 1.0]], [[1.0, 1.0], [-1.0, 1.0]], [[-1.0, 1.0], [-1.0, -1.0]]]
    {
        let d_ = scale2(sub2(b, a), 1.0 / 2.0);
        let (p, q) = (add2(scale2(a, PX), scale2(d_, 1.9)), sub2(scale2(b, PX), scale2(d_, 1.9)));
        add.push(iron_chain(cfg, v(p[0], p[1], zc), v(q[0], q[1], zc), 3.2, None));
    }
    // fangs under the cornice: front, right, back
    let hp = G - 0.2;
    &union(&[vec![m], add, dress.to_vec()].concat()) ^ &bx(-hp, hp, -hp, hp, Z2, 200.0)
}
