//! Mountain Stone Town (#167): Rock-Cut Dwelling (`mtn_cliff_dwelling`, #169).
//!
//! A two-story dwelling carved into a cliff face, 2x1 squares. The rock mass is one SDF (stratified,
//! cracked crag) that is cut at the two story lines into three stacked prints:
//!
//!     lower  - ground-floor room behind a dressed, recessed facade: carved door frame, window,
//!              carved chevron lintel band (the string course), corbels for the balcony
//!     upper  - upper room with its floor slab and a locating lip; balcony ledge with a stone rail
//!              in front of the upper door; carved cornice band at the top of the facade
//!     crown  - the craggy cliff top, with a lip that drops into the upper room
//!
//! Lifting the crown shows the upper room; lifting the upper story shows the ground-floor room.
//! Frame: front = -Y (the facade), x along the facade, z up.
use crate::geom::{modulo, rot, v, M3};
use crate::kits::mountain::{barrel, flags, rune_band, tool_marks};
use crate::kits::village::{
    arange, bounds, bx, cone, cyl, cyl_x, cyl_y, diff, hull, rod, solid, union, Opening, CLEAR, FLOOR, G,
};
use crate::kits::village_terrain::crag;
use crate::kits::village_walls::{door_leaf, opening_cut, opening_dress};
use crate::rng::Rng;
use crate::sdf::{add, Cuboid, Displace, Ellipsoid, Field};
use crate::{Built, Cfg, Manifold, Result};

