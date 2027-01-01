//! Mountain Stone Town Beacon Tower (#181, set #167): a squat dry-stone signal-fire tower.
//! Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS.
//!
//! Detail pass (#2843): the beacon warns of dragons. The watchman toasts a sausage over it on a long fork; behind him a dragon
//! whelp pulls the rest of the string out of his coat pocket. They stand on duckboards, a loose piece `watch`: once it is taken
//! off, a 25 mm base fits on the platform. On the right wall hangs a sign, a dragon struck through, with a bite out of it.
use crate::geom::{V3, rot, v};
use crate::kits::arctic::coat;
use crate::kits::city::brows;
use crate::kits::dragon::whelp_head;
use crate::kits::folk::{Gown, Local, Mouth, curve, face, hoop};
use crate::kits::mountain::{drystone_texture, fire_basket, plate_boulder};
use crate::kits::steppe_folk::{boot_leg, closing, sash, sleeve};
use crate::kits::village::{arange, bx, chain, cyl, cyl_x, cyl_y, diff, field, hull, make_room, prism, rod, solid, sphere, union};
use crate::rng::Rng;
use crate::sdf::{Cone, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// base plate and top platform half-size: the platform takes a 25 mm base
const HALF: f64 = 12.5;
/// half-size of the shaft, top of the platform, and the middle of the fire basket with the height of its stem's foot
const SHAFT: f64 = 9.5;
const DECK: f64 = 45.5;
const FIRE: [f64; 2] = [-5.8, 5.8];
const ZB: f64 = DECK + 28.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 181;
    let mut rng = Rng::new(seed as u64);
    // shaft half-size
    let s = SHAFT;
    // ground plate top
    let zg = 2.0;
    // corbel start
    let zc0 = 40.0;
    // platform top
    let zp = DECK;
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
    let [fx, fy] = FIRE;
    let basket = fire_basket(cfg, fx, fy, ZB - 0.3, &mut rng);
    let lit = flame(cfg, fx, fy, ZB + 6.5, &mut Rng::new((seed + 9) as u64));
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
            vec![arch, ring, basket, sign(cfg)],
            mast(cfg),
            logs,
        ]
        .concat(),
    );
    let mut pieces = vec![("tower", &tower ^ &bx(-HALF, HALF, -HALF, HALF, 0.0, 200.0)), ("flame", lit), ("watch", watch(cfg))];
    make_room(&mut pieces, "tower", "flame", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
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

/// The pier with the pole, and the arm that carries the basket.
fn mast(cfg: &Cfg) -> Vec<Manifold> {
    let zp = DECK;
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
    let [bx_, by] = FIRE;
    let zb = ZB;
    let pole = rod(v(px, py, zt - 3.0), v(px, py, zb + 2.0), rp, 20);
    let arm = rod(v(px, py, zb + 1.0), v(bx_, by, zb + 1.0), 1.3, 16);
    let strut = rod(
        v(px, py, zb - 7.0),
        v(bx_ - 0.8 * (bx_ - px) / (bx_ - px).abs(), by - 0.8 * (by - py) / (by - py).abs(), zb - 0.2),
        cfg.r_haft(0.8),
        16,
    );
    let stem = rod(v(bx_, by, zb + 1.0), v(bx_, by, zb - 0.3), 1.3, 16);
    vec![pier, pole, arm, strut, stem]
}

/// The warning on the right wall: a dragon, struck through. One has read it and bitten off the lower front corner.
fn sign(cfg: &Cfg) -> Manifold {
    // drawn on a wall whose face is y = 0, the middle of the board at the origin
    let (e, front) = (5.4, -1.5);
    let g = cfg.pick(0.17, 0.25);
    let board = hull(&[bx(-e, e, front, front + 0.1, 0.8 - e, e), bx(-e, e, -0.4, 0.4, -e, e)]);
    let mut cuts: Vec<Manifold> = [-1.8, 1.8].map(|z| bx(-9.0, 9.0, front - 1.0, front + 0.3, z - g, z + g)).into();
    cuts.extend([[-3.4, -5.7], [-4.6, -4.6], [-5.7, -3.4]].map(|[x, z]| cyl_y(x, z, 1.25, -5.0, 5.0, cfg.seg(28))));
    cuts.push(bx(-9.0, -4.2, -5.0, 5.0, -9.0, -4.2));

    // head to the left, wing up, tail to the right; (across, up)
    let beast = [
        [-3.3, 1.2], [-2.0, 2.2], [-0.9, 3.0], [-1.0, 1.7], [-0.4, 0.7], [0.3, 3.0], [1.0, 1.4], [2.3, 2.3], [1.8, 0.4], [1.6, -0.5], [2.6, -0.9],
        [3.0, 0.5], [3.6, -0.7], [3.1, -1.8], [1.7, -2.0], [1.6, -2.8], [0.4, -2.8], [0.4, -2.0], [-0.6, -1.8], [-0.7, -2.8], [-1.9, -2.8], [-1.5, -1.5],
        [-1.9, -0.3], [-1.6, 0.7], [-3.1, 0.3],
    ];
    // `prism` extrudes (y, z) along x: turned, so that it reads (x, z) along -y
    let beast = prism(&beast, 1.0, 0.5 - front).rotate(0.0, 0.0, -90.0);
    let y = front - 0.9;
    let w = cfg.pick(0.45, 0.55);
    let ring = &cyl_y(0.0, 0.0, 4.2 + w, y, -1.0, cfg.seg(64)) - &cyl_y(0.0, 0.0, 4.2 - w, y - 1.0, 0.0, cfg.seg(64));
    let bar = bx(-4.2, 4.2, y, -1.0, -w, w).rotate(0.0, 45.0, 0.0);
    let nails = [[-4.7, 4.7], [4.7, 4.7], [4.7, -4.3]].map(|[x, z]| sphere(cfg.pick(0.45, 0.6), 16).translate(x, front, z));
    union(&[vec![diff(&board, &cuts), beast, ring, bar], nails.into()].concat()).translate(0.0, -SHAFT, 24.0).rotate(0.0, 0.0, 90.0)
}

// ---------------------------------------------------------------- the watch

/// Thickness of the duckboards, and their sides in x and y.
const BOARDS: f64 = 1.3;
const SIDES: [f64; 4] = [-2.6, 12.2, -9.3, 6.4];

/// Everything on the platform that is not the tower, at its place.
fn watch(cfg: &Cfg) -> Manifold {
    union(&[duckboards(cfg), sculpted(cfg, &watchman(cfg)), sculpted(cfg, &whelp(cfg)), mustard(cfg)]).translate(0.0, 0.0, DECK)
}

fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(field(cfg, ops, 0.11, 0.6))
}

