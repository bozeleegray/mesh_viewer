//! Fish smokehouse, 2x1. Whitewashed rubble walls with a door and one smoke slot. On the front wall: a rail of kippers, the
//! last of them picked to the bones. Inside: a smolder trench of oak chips on the floor, two tiers of tenter rods across
//! the room hung with split fish (one place is empty), a basket of chips and a rake. In the yard on the west end: a
//! stacked log pile, a chopping block with an axe, split billets and a brine tub. Two pieces: smokehouse and a removable
//! 45-degree slate gable roof with a fish board on the west gable and two louvered smoke vents on the ridge. A gull
//! stands on the east vent with the missing kipper; the cat has come up the roof ladder and stalks it along the ridge.
use crate::geom::{V3, v};
use crate::kits::coast::{SH, chopping_block, hanging_fish, log_pile, ridge_louver, rubble_walls, shingle_plate};
use crate::kits::village::{
    FLOOR, G, Opening, T, arange, bx, chain, cone, cyl, cyl_x, cyl_y, diff, hull, on_face, rod, sphere, union,
};
use crate::kits::village_walls::gable_roof;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// Ellipsoid with the half-axes r round c.
fn egg(cfg: &Cfg, c: V3, r: V3) -> Manifold {
    sphere(1.0, cfg.seg(20)).scale(r[0], r[1], r[2]).translate(c[0], c[1], c[2])
}

/// Kipper lying on a wall, head down, its tail over the rail at zt (face-local: u along the wall, y < 0 outward).
fn wall_kipper(cfg: &Cfg, u: f64, zt: f64, l: f64) -> Manifold {
    let zb = zt - l;
    let e = |du: f64, z: f64, a: f64, c: f64| egg(cfg, v(u + du, -0.5, z), v(a, 0.8, c));
    let body = hull(&[e(0.0, zb + 1.6, 1.3, 1.3), e(0.0, zb + 1.0, 0.9, 0.9), e(0.0, zt - 1.4, 0.5, 0.5)]);
    let fish = &body + &wall_tail(cfg, u, zt);
    if cfg.fdm {
        fish
    } else {
        // the split down the back
        &fish - &bx(u - 0.15, u + 0.15, -1.8, -1.05, zb + 0.9, zt - 2.0)
    }
}

fn wall_tail(cfg: &Cfg, u: f64, zt: f64) -> Manifold {
    let e = |du: f64, z: f64, a: f64, c: f64| egg(cfg, v(u + du, -0.5, z), v(a, 0.8, c));
    hull(&[e(0.0, zt - 1.4, 0.5, 0.5), e(-0.9, zt + 0.2, 0.5, 0.5), e(0.9, zt + 0.2, 0.5, 0.5)])
}

/// What the cat left of a kipper: tail, backbone, ribs and head, in relief on the wall.
fn wall_bones(cfg: &Cfg, u: f64, zt: f64, l: f64) -> Manifold {
    let zb = zt - l;
    let h = cfg.pick(0.35, 0.5);
    let (n, pitch) = cfg.choose((3, 1.15), (2, 1.75));
    let knob = |du: f64, z: f64| bx(u + du - h, u + du + h, -0.95, 0.3, z - h, z + h);
    let skull = hull(&[egg(cfg, v(u, -0.4, zb + 1.35), v(0.95, 0.9, 0.75)), egg(cfg, v(u, -0.4, zb + 0.5), v(0.5, 0.7, 0.5))]);
    let eye = sphere(cfg.pick(0.35, 0.5), cfg.seg(16)).translate(u, -1.3, zb + 1.4);
    let mut parts = vec![wall_tail(cfg, u, zt), &skull - &eye, bx(u - h, u + h, -1.1, 0.3, zb + 1.6, zt - 1.0)];
    for k in 0..n {
        let z = zb + 2.7 + k as f64 * pitch;
        // swept back towards the tail
        parts.extend([-1.0, 1.0].map(|s: f64| hull(&[knob(0.0, z), knob(s * (1.25 - 0.15 * k as f64), z + 0.5)])));
    }
    union(&parts)
}

