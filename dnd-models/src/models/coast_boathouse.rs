//! Boathouse over the water, 3x2. A clapboard boathouse on a rubble-stone plinth stands on the
//! harbor water with a shingle bank behind it. The water runs into the house through a wide
//! opening in the front wall whose two plank doors stand open flat against the wall; a rowing boat
//! with its oars lies in the water slot between two plank walkways on low piles, with a back
//! walkway across the end. On the walls: two pairs of oars and a boat hook on pegs, a coiled rope,
//! a lifebuoy and a hung net with cork floats; tie beams carry a block and tackle over the slot.
//! Lobster pots, a barrel and a crate stand on the walkways. A back door opens onto the shingle
//! bank. Pieces: boathouse and a removable 45-degree tarred-shingle gable roof.
use crate::geom::{V3, v};
use crate::kits::coast::{pebbles, pot_stack, resin_float, rowing_boat};
use crate::kits::swamp::{WATER, barrel, coil, crate_box, mooring_post, water_plate};
use crate::kits::village::{G, Opening, T, arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, minmax, rod, sign, sphere, union};
use crate::kits::village_walls::{gable_roof, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// top of the interior walkways and of the shingle bank behind
const BH_WZ: f64 = 7.0;
/// plank pitch
const PLANK: f64 = 2.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 258;
    let mut rng = Rng::new(seed as u64);
    let (hx, hy) = (1.5 * G - 0.2, G - 0.2);
    let (w, d, hw) = (68.0, 34.0, 42.0);
    let by = -1.0;
    let wz = BH_WZ;
    // half-width of the water slot
    let sw = 10.0;
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let plate = water_plate(
        cfg,
        3.0,
        2.0,
        &mut rng,
        &[-1.0, 1.0].into_iter().map(|sx| [sx * 28.0, -21.5, 1.5]).collect::<Vec<_>>(),
        None,
        &[],
    );
    // shingle bank behind the house, its front a 45-degree beach slope into the water
    let yb = by + d / 2.0 - 4.0;
    let bank = hull(&[bx(-hx, hx, yb, hy, 0.0, wz), bx(-hx, hx, yb - (wz - WATER), hy, 0.0, WATER)]);
    let faces = vec![
        (
            "front",
            vec![Opening { kind: "door", u: 0.0, z0: WATER - 0.6, w: 2.0 * sw, h: 30.0, leaf: "both", ..Default::default() }],
        ),
        (
            "back",
            vec![
                Opening { kind: "door", u: -18.0, z0: wz, w: 10.0, h: 31.0, ..Default::default() },
                Opening { kind: "window", u: 12.0, z0: wz + 14.0, w: 6.0, h: 8.0, shutters: false, ..Default::default() },
            ],
        ),
        ("left", vec![Opening { kind: "window", u: 2.0, z0: wz + 14.0, w: 7.0, h: 9.0, ..Default::default() }]),
        ("right", vec![Opening { kind: "window", u: 2.0, z0: wz + 14.0, w: 7.0, h: 9.0, ..Default::default() }]),
    ];
    let body = walls(cfg, w, d, hw, &faces, "plank", &mut rng, wz + 1.0, 0.0, 2.4, 2.0);
    // walkways: west, east and back, plank-topped, on round piles at the slot edge
    let walk = vec![
        bx(-ix - 0.1, -sw, -iy - 0.1, iy + 0.1, 0.0, wz),
        bx(sw, ix + 0.1, -iy - 0.1, iy + 0.1, 0.0, wz),
        bx(-ix, ix, iy - 8.0, iy + 0.1, 0.0, wz),
    ];
    let mut seams = [
        arange(-ix + PLANK, -sw - 0.5, PLANK).into_iter().collect::<Vec<_>>(),
        arange(sw + PLANK, ix - 0.5, PLANK).into_iter().collect::<Vec<_>>(),
    ]
    .concat()
    .into_iter()
    .map(|x| bx(x - 0.17, x + 0.17, -iy - 1.0, iy - 8.0 + 0.2, wz - 0.3, wz + 1.0))
    .collect::<Vec<_>>();
    seams.extend(
        arange(iy - 8.0 + PLANK, iy - 0.5, PLANK)
            .into_iter()
            .map(|y| bx(-ix - 1.0, ix + 1.0, y - 0.17, y + 0.17, wz - 0.3, wz + 1.0)),
    );
    seams.push(bx(-sw + 0.2, sw - 0.2, iy - 8.0 - 0.17, iy - 8.0 + 0.17, wz - 0.3, wz + 1.0));
    let walk = diff(&union(&walk), &seams);
    let mut piles = Vec::new();
    for sx in [-1.0, 1.0] {
        for y in arange(-iy + 3.0, iy - 8.5, 6.5) {
            piles.push(cyl(sx * (sw + 0.3), y, 0.6, 1.2, wz + 0.2 - 0.6, cfg.seg(20)));
        }
    }
    for x in [-sw + 4.0, 0.0, sw - 4.0] {
        piles.push(cyl(x, iy - 8.0 - 0.3, 0.6, 1.2, wz + 0.2 - 0.6, cfg.seg(20)));
    }
    // kerb timbers along the slot edges
    let kh = cfg.fdm_min(1.0, 1.1);
    let kw = cfg.pick(0.8, 1.4);
    let mut kerb = vec![bx(-sw - kw, -sw, -iy, iy - 8.0, wz - 0.05, wz + kh), bx(sw, sw + kw, -iy, iy - 8.0, wz - 0.05, wz + kh)];
    kerb.push(bx(-sw, sw, iy - 8.0, iy - 8.0 + kw, wz - 0.05, wz + kh));
    // gear on the walls
    let mut gear = Vec::new();
    let xw = -w / 2.0 + T;
    gear.push(oar_on_wall(cfg, xw, 1.0, -iy + 2.0, 6.0, wz + 16.0));
    gear.push(oar_on_wall(cfg, xw, 1.0, -iy + 3.0, 7.0, wz + 20.5));
    // boat hook
    let bh_r = cfg.r_haft(0.5);
    gear.push(rod(v(xw + bh_r - 0.05, -iy + 1.5, wz + 25.0), v(xw + bh_r - 0.05, 9.0, wz + 25.0), bh_r, cfg.seg(12)));
    gear.push(rod(v(xw + bh_r - 0.05, 9.0, wz + 25.0), v(xw + bh_r - 0.05, 10.6, wz + 26.6), bh_r, cfg.seg(12)));
    gear.push(rod(v(xw + bh_r - 0.05, 9.0, wz + 25.0), v(xw + bh_r - 0.05, 10.4, wz + 23.8), bh_r, cfg.seg(12)));
    for yp in [-iy + 5.0, 5.0] {
        gear.push(cyl_x(yp, wz + 25.0 - bh_r - 0.5, 0.55, xw - 0.2, xw + 2.0 * bh_r + 0.5, cfg.seg(12)));
    }
    gear.push(coil(cfg, 0.0, 0.0, 0.0, 3.2, 3).rotate(0.0, 90.0, 0.0).translate(xw - 0.1, 11.0, wz + 15.0));
    // coil peg
    gear.push(cyl_x(11.0, wz + 15.0 + 2.2, 0.6, xw - 0.2, xw + 3.4, cfg.seg(12)));
    let xe = w / 2.0 - T;
    gear.push(lifebuoy(cfg, xe, -1.0, 8.0, wz + 19.0, 3.0));
    let tn = cfg.fdm_min(0.8, 1.1);
    let net_ =
        net(cfg, -iy + 1.5, 2.0, 0.0, wz + 6.0, wz + 24.0).rotate(0.0, 0.0, 90.0).translate(xe - tn / 2.0 - 0.05, 0.0, 0.0);
    gear.push(net_);
    // head rope
    gear.push(cyl_y(xe - tn - 0.5, wz + 24.3, cfg.pick(0.6, 0.7), -iy + 0.6, 2.9, cfg.seg(12)));
    let s = sphere(1.0, cfg.seg(16));
    // cork floats
    for yf in arange(-iy + 3.0, 1.5, 3.4) {
        gear.push(s.scale(cfg.pick(0.9, 1.0), 1.1, 0.8).translate(xe - tn - 0.9, yf, wz + 23.3));
    }
    for yp in [-iy + 1.0, 2.5] {
        gear.push(cyl_x(yp, wz + 25.0, 0.6, xe - tn - 2.0, xe + 0.2, cfg.seg(12)));
    }
    // tie beams across the house with a block and tackle over the slot
    let tbh = cfg.pick(1.8, 2.0);
    let zt = hw - 7.0;
    for yt in [-6.0, 6.0] {
        gear.push(bx(-w / 2.0 + 0.5, w / 2.0 - 0.5, yt - tbh / 2.0, yt + tbh / 2.0, zt, zt + tbh));
    }
    // strop
    gear.push(bx(-1.0, 1.0, -6.7, -5.3, zt - 1.4, zt + 0.1));
    // block
    gear.push(cyl_y(0.0, zt - 2.6, 1.4, -6.7, -5.3, cfg.seg(24)));
    gear.push(rod(v(0.9, -6.0, zt - 2.6), v(0.9, -6.0, wz + 12.0), cfg.r_haft(0.45), cfg.seg(12)));
    // hook
    gear.push(cone(0.9, -6.0, wz + 10.0, 0.4, cfg.pick(0.9, 1.0), 2.1, cfg.seg(12)));
    gear.push(rod(v(-0.9, -6.0, zt - 2.6), v(-sw - 3.0, -6.0, wz + 0.5), cfg.r_haft(0.45), cfg.seg(12)));
    // cleat post
    gear.push(cyl(-sw - 3.0, -6.0, wz - 0.1, 1.0, 1.4, cfg.seg(16)));
    // on the walkways: lobster pots, a barrel, a crate and a rope coil
    let floor = vec![
        pot_stack(cfg, 21.0, -9.5, 0.0, wz),
        barrel(cfg, -24.0, -10.0, wz - 0.05, 2.6, 5.4),
        barrel(cfg, -24.5, -4.2, wz - 0.05, 2.2, 4.6),
        crate_box(cfg, 24.0, 10.0, wz - 0.05, 5.0, 10.0),
        coil(cfg, -14.0, 11.5, wz - 0.1, 3.0, 3),
    ];
    // the rowing boat in the slot, bow to the doors
    let boat = rowing_boat(cfg, 19.0, 8.0, 4.0, true).rotate(0.0, 0.0, -90.0).translate(0.0, -5.0, WATER - 0.9);
    let house = union(&[vec![body, walk, boat], piles, kerb, gear, floor].concat()).translate(0.0, by, 0.0);
    // outside: mooring posts in front, stepping stones and a float on the bank
    let posts = [-1.0, 1.0].into_iter().map(|sx| mooring_post(cfg, sx * 28.0, -21.5, wz + 6.0)).collect::<Vec<_>>();
    let stones = [v(17.5, 19.0, 10.0), v(19.0, 23.0, -15.0)]
        .into_iter()
        .map(|V3([x, y, a])| s.scale(2.4, 1.8, 0.6).rotate(0.0, 0.0, a).translate(x, y, wz - 0.2))
        .collect::<Vec<_>>();
    let flt = resin_float(cfg, -26.0, 21.0, wz);
    let yard = vec![coil(cfg, 30.0, 21.0, wz - 0.1, 2.8, 2), flt];
    let keep = union(
        &[vec![bx(-w / 2.0 - 1.0, w / 2.0 + 1.0, by - d / 2.0 - 1.0, by + d / 2.0 + 0.5, -1.0, 80.0)], stones.clone(), {
            let mut list = Vec::new();
            for y in &yard {
                if true {
                    list.push(y.clone());
                }
            }
            list
        }]
        .concat(),
    );
    let peb = pebbles(cfg, -hx, hx, by + d / 2.0 + 0.5, hy, wz, &mut rng, &keep, 45);
    let base = union(&[vec![plate, bank, house, peb], posts, stones, yard].concat());
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        45.0,
        "shingle",
        2.6,
        2.0,
        2.4,
        "plank",
        None,
        None,
        3.0,
        None,
    );
    Ok(Built { pieces: vec![("boathouse", base), ("roof", roof.translate(0.0, by, 0.0))], info: Vec::new() })
}

