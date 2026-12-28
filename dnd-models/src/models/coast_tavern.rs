//! Dockside tavern, 3x2. A whitewashed rubble-stone ground floor under a tarred clapboard upper
//! floor. On the front: a ship's anchor mounted between the door and the window, a ship's wheel on
//! the upper floor between its windows, and a fish sign hung from a wrought bracket by the door; a
//! barrel and a rope coil stand outside. Inside the ground floor: a flagged floor, a plank bar
//! counter along the east end with tankards and barrels behind it, two tables with stools and
//! tankards, a hearth on the west wall, crossed oars on the front wall, a lifebuoy on the west wall
//! and two shelves of bottles behind the bar; outside also a bench under the front window and a
//! lobster pot by the back door. Upstairs: two beds, a sea chest, a small table with a candle and a
//! tankard, two stools, a washstand with basin and jug, and a peg rail with two cloaks and a hat. Three
//! pieces: ground floor, removable upper floor and a removable 45-degree slate gable roof with a
//! stone chimney over the hearth.
use crate::geom::{M3, v};
use crate::kits::coast::{SH, lobster_pot, rubble_walls, shingle_plate};
use crate::kits::swamp::{barrel, coil};
use crate::kits::village::{
    FLOOR, G, Opening, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, prism_on, revolve, rod, sphere, union,
};
use crate::kits::village_walls::{floor_flags, floorboards, gable_roof, lip_frame, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

const AXZ: M3 = M3([v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0)]);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 263;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (1.5 * G - 0.2, G - 0.2);
    // extra front inset leaves room for the hanging sign
    let (w, d) = (3.0 * G - 8.0, 2.0 * G - 15.0);
    let (h1, h2) = (36.0, 30.0);
    let f = FLOOR;
    let faces1 = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: -16.0, z0: f, w: 13.0, h: 31.0, ..Default::default() },
                Opening { kind: "window", u: 20.0, z0: 14.0, w: 9.0, h: 11.0, shutters: false, ..Default::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 14.0, w: 7.0, h: 9.0, shutters: false, ..Default::default() }]),
        (
            "back",
            vec![
                Opening { kind: "window", u: -18.0, z0: 14.0, w: 8.0, h: 10.0, shutters: false, ..Default::default() },
                Opening { kind: "door", u: 6.0, z0: f, w: 12.0, h: 31.0, ..Default::default() },
                Opening { kind: "window", u: 22.0, z0: 14.0, w: 8.0, h: 10.0, shutters: false, ..Default::default() },
            ],
        ),
    ];
    let ground = rubble_walls(cfg, w, d, h1, &faces1, &mut rng, 2.4, 2.0);
    let ground = &ground - &floor_flags(w, d, f, &mut rng, 2.4, 5.0);
    let ground = &ground + &on_face(&anchor(cfg, 3.0, 6.0, 22.0), "front", w, d);
    let ground = &ground + &on_face(&tavern_sign(cfg, -27.5, 31.0), "front", w, d);
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let mut inner = Vec::new();
    // bar along the east end with tankards, and barrels behind it
    let (bx0, bx1) = (ix - 10.0, ix - 7.0);
    inner.push(bar(cfg, bx0, bx1, -iy + 7.0, iy - 0.1, f, 10.5));
    inner.extend([-5.0, 1.5, 8.0].into_iter().map(|y| mug(cfg, bx0 + 0.6, y, f + 10.5)));
    for y in [-11.0, -5.0, 1.0, 7.0] {
        inner.push(barrel(cfg, ix - 3.2, y, f - 0.05, 2.4, 5.4));
    }
    inner.push(barrel(cfg, ix - 3.2, -11.0, f + 5.3, 2.2, 4.6));
    // tables with stools and tankards
    for [x0, y0] in [[-12.0, -4.0], [2.0, 2.0]] {
        inner.push(table(cfg, x0, x0 + 10.0, y0, y0 + 6.5, f - 0.05, 8.0));
        inner.extend([mug(cfg, x0 + 2.5, y0 + 2.0, f + 7.95), mug(cfg, x0 + 7.0, y0 + 4.2, f + 7.95)]);
        inner.extend(
            [[2.5, -2.4], [7.5, -2.4], [2.5, 8.9], [7.5, 8.9]]
                .into_iter()
                .map(|[xs, ys]| stool(cfg, x0 + xs, y0 + ys, f, 1.5, 4.4)),
        );
    }
    // hearth on the west wall
    let hx0 = -ix;
    inner.push(bx(hx0, hx0 + 4.0, -5.5, 5.5, f - 0.1, f + 1.6));
    inner.push(bx(hx0, hx0 + 2.0, -5.5, 5.5, f - 0.1, f + 15.0));
    inner.push(hull(&[bx(hx0, hx0 + 4.5, -6.0, 6.0, f + 15.0, f + 16.0), bx(hx0, hx0 + 0.1, -3.0, 3.0, f + 20.0, f + 20.1)]));
    inner.push(cyl(hx0 + 3.0, 0.0, f + 1.5, 1.5, 1.8, cfg.seg(24)));
    // crossed oars on the front wall, a lifebuoy on the west wall, bottle shelves behind the bar
    inner.extend([-35.0, 35.0].into_iter().map(|a| oar(cfg, 3.0, -iy, f + 21.0, a, 16.0)));
    // wall hook
    inner.push(bx(1.9, 4.1, -iy - 0.01, -iy + cfg.pick(1.4, 1.8), f + 19.9, f + 22.1));
    inner.push(lifebuoy(cfg, -ix, 10.0, f + 20.0, 2.8));
    for [ya, yb] in [[-13.0, -4.6], [4.6, 13.0]] {
        for zs in [f + 16.0, f + 21.0] {
            inner.push(wall_shelf_x(cfg, ix, ya, yb, zs, 2.6));
            inner.extend(arange(ya + 1.0, yb - 0.5, 1.9).into_iter().map(|y| bottle(cfg, ix - 1.4, y, zs + cfg.pick(0.8, 1.2))));
        }
    }
    let ground = union(&[vec![ground.clone()], inner].concat());
    // outside: a barrel and a rope coil by the front wall
    let mut yard =
        vec![barrel(cfg, 28.0, -d / 2.0 - 3.4, SH - 0.05, 2.3, 5.0), coil(cfg, -4.5, -d / 2.0 - 3.6, SH - 0.1, 2.8, 3)];
    // under the front window
    yard.push(yard_bench(cfg, 14.0, 24.0, -d / 2.0, SH, 3.8, 2.4));
    // by the back door
    yard.push(lobster_pot(cfg, 8.0, 5.6, 5.0).translate(6.0, d / 2.0 + 3.4, SH - 0.1));
    let keep = union(&[
        bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, -d / 2.0 - 1.0, d / 2.0 + 1.0, -1.0, 80.0),
        bx(-31.0, -24.0, -d / 2.0 - 8.0, -d / 2.0, -1.0, 80.0),
        bx(24.5, 31.5, -d / 2.0 - 7.0, -d / 2.0, -1.0, 80.0),
        bx(-8.5, -0.5, -d / 2.0 - 7.5, -d / 2.0, -1.0, 80.0),
        bx(13.0, 25.0, -d / 2.0 - 3.6, -d / 2.0, -1.0, 80.0),
        bx(1.5, 10.5, d / 2.0, d / 2.0 + 6.6, -1.0, 80.0),
    ]);
    let plate = shingle_plate(cfg, hx, hy, &mut rng, &keep, Some(24));
    let ground = union(&[vec![plate, ground.clone()], yard].concat());
    // upper floor
    let faces2 = vec![
        (
            "front",
            vec![
                Opening { kind: "window", u: -21.0, z0: 9.0, w: 9.0, h: 10.0, ..Default::default() },
                Opening { kind: "window", u: 21.0, z0: 9.0, w: 9.0, h: 10.0, ..Default::default() },
            ],
        ),
        (
            "back",
            vec![
                Opening { kind: "window", u: -15.0, z0: 9.0, w: 8.0, h: 10.0, ..Default::default() },
                Opening { kind: "window", u: 15.0, z0: 9.0, w: 8.0, h: 10.0, ..Default::default() },
            ],
        ),
        ("right", vec![Opening { kind: "window", u: 0.0, z0: 9.0, w: 7.0, h: 9.0, ..Default::default() }]),
        ("left", vec![Opening { kind: "window", u: 6.0, z0: 9.0, w: 6.0, h: 8.0, ..Default::default() }]),
    ];
    let upper = &walls(cfg, w, d, h2, &faces2, "plank", &mut rng, 0.0, 0.0, 2.4, 2.0) - &floorboards(w, d, f, 2.4, 3.0);
    let upper = &upper + &on_face(&ships_wheel(cfg, 0.0, 15.0, 6.0), "front", w, d);
    let mut up = vec![upper.clone(), lip_frame(w, d, 0.0, 3.0, 2.4, 1.6, 0.0)];
    // two beds along the back wall
    for bx_ in [-ix + 1.0, 10.0] {
        up.push(bx(bx_, bx_ + 9.0, iy - 15.0, iy, f - 0.1, f + 4.0));
        // headboard
        up.push(bx(bx_, bx_ + 9.0, iy - 1.4, iy, f - 0.1, f + 8.0));
        // blanket
        up.push(hull(&[
            bx(bx_ + 0.4, bx_ + 8.6, iy - 14.6, iy - 5.0, f + 3.9, f + 4.9),
            bx(bx_ + 0.8, bx_ + 8.2, iy - 14.2, iy - 5.4, f + 5.3, f + 5.4),
        ]));
        // bolster
        up.push(hull(&[
            bx(bx_ + 1.5, bx_ + 7.5, iy - 4.6, iy - 1.6, f + 3.9, f + 4.5),
            bx(bx_ + 2.0, bx_ + 7.0, iy - 4.1, iy - 2.1, f + 5.6, f + 5.7),
        ]));
    }
    // sea chest with a domed lid
    let cx0 = -2.0;
    up.push(bx(cx0, cx0 + 7.0, iy - 5.0, iy - 0.2, f - 0.1, f + 3.6));
    up.push(
        &cyl_x(iy - 2.6, f + 3.6, 2.4, cx0, cx0 + 7.0, cfg.seg(24)) ^ &bx(cx0, cx0 + 7.0, iy - 5.0, iy - 0.2, f + 3.5, f + 7.0),
    );
    up.extend([1.0, 5.2].into_iter().map(|x| bx(cx0 + x, cx0 + x + cfg.fdm_min(0.8, 1.0), iy - 5.2, iy - 0.2, f - 0.1, f + 5.9)));
    up.push(stool(cfg, -14.0, -6.0, f, 1.5, 4.4));
    // a small table with a candle and a mug, a second stool, a washstand, a peg rail with cloaks and a hat
    up.push(table(cfg, -19.0, -11.5, 1.5, 6.3, f - 0.05, 7.0));
    up.extend([
        cyl(-17.0, 3.9, f + 6.94, 0.8, 0.5, cfg.seg(16)),
        cyl(-17.0, 3.9, f + 7.43, cfg.pick(0.4, 0.5), 1.6, cfg.seg(12)),
        mug(cfg, -13.5, 4.5, f + 6.95),
        stool(cfg, -15.25, 8.4, f, 1.5, 4.4),
    ]);
    up.extend([
        bx(ix - 3.6, ix + 0.01, 6.0, 11.0, f - 0.1, f + 6.0),
        &cyl(ix - 1.8, 8.0, f + 5.99, 1.2, 0.8, cfg.seg(24)) - &cyl(ix - 1.8, 8.0, f + 6.4, 0.8, 1.0, cfg.seg(24)),
        cyl(ix - 1.7, 10.0, f + 5.99, 0.6, 1.8, cfg.seg(16)),
        cyl(ix - 1.7, 10.0, f + 7.0, 0.75, 0.9, cfg.seg(16)),
    ]);
    up.push(peg_rail(cfg, -8.0, 8.0, -iy, f + 14.0));
    let upper = union(&up).translate(0.0, 0.0, h1);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        h1 + h2,
        &mut Rng::new((seed + 1) as u64),
        45.0,
        "slate",
        2.6,
        2.0,
        2.4,
        "plank",
        None,
        Some([-w / 2.0 + T + 4.0, 0.0, 6.0]),
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("ground", ground), ("upper", upper), ("roof", roof)], info: Vec::new() })
}