/// Carved fish board on the gable (face-local), swimming to -u.
fn fish_board(cfg: &Cfg, u: f64, z: f64) -> Manifold {
    let e = |du: f64, dz: f64, a: f64, b: f64, c: f64| egg(cfg, v(u + du, -0.3, z + dz), v(a, b, c));
    let body = hull(&[e(0.0, 0.0, 2.6, 0.9, 1.7), e(-2.6, -0.1, 0.9, 0.8, 0.7), e(2.9, 0.0, 0.6, 0.8, 0.5)]);
    let tail = hull(&[e(2.7, 0.0, 0.6, 0.8, 0.5), e(4.0, 1.1, 0.5, 0.7, 0.55), e(4.0, -1.1, 0.5, 0.7, 0.55)]);
    let mut cuts = vec![sphere(cfg.pick(0.4, 0.5), cfg.seg(16)).translate(u - 2.4, -1.25, z + 0.3)];
    if !cfg.fdm {
        // gill cover and two rows of scales
        for c in [-2.6, -1.0, 0.6] {
            let arc = &cyl_y(u + c, z, 1.45, -2.0, -0.9, cfg.seg(32)) - &cyl_y(u + c, z, 1.15, -2.1, -0.8, cfg.seg(32));
            cuts.push(&arc ^ &bx(u + c + 0.3, u + c + 2.0, -3.0, 0.0, z - 2.0, z + 2.0));
        }
    }
    diff(&(&body + &tail), &cuts)
}

/// Brine tub on the ground at z with two herrings going in head first.
fn brine_tub(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let (r, wall) = (3.0, cfg.pick(0.9, 1.2));
    let mut tub = &cyl(0.0, 0.0, -0.2, r, 6.2, cfg.seg(48)) - &cyl(0.0, 0.0, 4.6, r - wall, 5.0, cfg.seg(48));
    if !cfg.fdm {
        // joints of the staves
        let joint = bx(r - 0.2, r + 1.0, -0.15, 0.15, 0.4, 7.0);
        tub = diff(&tub, &(0..14).map(|k| joint.rotate(0.0, 0.0, k as f64 * 360.0 / 14.0)).collect::<Vec<_>>());
    }
    let mut parts = vec![tub];
    for zh in [0.9, 4.3] {
        parts.push(cyl(0.0, 0.0, zh, r + 0.25, cfg.fdm_min(0.8, 1.0), cfg.seg(48)));
    }
    let ft = cfg.pick(0.45, 0.6);
    let e = |dx: f64, z: f64, a: f64, c: f64| egg(cfg, v(dx, 0.0, z), v(a, ft, c));
    let herring = union(&[
        hull(&[e(0.0, 0.0, 0.8, 0.8), e(0.0, 2.4, ft, ft)]),
        hull(&[e(0.0, 2.4, ft, ft), e(-0.8, 3.5, ft, ft), e(0.8, 3.5, ft, ft)]),
    ]);
    for (dx, dy, lean, yaw) in [(-0.7, 0.5, 10.0, 20.0), (0.7, -0.6, -12.0, 75.0)] {
        parts.push(herring.rotate(lean, 0.0, yaw).translate(dx, dy, 4.0));
    }
    union(&parts).translate(x, y, z)
}