/// Oar hung level on two pegs against the inner face of a side wall at x = xw (sx = +1 when the
/// room lies at +X of the face): a loom from y0 to y1 with the blade at y1, the blade lying flat on
/// the wall.
fn oar_on_wall(cfg: &Cfg, xw: f64, sx: f64, y0: f64, y1: f64, z: f64) -> Manifold {
    let r = cfg.r_haft(0.5);
    let xc = xw + sx * (r - 0.05);
    let tb = cfg.fdm_min(0.7, 1.0);
    let loom = rod(v(xc, y0, z), v(xc, y1 - 4.5 * sign(y1 - y0), z), r, cfg.seg(12));
    let yb = y1 - 5.0 * sign(y1 - y0);
    let [xa, xb] = minmax(xw - sx * 0.1, xw + sx * tb);
    let blade = bx(xa, xb, yb.min(y1), yb.max(y1), z - 1.1, z + 1.1);
    let grip = rod(v(xc, y0, z), v(xc, y0 - 1.4 * sign(y1 - y0), z), r * 0.9 + 0.1, cfg.seg(12));
    let mut pegs = Vec::new();
    for yp in [y0 + 0.3 * (y1 - y0), y0 + 0.7 * (y1 - y0)] {
        let [xa_, xb_] = minmax(xw - sx * 0.2, xw + sx * (2.0 * r + 0.6));
        pegs.push(cyl_x(yp, z - r - cfg.pick(0.45, 0.55) + 0.1, cfg.pick(0.45, 0.55), xa_, xb_, cfg.seg(12)));
    }
    union(&[vec![loom, blade, grip], pegs].concat())
}

