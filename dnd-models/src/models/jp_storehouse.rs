//! Japan-Inspired Village (#230): Plastered Storehouse (#241, `jp_storehouse`, 2x2).
//!
//! A fireproof storehouse: thick (3.2 mm) white plaster walls on a dressed-stone plinth, with a dark
//! tiled lower band in which square tiles are set diagonally between raised plaster joints, a molded
//! plaster band above it and a stepped plaster cornice under the eaves. The heavy door sits in a
//! three-step plaster surround; its two thick stepped-edge plaster leaves stand open flat against the
//! wall and a plank inner door is slid half aside. Small barred windows with plaster shutters on the side and back walls. Inside: floorboards, stacked chests, rice bales
//! and storage jars. A removable round-tile hip-and-gable roof with a near-full gable (curved roof kit,
//! village_hip::hip_roof, #136) covers it. Two pieces: walls (with base
//! plate and interior) and roof. Original design; not a copy of a specific building.
//!
//! Detail pass 2 (#21): the roof's blank fascia carries a row of rafter ends under a molded band and a disc on the end of
//! every tile column; ridge-end tiles with a boss and scrolls, bargeboards and a carved pendant on the gables. On the walls
//! iron hooks on plaster bosses, a fire ladder hung along the back, and a patch on the right where the plaster has fallen off
//! the bamboo lath. In the yard a staved rain butt with a pyramid of fire buckets, a stack of rice bales waiting to go in,
//! a pebble drip line under the eaves and moss at the plinth.
use crate::geom::{linspace, modulo, v};
use crate::kits::japan::{ball, pits};
use crate::kits::village::{
    arange, bx, cone, cyl, cyl_x, cylinder, diff, face_ops, hull, linspace_open, minmax, on_face, prism, rod, sphere, union,
    DRESS, FLOOR,
};
use crate::kits::village_hip::{gable_outline, hip_roof, HipInfo};
use crate::kits::village_masonry::ashlar_texture;
use crate::kits::village_walls::{floorboards, shell};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// wall shell
const W: f64 = 32.0;
/// wall shell
const D: f64 = 26.0;
/// house center on the plate (yard to the front)
const CX: f64 = 1.0;
/// door opening (front)
const DW: f64 = 12.0;
/// house center on the plate (yard to the front)
const CY: f64 = 2.5;
/// top of the stone plinth (walls start here)
const ZP: f64 = 3.2;
/// wall shell
const HW: f64 = 36.0;
/// thick plaster walls
const TK: f64 = 3.2;
/// door opening (front)
const DH: f64 = 31.0;
/// door leaves: degrees off the wall plane
const LEAF_OPEN: f64 = 40.0;
/// top of the tiled lower band
const ZT: f64 = 13.0;
const OE: f64 = 3.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(241);
    Ok(Built { pieces: vec![("walls", walls(cfg, &mut rng)), ("roof", roof(cfg))], info: Vec::new() })
}