/// Gull facing -X with its feet on a ridge along X at the origin, its beak on the kipper that lies across the ridge in
/// front of it; `fall` is the drop of the ridge's sides per mm.
fn gull(cfg: &Cfg, fall: f64) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let tip = cfg.pick(0.32, 0.5);
    let head = v(-1.9, 0.0, 2.3);
    let mut parts = vec![
        hull(&[e([1.0, 0.0, 1.9], [2.4, 1.5, 1.45]), e([3.2, 0.0, 2.1], [1.2, 0.9, 0.8])]),
        // tail
        hull(&[e([3.0, 0.0, 2.1], [1.0, 0.8, 0.6]), e([4.8, 0.6, 2.2], [0.6, 0.5, 0.5]), e([4.8, -0.6, 2.2], [0.6, 0.5, 0.5])]),
        // neck, head and beak
        hull(&[e([-0.3, 0.0, 2.4], [1.15, 1.15, 1.15]), egg(cfg, head, V3::splat(1.05))]),
        hull(&[e([-2.4, 0.0, 1.9], [0.6, 0.5, 0.55]), e([-3.1, 0.0, 0.7], [tip, tip, tip])]),
    ];
    for s in [-1.0, 1.0] {
        // folded wing with its points over the tail, and a leg
        parts.push(hull(&[e([0.6, s * 1.25, 2.2], [1.6, 0.55, 1.0]), e([4.0, s * 0.75, 2.6], [0.8, 0.5, 0.5])]));
        parts.push(cone(0.8, s * 0.65, -0.8, cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6), 2.0, cfg.seg(16)));
        if !cfg.fdm {
            parts.push(at_dir(cfg, head, v(-0.5, s * 0.75, 0.43), 0.95, 0.3));
        }
    }
    // the kipper, bent over the ridge
    let k = |x: f64, y: f64, a: f64, b: f64| e([x - 3.2, y, 0.2 - y.abs() * fall], [a, b, 0.55]);
    parts.push(hull(&[k(0.0, -2.6, 0.9, 0.9), k(0.0, -1.3, 1.25, 1.0), k(0.0, 0.0, 1.1, 0.6)]));
    parts.push(hull(&[k(0.0, 0.0, 1.1, 0.6), k(0.0, 1.7, 0.55, 0.55)]));
    parts.push(hull(&[k(0.0, 1.7, 0.55, 0.55), k(-0.9, 2.7, 0.5, 0.5), k(0.9, 2.7, 0.5, 0.5)]));
    union(&parts)
}

/// Ball of radius r at the distance l from c in the direction d.
fn at_dir(cfg: &Cfg, c: V3, d: V3, l: f64, r: f64) -> Manifold {
    let p = c + d.unit() * l;
    sphere(r, cfg.seg(12)).translate(p[0], p[1], p[2])
}

/// Cat crouched to spring, facing +X and looking up, on a ridge roll along X whose top is at the origin.
fn cat(cfg: &Cfg) -> Manifold {
    let e = |c: [f64; 3], r: [f64; 3]| egg(cfg, V3(c), V3(r));
    let head = v(2.7, 0.0, 2.0);
    let mut parts = vec![
        // haunches high, chest low
        hull(&[e([-2.0, 0.0, 1.35], [1.6, 1.5, 1.7]), e([1.0, 0.0, 0.9], [1.4, 1.25, 1.3])]),
        hull(&[e([1.2, 0.0, 1.2], [1.1, 1.0, 1.0]), egg(cfg, head, V3::splat(1.2))]),
        e([3.65, 0.0, 2.0], [0.65, 0.75, 0.55]),
        chain(
            &[v(-3.2, 0.0, 1.6), v(-3.9, 0.0, 2.6), v(-4.0, 0.0, 3.8), v(-3.4, 0.0, 4.7)],
            &[cfg.pick(0.5, 0.6)],
            cfg.seg(16),
        ),
    ];
    for s in [-1.0, 1.0] {
        parts.push(e([-2.0, s * 1.35, 0.7], [1.3, 0.65, 1.2]));
        parts.push(hull(&[e([1.2, s * 0.85, 0.6], [0.7, 0.55, 0.6]), e([3.4, s * 0.75, 0.2], [0.6, 0.5, 0.45])]));
        parts.push(cone(2.45, s * 0.72, 2.6, cfg.pick(0.55, 0.65), cfg.pick(0.3, 0.5), 1.25, cfg.seg(12)));
        if !cfg.fdm {
            parts.push(at_dir(cfg, head, v(0.75, s * 0.5, 0.42), 1.08, 0.28));
        }
    }
    union(&parts)
}