/// Anchor mounted flat on a wall, face-local (u along the face, y < 0 outward): shank, ring,
/// stock with ball ends, curved arms and two flukes, standing 1.3 mm (FDM 1.0 mm) proud. FDM (#1125): the arms
/// are widened and the whole relief sunk into the wall, so the arms and flukes are no longer thin fins.
fn anchor(cfg: &Cfg, u: f64, z0: f64, h: f64) -> Manifold {
    let y0 = -cfg.pick(1.3, 1.0);
    let sh = cfg.pick(1.4, 1.6);
    let r = h * 0.33;
    let zc = z0 + r + 1.0;
    // shank
    let mut parts = vec![bx(u - sh / 2.0, u + sh / 2.0, y0, 0.2, z0 + 1.0, z0 + h - 2.6)];
    let rw = cfg.pick(1.0, 1.1);
    let zr = z0 + h - 1.4;
    // ring
    parts.push(&cyl_y(u, zr, 1.4 + rw, y0, 0.2, cfg.seg(24)) - &cyl_y(u, zr, 1.4, y0 - 1.0, 1.0, cfg.seg(24)));
    let zs = z0 + h - 5.5;
    // stock
    parts.push(bx(u - r * 0.75, u + r * 0.75, y0, 0.2, zs - 0.6, zs + 0.6));
    parts.extend([-1.0, 1.0].into_iter().map(|sx| sphere(1.0, cfg.seg(16)).translate(u + sx * r * 0.75, y0 / 2.0 + 0.1, zs)));
    let aw = cfg.pick(1.4, 2.1);
    let arc = &(&cyl_y(u, zc, r, y0, 0.2, cfg.seg(48)) - &cyl_y(u, zc, r - aw, y0 - 1.0, 1.0, cfg.seg(48)))
        ^ &bx(u - r - 1.0, u + r + 1.0, y0 - 1.0, 1.0, z0, zc - 1.0);
    parts.push(arc);
    // flukes
    for sx in [-1.0, 1.0] {
        let a = [u + sx * (r - aw / 2.0), zc - 1.2];
        let poly = vec![[a[0] - sx * 1.4, a[1] - 0.2], [a[0] + sx * 1.4, a[1] - 0.6], [a[0] + sx * 0.6, a[1] + 3.8]];
        parts.push(prism_on(&poly, y0, 0.2, AXZ, v(0.0, 0.0, 0.0)));
    }
    // crown
    parts.push(sphere(1.0, cfg.seg(16)).scale(1.2, -y0 / 2.0, 1.2).translate(u, y0 / 2.0 + 0.1, z0 + 1.0));
    union(&parts)
}