/// story splits: lower | upper | crown
const Z2: f64 = 76.0;
/// half-width of the facade recess
const XF: f64 = 17.0;
/// lower room: |x| < RX, RY0 < y < RY1
const RX: f64 = 18.0;
/// dressed facade plane
const YF: f64 = -8.0;
/// story splits: lower | upper | crown
const Z1: f64 = 38.0;
/// lower room: |x| < RX, RY0 < y < RY1
const RY0: f64 = -4.5;
/// lower room: |x| < RX, RY0 < y < RY1
const RY1: f64 = 8.0;
/// facade (front wall) thickness
const TF: f64 = 3.5;
/// upper room half-width
const UX: f64 = 17.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 169;
    let mut rng = Rng::new(seed as u64);
    let rock = &rock_mass(cfg, seed, 84.0) - &facade_cut();
    let top = bounds(&rock)[5];
    // openings (facade-local; wall thickness TF)
    let door = Opening { kind: "door", u: -6.0, z0: FLOOR, w: 11.0, h: 30.5, ..Opening::default() };
    let win = Opening { kind: "window", u: 9.5, z0: 14.0, w: 7.0, h: 9.0, ..Opening::default() };
    let udoor = Opening { kind: "door", u: 4.0, z0: Z1 + FLOOR, w: 10.0, h: 26.0, ..Opening::default() };
    let uwin = Opening { kind: "window", u: -10.5, z0: Z1 + 12.0, w: 6.0, h: 8.5, ..Opening::default() };
    let loop_ = Opening { kind: "round", u: 13.0, z0: Z1 + 14.0, w: 5.0, h: 5.0, ..Opening::default() };
    // lower story
    let lower = &rock ^ &bx(-50.0, 50.0, -50.0, 50.0, -1.0, Z1);
    let room = bx(-RX, RX, RY0, RY1, FLOOR, Z1 + 1.0);
    let cuts =
        [vec![room.clone()], [door.clone(), win.clone()].into_iter().map(|o| f(&opening_cut(cfg, &o, TF))).collect::<Vec<_>>()]
            .concat();
    // carved lintel band (string course)
    let (band_z0, band_z1) = (Z1 - 5.0, Z1 - 0.4);
    let mut band = bx(-XF, XF, -1.0, 0.2, band_z0, band_z1);
    // FDM: a carved dentil course (the chevron's acute lands would be under 1 mm)
    if cfg.fdm {
        band = diff(
            &union(
                &[
                    vec![band],
                    arange(-XF + 1.2, XF - 2.6, 3.0)
                        .into_iter()
                        .map(|x| bx(x, x + 1.6, -1.8, -0.9, band_z0 + 0.9, band_z1 - 0.9))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ),
            &[band_z0 + 0.4, band_z1 - 0.4]
                .into_iter()
                .map(|z| bx(-XF - 1.0, XF + 1.0, -2.0, -0.6, z - 0.3, z + 0.3))
                .collect::<Vec<_>>(),
        );
    } else {
        band = diff(&band, &[rune_band(cfg, -XF + 0.6, XF - 0.6, band_z0, band_z1, -1.0, 3.2)]);
    }
    let pil = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(s * XF - (if s > 0.0 { 2.2 } else { 0.0 }), s * XF + (if s < 0.0 { 2.2 } else { 0.0 }), -0.8, 0.2, 0.0, Z2))
        .collect::<Vec<_>>();
    let plinth = bx(-XF, XF, -1.2, 0.2, 0.0, FLOOR + 0.4);
    let marks = tool_marks(
        cfg,
        -XF + 2.2,
        XF - 2.2,
        FLOOR + 0.6,
        band_z0 - 0.2,
        &mut rng,
        &[[door.u - 9.0, door.u + 9.0, 0.0, 40.0], [win.u - 6.0, win.u + 6.0, 11.0, 27.0]],
    );
    let mut feats = [
        vec![band, plinth],
        pil.iter().map(|p| p ^ &bx(-50.0, 50.0, -50.0, 50.0, -1.0, Z1)).collect::<Vec<_>>(),
        vec![
            carved_frame(door.u, door.z0, door.w, door.h, 1.6, 0.7),
            carved_frame(win.u, win.z0, win.w, win.h, 1.3, 0.6),
            opening_dress(cfg, &win, "stone", TF),
        ],
    ]
    .concat();
    // door leaf standing open against the facade, threshold slab and a worn rock-cut step
    let (du, dw) = (door.u, door.w);
    // door leaf swung open into the room against the east jamb (world coordinates, added below)
    let leaf =
        door_leaf(cfg, 0.0, dw - 1.2, FLOOR - 0.2, FLOOR + 30.0).rotate(0.0, 0.0, 90.0).translate(du + dw / 2.0 - 1.1, RY0, 0.0);
    let step = bx(du - dw / 2.0 - 2.0, du + dw / 2.0 + 2.0, -3.2, 0.2, 0.0, FLOOR);
    let step = diff(&step, &[bx(du - dw / 2.0 - 3.0, du + dw / 2.0 + 3.0, -1.7, -1.35, FLOOR - 0.35, FLOOR + 1.0)]);
    feats.push(step);
    // balcony corbels sit on the lintel band
    let (bx0, bx1) = (-4.5, 12.5);
    for x in [bx0 + 2.0, bx1 - 2.0] {
        feats.push(corbel(x, Z1, G / 2.0 - 0.8 + YF, 2.4, 4.2));
    }
    let facade = diff(&f(&union(&feats)), &[]);
    let lower = diff(&lower, &[cuts, vec![f(&marks)]].concat());
    let lower =
        union(&[lower, diff(&facade, &[f(&(&opening_cut(cfg, &door, TF) ^ &bx(-50.0, 50.0, -0.1, 20.0, -50.0, 200.0))), room])]);
    let lower = &lower - &flags(-RX, RX, RY0, RY1, FLOOR, &mut rng, 4.6);
    let lower = &lower + &leaf;
    let lower = union(&[lower, lower_interior(cfg)]);
    // upper story
    let upper = &rock ^ &bx(-50.0, 50.0, -50.0, 50.0, Z1, Z2);
    let uroom = bx(-UX, UX, RY0, RY1, Z1 + FLOOR, Z2 + 1.0);
    let ucuts = [
        vec![uroom.clone()],
        [udoor.clone(), uwin.clone(), loop_.clone()].into_iter().map(|o| f(&opening_cut(cfg, &o, TF))).collect::<Vec<_>>(),
    ]
    .concat();
    // carved cornice band
    let (cz0, cz1) = (Z2 - 6.0, Z2 - 2.4);
    let mut corn = bx(-XF, XF, -1.0, 0.2, cz0, cz1);
    // the chevron's acute lands are under 1 mm at FDM sizes: a dentil course instead
    if cfg.fdm {
        corn = union(
            &[
                vec![corn],
                arange(-XF + 1.2, XF - 2.6, 3.0)
                    .into_iter()
                    .map(|x| bx(x, x + 1.6, -1.8, -0.9, cz0 + 0.8, cz1 - 0.8))
                    .collect::<Vec<_>>(),
            ]
            .concat(),
        );
    } else {
        corn = diff(&corn, &[rune_band(cfg, -XF + 0.6, XF - 0.6, cz0, cz1, -1.0, 2.6)]);
    }
    let cap = union(&[
        hull(&[bx(-XF, XF, -1.0, 0.2, cz1 - 0.01, cz1), bx(-XF, XF, -2.2, 0.2, cz1 + 1.2, cz1 + 1.21)]),
        bx(-XF, XF, -2.2, 0.2, cz1 + 1.2, Z2),
    ]);
    let umarks = tool_marks(
        cfg,
        -XF + 2.2,
        XF - 2.2,
        Z1 + FLOOR + 0.5,
        cz0 - 0.2,
        &mut rng,
        &[
            [udoor.u - 8.0, udoor.u + 8.0, Z1, Z2],
            [uwin.u - 5.5, uwin.u + 5.5, Z1 + 9.0, Z1 + 24.0],
            [loop_.u - 4.5, loop_.u + 4.5, Z1 + 11.0, Z1 + 22.0],
            [bx0 - 1.0, bx1 + 1.0, Z1, Z1 + 16.0],
        ],
    );
    let mut ufeats = vec![
        corn,
        cap,
        carved_frame(udoor.u, udoor.z0, udoor.w, udoor.h, 1.4, 0.6),
        carved_frame(uwin.u, uwin.z0, uwin.w, uwin.h, 1.3, 0.6),
        opening_dress(cfg, &uwin, "stone", TF),
        opening_dress(cfg, &loop_, "stone", TF),
    ];
    for p in &pil {
        ufeats.push(p ^ &bx(-50.0, 50.0, -50.0, 50.0, Z1, Z2));
    }
    // small chevron lintel stone over the upper door
    let ul0 = udoor.z0 + udoor.h + 2.6;
    let ul = bx(udoor.u - 7.5, udoor.u + 7.5, -1.2, 0.2, ul0, ul0 + 3.0);
    ufeats.push(if cfg.fdm {
        ul.clone()
    } else {
        diff(&ul, &[rune_band(cfg, udoor.u - 7.2, udoor.u + 7.2, ul0, ul0 + 3.0, -1.2, 2.4)])
    });
    ufeats.push(balcony(cfg, bx0, bx1, Z1));
    let upper = diff(&upper, &[ucuts, vec![f(&umarks)]].concat());
    let upper = union(&[
        upper,
        diff(&f(&union(&ufeats)), &[f(&(&opening_cut(cfg, &udoor, TF) ^ &bx(-50.0, 50.0, -0.1, 20.0, -50.0, 200.0))), uroom]),
    ]);
    // floor flags and the locating lip into the lower room
    let upper = &upper + &bx(-UX - 0.2, UX + 0.2, RY0, RY1, Z1, Z1 + FLOOR);
    let upper = &upper - &flags(-UX, UX, RY0, RY1, Z1 + FLOOR, &mut rng, 4.6);
    let upper = union(&[upper, lip_ring(-RX, RX, RY0, RY1, Z1, 3.0, 1.6), upper_interior(cfg, Z1 + FLOOR)]);
    // crown: the cliff top, with a lip into the upper room
    let crown = &rock ^ &bx(-50.0, 50.0, -50.0, 50.0, Z2, top + 1.0);
    let crown = union(&[crown, bx(-UX - 0.2, UX + 0.2, RY0, RY1, Z2, Z2 + 2.0), lip_ring(-UX, UX, RY0, RY1, Z2, 3.0, 1.6)]);
    Ok(Built { pieces: vec![("lower", lower), ("upper", upper), ("crown", crown)], info: Vec::new() })
}