/// Ladder lying on the front slope of a 45-degree roof (top of the slab at r_top - |y|), up to the ridge roll.
fn roof_ladder(cfg: &Cfg, x: f64, r_top: f64, y_eave: f64) -> Manifold {
    // the slates stand 0.8 mm at most: the rails lie on their butts
    let off = 1.1 / 2.0_f64.sqrt();
    let on = |dx: f64, y: f64| v(x + dx, y - off, r_top + y + off);
    let half = 1.9;
    let mut parts = [-half, half].map(|dx| rod(on(dx, y_eave), on(dx, -0.6), cfg.r_haft(0.6), cfg.seg(16))).to_vec();
    for y in arange(y_eave + 1.0, -1.6, 1.9) {
        parts.push(rod(on(-half, y), on(half, y), cfg.r_haft(0.5), cfg.seg(12)));
    }
    union(&parts)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(261);
    let (w, d, hw) = (34.0, 20.0, 36.0);
    let cx = 6.0;
    let faces = [
        ("front", vec![Opening { kind: "door", u: -9.0, z0: FLOOR, w: 11.0, h: 31.0, ..Opening::default() }]),
        ("back", vec![Opening { kind: "window", u: 8.0, z0: 26.0, w: 5.0, h: 4.0, shutters: false, ..Opening::default() }]),
    ];
    let body = rubble_walls(cfg, w, d, hw, &faces, &mut rng, T, FLOOR);
    let iy = d / 2.0 - T;
    let f = FLOOR;
    let mut parts = vec![body];
    // smolder trench: low stone curb filled with chips and glowing lumps
    parts.push(&bx(-2.0, 13.0, -2.6, 2.6, f - 0.1, f + 1.6) - &bx(-1.0, 12.0, -1.6, 1.6, f + 0.8, f + 3.0));
    for _ in 0..cfg.choose(10, 6) {
        parts.push(sphere(1.0, cfg.seg(12)).scale(rng.uniform(0.8, 1.2), 0.8, 0.5).translate(
            rng.uniform(-0.2, 11.2),
            rng.uniform(-0.6, 0.6),
            f + 0.9,
        ));
    }
    // tenter rods across the room (along Y) at two heights, each hung with split fish
    let rr = cfg.pick(0.7, 0.8);
    for zr in [30.0, 21.0] {
        for xr in [-4.0, 3.0, 10.0, 15.5] {
            parts.push(cyl_y(xr, zr, rr, -iy - 0.6, iy + 0.6, cfg.seg(16)));
            for (k, yf) in arange(-iy + 1.6, iy - 1.0, 2.6).into_iter().enumerate() {
                // the empty place: this one is up on the roof
                if (zr, xr, k) != (30.0, -4.0, 2) {
                    parts.push(hanging_fish(cfg, xr, yf, zr + rr * 0.3, 5.4));
                }
            }
        }
    }
    // basket of oak chips in the back corner, and the rake for the trench leaning on the back wall
    let mut chips = Rng::new(2610);
    let (xb, yb, chip) = (-12.5, 5.5, cfg.pick(0.35, 0.5));
    parts.push(cone(xb, yb, f - 0.1, 1.7, 2.2, 3.4, cfg.seg(32)));
    parts.push(cyl(xb, yb, f + 2.6, 2.35, cfg.fdm_min(0.8, 1.0), cfg.seg(32)));
    for _ in 0..cfg.choose(9, 5) {
        let turn = [chips.uniform(-25.0, 25.0), chips.uniform(-25.0, 25.0), chips.uniform(0.0, 180.0)];
        parts.push(bx(-0.8, 0.8, -0.5, 0.5, -chip, chip).rotate(turn[0], turn[1], turn[2]).translate(
            xb + chips.uniform(-1.0, 1.0),
            yb + chips.uniform(-1.0, 1.0),
            f + 3.45,
        ));
    }
    parts.push(rod(v(-8.6, 3.2, f + 0.4), v(-8.6, iy + 0.1, f + 17.0), cfg.r_haft(0.5), cfg.seg(12)));
    parts.push(bx(-10.2, -7.0, 2.7, 3.7, f - 0.1, f + 1.2));
    // kippers on a rail along the front wall, the last one picked clean
    let (zt, lf) = (27.0, 6.6);
    let mut rail = vec![cyl_x(-1.5, zt, cfg.pick(0.7, 0.8), -0.3, 16.8, cfg.seg(16))];
    rail.extend([0.0, 16.5].map(|u| cyl_y(u, zt, cfg.pick(0.7, 0.8), -2.3, 0.3, cfg.seg(16))));
    rail.extend([2.2, 5.3, 8.4, 11.5].map(|u| wall_kipper(cfg, u, zt, lf)));
    rail.push(wall_bones(cfg, 14.6, zt, lf));
    parts.push(on_face(&union(&rail), "front", w, d));
    let house = union(&parts).translate(cx, 0.0, 0.0);
    // yard: log pile against the west end, chopping block with split billets, brine tub
    let pile = log_pile(cfg, -23.5, -12.2, -1.0, 11.0, SH, 5, &mut rng);
    let block = chopping_block(cfg, -21.0, -8.8, SH);
    let tub = brine_tub(cfg, -15.4, -5.2, SH);
    let billet = &cyl_x(0.0, 0.0, 1.0, -2.2, 2.2, cfg.seg(24)) ^ &bx(-3.0, 3.0, -2.0, 2.0, 0.0, 2.0);
    let billets = [(0.0, -0.1), (25.0, 0.7)].map(|(yaw, z)| billet.rotate(0.0, 0.0, yaw).translate(-21.7, -3.9, SH + z));
    let yard = union(&[vec![pile, block, tub], billets.to_vec()].concat());
    let keep = union(&[
        bx(cx - w / 2.0 - 1.0, cx + w / 2.0 + 1.0, -20.0, 20.0, -1.0, 80.0),
        bx(-24.0, -11.5, -1.5, 11.5, -1.0, 50.0),
        cyl(-15.4, -5.2, -1.0, 3.7, 50.0, 32),
        cyl(-21.0, -8.8, -1.0, 2.7, 50.0, 32),
        bx(-24.4, -19.0, -6.3, -1.4, -1.0, 50.0),
    ]);
    let plate = shingle_plate(cfg, 1.0 * G - 0.2, 0.5 * G - 0.2, &mut rng, &keep, Some(30));
    let (roof, info) =
        gable_roof(cfg, w, d, hw, &mut Rng::new(261 + 1), 45.0, "slate", 2.4, 2.0, T, "stone", None, None, 3.0, None);
    let r_top = info.ridge_top;
    // the vents leave the middle of the ridge to the cat; the caps are 9.2 mm above the slab, their sides fall 2.6 in 4.4
    let xv = 10.0;
    let mut on_roof = [-xv, xv].map(|x| ridge_louver(x, r_top, 8.0)).to_vec();
    on_roof.push(gull(cfg, 2.6 / 4.4).translate(xv + 1.4, 0.0, r_top + 9.2));
    on_roof.push(cat(cfg).translate(0.2, 0.0, r_top + 1.8));
    on_roof.push(roof_ladder(cfg, 0.0, r_top, -11.0));
    on_roof.push(on_face(&fish_board(cfg, -0.3, 39.4), "left", w, d));
    let roof = &roof + &union(&on_roof);
    Ok(Built {
        pieces: vec![("smokehouse", union(&[plate, house, yard])), ("roof", roof.translate(cx, 0.0, 0.0))],
        info: Vec::new(),
    })
}