/// Planks, closed underneath, with the nails that hold them to their battens.
fn duckboards(cfg: &Cfg) -> Manifold {
    let g = cfg.pick(0.17, 0.25);
    let [x0, x1, y0, y1] = SIDES;
    let pitch = (y1 - y0) / 5.0;
    let seams: Vec<Manifold> = (1..5).map(|i| y0 + pitch * i as f64).map(|y| bx(x0 - 1.0, x1 + 1.0, y - g, y + g, BOARDS - 0.45, BOARDS + 1.0)).collect();
    let mut parts = vec![diff(&bx(x0, x1, y0, y1, 0.0, BOARDS), &seams)];
    for i in 0..5 {
        for x in [x0 + 1.1, x1 - 1.1] {
            parts.push(sphere(cfg.pick(0.4, 0.55), 12).scale(1.0, 1.0, 0.6).translate(x, y0 + pitch * (i as f64 + 0.5), BOARDS));
        }
    }
    union(&parts)
}

/// The pot of mustard, with its spoon.
fn mustard(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(32);
    let (x, y, z) = (-0.5, -7.4, BOARDS - 0.1);
    let pot = union(&[cyl(x, y, z, 1.45, 2.3, seg), cyl(x, y, z + 1.8, 1.7, 0.7, seg)]);
    let r = cfg.r_haft(0.45);
    union(&[&pot - &cyl(x, y, z + 1.9, 1.05, 2.0, seg), chain(&[v(x - 0.1, y, z + 1.5), v(x + 0.9, y + 0.5, z + 4.3)], &[r], 12)])
}

