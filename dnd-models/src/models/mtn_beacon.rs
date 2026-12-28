//! Mountain Stone Town Beacon Tower (#181, set #167): a squat dry-stone signal-fire tower.
//! Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS.
use crate::geom::{modulo, v};
use crate::kits::mountain::{drystone_texture, plate_boulder};
use crate::kits::village::{arange, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// base plate and top platform half-size: the platform takes a 25 mm base
const HALF: f64 = 12.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 181;
    let mut rng = Rng::new(seed as u64);
    // shaft half-size
    let s = 9.5;
    // ground plate top
    let zg = 2.0;
    // corbel start
    let zc0 = 40.0;
    // platform top
    let zp = 45.5;
    let plate =
        hull(&[bx(-HALF, HALF, -HALF, HALF, 0.0, zg - 0.6), bx(-HALF + 0.6, HALF - 0.6, -HALF + 0.6, HALF - 0.6, zg - 0.01, zg)]);
    // gravel and small rocks on the plate
    let mut pebbles: Vec<Manifold> = Vec::new();
    for _ in 0..60 {
        let (x, y) = (rng.uniform(-HALF + 1.2, HALF - 1.2), rng.uniform(-HALF + 1.2, HALF - 1.2));
        if x.abs().max(y.abs()) < s + 0.6 {
            continue;
        }
        let r = rng.uniform(0.5, 0.9);
        pebbles.push(sphere(r, 12).scale(1.2, 1.0, 0.6).translate(x, y, zg - 0.1));
    }
    let mut rng_b = Rng::new((seed + 7) as u64);
    for [x, y, r] in [[10.6, -10.6, 1.6], [-10.8, -10.5, 1.3], [10.5, 10.6, 1.5], [-10.6, 10.7, 1.2]] {
        pebbles.push(plate_boulder(cfg, x, y, r, zg, &mut rng_b));
    }
    let shaft = bx(-s, s, -s, s, 0.0, zc0 + 0.01);
    let mut tex: Vec<Manifold> = Vec::new();
    for (i, rot) in [0.0, 90.0, 180.0, -90.0].into_iter().enumerate() {
        let t = drystone_texture(
            2.0 * s,
            zg,
            zc0,
            &mut rng,
            (i % 2) as i64,
            true,
            seed + 3,
            6.5,
            4.0,
            0.5,
            [0.25, 0.65],
            [2.2, 3.6],
            [3.0, 6.5],
        );
        // face-local front at y = -s; rotate to each face
        tex.push(t.translate(0.0, -s, 0.0).rotate(0.0, 0.0, rot));
    }
    // corbel table: a shallow continuous core course carrying individual stepped corbel stones
    // (three 1 mm steps over 1.3 mm each) with open gaps between them, and stepped corner stones
    let zz = zc0 + 3.9;
    let core = hull(&[bx(-s, s, -s, s, zc0, zc0 + 0.01), bx(-s - 1.2, s + 1.2, -s - 1.2, s + 1.2, zz - 0.01, zz)]);
    let mut stones: Vec<Manifold> = Vec::new();
    for rot in [0.0, 90.0, 180.0, -90.0] {
        // clear of the ladder notch edges (no slivers)
        for x in arange(-s + 3.0, s - 2.0, 2.9) {
            let st = union(
                &(0..3)
                    .map(|k| bx(x - 0.85, x + 0.85, -(s + k as f64 + 1.0), -s + 0.3, zc0 + k as f64 * 1.3, zz))
                    .collect::<Vec<_>>(),
            );
            stones.push(st.rotate(0.0, 0.0, rot));
        }
        let corner = union(
            &(0..3)
                .map(|k| bx(-(s + k as f64 + 1.0), -s + 1.6, -(s + k as f64 + 1.0), -s + 1.6, zc0 + k as f64 * 1.3, zz))
                .collect::<Vec<_>>(),
        );
        stones.push(corner.rotate(0.0, 0.0, rot));
    }
    let cors = [vec![core], stones].concat();
    let slab = hull(&[
        bx(-HALF + 0.2, HALF - 0.2, -HALF + 0.2, HALF - 0.2, zz - 0.01, zz),
        bx(-HALF, HALF, -HALF, HALF, zz + 0.2, zp - 0.3),
        bx(-HALF + 0.3, HALF - 0.3, -HALF + 0.3, HALF - 0.3, zp - 0.01, zp),
    ]);
    // flagstone joints on the platform
    let gw = cfg.pick(0.35, 0.55);
    let mut flags = [-4.6, 3.8]
        .into_iter()
        .map(|y| bx(-HALF - 1.0, HALF + 1.0, y - gw / 2.0, y + gw / 2.0, zp - 0.35, zp + 1.0))
        .collect::<Vec<_>>();
    for x in [-2.5, 6.0] {
        flags.push(bx(x - gw / 2.0, x + gw / 2.0, -HALF - 1.0, -4.6, zp - 0.35, zp + 1.0));
    }
    for x in [-6.5, 3.0] {
        flags.push(bx(x - gw / 2.0, x + gw / 2.0, -4.6, 3.8, zp - 0.35, zp + 1.0));
    }
    for x in [-1.0, 7.5] {
        flags.push(bx(x - gw / 2.0, x + gw / 2.0, 3.8, HALF + 1.0, zp - 0.35, zp + 1.0));
    }
    let platform = diff(&union(&[cors, vec![slab]].concat()), &flags);
    // ladder up the front face through a notch in the corbel and platform edge
    // ladder half-width (rail centers)
    let lx = 3.0;
    let rr = cfg.r_haft(0.6);
    let rg = cfg.r_haft(0.45);
    // rail y at the foot and at the top
    let (yb, yt) = (-s - 2.6, -s - 1.2);
    let notch = bx(-lx - 1.6, lx + 1.6, -HALF - 1.0, -s + 0.01, zc0 - 0.5, zp + 1.0);
    let platform = diff(&platform, &[notch]);
    let rails = [-lx, lx].into_iter().map(|x| rod(v(x, yb, zg - 0.3), v(x, yt, zp), rr, 16)).collect::<Vec<_>>();
    let mut rungs: Vec<Manifold> = Vec::new();
    for z in arange(zg + 3.0, zp - 0.5, 3.2) {
        let y = yb + (yt - yb) * (z - zg) / (zp - zg);
        rungs.push(cyl_x(y, z, rg, -lx, lx, 16));
    }
    // top step filling the notch at platform level, and iron staples pinning the rails to the wall
    let top_step = bx(-lx - 1.6, lx + 1.6, -s - 0.6, -s + 0.2, zp - 1.6, zp);
    let staples = {
        let mut list = Vec::new();
        for x in [-lx, lx] {
            for z in [zp - 6.0, zp - 22.0] {
                list.push(bx(x - 0.5, x + 0.5, yt - 0.3, -s + 0.3, z - 0.5, z + 0.5));
            }
        }
        list
    };
    let ladder = union(&[rails, rungs, vec![top_step], staples].concat());
    // store door in the back face
    let (dw, dh) = (7.0, 13.0);
    let door_cut = &bx(-dw / 2.0, dw / 2.0, s - 0.8, s + 2.0, zg, zg + dh - dw / 2.0)
        + &cyl_y(0.0, zg + dh - dw / 2.0, dw / 2.0, s - 0.8, s + 2.0, cfg.seg(40));
    let mut planks: Vec<Manifold> = Vec::new();
    for x in arange(-dw / 2.0 + 1.75, dw / 2.0 - 0.5, 1.75) {
        planks.push(bx(x - 0.17, x + 0.17, s - 0.9, s - 0.6, zg, zg + dh));
    }
    let strap = [zg + 2.5, zg + 7.5]
        .into_iter()
        .map(|z| bx(-dw / 2.0, dw / 2.0, s - 1.1, s - 0.6, z, z + cfg.fdm_min(0.8, 1.1)))
        .collect::<Vec<_>>();
    let arch = &(&cyl_y(0.0, zg + dh - dw / 2.0, dw / 2.0 + 1.6, s - 0.2, s + 0.9, cfg.seg(40))
        - &cyl_y(0.0, zg + dh - dw / 2.0, dw / 2.0, s - 1.0, s + 2.0, cfg.seg(40)))
        - &bx(-10.0, 10.0, s - 2.0, s + 2.0, 0.0, zg + dh - dw / 2.0);
    let jambs = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            bx(
                sx * dw / 2.0 + (if sx > 0.0 { 0.0 } else { -1.6 }),
                sx * dw / 2.0 + (if sx > 0.0 { 1.6 } else { 0.0 }),
                s - 0.2,
                s + 0.9,
                zg,
                zg + dh - dw / 2.0,
            )
        })
        .collect::<Vec<_>>();
    let ring = cyl_y(1.8, zg + 6.0, 0.6, s - 1.4, s - 0.6, 16);
    // fire pole on a dry-stone pedestal in the back-left corner, bracket arm and basket
    // The pedestal is a right-triangular pier (6.5 mm legs) that stays outside a 25 mm base's
    // circle; it carries the pole 12 mm up, so the pole's free span is 16 mm at r 1.5 mm.
    let e = HALF - 0.3;
    let lp = 6.5;
    let zt = zp + 12.0;
    let col = |x: f64, y: f64, z0: f64, z1: f64| bx(x - 0.005, x + 0.005, y - 0.005, y + 0.005, z0, z1);
    let tri = |l: f64, z0: f64, z1: f64, i: f64| -> Manifold {
        let (x0, y0, li) = (-e + i, e - i, l - 2.41 * i);
        hull(&[
            col(x0, y0, z0, z1),
            col(x0 + li - 1.0, y0, z0, z1),
            col(x0 + li - 1.0, y0 - 1.0, z0, z1),
            col(x0 + 1.0, y0 - li + 1.0, z0, z1),
            col(x0, y0 - li + 1.0, z0, z1),
        ])
    };
    let pier = union(&[tri(lp, zp - 0.5, zt, 0.0), hull(&[tri(lp, zt - 0.01, zt, 0.0), tri(lp + 0.8, zt + 0.8, zt + 1.6, 0.0)])]);
    let gwp = cfg.pick(0.35, 0.55);
    let pier = diff(
        &pier,
        &arange(zp + 2.4, zt - 0.8, 2.4)
            .into_iter()
            .map(|z| &tri(lp + 1.0, z - gwp / 2.0, z + gwp / 2.0, 0.0) - &tri(lp, z - 1.0, z + 1.0, 0.4))
            .collect::<Vec<_>>(),
    );
    // incenter of the pier
    let (px, py) = (-e + 1.9, e - 1.9);
    let rp = 1.5;
    let (bx_, by) = (-5.8, 5.8);
    let zb = zp + 28.0;
    let pole = rod(v(px, py, zt - 3.0), v(px, py, zb + 2.0), rp, 20);
    let socket = vec![pier];
    let arm = rod(v(px, py, zb + 1.0), v(bx_, by, zb + 1.0), 1.3, 16);
    let strut = rod(
        v(px, py, zb - 7.0),
        v(bx_ - 0.8 * (bx_ - px) / (bx_ - px).abs(), by - 0.8 * (by - py) / (by - py).abs(), zb - 0.2),
        cfg.r_haft(0.8),
        16,
    );
    let stem = rod(v(bx_, by, zb + 1.0), v(bx_, by, zb - 0.3), 1.3, 16);
    let basket = fire_basket(cfg, bx_, by, zb - 0.3, &mut rng);
    let lit = flame(cfg, bx_, by, zb + 6.5, &mut Rng::new((seed + 9) as u64));
    // split logs stacked at the foot of the right face
    let mut logs: Vec<Manifold> = Vec::new();
    let rl = 1.2;
    for (side, row, n) in [(1.0, 0.0, 1), (1.0, 1.0, 1), (1.0, 2.0, 1), (-1.0, 0.0, 1), (-1.0, 1.0, 1)] {
        let zc = zg + rl - 0.2 + row * (2.0 * rl - 0.3);
        for _ in 0..n {
            let xc = side * (s + 0.2 + rl);
            let (ya, yb2) = (-7.5 + rng.uniform(0.0, 0.8), 6.5 - rng.uniform(0.0, 0.8));
            let mut lg = cyl_y(xc, zc, rl, ya, yb2, cfg.seg(24));
            if !cfg.fdm {
                for ye in [ya, yb2] {
                    lg = &lg
                        - &(&cyl_y(xc, zc, rl * 0.55, ye - 0.25, ye + 0.25, 16)
                            - &cyl_y(xc, zc, rl * 0.55 - 0.3, ye - 1.0, ye + 1.0, 16));
                }
            }
            logs.push(lg);
        }
    }
    let tower = union(
        &[
            vec![plate, diff(&union(&[vec![shaft], tex].concat()), &[door_cut]), platform, ladder],
            pebbles,
            planks,
            strap,
            jambs,
            vec![arch, ring, pole, arm, strut, stem, basket],
            socket,
            logs,
        ]
        .concat(),
    );
    let mut pieces = vec![("tower", &tower ^ &bx(-HALF, HALF, -HALF, HALF, 0.0, 200.0)), ("flame", lit)];
    make_room(&mut pieces, "tower", "flame", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Iron fire basket (cresset): a dished pan, six bars flaring up to a top ring, filled with
/// split logs laid crosswise, unlit and ready to fire.
fn fire_basket(cfg: &Cfg, cx: f64, cy: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let rb = cfg.pick(cfg.r_haft(0.45), 0.65);
    let (r0, r1, h) = (2.4, 3.6, 5.0);
    let pan = cone(cx, cy, z0, r0 - 0.6, r0, 1.2, cfg.seg(40));
    let mut bars: Vec<Manifold> = Vec::new();
    for k in 0..6 {
        let a = (30.0 + 60.0 * k as f64).to_radians();
        bars.push(rod(
            v(cx + r0 * a.cos(), cy + r0 * a.sin(), z0 + 0.6),
            v(cx + r1 * a.cos(), cy + r1 * a.sin(), z0 + h),
            rb,
            12,
        ));
        // curled finial
        bars.push(rod(
            v(cx + r1 * a.cos(), cy + r1 * a.sin(), z0 + h),
            v(cx + (r1 + 0.9) * a.cos(), cy + (r1 + 0.9) * a.sin(), z0 + h + 1.4),
            rb,
            12,
        ));
    }
    let ring_w = cfg.fdm_min(0.7, 1.0);
    let rw = cfg.pick(0.4, 0.7);
    let ring = &cyl(cx, cy, z0 + h - 0.8, r1 + rw, ring_w, cfg.seg(48)) - &cyl(cx, cy, z0 + h - 2.0, r1 - rw, 4.0, cfg.seg(48));
    let mid = &cyl(cx, cy, z0 + h * 0.45 - 0.35, r0 + (r1 - r0) * 0.45 + rw, ring_w, cfg.seg(48))
        - &cyl(cx, cy, z0, r0 + (r1 - r0) * 0.45 - rw, h, cfg.seg(48));
    let mut logs: Vec<Manifold> = Vec::new();
    let lr = 0.75;
    for layer in 0..4 {
        let zc = z0 + 1.2 + lr + layer as f64 * (2.0 * lr - 0.25);
        let span = r0 + (r1 - r0) * (zc - z0) / h - 0.4;
        let ang = 90.0 * modulo(layer as f64, 2.0) + rng.uniform(-12.0, 12.0);
        for off in [-1.0, 1.0] {
            let d = v(ang.to_radians().cos(), ang.to_radians().sin(), 0.0);
            let n = v(-d[1], d[0], 0.0);
            let c = v(cx, cy, zc) + n * off * 1.0;
            logs.push(rod(c - d * span, c + d * span, lr * rng.uniform(0.9, 1.0), 16));
        }
    }
    let kindling = (0..4)
        .map(|_| {
            rod(
                v(cx + rng.uniform(-1.0, 1.0), cy + rng.uniform(-1.0, 1.0), z0 + h - 0.3),
                v(cx + rng.uniform(-1.5, 1.5), cy + rng.uniform(-1.5, 1.5), z0 + h + 1.8),
                rb,
                10,
            )
        })
        .collect::<Vec<_>>();
    union(&[vec![pan, ring, mid], bars, logs, kindling].concat())
}

/// Flame sculpt for the lit variant: an ember disc with five twisting tongues round a tall
/// central one. Printed separately and glued onto the kindling in the fire basket.
fn flame(cfg: &Cfg, cx: f64, cy: f64, z0: f64, rng: &mut Rng) -> Manifold {
    let sph = |x: f64, y: f64, z: f64, r: f64| sphere(r, cfg.seg(32)).translate(x, y, z);
    let rt = cfg.pick(0.6, 0.7);
    let mut parts = vec![
        cyl(cx, cy, z0, 2.4, 1.6, cfg.seg(40)),
        hull(&[sph(cx, cy, z0 + 1.6, 1.6), sph(cx + 0.3, cy - 0.2, z0 + 7.6, rt + 0.1)]),
    ];
    for k in 0..5 {
        let a = (72.0 * k as f64 + rng.uniform(-15.0, 15.0)).to_radians();
        // tips twist round the axis
        let at_ = a + 40.0_f64.to_radians();
        let h = rng.uniform(3.8, 5.4);
        parts.push(hull(&[
            sph(cx + 1.1 * a.cos(), cy + 1.1 * a.sin(), z0 + 1.3, 1.1),
            sph(cx + 1.7 * at_.cos(), cy + 1.7 * at_.sin(), z0 + h, rt),
        ]));
    }
    union(&parts)
}