/// Face-local stepped door surround, two open plaster leaves, a half-slid plank inner door.
/// The roof's eave shelters it: a hood of its own would stand in the roof (#1649). Returns (cut, add).
fn door(cfg: &Cfg, u_: f64) -> [Manifold; 2] {
    let z0 = FLOOR;
    let cut = bx(u_ - DW / 2.0, u_ + DW / 2.0, -0.1, TK + 0.1, z0, z0 + DH);
    let st = cfg.pick(1.0, 1.2);
    let sp = cfg.pick(0.6, 0.8);
    let mut rings: Vec<Manifold> = Vec::new();
    for k in 0..3 {
        let g = (3.0 - k as f64) * st;
        let out = (k as f64 + 1.0) * sp;
        // below the underside of the roof
        let top = (z0 + DH + g).min(if out <= DRESS { HW } else { HW - out - 0.2 });
        rings.push(
            &bx(u_ - DW / 2.0 - g, u_ + DW / 2.0 + g, -out, 0.05, ZP - 0.1, top)
                - &bx(u_ - DW / 2.0, u_ + DW / 2.0, -5.0, 1.0, z0 - 1.0, z0 + DH),
        );
    }
    // two thick leaves swung open 40 degrees off the wall (detail pass #551: standing flat against
    // the wall they read as pilasters), hinged at the outer edge of the front surround ring, standing
    // on the stone landing; each carries a two-step raised panel and a handle on its outer face
    let lt = cfg.pick(1.6, 1.8);
    let wl = DW / 2.0 - 0.5;
    // landing top (world FLOOR) in local z
    let zb = 2.0 * FLOOR - ZP;
    let mut leaves: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let leaf = bx(0.0, wl, -lt, 0.0, zb - 0.2, z0 + DH - 0.5);
        let step1 = bx(0.8, wl - 0.8, -lt - sp, -lt + 0.05, zb + 1.6, z0 + DH - 1.6);
        let step2 = bx(1.6, wl - 1.6, -lt - 2.0 * sp, -lt - sp + 0.05, zb + 3.0, z0 + DH - 3.0);
        let hx = wl - 1.4;
        let handle = bx(hx - 0.6, hx + 0.6, -lt - 2.0 * sp - cfg.pick(0.8, 1.0), -lt - 2.0 * sp + 0.05, z0 + 13.0, z0 + 15.5);
        let mut lf = union(&[leaf, step1, step2, handle]);
        if s < 0.0 {
            lf = lf.mirror([1.0, 0.0, 0.0]).rotate(0.0, 0.0, LEAF_OPEN);
        } else {
            lf = lf.rotate(0.0, 0.0, -LEAF_OPEN);
        }
        // hinge set 0.4 mm into the surround ring: a leaf edge that only touches the ring's corner
        // along a line slices into false layers (see the FDM thin-feature audit notes)
        leaves.push(lf.translate(u_ + s * (DW / 2.0 + st - 0.4), -3.0 * sp + 0.4, 0.0));
    }
    // inner plank door, slid half aside inside the opening, recessed from the outer face
    let yi = TK - cfg.pick(1.0, 1.3);
    let plank = bx(u_, u_ + DW / 2.0 + 0.6, yi, TK + 0.05, z0, z0 + DH - 0.1);
    let g = cfg.pick(0.34, 0.6);
    let plank = diff(
        &plank,
        &arange(u_ + 1.8, u_ + DW / 2.0, 1.8)
            .into_iter()
            .map(|x| bx(x - g / 2.0, x + g / 2.0, yi - 0.1, yi + 0.3, z0 - 0.1, z0 + DH))
            .collect::<Vec<_>>(),
    );
    [cut, union(&[rings, leaves, vec![plank]].concat())]
}

/// Face-local diagonal tile band: a proud slab carrying raised plaster joints at +-45 degrees.
fn tile_band(cfg: &Cfg, l: f64, z0: f64, z1: f64) -> Manifold {
    let pr = cfg.pick(0.5, 0.6);
    let slab = bx(-l / 2.0, l / 2.0, -pr, 0.05, z0, z1);
    // joint radius (half round)
    let jr = cfg.pick(0.35, 0.55);
    let pitch = cfg.pick(3.0, 3.6);
    let mut joints: Vec<Manifold> = Vec::new();
    let h = z1 - z0;
    for s in [-1.0, 1.0] {
        for c in arange(-l / 2.0 - h, l / 2.0 + h, pitch) {
            let a = v(c, -pr, z0);
            let b = v(c + s * h, -pr, z1);
            joints.push(rod(a, b, jr, 8));
        }
    }
    let joints = &union(&joints) ^ &bx(-l / 2.0, l / 2.0, -pr - 1.0, 0.05, z0, z1);
    // molded band
    let cap = bx(-l / 2.0, l / 2.0, -pr - cfg.pick(0.5, 0.7), 0.05, z1, z1 + cfg.fdm_min(0.9, 1.2));
    union(&[slab, joints, cap])
}

/// Stepped plaster cornice under a wall top at z: three courses each 0.6 mm further out, set low enough to
/// clear the falling underside of the roof (#1649).
fn cornice(cfg: &Cfg, l: f64, mut z: f64) -> Manifold {
    let st = cfg.pick(0.6, 0.8);
    z -= 3.0 * st + 0.2;
    union(
        &(0..3)
            .map(|k| {
                bx(-l / 2.0 - k as f64 * st, l / 2.0 + k as f64 * st, -(k as f64 + 1.0) * st, 0.05, z - 3.6 + k as f64 * 1.2, z)
            })
            .collect::<Vec<_>>(),
    )
}