/// The watchman's frame: he faces the fire, a little toward the front; z = 0 is the top of the boards.
fn stand() -> Local {
    Local(v(4.4, 1.2, BOARDS), rot(0.0, 0.0, -80.0), 1.0)
}

fn watchman_coat() -> Gown<fn(f64, f64) -> f64> {
    let k = stand();
    coat(Local(k.p(0.0, 0.2, 8.7), k.r * rot(-5.0, 0.0, 0.0), 1.0), -3.4, 0.3, 0.0)
}

/// The fork: end of the handle, and the middle of the sausage on it, in front of the fire and above the rim of the basket.
fn fork() -> [V3; 2] {
    [v(1.4, 0.2, BOARDS + 8.0), v(-1.2, 0.8, BOARDS + 35.2)]
}

/// The watchman: head back, eyes on his sausage, both hands on the fork.
fn watchman(cfg: &Cfg) -> Vec<Op> {
    let k = stand();
    let c = watchman_coat();
    let t = c.frame;
    let mut o = vec![add(k.ell([0.0, 0.3, 8.6], [2.5, 2.1, 2.0]), 0.0)];
    for s in [-1.0, 1.0] {
        // feet apart, the left one ahead
        o.extend(boot_leg(cfg, k.p(1.3 * s, 0.2, 8.4), k.p(1.75 * s, 0.5 - 1.1 * s, 1.15), k.dir(0.3 * s, -1.0, 0.0), k.dir(0.25 * s, -1.0, 0.1), (4.2, 4.1)));
    }
    let h = Local(t.p(0.0, -0.5, 10.1), k.r * rot(-26.0, 0.0, 0.0), 0.95);
    let mut trim = closing(cfg, &c, -3.0);
    trim.extend(sash(cfg, &c, 205.0));
    // pocket on the left, its rim pulled open by the string
    trim.push(add(crate::sdf::Ellipsoid(c.on(POCKET, -2.2, 0.0).0, v(1.35, 1.35, 1.25), k.r), 0.2));
    trim.push(add(curve(&c.line(&[(POCKET - 24.0, -1.1), (POCKET, -1.35), (POCKET + 24.0, -1.1)], 0.75), &[cfg.pick(0.32, 0.48)]), 0.12));
    o.push(add(Cone(t.p(0.0, 0.0, 7.8), h.p(0.0, 0.4, -1.2), 1.4, 1.2), 0.3));
    o.push(add(t.cone([-2.4, 0.1, 6.9], [2.4, 0.1, 6.9], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);

    // head: eyebrows up, tongue in the corner of his mouth
    o.extend(face(cfg, &h, Mouth::Shut, (0.0, 0.16), (0.6, 0.48), 0.0));
    o.extend(brows(cfg, &h, [(0.78, 1.08), (0.78, 1.08)], 0.22));
    o.push(add(h.ell([0.5, -2.05, -1.42], [cfg.pick(0.36, 0.5), 0.5, cfg.pick(0.28, 0.45)]), 0.04));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone([1.75 * s, -0.5, 0.4], [1.6 * s, -0.8, -1.2], 0.42, 0.42), 0.1)); // side whiskers
    }
    // kettle hat with a ridge over the crown
    o.extend([
        add(h.ell([0.0, 0.2, 1.3], [2.0, 2.15, 1.85]), 0.05),
        add(h.disc([0.0, 0.2, 1.15], [0.0, 0.2, 1.75], 2.85, 1.9, 0.1), 0.15),
        add(hoop(h.p(0.0, 0.2, 1.2), h.dir(0.0, 0.0, 1.0), 2.65, cfg.pick(0.35, 0.5)), 0.08),
        add(h.tube(&[[0.0, -1.6, 2.1], [0.0, -0.6, 3.0], [0.0, 0.9, 3.0], [0.0, 2.0, 2.1]], &[cfg.pick(0.32, 0.5)]), 0.12),
    ]);

    // fork and sausage
    let [end, meat] = fork();
    let up = (meat - end).unit();
    let r = cfg.r_haft(0.5);
    let neck = meat - up * 2.9;
    o.push(add(Cone(end, neck, r, r), 0.0));
    o.push(add(Sphere(end, 1.5 * r), 0.1));
    let x = v(1.0, 0.0, 0.0);
    for s in [-1.0, 1.0] {
        let tine = [neck - up * 0.3, neck + x * (1.15 * s) + up * 0.7, meat + x * (1.15 * s), meat + x * (1.15 * s) + up * 1.9];
        o.push(add(curve(&tine, &[r, r, r, cfg.r_feature(0.3)]), 0.08));
    }
    let bent = [-2.5, -1.2, 0.0, 1.2, 2.5].map(|a: f64| meat + x * a + up * (0.09 * a * a));
    o.push(add(curve(&bent, &[0.8, 1.0, 1.02, 1.0, 0.8]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(Cone(meat + x * (2.5 * s) + up * 0.56, meat + x * (3.35 * s) + up * 1.0, 0.45, cfg.r_haft(0.4)), 0.1));
    }
    if !cfg.fdm {
        // where the heat has split the skin
        for a in [-1.9, 0.0, 1.9] {
            let p = meat + x * a + up * (0.09 * a * a) - v(0.0, 1.0, 0.0);
            o.push(sub(Cone(p - x * 0.35 - up * 0.45, p + x * 0.35 + up * 0.45, 0.16, 0.16), 0.04));
        }
    }

    // right hand above, left hand below, thumbs up
    for (s, along) in [(-1.0, 0.31), (1.0, 0.13)] {
        let c = end.lerp(meat, along);
        o.extend(sleeve(cfg, s, t.p(2.8 * s, 0.1, 6.9), c, up * s, r, k.dir(s, 0.5, -0.9), (4.2, 4.0)));
    }
    o
}