/// Ship's wheel mounted flat on a wall, face-local: rim, hub and eight spokes ending in turned
/// handles beyond the rim.
fn ships_wheel(cfg: &Cfg, u: f64, zc: f64, r: f64) -> Manifold {
    let y0 = -cfg.pick(1.3, 1.6);
    let rw = cfg.pick(1.0, 1.1);
    let sw = cfg.pick(0.8, 1.0);
    let rim = &cyl_y(0.0, 0.0, r, y0, 0.2, cfg.seg(48)) - &cyl_y(0.0, 0.0, r - rw, y0 - 1.0, 1.0, cfg.seg(48));
    let hub = cyl_y(0.0, 0.0, 1.6, y0 - 0.3, 0.2, cfg.seg(24));
    let mut parts = vec![rim, hub];
    for k in 0..8 {
        let sp = bx(0.5, r + 1.4, y0 + 0.2, 0.2, -sw / 2.0, sw / 2.0);
        let knob = sphere(1.0, cfg.seg(16)).scale(1.0, -y0 / 2.0, cfg.pick(0.8, 0.9)).translate(r + 1.8, y0 / 2.0 + 0.1, 0.0);
        parts.push(union(&[sp, knob]).rotate(0.0, k as f64 * 45.0 + 22.5, 0.0));
    }
    union(&parts).translate(u, 0.0, zc)
}