/// The cliff block as one SDF mesh: a core whose front reaches past the facade plane (the
/// facade is cut flat into it), cheek buttresses that frame the recess, craggy outcrops breaking
/// the skyline and two boulders at the foot. Plain backing boxes keep the walls round the rooms
/// and behind the facade solid wherever the noise dips.
fn rock_mass(cfg: &Cfg, seed: i64, top: f64) -> Manifold {
    let crag_ = crag(seed);
    let mut rng = Rng::new(seed as u64);
    let a = 2.1;
    let mut ops = vec![
        add(Displace(Cuboid(v(0.0, -0.1, top / 2.0), v(21.6, 10.1, top / 2.0), 2.0, M3::ID), crag_.clone(), a), 0.0),
        add(Cuboid(v(0.0, -6.5, (Z2 + 4.0) / 2.0), v(XF + 1.0, 3.5, (Z2 + 4.0) / 2.0), 0.0, M3::ID), 0.0),
        add(Cuboid(v(0.0, 0.0, (Z2 + 4.0) / 2.0), v(RX + 1.4, 9.6, (Z2 + 4.0) / 2.0), 1.0, M3::ID), 0.0),
    ];
    // cheeks framing the recess, set slightly forward of the core
    for s in [-1.0, 1.0] {
        ops.push(add(Displace(Cuboid(v(s * 20.4, -0.3, 40.0), v(2.2, 9.9, 40.0), 1.5, M3::ID), crag_.clone(), a), 1.2));
    }
    // skyline crags
    for k in 0..4 {
        let x = -16.0 + k as f64 * 10.6 + rng.uniform(-2.5, 2.5);
        let rz = rng.uniform(5.0, 8.5);
        ops.push(add(
            Displace(
                Ellipsoid(
                    v(x, rng.uniform(1.0, 4.0), top - 1.0),
                    v(rng.uniform(5.5, 8.0), 7.0, rz),
                    rot(rng.uniform(-12.0, 12.0), rng.uniform(-15.0, 15.0), 0.0),
                ),
                crag_.clone(),
                a,
            ),
            2.0,
        ));
    }
    // boulders at the foot of the cheeks
    for [s, sc] in [[-1.0, 1.0], [1.0, 0.8]] {
        ops.push(add(
            Displace(
                Ellipsoid(v(s * 20.5, -8.8, 1.5), v(3.0 * sc, 2.4 * sc, 3.2 * sc), rot(0.0, 0.0, rng.uniform(-30.0, 30.0))),
                crag_.clone(),
                a,
            ),
            1.0,
        ));
    }
    let m = solid(Field::from_ops(&ops, cfg.vox(0.3), 0.8));
    // flat underside, and keep inside the 2x1 footprint
    &m ^ &bx(-G + 0.6, G - 0.6, -G / 2.0 + 0.4, G / 2.0 - 0.4, 0.0, 200.0)
}