/// Cork lifebuoy ring hung flat on a wall at x = xw, with four rope bands.
fn lifebuoy(cfg: &Cfg, xw: f64, sx: f64, y: f64, z: f64, r: f64) -> Manifold {
    let rw = cfg.pick(1.1, 1.3);
    let [xa, xb] = minmax(xw - sx * 0.1, xw + sx * 1.6);
    let ring = &cyl_x(y, z, r, xa, xb, cfg.seg(40)) - &cyl_x(y, z, r - rw, xa - 1.0, xb + 1.0, cfg.seg(40));
    let mut bands = Vec::new();
    let [xa2, xb2] = minmax(xw - sx * 0.1, xw + sx * 2.0);
    for a in [45.0_f64, 135.0, 225.0, 315.0] {
        let c = [y + (r - rw / 2.0) * a.to_radians().cos(), z + (r - rw / 2.0) * a.to_radians().sin()];
        bands.push(bx(xa2, xb2, c[0] - 0.6, c[0] + 0.6, c[1] - 0.6, c[1] + 0.6));
    }
    let peg = cyl_x(y, z + r - rw / 2.0, 0.6, xa2, xb2 + sx * 0.6, cfg.seg(12));
    union(&[vec![ring, peg], bands].concat())
}

/// Fishing net hanging flat in the XZ plane at y: a cord panel with square meshes.
fn net(cfg: &Cfg, x0: f64, x1: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let t = cfg.fdm_min(0.8, 1.1);
    let cord = cfg.pick(0.7, 1.1);
    let hole = cfg.pick(1.3, 1.6);
    let p = cord + hole;
    let holes = arange(x0 + cord, x1 - hole - cord + 1e-06, p)
        .into_iter()
        .flat_map(|xa| {
            arange(z0 + cord + 2.0, z1 - hole - cord + 1e-06, p)
                .into_iter()
                .map(move |za| bx(xa, xa + hole, y - 1.0, y + 1.0, za, za + hole))
        })
        .collect::<Vec<_>>();
    diff(&bx(x0, x1, y - t / 2.0, y + t / 2.0, z0, z1), &holes)
}