/// Wrought bracket off the front wall (y = 0, reaching 7 mm out) with a sign board hung
/// perpendicular to the wall, a fish in relief on both faces.
fn tavern_sign(cfg: &Cfg, x: f64, z: f64) -> Manifold {
    let rh = cfg.r_haft(0.5);
    let arm = bx(x - 0.6, x + 0.6, -7.2, 0.3, z - 0.6, z + 0.6);
    let brace = rod(v(x, -0.2, z - 4.5), v(x, -4.5, z - 0.3), rh, cfg.seg(24));
    let plate = bx(x - 1.6, x + 1.6, -0.6, 0.3, z - 5.5, z + 1.2);
    let hooks = [-6.2, -2.4].into_iter().map(|y| rod(v(x, y, z - 0.5), v(x, y, z - 2.4), rh, cfg.seg(24))).collect::<Vec<_>>();
    let board = bx(x - 0.6, x + 0.6, -6.9, -1.6, z - 8.6, z - 2.2);
    let rim = diff(&bx(x - 0.9, x + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), &[bx(x - 2.0, x + 2.0, -6.3, -2.2, z - 8.0, z - 2.8)]);
    let s = sphere(1.0, cfg.seg(16));
    let zf = z - 5.4;
    let mut fish = Vec::new();
    for sx in [-1.0, 1.0] {
        let xf = x + sx * 0.6;
        fish.push(hull(&[s.scale(0.4, 1.6, 0.9).translate(xf, -4.6, zf), s.scale(0.4, 0.4, 0.4).translate(xf, -3.0, zf)]));
        fish.push(hull(&[
            s.scale(0.4, 0.3, 0.3).translate(xf, -3.0, zf),
            s.scale(0.4, 0.3, 0.35).translate(xf, -2.5, zf + 0.9),
            s.scale(0.4, 0.3, 0.35).translate(xf, -2.5, zf - 0.9),
        ]));
    }
    union(&[vec![arm, brace, plate, board, rim], hooks, fish].concat())
}