/// Recess cut into the rock: flat facade plane at YF, sloping back at 45 degrees above the
/// cornice so the overhanging crag prints without supports.
fn facade_cut() -> Manifold {
    hull(&[bx(-XF, XF, -30.0, YF, -1.0, Z2), bx(-XF - 0.01, XF + 0.01, -30.0, YF - 6.0, -1.0, Z2 + 6.0)])
}

/// Facade-local (x, y into the rock from the facade plane, z) -> world.
fn f(m: &Manifold) -> Manifold {
    m.translate(0.0, YF, 0.0)
}

/// Two-step carved surround of a rectangular opening: a raised architrave and a fillet.
fn carved_frame(u_: f64, z0: f64, w: f64, h: f64, step: f64, proud: f64) -> Manifold {
    let outer = bx(u_ - w / 2.0 - 2.0 * step, u_ + w / 2.0 + 2.0 * step, -proud, 0.2, z0, z0 + h + 2.0 * step);
    let inner = bx(u_ - w / 2.0 - step, u_ + w / 2.0 + step, -proud - 0.5, 0.2, z0, z0 + h + step);
    diff(&union(&[outer, inner]), &[bx(u_ - w / 2.0, u_ + w / 2.0, -3.0, 3.0, z0 - 1.0, z0 + h)])
}