/// Face-local small window: plaster frame, three square bars, a thick plaster shutter standing
/// open square to the wall on the `side` (+1 / -1 along the face) edge of the frame, its stepped
/// inner face (the face that closes over the window) turned toward the opening (detail pass #551:
/// flat shutters crowded the paired windows). Returns (cut, add).
fn barred_window(cfg: &Cfg, u_: f64, z0: f64, w: f64, h: f64, side: f64) -> [Manifold; 2] {
    let cut = bx(u_ - w / 2.0, u_ + w / 2.0, -0.1, TK + 0.1, z0, z0 + h);
    let fr = cfg.pick(0.8, 1.1);
    let frame = &bx(u_ - w / 2.0 - fr, u_ + w / 2.0 + fr, -0.7, 0.05, z0 - fr, z0 + h + fr)
        - &bx(u_ - w / 2.0, u_ + w / 2.0, -1.0, 1.0, z0, z0 + h);
    let bw = cfg.pick(0.7, 1.0);
    let bars = linspace(u_ - w / 2.0 + 1.25, u_ + w / 2.0 - 1.25, 3)
        .map(|x| bx(x - bw / 2.0, x + bw / 2.0, 0.6, 0.6 + bw, z0 - 0.05, z0 + h + 0.05))
        .collect::<Vec<_>>();
    let st = cfg.pick(1.0, 1.3);
    // hinge line: the frame's outer edge
    let xh = u_ + side * (w / 2.0 + fr);
    let [x0, x1] = minmax(xh, xh + side * st);
    let shutter = bx(x0, x1, -0.7 - w - 0.3, -0.65, z0 - 0.5, z0 + h + 0.5);
    let lp = cfg.pick(0.5, 0.7);
    let [lx0, lx1] = minmax(xh - side * lp, xh + side * 0.05);
    let lip = bx(lx0, lx1, -0.7 - w + 0.3, -1.3, z0 + 0.1, z0 + h - 0.1);
    [cut, union(&[vec![frame, shutter, lip], bars].concat())]
}