/// Oar hung flat on a wall face y = yw (proud toward +y), crossed at (xc, zc), tilted a degrees.
fn oar(cfg: &Cfg, xc: f64, yw: f64, zc: f64, a: f64, l: f64) -> Manifold {
    let t = cfg.pick(0.8, 1.2);
    let sw = cfg.pick(0.9, 1.2);
    // grip
    let oar = union(&[
        bx(-sw / 2.0, sw / 2.0, yw - 0.01, yw + t, -l / 2.0, l / 2.0),
        hull(&[
            bx(-0.5, 0.5, yw - 0.01, yw + t, -l / 2.0 + 4.6, -l / 2.0 + 4.61),
            bx(-1.1, 1.1, yw - 0.01, yw + t, -l / 2.0 + 3.2, -l / 2.0 + 3.21),
        ]),
        bx(-1.1, 1.1, yw - 0.01, yw + t, -l / 2.0, -l / 2.0 + 3.21),
        bx(-0.9, 0.9, yw - 0.01, yw + t, l / 2.0 - 1.6, l / 2.0),
    ]);
    oar.rotate(0.0, a, 0.0).translate(xc, 0.0, zc)
}

/// Ring lifebuoy hung on a wall face x = xw (proud toward +x), with four rope grips.
fn lifebuoy(cfg: &Cfg, xw: f64, y: f64, zc: f64, r: f64) -> Manifold {
    let rt = cfg.pick(0.75, 0.95);
    let ring = revolve(&CrossSection::circle(rt, 16 as i32).translate(r, 0.0), cfg.seg(32));
    let grips = [45.0, 135.0, 225.0, 315.0]
        .into_iter()
        .map(|a| bx(r - rt - 0.25, r + rt + 0.25, -0.5, 0.5, -rt - 0.25, rt + 0.25).rotate(0.0, 0.0, a))
        .collect::<Vec<_>>();
    let buoy = union(&[vec![ring], grips].concat()).rotate(0.0, 90.0, 0.0);
    buoy.translate(xw + rt + 0.05, y, zc)
}

/// Shelf on a wall face x = xw (shelf toward -x) on a 45-degree cleat; top at z + board.
fn wall_shelf_x(cfg: &Cfg, xw: f64, y0: f64, y1: f64, z: f64, depth: f64) -> Manifold {
    let bt = cfg.pick(0.8, 1.2);
    let board = bx(xw - depth, xw + 0.01, y0, y1, z, z + bt);
    let cleat = hull(&[
        bx(xw - 0.01, xw + 0.01, y0 + 0.5, y1 - 0.5, z - 1.6, z + 0.01),
        bx(xw - 1.6, xw + 0.01, y0 + 0.5, y1 - 0.5, z - 0.01, z + 0.01),
    ]);
    union(&[board, cleat])
}

/// Bottle standing on z: body, shoulder, neck.
fn bottle(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.6, 0.75);
    let nr = cfg.pick(0.3, 0.5);
    union(&[
        cyl(x, y, z - 0.05, r, 1.9, cfg.seg(16)),
        cone(x, y, z + 1.84, r, nr, 0.4, cfg.seg(16)),
        cyl(x, y, z + 2.2, nr, 1.0, cfg.seg(12)),
    ])
}