/// Corbel under the balcony slab: 45-degree-or-steeper underside (facade-local).
fn corbel(x: f64, z_top: f64, depth: f64, w: f64, h: f64) -> Manifold {
    hull(&[
        bx(x - w / 2.0, x + w / 2.0, -0.8, 0.2, z_top - h, z_top - h + 0.01),
        bx(x - w / 2.0, x + w / 2.0, -depth, 0.2, z_top - 0.01, z_top),
    ])
}

fn lower_interior(cfg: &Cfg) -> Manifold {
    let z = FLOOR;
    let mut out: Vec<Manifold> = Vec::new();
    // rock-cut bench along the west wall, with a rolled fleece on it
    out.push(bx(-RX - 0.1, -RX + 4.5, RY0 + 1.0, RY1 + 0.1, z - 0.3, z + 6.5));
    out.push(cyl_y(-RX + 2.3, z + 7.6, 1.3, RY0 + 2.5, RY1 - 2.0, cfg.seg(32)));
    // rock-cut shelf ledge on the back wall, corbelled at 45 degrees, with crocks
    let (sx0, sx1, sz) = (-10.0, 6.0, z + 20.0);
    out.push(hull(&[bx(sx0, sx1, RY1 - 0.1, RY1 + 0.1, sz - 2.6, sz - 2.59), bx(sx0, sx1, RY1 - 2.6, RY1 + 0.1, sz - 0.01, sz)]));
    for (k, x) in arange(sx0 + 1.8, sx1 - 1.0, 3.4).into_iter().enumerate() {
        let r = 1.1 + 0.2 * modulo(k as f64, 2.0);
        let jar = cone(x, RY1 - 1.3, sz - 0.05, r, r * 0.7, 2.6 + 0.8 * modulo(k as f64, 3.0), cfg.seg(24));
        out.push(jar);
    }
    // hearth pit with a stone kerb, logs and a pot on a tripod (east half)
    let (hx, hy) = (9.0, 2.0);
    let kerb = &cyl(hx, hy, z - 0.3, 4.2, 1.9, cfg.seg(40)) - &cyl(hx, hy, z - 1.0, 3.0, 4.0, cfg.seg(40));
    let stones = if !cfg.fdm {
        diff(
            &kerb,
            &vec![
                bx(hx - 0.17, hx + 0.17, hy - 5.0, hy + 5.0, z + 0.6, z + 2.0),
                bx(hx - 5.0, hx + 5.0, hy - 0.17, hy + 0.17, z + 0.6, z + 2.0),
            ],
        )
    } else {
        kerb
    };
    let logs = (0..3)
        .map(|k| cyl_x(hy - 1.2 + 1.2 * k as f64, z + 0.9 + 0.4 * (k == 1) as i64 as f64, 0.7, hx - 2.3, hx + 2.3, 20))
        .collect::<Vec<_>>();
    let rl = cfg.r_haft(0.45);
    let mut legs: Vec<Manifold> = Vec::new();
    for a in [90.0_f64, 210.0, 330.0] {
        let (px, py) = (hx + 3.4 * a.to_radians().cos(), hy + 3.4 * a.to_radians().sin());
        legs.push(rod(v(px, py, z - 0.2), v(hx, hy, z + 12.5), rl, 12));
    }
    let pot = cone(hx, hy, z + 5.0, 1.9, 2.2, 3.2, cfg.seg(32));
    let pot = diff(&pot, &[cyl(hx, hy, z + 6.4, cfg.pick(1.4, 1.2), 3.0, cfg.seg(32))]);
    let chain = bx(hx - 0.35, hx + 0.35, hy - 0.35, hy + 0.35, z + 8.0, z + 12.6);
    out.extend([stones, pot, chain]);
    out.extend(logs);
    out.extend(legs);
    // table and a stool by the bench
    let (tz, tt) = (z + 9.0, cfg.fdm_min(1.2, 1.4));
    let (tx0, tx1, ty0, ty1) = (-12.0, -3.0, RY0 + 2.0, RY0 + 8.5);
    out.push(bx(tx0, tx1, ty0, ty1, tz - tt, tz));
    for x in [tx0 + 1.1, tx1 - 1.1] {
        for y in [ty0 + 1.0, ty1 - 1.0] {
            out.push(bx(x - 0.7, x + 0.7, y - 0.7, y + 0.7, z - 0.3, tz - tt + 0.05));
        }
    }
    out.push(cone(-7.5, ty0 + 3.0, tz - 0.05, 1.2, 1.4, 0.9, 24));
    // stool
    out.push(cyl(3.5, RY0 + 7.0, z - 0.3, 1.8, 5.8, cfg.seg(32)));
    out.push(barrel(cfg, RX - 3.0, RY1 - 3.0, z - 0.3, 2.4, 7.6));
    union(&out)
}