/// Angle of the pocket round the coat, 90 is his left.
const POCKET: f64 = 100.0;

/// The whelp's frame: it sits behind him at the front and faces his pocket.
fn seat() -> Local {
    Local(v(9.7, -4.9, BOARDS), rot(0.0, 0.0, -100.0), 1.05)
}

fn whelp_face() -> Local {
    let q = seat();
    Local(q.p(0.0, -1.1, 6.5), q.r * rot(-12.0, 0.0, 0.0), 1.15)
}

/// The string: inside the pocket, over its rim, into the whelp's mouth on one side and out on the other, and its end.
fn string() -> [V3; 5] {
    let (c, h) = (watchman_coat(), whelp_face());
    [c.on(POCKET, -2.2, 0.0).0, c.on(POCKET, -0.75, 1.15).0, h.p(-1.55, -1.75, -0.85), h.p(1.45, -1.75, -0.8), h.p(1.95, -1.9, -3.1)]
}

/// The whelp, sitting like a dog that has been good: the string in its mouth, wings up, its tail round its feet.
fn whelp(cfg: &Cfg) -> Vec<Op> {
    let q = seat();
    let claw = cfg.r_feature(0.27);
    let mut o = vec![
        add(q.ell([0.0, 0.5, 1.9], [1.65, 1.5, 1.9]), 0.0),
        // it has had some already
        add(q.ell([0.0, -0.45, 2.2], [1.4, 1.3, 1.5]), 0.3),
        add(q.cone([0.0, 0.2, 2.6], [0.0, -0.4, 4.4], 1.3, 1.0), 0.4),
        add(q.cone([0.0, -0.4, 4.3], [0.0, -0.8, 6.0], 0.95, 0.85), 0.3),
    ];
    if !cfg.fdm {
        // plates of the belly
        for z in [1.6, 2.2, 2.8, 3.4] {
            o.push(sub(q.tube(&[[-0.8, -1.5, z + 0.15], [0.0, -1.8, z], [0.8, -1.5, z + 0.15]], &[0.13]), 0.04));
        }
    }
    let tail = [[0.5, 1.2, 1.0], [1.9, 1.2, 0.65], [2.85, 0.1, 0.5], [2.95, -1.4, 0.45], [2.4, -2.7, 0.5]];
    o.push(add(q.tube(&tail, &[0.95, 0.75, 0.62, 0.55, cfg.r_haft(0.5)]), 0.2));
    o.push(add(q.ell([2.1, -3.2, 0.6], [0.8, 0.8, cfg.pick(0.5, 0.6)]), 0.1));
    for s in [-1.0, 1.0] {
        // hind leg, folded
        o.push(add(q.ell([1.4 * s, 0.1, 1.3], [0.75, 1.3, 1.25]), 0.25));
        o.push(add(q.ell([1.5 * s, -1.1, 0.35], [0.55, 0.95, 0.5]), 0.15));
        // foreleg between the knees
        let paw = [0.72 * s, -2.05, 0.4];
        o.push(add(q.cone([0.95 * s, -0.5, 3.7], [1.05 * s, -1.3, 2.1], 0.75, 0.52), 0.25));
        o.push(add(q.cone([1.05 * s, -1.3, 2.1], paw, 0.52, 0.48), 0.12));
        o.push(add(q.ell([0.72 * s, -2.25, 0.3], [0.56, 0.65, 0.45]), 0.1));
        for x in cfg.choose(vec![-0.34, 0.0, 0.34], vec![-0.28, 0.28]) {
            o.push(add(q.cone([0.72 * s + x, -2.6, 0.3], [0.72 * s + 1.15 * x, -3.0, 0.2], 0.28, claw), 0.05));
            o.push(add(q.cone([1.5 * s + x, -1.8, 0.3], [1.5 * s + 1.15 * x, -2.2, 0.2], 0.28, claw), 0.05));
        }
        // wing: fingers with skin between them, raised in delight
        let root = [0.85 * s, 0.7, 4.0];
        let n = cfg.choose(9, 7);
        for i in 0..n {
            let f = i as f64 / (n - 1) as f64;
            let (sa, ca) = f64::to_radians(78.0 - 88.0 * f).sin_cos();
            // a finger is longer and thicker than the skin beside it
            let (l, r) = if i % 2 == 0 { (4.2 - 1.5 * f, cfg.pick(0.44, 0.52)) } else { (3.3 - 1.1 * f, cfg.pick(0.38, 0.5)) };
            o.push(add(q.cone(root, [root[0] + s * l * ca, 0.7 + 0.25 * l, root[2] + l * sa], 0.55, r), 0.12));
        }
    }
    // spines from the nape to the root of the tail
    for (y, z, l) in [(0.15, 5.7, 0.75), (0.75, 4.6, 0.85), (1.35, 3.4, 0.85), (1.95, 2.2, 0.7)] {
        o.push(add(q.cone([0.0, y - 0.1, z], [0.0, y + 0.6 * l, z + 0.7 * l], 0.48, cfg.pick(0.28, 0.45)), 0.1));
    }
    o.extend(whelp_head(cfg, &whelp_face()));

    // the sausages, tied off between one and the next
    for w in string().windows(2) {
        let (a, b) = (w[0], w[1]);
        o.push(add(Cone(a, b, 0.42, 0.42), 0.03));
        o.push(add(Cone(a.lerp(b, 0.27), a.lerp(b, 0.73), 0.72, 0.72), 0.05));
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn pieces_are_whole_and_fit() {
        crate::kits::river::whole_and_fit(super::build);
    }

    /// One body, without a sealed hollow (which would be a body with a negative volume).
    fn whole(m: &Manifold) -> bool {
        let parts = m.decompose();
        parts.iter().filter(|b| b.volume() > 0.01).count() == 1 && parts.iter().all(|b| b.volume() > -1e-3)
    }

    /// Watchman and whelp are one body each, stand on the boards, and only the string joins them.
    #[test]
    fn the_string_leads_from_the_pocket_to_the_whelp() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (man, whelp, pot, planks) = (sculpted(cfg, &watchman(cfg)), sculpted(cfg, &whelp(cfg)), mustard(cfg), duckboards(cfg));
            for (name, m) in [("man", &man), ("whelp", &whelp), ("pot", &pot), ("boards", &planks)] {
                let b = bounds(m);
                assert!(whole(m), "{name} {b:.2?}, fdm {fdm}");
                assert!(b[2] > -0.01 && b[3] < HALF && b[1] > -HALF && b[4] < HALF, "{name} {b:.2?}, fdm {fdm}");
            }
            let cut = |a: &Manifold, b: &Manifold| (a ^ b).volume();
            let feet = [
                ("left boot", &man, stand().p(1.9, -1.6, 0.0)),
                ("right boot", &man, stand().p(-1.9, 0.6, 0.0)),
                ("left paw", &whelp, seat().p(0.72, -2.25, 0.0)),
                ("right paw", &whelp, seat().p(-0.72, -2.25, 0.0)),
                ("tail", &whelp, seat().p(2.95, -1.4, 0.0)),
                ("pot", &pot, v(-0.5, -7.4, BOARDS)),
            ];
            for (name, m, p) in feet {
                assert!(cut(m, &(&planks ^ &sphere(1.5, 24).translate(p[0], p[1], p[2]))) > 0.01, "{name}, fdm {fdm}");
            }
            // they meet at the pocket and nowhere else
            let p = string()[0];
            let near = sphere(2.6, 32).translate(p[0], p[1], p[2]);
            let both = &man ^ &whelp;
            assert!((&both ^ &near).volume() > 0.3, "string, fdm {fdm}");
            assert!((&both - &near).volume() < 1e-3, "he would notice: {:.2?}, fdm {fdm}", bounds(&(&both - &near)));
            assert!(cut(&pot, &man) == 0.0 && cut(&pot, &whelp) == 0.0, "pot, fdm {fdm}");
        }
    }

    /// The piece lifts straight off: pier, pole, basket and flame are not in its way, and the sausage is close to the fire.
    #[test]
    fn the_watch_can_be_relieved() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let scene = watch(cfg);
            assert!(whole(&scene), "fdm {fdm}");
            assert!((bounds(&scene)[2] - DECK).abs() < 1e-6, "fdm {fdm}");
            let mut fixed = mast(cfg);
            fixed.push(fire_basket(cfg, FIRE[0], FIRE[1], ZB - 0.3, &mut Rng::new(1)));
            fixed.push(flame(cfg, FIRE[0], FIRE[1], ZB + 6.5, &mut Rng::new(190)));
            let fixed = union(&fixed);
            for i in 0..24 {
                let hit = &scene.translate(0.0, 0.0, 2.0 * i as f64 + 0.05) ^ &fixed;
                assert!(hit.is_empty(), "caught {i}: {:.2?}, fdm {fdm}", bounds(&hit));
            }
            let meat = fork()[1];
            assert!((meat[0] - FIRE[0]).hypot(meat[1] - FIRE[1]) < 7.0);
        }
    }

    /// The sign is one body, sits in the wall and stays over the base plate.
    #[test]
    fn the_sign_hangs_on_the_wall() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let m = sign(cfg);
            let b = bounds(&m);
            assert!(whole(&m), "{b:.2?}, fdm {fdm}");
            assert!(b[3] < HALF && b[0] < SHAFT - 0.3 && b[1] > -SHAFT && b[4] < SHAFT, "{b:.2?}, fdm {fdm}");
        }
    }
}
