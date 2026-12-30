//! Parts that several buildings of the Rustic village share: casks, packed earth, wall openings, a hoist.
use crate::geom::{linspace, v};
use crate::kits::village::{FLOOR, Opening, T, arange, bx, cyl, cyl_x, cyl_y, diff, hull, revolve, rod, section, sphere, union};
use crate::kits::village_walls::{opening_cut, opening_dress, stone_texture, timber_texture};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// packed-earth base slab
pub const BASE: f64 = 3.0;

pub fn ell(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, rz: f64, seg: i64) -> Manifold {
    sphere(1.0, cfg.seg(seg as usize)).scale(rx, ry, rz).translate(x, y, z)
}

/// Packed-earth top: shallow scuffs and a scatter of pebbles (resin only).
pub fn earth(
    cfg: &Cfg,
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
    z: f64,
    rng: &mut Rng,
    holes: &[[f64; 4]],
) -> (Vec<Manifold>, Vec<Manifold>) {
    if cfg.fdm {
        return (Vec::new(), Vec::new());
    }
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    for _ in 0..60 {
        let (x, y) = (rng.uniform(x0 + 1.0, x1 - 1.0), rng.uniform(y0 + 1.0, y1 - 1.0));
        if holes.iter().copied().any(|[a0, a1, b0, b1]| a0 - 1.0 < x && x < a1 + 1.0 && b0 - 1.0 < y && y < b1 + 1.0) {
            continue;
        }
        if rng.unit() < 0.6 {
            cuts.push(ell(cfg, x, y, z, rng.uniform(0.8, 1.8), rng.uniform(0.6, 1.4), 0.22, 16));
        } else {
            adds.push(ell(cfg, x, y, z - 0.1, rng.uniform(0.4, 0.75), rng.uniform(0.35, 0.6), 0.35, 12));
        }
    }
    (cuts, adds)
}

/// Flat ring (a hoop band) lying in the XY plane from z to z + h.
pub fn ring(cfg: &Cfg, x: f64, y: f64, z: f64, r_out: f64, r_in: f64, h: f64, seg: i64) -> Manifold {
    &cyl(x, y, z, r_out, h, cfg.seg(seg as usize)) - &cyl(x, y, z - 1.0, r_in, h + 2.0, cfg.seg(seg as usize))
}

pub fn barrel_r(z: f64, h: f64, r_end: f64, r_belly: f64) -> f64 {
    r_end + (r_belly - r_end) * (PI * (z / h).max(0.0).min(1.0)).sin()
}

/// Barrel standing on its end at the origin (z = 0 .. h): a bulged body of revolution with stave
/// joints, two pairs of iron hoops (chime and bilge), and either a sunken head with its board joints and
/// a bung on the belly, or (head=False) an open top showing the stave ends and the croze groove inside.
pub fn barrel(cfg: &Cfg, h: f64, r_end: f64, r_belly: f64, rng: &mut Rng, head: bool, n_staves: i64) -> Manifold {
    let n = 16;
    let prof = [
        vec![[0.0, 0.0]],
        linspace(0.0, h, n as usize).map(|z| [barrel_r(z, h, r_end, r_belly), z]).collect::<Vec<_>>(),
        vec![[0.0, h]],
    ]
    .concat();
    let body = revolve(&section(&prof), cfg.seg(64));
    let wall = cfg.fdm_min(1.0, 1.3);
    let mut cuts = Vec::new();
    if head {
        // head sunk inside the chime
        cuts.push(cyl(0.0, 0.0, h - 0.7, r_end - wall, 2.0, cfg.seg(48)));
    } else {
        let inner = [
            vec![[0.0, 1.2]],
            linspace(1.2, h + 0.5, n as usize).map(|z| [barrel_r(z, h, r_end, r_belly) - wall, z]).collect::<Vec<_>>(),
            vec![[0.0, h + 0.5]],
        ]
        .concat();
        cuts.push(revolve(&section(&inner), cfg.seg(64)));
    }
    if !cfg.fdm {
        let skin_in = [
            vec![[0.0, -1.0]],
            linspace(0.0, h, n as usize).map(|z| [barrel_r(z, h, r_end, r_belly) - 0.3, z]).collect::<Vec<_>>(),
            vec![[0.0, h + 1.0]],
        ]
        .concat();
        let skin = &revolve(&section(&prof), cfg.seg(64)).scale(1.05, 1.05, 1.0) - &revolve(&section(&skin_in), cfg.seg(64));
        let mut grooves = Vec::new();
        // stave joints
        for k in 0..n_staves {
            let a = 360.0 * k as f64 / n_staves as f64 + rng.uniform(-3.0, 3.0);
            grooves.push(bx(-0.12, 0.12, -r_belly - 1.0, 0.0, 0.4, h - 0.4).rotate(0.0, 0.0, a));
        }
        cuts.push(&union(&grooves) ^ &skin);
        if head {
            // joints between the three head boards
            for y in [-r_end * 0.35, r_end * 0.35] {
                cuts.push(bx(-r_end, r_end, y - 0.12, y + 0.12, h - 0.9, h));
            }
        }
    }
    let body = diff(&body, &cuts);
    let hb = cfg.fdm_min(0.7, 1.0);
    let mut hoops = Vec::new();
    for zc in [0.9, 2.6, h - 2.6 - hb, h - 0.9 - hb] {
        let r = barrel_r(zc + hb / 2.0, h, r_end, r_belly);
        hoops.push(ring(cfg, 0.0, 0.0, zc, r + 0.3, r - 0.6, hb, 48));
    }
    // bilge hoops
    for zc in [h * 0.36, h * 0.64 - hb] {
        let r = barrel_r(zc + hb / 2.0, h, r_end, r_belly);
        hoops.push(ring(cfg, 0.0, 0.0, zc, r + 0.3, r - 0.6, hb, 48));
    }
    let mut parts = [vec![body], hoops].concat();
    // bung plug on the belly
    if head {
        parts.push(cyl(0.0, 0.0, 0.0, cfg.pick(0.6, 0.8), 0.6, 16).rotate(90.0, 0.0, 0.0).translate(
            0.0,
            -r_belly + 0.2,
            h / 2.0,
        ));
    }
    union(&parts)
}