/// Ledge slab (z0 .. z0+2) from the facade to y=-12.2 world, with a stone rail: corner posts,
/// turned balusters, a molded top rail, and side rails returning to the facade.
fn balcony(cfg: &Cfg, x0: f64, x1: f64, z0: f64) -> Manifold {
    // facade-local front edge
    let yo = -G / 2.0 + 0.6 - YF;
    let slab = bx(x0, x1, yo, 0.2, z0, z0 + FLOOR);
    // rail top
    let zr = z0 + FLOOR + 11.0;
    let pw = cfg.fdm_min(1.8, 2.0);
    let mut ps = [x0 + pw / 2.0 + 0.1, x1 - pw / 2.0 - 0.1]
        .into_iter()
        .map(|x| bx(x - pw / 2.0, x + pw / 2.0, yo + 0.1, yo + 0.1 + pw, z0 + FLOOR - 0.1, zr))
        .collect::<Vec<_>>();
    for x in [x0 + pw / 2.0 + 0.1, x1 - pw / 2.0 - 0.1] {
        ps.push(bx(x - pw / 2.0, x + pw / 2.0, -pw + 0.2, 0.2, z0 + FLOOR - 0.1, zr));
    }
    let caps = ps[..2]
        .iter()
        .map(|p| {
            hull(&[
                bx(bounds(p)[0], bounds(p)[3], bounds(p)[1], bounds(p)[4], zr, zr + 0.01),
                bx(bounds(p)[0] + 0.5, bounds(p)[3] - 0.5, bounds(p)[1] + 0.5, bounds(p)[4] - 0.5, zr + 1.0, zr + 1.01),
            ])
        })
        .collect::<Vec<_>>();
    let rh = cfg.fdm_min(1.4, 1.6);
    let yr = yo + 0.1 + pw / 2.0;
    // top rail, plinth
    let mut top = vec![
        bx(x0 + 0.1, x1 - 0.1, yr - rh / 2.0 - 0.2, yr + rh / 2.0 + 0.2, zr - rh, zr),
        bx(x0 + 0.1, x1 - 0.1, yr - rh / 2.0, yr + rh / 2.0, z0 + FLOOR - 0.1, z0 + FLOOR + 1.2),
    ];
    // side rails back to the facade
    for x in [x0 + pw / 2.0 + 0.1, x1 - pw / 2.0 - 0.1] {
        top.push(bx(x - rh / 2.0 - 0.2, x + rh / 2.0 + 0.2, yo + 0.1, 0.2, zr - rh, zr));
        top.push(bx(x - rh / 2.0, x + rh / 2.0, yo + 0.1, 0.2, z0 + FLOOR - 0.1, z0 + FLOOR + 1.2));
    }
    let mut bal: Vec<Manifold> = Vec::new();
    let rb = cfg.pick(0.65, 0.85);
    let (zb0, zb1) = (z0 + FLOOR + 1.1, zr - rh + 0.1);
    for x in arange(x0 + pw + 1.9, x1 - pw - 1.0, 3.0) {
        let b = cyl(x, yr, zb0, rb, zb1 - zb0, cfg.seg(20));
        let bulb = hull(&[
            cyl(x, yr, zb0 + 1.2, rb, 0.01, cfg.seg(20)),
            cyl(x, yr, zb0 + 3.4, rb + 0.4, 0.01, cfg.seg(20)),
            cyl(x, yr, zb0 + 5.6, rb, 0.01, cfg.seg(20)),
        ]);
        bal.extend([b, bulb]);
    }
    union(&[vec![slab], ps, caps, top, bal].concat())
}