/// Face-local ladder hung on its side along the wall, half sunk in the plaster so it prints as relief.
fn ladder(cfg: &Cfg, u0: f64, u1: f64, z: f64) -> Manifold {
    let q = cfg.pick(0.55, 0.75);
    let rails = [z, z + 3.8].into_iter().map(|zz| cyl_x(-0.35, zz, q, u0, u1, 12)).collect::<Vec<_>>();
    union(
        &[
            rails,
            arange(u0 + 1.6, u1 - 0.8, cfg.pick(2.6, 3.2))
                .into_iter()
                .map(|u_| bx(u_ - q * 0.8, u_ + q * 0.8, -0.7, 0.05, z, z + 3.8))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// Face-local iron hook on a round plaster boss, where ladders and wet matting are hung against fire.
fn hook(cfg: &Cfg, u_: f64, z: f64) -> Manifold {
    let boss = cylinder(0.75, cfg.pick(1.3, 1.5), cfg.pick(0.85, 1.0), 20).rotate(90.0, 0.0, 0.0).translate(u_, 0.05, z);
    if cfg.fdm {
        return boss.clone();
    }
    union(&[
        boss,
        rod(v(u_, -0.5, z), v(u_, -1.7, z), 0.4, 10),
        rod(v(u_, -1.7, z), v(u_, -1.7, z + 1.3), 0.4, 10),
        ball(cfg, u_, -1.7, z, 0.4, None, None, 10),
    ])
}

/// Face-local patch where the plaster has dropped off, the bamboo lath showing, with cracks running out of it.
/// Returns (cut, add).
fn fallen_plaster(cfg: &Cfg, u_: f64, z: f64, rng: &mut Rng) -> [Manifold; 2] {
    let dp = 1.1;
    let lobes = vec![[0.0, 0.0, 3.0, 2.3], [-2.0, 1.4, 2.0, 1.7], [1.9, -1.3, 2.3, 1.6], [1.2, 1.7, 1.6, 1.3]];
    let hole = union(
        &lobes
            .iter()
            .copied()
            .map(|[du, dz, a, b]| {
                cylinder(dp + 1.0, 1.0, 1.0, 9).rotate(90.0, 0.0, 0.0).scale(a, 1.0, b).translate(u_ + du, dp, z + dz)
            })
            .collect::<Vec<_>>(),
    );
    let [lr, pv, ph] = cfg.choose([0.4, 1.25, 1.9], [0.6, 2.1, 2.6]);
    let mut lath =
        arange(u_ - 5.0, u_ + 5.0, pv).into_iter().map(|x| cyl(x, dp - 0.05, z - 5.0, lr, 10.0, 10)).collect::<Vec<_>>();
    for zz in arange(z - 4.0, z + 4.0, ph) {
        lath.push(cyl_x(dp - 0.3, zz, lr, u_ - 6.0, u_ + 6.0, 10));
    }
    let add = &(&union(&lath) ^ &hole) ^ &bx(u_ - 9.0, u_ + 9.0, 0.05, 3.0, z - 9.0, z + 9.0);
    let mut cuts = vec![hole];
    if !cfg.fdm {
        for [du, dz, ang] in [[-3.4, 2.4, 140.0_f64], [3.8, -1.6, -25.0], [1.6, 2.6, 70.0], [-2.0, -1.8, 215.0]] {
            let mut p = vec![u_ + du, z + dz];
            let mut a = ang.to_radians();
            for _ in 0..4 {
                let r = rng.uniform(0.9, 1.5);
                let q = vec![p[0] + r * a.cos(), p[1] + r * a.sin()];
                cuts.push(rod(v(p[0], -0.05, p[1]), v(q[0], -0.05, q[1]), 0.24, 6));
                (p, a) = (q, a + rng.uniform(-0.8, 0.8));
            }
        }
    }
    [union(&cuts), add]
}

/// Straw rice bale lying along X, open end toward +X: lengthwise straw grooves, two rope ties, a domed end.
fn bale(cfg: &Cfg, y: f64, z: f64, x0: f64, x1: f64) -> Manifold {
    let gr = 0.25;
    let mut m = cyl_x(y, z, 2.0, x0, x1, cfg.seg(48));
    if !cfg.fdm {
        m = diff(
            &m,
            &linspace_open(0.0, 2.0 * PI, 14)
                .map(|t| cyl_x(y + 2.0 * t.cos(), z + 2.0 * t.sin(), gr, x0 + 0.2, x1 - 0.2, 8))
                .collect::<Vec<_>>(),
        );
    }
    union(
        &[
            vec![m, ball(cfg, x1, y, z, 0.6, Some(1.8), Some(1.8), 20)],
            [x0 + 1.4, x1 - 1.4]
                .into_iter()
                .map(|xx| cyl_x(y, z, cfg.pick(2.3, 2.45), xx - cfg.pick(0.4, 0.65), xx + cfg.pick(0.4, 0.65), cfg.seg(48)))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

fn interior(cfg: &Cfg) -> Manifold {
    let (ix, iy) = (W / 2.0 - TK, D / 2.0 - TK);
    let mut parts: Vec<Manifold> = Vec::new();
    // stacked chests along the back wall: lid seam, iron corner plates and a lock plate (#551)
    let fo = cfg.pick(0.25, 0.5);
    for (_, (x, n)) in [(-ix + 4.0, 2), (-ix + 11.0, 1), (ix - 4.5, 3)].into_iter().enumerate() {
        for k in 0..n {
            let z = FLOOR + k as f64 * 3.95;
            let c = bx(x - 3.0, x + 3.0, iy - 5.0, iy - 0.2, z, z + 4.0);
            let seam = bx(x - 3.1, x + 3.1, iy - 5.1, iy - 0.2, z + 3.0, z + 3.0 + cfg.pick(0.25, 0.4));
            // FDM: no seam or corner plates (sub-line relief)
            let c = if cfg.fdm { c.clone() } else { diff(&c, &[seam]) };
            let bo = cfg.pick(0.2, 0.5);
            let band = bx(x - 3.0 - bo, x + 3.0 + bo, iy - 5.0 - bo, iy - 0.2, z + 1.4, z + 2.6);
            let corners = (if cfg.fdm { Vec::new() } else { vec![-1.0, 1.0] })
                .into_iter()
                .map(|sx| bx(x + sx * 3.0 - 0.8, x + sx * 3.0 + 0.8, iy - 5.0 - fo, iy - 4.0, z + 0.1, z + 3.9))
                .collect::<Vec<_>>();
            let lock = bx(x - 0.7, x + 0.7, iy - 5.0 - bo - fo, iy - 4.5, z + 2.2, z + 3.6);
            parts.extend([c, band, lock]);
            parts.extend(corners);
        }
    }
    // rice bales (bound straw cylinders) on the left
    for [y, z] in [[-2.0, FLOOR + 1.9], [2.4, FLOOR + 1.9], [0.2, FLOOR + 5.4]] {
        parts.push(bale(cfg, y, z, -ix + 0.4, -ix + 7.0));
    }
    // storage jars on the right, clear of the door path
    for [x, y] in [[ix - 3.0, -4.0], [ix - 3.2, 0.2], [ix - 7.0, -5.2]] {
        let jar = &sphere(1.0, cfg.seg(32)).scale(2.2, 2.2, 2.6).translate(x, y, FLOOR + 2.5)
            ^ &bx(x - 3.0, x + 3.0, y - 3.0, y + 3.0, FLOOR - 0.1, FLOOR + 4.6);
        parts.extend([jar, cyl(x, y, FLOOR + 4.4, 1.2, 0.9, cfg.seg(48)), cyl(x, y, FLOOR + 5.2, 1.5, 0.6, cfg.seg(48))]);
    }
    union(&parts)
}

/// Staved rain butt with a plank lid carrying a pyramid of fire buckets.
fn rain_butt(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (r, h) = (3.2, 5.6);
    let mut tub = cone(x, y, z - 0.3, r - 0.3, r, h + 0.3, 40);
    if !cfg.fdm {
        tub = diff(
            &tub,
            &linspace_open(0.0, 2.0 * PI, 18)
                .map(|t| cyl(x + r * t.cos(), y + r * t.sin(), z + 0.3, 0.22, h, 6))
                .collect::<Vec<_>>(),
        );
    }
    let hp = cfg.pick(0.3, 0.45);
    let mut parts = [
        vec![tub],
        [0.9, 3.9]
            .into_iter()
            .map(|zz| cyl(x, y, z + zz, r - 0.3 + 0.3 * zz / h + hp, cfg.pick(0.8, 1.1), 40))
            .collect::<Vec<_>>(),
    ]
    .concat();
    parts.push(bx(x - 3.3, x + 3.3, y - 2.6, y + 2.6, z + h - cfg.pick(0.05, 0.5), z + h + 1.0));
    let bucket = |bx_: f64, by: f64, bz: f64| -> Manifold {
        union(&[cone(bx_, by, bz - 0.1, 1.45, 1.15, 2.3, 24), cyl(bx_, by, bz - 0.1, 1.45 + cfg.pick(0.25, 0.4), 0.8, 24)])
    };
    let z1 = z + h + 1.0;
    for dx in [-1.5, 1.5] {
        for dy in [-1.35, 1.35] {
            parts.push(bucket(x + dx, y + dy, z1));
        }
    }
    parts.extend([bx(x - 1.5, x + 1.5, y - 1.35, y + 1.35, z1 - 0.1, z1 + 2.2), bucket(x, y, z1 + 2.2)]);
    union(&parts)
}

/// Rain butt, waiting rice bales, the pebble drip line under the eaves and moss at the plinth.
fn yard(cfg: &Cfg, rng: &mut Rng, za: f64) -> Manifold {
    let mut parts = vec![rain_butt(cfg, -20.3, -18.6, za)];
    for [y, z] in [[-20.6, 1.8], [-16.4, 1.8], [-18.5, 5.2]] {
        parts.push(bale(cfg, y, za + z, 17.0, 23.6));
    }
    // no slot between the bales
    parts.push(bx(17.6, 23.0, -20.0, -17.0, za - 0.1, za + 3.6));
    let (hx, hy) = (W / 2.0 + 2.6, D / 2.0 + 2.6);
    let mut line = {
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for v_ in arange(CY - hy + 2.0, CY + hy, 1.55) {
                list.push([CX + s * hx, v_]);
            }
        }
        list
    };
    for v_ in arange(CX - hx, CX + hx + 0.1, 1.55) {
        line.push([v_, CY + hy]);
    }
    for [x, y] in line.iter().copied() {
        let q = rng.uniform(0.75, 1.15);
        parts.push(
            ball(
                cfg,
                x + rng.uniform(-0.25, 0.25),
                y + rng.uniform(-0.25, 0.25),
                za,
                q,
                Some(q * rng.uniform(0.7, 1.0)),
                Some(0.6),
                12,
            )
            .rotate(0.0, 0.0, 0.0),
        );
    }
    for [x, y] in [
        [CX - 17.0, CY - 14.0],
        [CX + 17.0, CY - 13.8],
        [CX - 17.2, CY + 6.0],
        [CX + 17.0, CY + 9.0],
        [-22.0, 14.0],
        [22.5, 3.0],
        [-23.0, -3.0],
    ] {
        for _ in 0..4 {
            let q = rng.uniform(0.9, 1.7);
            parts.push(ball(
                cfg,
                x + rng.uniform(-1.2, 1.2),
                y + rng.uniform(-1.2, 1.2),
                za - 0.1,
                q,
                Some(q),
                Some(q * 0.6),
                14,
            ));
        }
    }
    &union(&parts) ^ &bx(-25.0, 25.0, -25.0, 25.0, za - 0.4, 60.0)
}

fn walls(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (w, d_) = (W, D);
    // base plate: packed earth yard, a stone path to the door, the stone plinth under the walls
    let za = cfg.pick(1.2, 1.8);
    let plate = &bx(-25.3, 25.3, -25.3, 25.3, 0.0, za) - &pits(cfg, -25.0, 25.0, -25.0, 25.0, za, rng, 0.18);
    let path = (0..2)
        .map(|k| {
            bx(
                CX - 4.5 + 0.8 * modulo(k as f64, 2.0),
                CX + 4.5 - 0.8 * modulo(k as f64, 2.0),
                -24.6 + 3.8 * k as f64,
                -24.6 + 3.8 * k as f64 + 3.3,
                0.0,
                za + 0.4,
            )
        })
        .collect::<Vec<_>>();
    // stone landing in front of the door, wide enough for the swung leaves to stand on (#551): three
    // dressed slabs split by joint grooves, one step below the threshold
    let lw = DW / 2.0 + 1.0 + DW / 2.0 + 0.3;
    let ly0 = CY - d_ / 2.0 - 7.6;
    let step = bx(CX - lw, CX + lw, ly0, CY - d_ / 2.0 + 0.1, 0.0, FLOOR);
    let jg = cfg.pick(0.4, 0.6);
    let step = diff(
        &step,
        &[-lw / 3.0, lw / 3.0]
            .into_iter()
            .map(|xj| bx(CX + xj - jg / 2.0, CX + xj + jg / 2.0, ly0 - 1.0, CY - d_ / 2.0 + 1.0, FLOOR - 0.4, FLOOR + 1.0))
            .collect::<Vec<_>>(),
    );
    let plinth = bx(-w / 2.0 - 0.8, w / 2.0 + 0.8, -d_ / 2.0 - 0.8, d_ / 2.0 + 0.8, 0.6, ZP);
    let mut texs: Vec<Manifold> = Vec::new();
    for (i, face) in ["front", "right", "back", "left"].into_iter().enumerate() {
        let l = if matches!(face, "front" | "back") { w + 1.6 } else { d_ + 1.6 };
        let tex = ashlar_texture(cfg, l, 0.6, ZP, rng, (i % 2) as i64, false, false, Some([2.6, 2.7]), [6.0, 8.5]);
        texs.push(on_face(&tex, face, w + 1.6, d_ + 1.6));
    }
    let plinth = union(&[vec![plinth], texs].concat());
    let body = shell(w, d_, HW, TK, FLOOR, 0.0);
    let body = union(&[body, bx(-w / 2.0 + 0.01, w / 2.0 - 0.01, -d_ / 2.0 + 0.01, d_ / 2.0 - 0.01, 0.0, FLOOR)]);
    let (mut cuts, mut adds) = (Vec::new(), Vec::new());
    let [dcut, dadd] = door(cfg, 0.0);
    for face in ["front", "right", "back", "left"] {
        let l = if matches!(face, "front" | "back") { w } else { d_ };
        let band = tile_band(cfg, l, ZP, ZT);
        let cor = cornice(cfg, l, HW);
        let (mut fc, mut fa) = (Vec::new(), vec![band.clone(), cor.clone()]);
        if face == "front" {
            fc.push(dcut.clone());
            let band_cut = bx(-DW / 2.0 - 3.4, DW / 2.0 + 3.4, -5.0, 1.0, ZP - 1.0, ZT + 2.0);
            fa = vec![diff(&band, &[band_cut]), cor, dadd.clone()];
        } else {
            let wins = face_ops(
                &vec![
                    ("right", vec![[-4.75, 24.0, -1.0], [4.75, 24.0, 1.0]]),
                    ("back", vec![[-7.0, 24.0, -1.0], [7.0, 24.0, 1.0]]),
                    ("left", vec![[0.0, 24.0, 1.0]]),
                ],
                face,
            )
            .to_vec();
            for [u_, z, sd] in wins.iter().copied() {
                let [c, a] = barred_window(cfg, u_, z, 5.0, 4.0, sd);
                fc.push(c.clone());
                fa.push(a.clone());
            }
            if face == "back" {
                fa.push(ladder(cfg, -12.5, 11.0, 15.4));
                for u_ in [-10.0, 0.0, 10.0] {
                    fa.push(hook(cfg, u_, 20.6));
                }
            } else if face == "right" {
                let [c, a] = fallen_plaster(cfg, 5.2, 18.6, rng);
                fc.push(c.clone());
                fa.push(a.clone());
                for u_ in [-9.6, -3.6] {
                    fa.push(hook(cfg, u_, 18.6));
                }
            } else {
                for u_ in [-9.6, -3.2, 3.2, 9.6] {
                    fa.push(hook(cfg, u_, 18.6));
                }
            }
        }
        for c in &fc {
            cuts.push(on_face(c, face, w, d_));
        }
        for a in &fa {
            adds.push(on_face(a, face, w, d_));
        }
    }
    let body = diff(&body, &cuts);
    let body = union(&[vec![body], adds].concat());
    let body = diff(&body, &[floorboards(w, d_, FLOOR, TK, 3.0)]);
    let body = union(&[body, interior(cfg)]);
    let house = body.translate(CX, CY, ZP - FLOOR);
    let plinth = plinth.translate(CX, CY, 0.0);
    union(&[vec![plate, plinth, house, step, yard(cfg, rng, za)], path].concat())
}

/// Dressing of the deep fascia: a row of rafter ends on 45-degree feet, a molded band above them and a round
/// end disc on every tile column (the columns and the corner lift are laid out as in village_hip::hip_roof).
fn eaves(cfg: &Cfg, info: &HipInfo) -> Manifold {
    let (a, b, z0, _) = (info.a, info.b, info.eave_z, info.eave_z + info.fascia);
    let [pr, pitch, wr] = cfg.choose([0.7, 2.45, 1.3], [0.9, 3.2, 1.7]);
    let (zr, zb) = (z0 + 0.5, z0 + 3.0);
    let (pc, rd, dl) = (cfg.pick(2.2, 2.6), cfg.pick(0.9, 1.1), 3.0 * OE);
    let mut parts: Vec<Manifold> = Vec::new();
    for (face, half) in [("front", a), ("back", a), ("right", b), ("left", b)] {
        let n = ((2.0 * half - 1.6) / pitch).floor() as i64;
        let mut fs: Vec<Manifold> = Vec::new();
        for x in arange(0.0, n as f64, 1.0).into_iter().map(|x| x - ((n as f64 - 1.0) / 2.0)).map(|x| x * pitch) {
            fs.push(prism(&[[0.3, zr - 0.3], [-pr, zr + pr], [-pr, zb + 0.1], [0.3, zb + 0.1]], x - wr / 2.0, x + wr / 2.0));
        }
        let q = pr + 0.3;
        fs.push(prism(
            &[[0.3, zb - 0.3], [0.0, zb], [-q, zb + 0.3], [-q, zb + 1.2], [0.0, zb + 1.2 + q * 0.6], [0.3, zb + 1.2 + q * 0.6]],
            -half - q,
            half + q,
        ));
        for c in arange(-half + pc / 2.0, half - pc / 4.0, pc) {
            let z = info.h(0.0) + 0.8 * (1.0 - (half - c.abs()) / dl).max(0.0).powi(2);
            fs.push(cylinder(cfg.pick(0.9, 1.5), rd, rd, 20).rotate(90.0, 0.0, 0.0).translate(c, cfg.pick(0.4, 0.9), z));
        }
        parts.push(on_face(&union(&fs), face, 2.0 * a, 2.0 * b));
    }
    union(&parts)
}

/// Bargeboards following the curved gable, a carved pendant at the apex, and ridge-end tiles with boss and scrolls.
fn gable_trim(cfg: &Cfg, info: &HipInfo, outline: &[[f64; 2]]) -> Manifold {
    let (xg, zr) = (info.gable_x, info.ridge_under);
    let n = outline.len() / 2;
    // one side, eave to ridge (y falls to 0)
    let side = outline[..n + 1].iter().copied().map(|[y, z]| [y, z]).collect::<Vec<_>>();
    let (bw, pr) = (cfg.pick(1.4, 1.8), cfg.pick(0.7, 0.9));
    let mut parts: Vec<Manifold> = Vec::new();
    for sg in [-1.0, 1.0] {
        let slab = |poly: &[[f64; 2]], e0: f64, e1: f64| -> Manifold {
            prism(poly, minmax(sg * (xg + e0), sg * (xg + e1))[0], minmax(sg * (xg + e0), sg * (xg + e1))[1])
        };
        for m in [1.0, -1.0] {
            for ([ya, za], [yb, zb]) in side.windows(2).map(|w| (w[0], w[1])) {
                parts.push(hull(
                    &[[ya, za], [yb, zb]]
                        .into_iter()
                        .map(|[y, z]| {
                            slab(
                                &[[m * y - 0.02, z - bw], [m * y + 0.02, z - bw], [m * y + 0.02, z], [m * y - 0.02, z]],
                                -0.4,
                                pr,
                            )
                        })
                        .collect::<Vec<_>>(),
                ));
            }
        }
        let disc = |y: f64, z: f64, q: f64, e: f64| -> Manifold {
            cyl_x(y, z, q, minmax(sg * (xg - 0.4), sg * (xg + e))[0], minmax(sg * (xg - 0.4), sg * (xg + e))[1], 24)
        };
        // pendant under the apex: two lobes and a drop
        let z = zr - 2.6;
        parts.extend([disc(-0.75, z, 0.95, pr + 0.4), disc(0.75, z, 0.95, pr + 0.4), disc(0.0, z - 1.0, 0.85, pr + 0.4)]);
        // ridge-end tile: a shield with a boss, a scroll at each foot
        parts.push(hull(&[disc(0.0, zr + 0.9, 1.7, 1.1), disc(-1.3, zr - 0.4, 0.8, 1.1), disc(1.3, zr - 0.4, 0.8, 1.1)]));
        parts.extend([disc(0.0, zr + 0.9, 0.9, 1.6), disc(-2.0, zr - 0.7, 0.85, 1.4), disc(2.0, zr - 0.7, 0.85, 1.4)]);
    }
    // a raised fillet along each side of the ridge
    let q = cfg.pick(1.2, 1.4) + cfg.pick(0.35, 0.5);
    parts.push(prism(
        &[
            [-q + 0.5, zr - 0.5],
            [q - 0.5, zr - 0.5],
            [q, zr],
            [q, zr + cfg.pick(0.6, 0.8)],
            [-q, zr + cfg.pick(0.6, 0.8)],
            [-q, zr],
        ],
        -xg,
        xg,
    ));
    union(&parts)
}

fn roof(cfg: &Cfg) -> Manifold {
    let (roof, info) =
        hip_roof(cfg, W, D, HW, "tile", Some(OE + TK + 1.0), OE, 0.55, 1.3, 1.6, 0.8, None, TK, 3.0, Some(1.6), DRESS);
    let roof = union(&[roof, eaves(cfg, &info), gable_trim(cfg, &info, &gable_outline(&info, 32))]);
    roof.translate(CX, CY, ZP - FLOOR)
}