/// Plank bench against a wall face y = yw (bench toward -y) on two slab ends.
fn yard_bench(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64, h: f64, d: f64) -> Manifold {
    let st = cfg.pick(0.9, 1.2);
    let seat = bx(x0, x1, yw - d, yw + 0.01, z + h - st, z + h);
    let ends = [x0 + 0.6, x1 - 1.8]
        .into_iter()
        .map(|x| bx(x, x + cfg.pick(1.0, 1.2), yw - d + 0.2, yw + 0.01, z - 0.1, z + h - st + 0.01))
        .collect::<Vec<_>>();
    union(&[vec![seat], ends].concat())
}

/// Peg rail on a wall face y = yw (toward +y) with two hanging cloaks and a hat on a peg.
fn peg_rail(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z: f64) -> Manifold {
    let rail = bx(x0, x1, yw - 0.01, yw + cfg.pick(0.8, 1.2), z, z + 1.2);
    let ct = cfg.pick(1.2, 1.5);
    let mut parts = vec![rail];
    for xc in [x0 + 3.5, x0 + 8.5] {
        // peg
        parts.push(bx(xc - 0.4, xc + 0.4, yw, yw + 2.0, z + 0.2, z + 1.0));
        // cloak
        parts.push(hull(&[
            bx(xc - 1.0, xc + 1.0, yw - 0.01, yw + ct, z - 0.01, z + 0.6),
            bx(xc - 2.0, xc + 2.0, yw - 0.01, yw + ct + 0.4, z - 8.5, z - 8.0),
        ]));
    }
    let xh = x1 - 3.0;
    parts.push(bx(xh - 0.4, xh + 0.4, yw, yw + 2.6, z + 0.2, z + 1.0));
    // hat brim
    parts.push(cyl_y(xh, z + 0.6, 1.8, yw + 0.4, yw + 1.0, cfg.seg(24)));
    // crown
    parts.push(cyl_y(xh, z + 0.6, 1.1, yw + 1.0, yw + 2.4, cfg.seg(24)));
    union(&parts)
}

/// Tankard standing on z: a body and (resin) a handle.
fn mug(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let r = cfg.pick(0.8, 0.9);
    let mut parts = vec![cyl(x, y, z - 0.05, r, 1.9, cfg.seg(16))];
    if !cfg.fdm {
        parts.push(
            &bx(x + r - 0.2, x + r + 0.7, y - 0.3, y + 0.3, z + 0.3, z + 1.6)
                - &bx(x + r - 0.2, x + r + 0.2, y - 1.0, y + 1.0, z + 0.75, z + 1.15),
        );
    }
    union(&parts)
}

/// Log-round stool standing on z.
fn stool(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    cone(x, y, z - 0.1, r * 0.9, r, h + 0.1, cfg.seg(20))
}

/// Bar counter standing on z: a plank-fronted block along Y with an overhanging top board.
fn bar(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let mut body = bx(x0, x1, y0, y1, z - 0.1, z + h - t);
    // vertical plank seams on the customer (-X) face
    if !cfg.fdm {
        body = diff(
            &body,
            &arange(y0 + 2.4, y1 - 1.0, 2.4)
                .into_iter()
                .map(|y| bx(x0 - 1.0, x0 + 0.3, y - 0.17, y + 0.17, z + 0.4, z + h - t - 0.4))
                .collect::<Vec<_>>(),
        );
    }
    let top = bx(x0 - 0.8, x1 + 0.3, y0 - 0.8, y1, z + h - t, z + h);
    // kick rail
    let foot = bx(x0 - 0.5, x0 + 0.4, y0 - 0.5, y1, z - 0.1, z + 0.9);
    union(&[body, top, foot])
}

/// Plank worktable standing at z with four square legs.
fn table(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64) -> Manifold {
    let t = 1.0;
    let lg = cfg.pick(1.2, 1.4);
    let mut top = bx(x0, x1, y0, y1, z + h - t, z + h);
    if !cfg.fdm {
        top = diff(
            &top,
            &arange(x0 + 1.8, x1 - 0.6, 1.8)
                .into_iter()
                .map(|xx| bx(xx - 0.15, xx + 0.15, y0 - 1.0, y1 + 1.0, z + h - 0.25, z + h + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    let legs = [x0 + 0.4, x1 - 0.4 - lg]
        .into_iter()
        .flat_map(|xx| [y0 + 0.4, y1 - 0.4 - lg].into_iter().map(move |yy| bx(xx, xx + lg, yy, yy + lg, z, z + h - t + 0.01)))
        .collect::<Vec<_>>();
    union(&[vec![top], legs].concat())
}