/// Locating lip hanging below z_top that drops into the opening x0..x1, y0..y1.
fn lip_ring(x0: f64, x1: f64, y0: f64, y1: f64, z_top: f64, depth: f64, width: f64) -> Manifold {
    let (a, b, c, e) = (x0 + CLEAR, x1 - CLEAR, y0 + CLEAR, y1 - CLEAR);
    &bx(a, b, c, e, z_top - depth, z_top) - &bx(a + width, b - width, c + width, e - width, z_top - depth - 1.0, z_top + 1.0)
}

fn upper_interior(cfg: &Cfg, z: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    // rock-cut bed platform against the back wall, west end, with straw mattress and blanket roll
    let (bx0, bx1, by0, by1) = (-UX - 0.1, -UX + 14.0, RY1 - 8.0, RY1 + 0.1);
    let side = cfg.fdm_min(1.0, 1.2);
    let plat = diff(
        &bx(bx0, bx1, by0, by1, z - 0.3, z + 5.0),
        &[bx(bx0 + side + 0.1, bx1 - side, by0 + side, by1 - side, z + 2.6, z + 6.0)],
    );
    let matt = hull(&[
        bx(bx0 + side + 0.1, bx1 - side, by0 + side, by1 - side, z + 2.5, z + 2.6),
        bx(bx0 + side + 0.7, bx1 - side - 0.6, by0 + side + 0.6, by1 - side - 0.6, z + 4.3, z + 4.4),
    ]);
    let roll = cyl_y(bx1 - side - 2.2, z + 5.0, 1.4, by0 + side + 0.3, by1 - side - 0.3, cfg.seg(32));
    out.extend([plat, matt, roll]);
    // chest at the foot of the bed
    let (cx0, cx1, cy0, cy1) = (8.0, 15.0, RY1 - 4.6, RY1 - 0.2);
    let chest = &(&bx(cx0, cx1, cy0, cy1, z - 0.3, z + 4.2)
        + &cyl_x((cy0 + cy1) / 2.0, z + 4.2, (cy1 - cy0) / 2.0, cx0, cx1, cfg.seg(32)))
        ^ &bx(cx0 - 1.0, cx1 + 1.0, cy0 - 1.0, cy1 + 1.0, z - 1.0, z + 4.2 + (cy1 - cy0) / 2.0 - 0.6);
    let bands = [cx0 + 1.2, cx1 - 1.2]
        .into_iter()
        .map(|x| {
            &bx(x - 0.4, x + 0.4, cy0 - 0.25, cy1 + 0.25, z - 0.3, z + 6.0)
                ^ &(&cyl_x((cy0 + cy1) / 2.0, z + 4.2, (cy1 - cy0) / 2.0 + 0.25, cx0 - 1.0, cx1 + 1.0, cfg.seg(32))
                    + &bx(cx0 - 1.0, cx1 + 1.0, cy0 - 0.3, cy1 + 0.3, z - 0.3, z + 4.2))
        })
        .collect::<Vec<_>>();
    out.push(chest);
    out.extend(bands);
    union(&out)
}