/// Half-timber wall on a fieldstone plinth, in face-local coordinates (outer face at y = 0).
pub fn wall(cfg: &Cfg, _face: &'static str, l: f64, hw: f64, zp: f64, ops: &[Opening], rng: &mut Rng) -> Manifold {
    let lc = ops.iter().copied().map(|o| opening_cut(cfg, &o, 2.4)).collect::<Vec<_>>();
    let tex = vec![
        stone_texture(l, 0.0, zp, rng, 0, [3.0, 3.8], [4.0, 7.5], 0.35, [0.3, 0.6], false, 0.0),
        timber_texture(cfg, l, zp, hw, &lc, rng),
    ];
    let wall = diff(&bx(-l / 2.0, l / 2.0, 0.0, T, 0.0, hw), &lc);
    union(
        &[
            vec![wall, diff(&union(&tex), &lc)],
            ops.iter().copied().map(|o| opening_dress(cfg, &o, "timber", 2.4)).collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

pub fn door(u: f64, w: f64, h: f64, leaf: Option<&'static str>) -> Opening {
    Opening { kind: "door", u, z0: FLOOR, w, h, leaf: leaf.unwrap_or(""), ..Default::default() }
}

pub fn win(u: f64, z0: f64, w: f64, h: f64, shutters: bool) -> Opening {
    Opening { kind: "window", u, z0, w, h, shutters, ..Default::default() }
}

/// Rectangular hay bale with two twine bands and straw grooves along its length.
pub fn hay_bale(cfg: &Cfg, x: f64, y: f64, z: f64, lx: f64, ly: f64, lz: f64, _rng: &mut Rng, along_x: bool) -> Manifold {
    let b = bx(x - lx / 2.0, x + lx / 2.0, y - ly / 2.0, y + ly / 2.0, z, z + lz);
    let g = cfg.pick(0.3, 0.5);
    let mut cuts = Vec::new();
    if along_x {
        for f in [-0.25, 0.25] {
            let xc = x + f * lx;
            cuts.push(diff(
                &bx(xc - 0.35, xc + 0.35, y - ly, y + ly, z + 0.8, z + lz + 1.0),
                &[bx(xc - 1.0, xc + 1.0, y - ly / 2.0 + 0.3, y + ly / 2.0 - 0.3, z - 1.0, z + lz - 0.3)],
            ));
        }
        if !cfg.fdm {
            for zz in arange(z + 1.0, z + lz - 0.6, 1.3) {
                cuts.push(bx(x - lx / 2.0 - 1.0, x + lx / 2.0 + 1.0, y - ly / 2.0 - 1.0, y - ly / 2.0 + g, zz, zz + 0.3));
                cuts.push(bx(x - lx / 2.0 - 1.0, x + lx / 2.0 + 1.0, y + ly / 2.0 - g, y + ly / 2.0 + 1.0, zz, zz + 0.3));
            }
        }
    } else {
        for f in [-0.25, 0.25] {
            let yc = y + f * ly;
            cuts.push(diff(
                &bx(x - lx, x + lx, yc - 0.35, yc + 0.35, z + 0.8, z + lz + 1.0),
                &[bx(x - lx / 2.0 + 0.3, x + lx / 2.0 - 0.3, yc - 1.0, yc + 1.0, z - 1.0, z + lz - 0.3)],
            ));
        }
        if !cfg.fdm {
            for zz in arange(z + 1.0, z + lz - 0.6, 1.3) {
                cuts.push(bx(x - lx / 2.0 - 1.0, x - lx / 2.0 + g, y - ly / 2.0 - 1.0, y + ly / 2.0 + 1.0, zz, zz + 0.3));
                cuts.push(bx(x + lx / 2.0 - g, x + lx / 2.0 + 1.0, y - ly / 2.0 - 1.0, y + ly / 2.0 + 1.0, zz, zz + 0.3));
            }
        }
    }
    diff(&b, &cuts)
}

/// Hoist beam out of the gable face at x = xw (gable on the -X end), knee brace, pulley block,
/// rope and hook. Returned in assembled position, joined to the roof's gable.
pub fn hoist(cfg: &Cfg, xw: f64, zb: f64) -> Manifold {
    let bh = 1.4;
    let beam = bx(xw - 6.2, xw + T - 0.2, -bh, bh, zb - bh, zb + bh);
    let knee = hull(&[
        bx(xw - 0.01, xw + 0.2, -1.0, 1.0, zb - bh - 4.0, zb - bh + 0.01),
        bx(xw - 3.2, xw + 0.2, -1.0, 1.0, zb - bh - 0.01, zb - bh + 0.01),
    ]);
    let xp = xw - 4.8;
    let strap = bx(xp - 0.6, xp + 0.6, -1.0, 1.0, zb - 3.2, zb - bh + 0.1);
    let zc = zb - 5.0;
    let cw = cfg.fdm_min(0.6, 1.0);
    let cheeks = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            bx(
                xp - 1.5,
                xp + 1.5,
                s * 0.7 - (if s < 0.0 { cw } else { 0.0 }),
                s * 0.7 + (if s > 0.0 { cw } else { 0.0 }),
                zc - 1.6,
                zb - 3.0,
            )
        })
        .collect::<Vec<_>>();
    let sheave = &cyl_y(xp, zc, 1.9, -0.75, 0.75, cfg.seg(32))
        - &diff(&cyl_y(xp, zc, 2.2, -0.2, 0.2, cfg.seg(32)), &[cyl_y(xp, zc, 1.55, -1.0, 1.0, cfg.seg(32))]);
    let axle = cyl_y(xp, zc, 0.55, -0.7 - cw - 0.3, 0.7 + cw + 0.3, 16);
    let rr = cfg.r_haft(0.45);
    // the fall hangs on the wall side of the sheave, inside the footprint
    let x_r = xp + 1.7;
    let z_h = zb - 13.0;
    let rope = rod(v(x_r, 0.0, zc), v(x_r, 0.0, z_h + 0.5), rr, cfg.seg(24));
    let hook = diff(
        &cyl_y(x_r - 1.0, z_h, 1.6, -0.5, 0.5, cfg.seg(32)),
        &[cyl_y(x_r - 1.0, z_h, 0.8, -1.0, 1.0, 16), bx(x_r - 3.0, x_r - 1.0, -1.0, 1.0, z_h, z_h + 2.0)],
    );
    union(&[vec![beam, knee, strap, sheave, axle, rope, hook], cheeks].concat())
}

/// Undershot wheel in the YZ plane, axle along X at (y = 0, z = za): two rims, sixteen radial
/// floats between them, eight spokes on each side, an iron-banded hub and the axle pin whose ends
/// (pin = (xa, xb)) drop into the bearing notches.
pub fn water_wheel(cfg: &Cfg, x0: f64, x1: f64, za: f64, r: f64, pin: [f64; 2]) -> Manifold {
    let (rt, rw) = (cfg.pick(1.2, 1.5), 1.7);
    let seg = cfg.seg(96);
    let rims = [x0, x1 - rt]
        .into_iter()
        .map(|xa| &cyl_x(0.0, za, r, xa, xa + rt, seg) - &cyl_x(0.0, za, r - rw, xa - 1.0, xa + rt + 1.0, seg))
        .collect::<Vec<_>>();
    let ft = cfg.fdm_min(1.0, 1.2);
    let floats = (0..16)
        .map(|k| {
            bx(x0, x1, -ft / 2.0, ft / 2.0, r - 5.0, r + 0.8)
                .rotate(360.0 * k as f64 / 16.0 + 5.6, 0.0, 0.0)
                .translate(0.0, 0.0, za)
        })
        .collect::<Vec<_>>();
    let mut spokes = Vec::new();
    for xa in [x0, x1 - rt] {
        for k in 0..8 {
            spokes
                .push(bx(xa, xa + rt, -0.75, 0.75, 2.4, r - rw + 0.3).rotate(22.5 * k as f64, 0.0, 0.0).translate(0.0, 0.0, za));
        }
    }
    let hub = cyl_x(0.0, za, 3.0, x0 - 0.4, x1 + 0.4, cfg.seg(48));
    let bands = if cfg.fdm {
        Vec::new()
    } else {
        [x0 + 1.4, x1 - 2.2].into_iter().map(|xb| cyl_x(0.0, za, 3.35, xb, xb + 0.8, cfg.seg(48))).collect::<Vec<_>>()
    };
    let axle = cyl_x(0.0, za, 1.3, pin[0], pin[1], cfg.seg(32));
    union(&[rims, floats, spokes, vec![hub, axle], bands].concat())
}

/// Bearing block with an open-topped U notch for an axle along X at height za.
pub fn notched_block(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, za: f64, rn: f64) -> Manifold {
    diff(
        &bx(x0, x1, y0, y1, z0, z1),
        &[cyl_x(0.0, za, rn, x0 - 1.0, x1 + 1.0, cfg.seg(32)), bx(x0 - 1.0, x1 + 1.0, -rn, rn, za, z1 + 1.0)],
    )
}
