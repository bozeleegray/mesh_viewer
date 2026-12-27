//! Mountain Stone Town Goat Byre (#179, set #167): a dry-stone byre built into a hillside.
//! Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS.
use crate::geom::{v, V3};
use crate::kits::mountain::{drystone_walls, rune_band, slate_roof, stone};
use crate::kits::village::{
    arange, at, bx, cone, cyl, cyl_x, cylinder, diff, hull, make_room, minmax, on_face, prism, rod, sphere, union, Opening,
    FLOOR, T,
};
use crate::kits::village_walls::planks;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half-size (49.2 mm plate on a 2x2 footprint)
const HALF: f64 = 24.6;
/// ground height at the front and back edge of the plate
const SLOPE_Z1: f64 = 13.0;
/// ground height at the front and back edge of the plate
const SLOPE_Z0: f64 = 2.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed: i64 = 179;
    let mut rng = Rng::new(seed as u64);
    let (w, d_) = (38.0, 30.0);
    // body center: front at -19, back at +11 (world)
    let yc = -4.0;
    let hw = 34.0;
    let door = Opening { kind: "door", u: 1.0, z0: FLOOR, w: 10.0, h: 30.0, leaf: "right", ..Opening::default() };
    let goat = Opening { kind: "arch_door", u: -10.5, z0: FLOOR, w: 8.0, h: 15.0, ..Opening::default() };
    let faces = vec![
        ("front", vec![door.clone(), goat.clone()]),
        ("left", vec![Opening { kind: "window", u: -4.0, z0: 18.0, w: 5.0, h: 6.5, ..Opening::default() }]),
        ("right", vec![Opening { kind: "slit", u: 4.0, z0: 16.0, w: 1.6, h: 8.0, ..Opening::default() }]),
    ];
    let body = drystone_walls(cfg, w, d_, hw, &faces, &mut rng, seed + 11, T, FLOOR, "kit");
    // cobbled floor: domed setts pressed into the floor slab
    let mut setts: Vec<Manifold> = Vec::new();
    for y in arange(-d_ / 2.0 + T + 1.3, d_ / 2.0 - T - 1.0, 2.4) {
        let off = rng.uniform(0.0, 2.4);
        for x in arange(-w / 2.0 + T + 1.0 + off, w / 2.0 - T - 1.0, 2.5) {
            setts.push(sphere(1.0, 12).scale(1.05, 1.0, 0.45).translate(x, y, FLOOR - 0.05));
        }
    }
    let body = &body + &(&union(&setts) ^ &bx(-w / 2.0 + T, w / 2.0 - T, -d_ / 2.0 + T, d_ / 2.0 - T, FLOOR - 0.5, FLOOR + 0.5));
    // carved lintel over the goat door, threshold slabs
    let gu = goat.u;
    let lint = stone(gu - 6.0, gu + 6.0, FLOOR + goat.h + 1.4, FLOOR + goat.h + 4.6, 1.1, 0.3);
    let lint = diff(&lint, &[rune_band(cfg, gu - 5.3, gu + 5.3, FLOOR + goat.h + 1.6, FLOOR + goat.h + 4.4, -1.1, 3.0)]);
    let sills = vec![stone(door.u - 6.5, door.u + 6.5, 0.0, FLOOR, 2.6, T), stone(gu - 4.8, gu + 4.8, 0.0, FLOOR, 2.6, T)];
    // stable-style half door in the goat door: lower leaf shut in the opening, upper leaf open inward
    let lt = cfg.pick(1.0, 1.3);
    let lower = planks(gu - 4.3, gu + 4.3, FLOOR - 0.2, FLOOR + 7.5, T * 0.35, T * 0.35 + lt, true, 2.0, 0.3);
    let lstrap = bx(gu - 4.0, gu + 4.0, T * 0.35 - 0.3, T * 0.35 + 0.35, FLOOR + 5.0, FLOOR + 5.0 + cfg.fdm_min(0.8, 1.1));
    let upper = bx(gu - 4.0, gu - 4.0 + lt, T - 0.1, T + 7.6, FLOOR + 7.8, FLOOR + 14.0);
    let upper = diff(
        &upper,
        &[T + 2.5, T + 5.0]
            .into_iter()
            .map(|yy| bx(gu - 4.1, gu - 3.7, yy - 0.17, yy + 0.17, FLOOR + 7.7, FLOOR + 14.1))
            .collect::<Vec<_>>(),
    );
    let body = &body + &on_face(&union(&[vec![lint, lower, lstrap, upper], sills].concat()), "front", w, d_);
    // outside hay rack on the west wall (face-local: left face runs back to front)
    let mut rng_h = Rng::new((seed + 4) as u64);
    let body = &body + &on_face(&hay_rack(cfg, 3.0, 13.0, 16.5, 25.0, 4.0, &mut rng_h), "left", w, d_);
    // interior: hay rack and manger along the back wall (face-local from inside: mirror via 'back')
    let inner = hay_rack(cfg, -12.0, 6.0, 15.0, 24.0, 4.5, &mut rng_h).translate(0.0, d_ / 2.0 - T, 0.0);
    // pen partition: plank hurdle across the east half with a gate gap
    let pt = cfg.fdm_min(0.9, 1.2);
    let px = 8.0;
    let mut hurdle: Vec<Manifold> = Vec::new();
    for [ya, yb] in [[-d_ / 2.0 + T + 9.0, -d_ / 2.0 + T + 12.0], [-1.0, d_ / 2.0 - T]] {
        let posts = [ya + 0.8, yb - 0.8]
            .into_iter()
            .map(|y| bx(px - 0.8, px + 0.8, y - 0.8, y + 0.8, FLOOR - 0.3, FLOOR + 12.0))
            .collect::<Vec<_>>();
        hurdle.extend(posts);
        hurdle.push(wattle_hurdle(cfg, px, ya + 0.8, yb - 0.8, FLOOR - 0.3, FLOOR + 11.0));
    }
    // gate leaf swung open into the pen (along x), hinged on the post at y = -1
    let mut gate = [FLOOR + 3.0, FLOOR + 7.0, FLOOR + 10.4]
        .into_iter()
        .map(|z| bx(px, px + 9.5, -1.8, -1.8 + pt, z, z + 1.6))
        .collect::<Vec<_>>();
    gate.push(bx(px + 8.0, px + 9.5, -1.8, -1.8 + pt, FLOOR + 1.0, FLOOR + 12.0));
    let brace_len = 8.0_f64.hypot(6.4);
    let ang = 6.4_f64.atan2(8.0).to_degrees();
    gate.push(bx(0.0, brace_len, -1.8, -1.8 + pt, -0.7, 0.7).rotate(0.0, -ang, 0.0).translate(px + 0.4, 0.0, FLOOR + 4.2));
    // foot on the floor
    gate.push(bx(px + 8.0, px + 9.5, -1.8, -1.8 + pt, FLOOR - 0.3, FLOOR + 1.1));
    // milking stool and pail by the partition
    let (sx, sy) = (-2.0, -6.0);
    let mut stool = vec![cyl(sx, sy, FLOOR + 4.0, 2.2, cfg.fdm_min(1.0, 1.2), 32)];
    for k in 0..3 {
        let a = (90.0 + 120.0 * k as f64).to_radians();
        stool.push(rod(
            v(sx + 2.6 * a.cos(), sy + 2.6 * a.sin(), FLOOR - 0.3),
            v(sx + 1.2 * a.cos(), sy + 1.2 * a.sin(), FLOOR + 4.3),
            cfg.r_haft(0.5),
            12,
        ));
    }
    let pail = diff(
        &cone(sx + 4.0, sy - 1.5, FLOOR - 0.3, 1.8, 2.1, 4.3, 32),
        &[cyl(sx + 4.0, sy - 1.5, FLOOR + cfg.fdm_min(0.8, 1.1), 2.1 - cfg.fdm_min(0.7, 1.0), 6.0, 32)],
    );
    let hoop =
        &cyl(sx + 4.0, sy - 1.5, FLOOR + 2.6, 2.1, cfg.fdm_min(0.6, 1.0), 32) - &cyl(sx + 4.0, sy - 1.5, FLOOR, 1.3, 6.0, 32);
    // in the pen, facing the gate
    let nanny = goat_figure(cfg, 12.4, 6.6, -90.0, &(|_: f64, _: f64| FLOOR - 0.3));
    let fittings = union(&[vec![inner], hurdle, gate, stool, vec![pail, hoop, nanny]].concat());
    let byre = union(&[body, fittings]).translate(0.0, yc, 0.0);
    // hillside, stepped foundation, boulders, trough outside
    let plate = hillside();
    let (yf, yb_) = (yc - d_ / 2.0, yc + d_ / 2.0);
    // the byre sits in a cut in the slope
    let hole = bx(-w / 2.0 + 0.05, w / 2.0 - 0.05, yf + 0.05, yb_ - 0.05, 0.5, 100.0);
    let plate = &plate - &hole;
    let steps = vec![stepped_footing(cfg, -w / 2.0, -1.0, yf, yb_, 7.5), stepped_footing(cfg, w / 2.0, 1.0, yf, yb_, 7.5)];
    let mut rng_b = Rng::new((seed + 9) as u64);
    let rocks = vec![
        boulder(cfg, -19.0, 19.5, 3.0, &mut rng_b, 0.55),
        boulder(cfg, 18.5, 20.0, 2.6, &mut rng_b, 0.55),
        boulder(cfg, -21.5, 2.0, 1.8, &mut rng_b, 0.55),
        boulder(cfg, 21.0, -8.0, 1.6, &mut rng_b, 0.55),
        boulder(cfg, 4.0, 21.0, 1.8, &mut rng_b, 0.55),
    ];
    let scree = (0..8)
        .map(|_| {
            let x_a = rng_b.uniform(-22.0, 22.0);
            let y_a = rng_b.uniform(14.0, 22.0);
            let r_a = rng_b.uniform(0.8, 1.2);
            boulder(cfg, x_a, y_a, r_a, &mut rng_b, 0.55)
        })
        .collect::<Vec<_>>();
    // stone water trough at the east front corner: hewn block with a hollow
    let (tx, ty) = (17.0, yf - 2.8);
    let trough =
        diff(&bx(tx - 4.5, tx + 4.0, ty - 2.2, ty + 2.2, 0.5, 5.2), &[bx(tx - 3.5, tx + 3.0, ty - 1.2, ty + 1.2, 2.2, 6.0)]);
    let water = bx(tx - 3.5, tx + 3.0, ty - 1.2, ty + 1.2, 2.0, 4.0);
    // gravel over the slope (not in the byre's cut or on the footings), a turf bank along the
    // buried back wall, and a goat on the slope among the rocks
    let mut rng_g = Rng::new((seed + 12) as u64);
    let mut gravel: Vec<Manifold> = Vec::new();
    let mut tries = 0.0;
    let n_g = if !cfg.draft { 110 } else { 45 };
    while (gravel.len() as i64) < n_g && tries < 3000.0 {
        tries += 1.0;
        let (gx, gy) = (rng_g.uniform(-HALF + 1.2, HALF - 1.2), rng_g.uniform(-HALF + 1.2, HALF - 1.2));
        if gx.abs() < w / 2.0 + 3.6 && (yf - 0.5 < gy && gy < yb_ + 0.3) {
            continue;
        }
        let r = rng_g.uniform(cfg.pick(0.5, 0.8), cfg.pick(1.1, 1.4));
        let st = sphere(1.0, 10).scale(r * rng_g.uniform(0.8, 1.3), r, r * rng_g.uniform(0.4, 0.6));
        gravel.push(st.rotate(0.0, 0.0, rng_g.uniform(0.0, 180.0)).translate(gx, gy, ground_z(gy) - 0.15));
    }
    let yt = yb_ + 1.1;
    let mut turf = vec![cyl_x(yt, ground_z(yt) - 0.2, 1.5, -w / 2.0 - 3.2, w / 2.0 + 3.2, cfg.seg(24))];
    for _ in 0..26 {
        let tx_ = rng_g.uniform(-w / 2.0 - 2.8, w / 2.0 + 2.8);
        turf.push(sphere(1.0, 10).scale(rng_g.uniform(0.6, 1.0), 0.7, 0.6).translate(
            tx_,
            yt + rng_g.uniform(-0.6, 0.8),
            ground_z(yt) + rng_g.uniform(0.6, 1.1),
        ));
    }
    let billy = goat_figure(cfg, -11.0, 18.5, 15.0, &(|_: f64, gy: f64| ground_z(gy) - 0.3));
    let mut extras = vec![
        chopping_block(cfg, -20.6, yf - 3.2, ground_z(yf - 3.2) - 0.3),
        bucket(cfg, 9.6, ty - 0.6, ground_z(ty - 0.6) - 0.3),
    ];
    if !cfg.fdm {
        extras.push(kid(cfg, 5.0, 17.0, 160.0, ground_z(17.0) - 0.25));
    }
    let ground = &union(&[vec![plate, trough, water, billy], extras, steps, rocks, scree, gravel, turf].concat())
        ^ &bx(-HALF, HALF, -HALF, HALF, 0.0, 100.0);
    let byre_piece = union(&[byre, ground]);
    let roof = slate_roof(cfg, w, d_, hw, seed, 45.0, None, 2.6, 2.0, None, false, "slate");
    // hay-loft hatch in the east gable: closed plank hatch in a dressed stone frame
    let clear = bx(-3.6, 3.6, -3.0, -0.01, hw + 1.8, hw + 11.0);
    let mut hatch = vec![
        planks(-2.5, 2.5, hw + 3.0, hw + 8.0, -1.1, 0.3, true, 1.7, 0.3),
        bx(-2.3, 2.3, -1.4, -0.75, hw + 6.0, hw + 6.0 + cfg.fdm_min(0.8, 1.1)),
        stone(-3.0, 3.0, hw + 1.8, hw + 3.0, 1.2, 0.3),
        stone(-3.4, 3.4, hw + 8.0, hw + 10.6, 1.0, 0.3),
    ];
    for sx in [-1.0, 1.0] {
        hatch.push(stone(f64::min(sx * 2.5, sx * 3.4), f64::max(sx * 2.5, sx * 3.4), hw + 3.0, hw + 8.0, 0.9, 0.3));
    }
    let roof = union(&[diff(&roof, &[on_face(&clear, "right", w, d_)]), on_face(&union(&hatch), "right", w, d_)])
        .translate(0.0, yc, 0.0);
    let mut pieces = vec![("byre", byre_piece), ("roof", roof)];
    make_room(&mut pieces, "byre", "roof", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Loose hay mass: overlapping squashed ellipsoids clipped to a box, with a few stalks sticking out.
fn hay(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, rng: &mut Rng) -> Manifold {
    let mut lumps: Vec<Manifold> = Vec::new();
    for _ in 0..((x1 - x0) * 1.2) as i64 + 4 {
        let (cx, cy) = (rng.uniform(x0, x1), rng.uniform(y0, y1));
        let cz = rng.uniform(z0 + (z1 - z0) * 0.3, z1 - 0.6);
        let r = rng.uniform(1.4, 2.2);
        lumps.push(
            sphere(1.0, cfg.seg(20))
                .scale(r * 1.3, r * 0.9, r * 0.7)
                .rotate(0.0, 0.0, rng.uniform(0.0, 180.0))
                .translate(cx, cy, cz),
        );
    }
    let hay = &union(&lumps) ^ &bx(x0 - 1.0, x1 + 1.0, y0, y1, z0, z1 + 1.2);
    // strand grooves: thin rods of random direction cut through the upper part of the mass
    let gr = cfg.pick(0.22, 0.32);
    let mut grooves: Vec<Manifold> = Vec::new();
    // resin only: too fine for FDM
    for _ in 0..if cfg.fdm { 0 } else { ((x1 - x0) * 1.6) as i64 + 4 } {
        let a = v(rng.uniform(x0, x1), rng.uniform(y0, y1), rng.uniform(z0 + (z1 - z0) * 0.45, z1 + 0.3));
        let (ang, ln) = (rng.uniform(0.0, PI), rng.uniform(2.5, 5.0));
        let dv = v(ang.cos() * ln / 2.0, ang.sin() * ln / 2.0 * 0.6, rng.uniform(-0.6, 0.6));
        grooves.push(rod(a - dv, a + dv, gr, 8));
    }
    let hay = diff(&hay, &grooves);
    let rh = cfg.r_haft(0.4);
    let mut stalks: Vec<Manifold> = Vec::new();
    for _ in 0..((x1 - x0) / 2.5) as i64 {
        let a = v(rng.uniform(x0, x1), rng.uniform(y0, y1), z1 - 0.6);
        let bvec = a + v(rng.uniform(-2.5, 2.5), rng.uniform(-1.5, 0.5), rng.uniform(0.6, 1.4));
        stalks.push(rod(a, bvec, rh, 12));
    }
    // drop crumbs and stalks cut loose
    union(
        &union(&[vec![hay], stalks].concat()).decompose().into_iter().filter(|c| c.volume() > 3.0).map(|c| c).collect::<Vec<_>>(),
    )
}

/// Wall-mounted hay rack in face-local coords (wall face at y = 0, rack toward -y): a top rail on
/// brackets, slats sloping back to the wall at the bottom (a V-shaped crib), filled with hay, and a
/// plank manger trough below to catch what falls.
fn hay_rack(cfg: &Cfg, x0: f64, x1: f64, z0: f64, z1: f64, depth: f64, rng: &mut Rng) -> Manifold {
    let rs = cfg.fdm_min(0.8, 1.1);
    let rail = bx(x0, x1, -depth - rs, -depth + rs * 0.2, z1 - rs, z1);
    let bottom = bx(x0, x1, -1.2, 0.3, z0, z0 + rs);
    let ends = [x0, x1 - rs]
        .into_iter()
        .map(|xe| prism(&[[0.3, z0], [-1.2, z0], [-depth - rs, z1], [0.3, z1]], xe, xe + rs))
        .collect::<Vec<_>>();
    let mut slats: Vec<Manifold> = Vec::new();
    let rsl = cfg.r_haft(0.45);
    for x in arange(x0 + 2.0, x1 - 1.0, 2.1) {
        slats.push(rod(v(x, -0.6, z0 + rs / 2.0), v(x, -depth - rs / 2.0, z1 - rs / 2.0), rsl, 12));
    }
    let hay_ = hay(cfg, x0 + rs, x1 - rs, -depth + 0.4, -0.1, z0 + rs + (z1 - z0) * 0.25, z1 - 0.4, rng);
    let hay_ = &hay_ ^ &prism(&[[0.3, z0], [-1.4, z0], [-depth - 0.5, z1], [-depth - 0.5, z1 + 3.0], [0.3, z1 + 3.0]], x0, x1);
    // manger: plank trough on a 45-degree wedge under the rack
    let mz = z0 - 6.5;
    let mw = cfg.fdm_min(0.8, 1.1);
    let trough = diff(
        &prism(&[[0.3, mz - 4.0], [0.3, mz + 3.0], [-4.5, mz + 3.0], [-4.5, mz], [0.3 - 0.01, mz - 4.0]], x0, x1),
        &[bx(x0 + mw, x1 - mw, -4.5 + mw, -0.0, mz + mw, mz + 4.0)],
    );
    let tr_hay = hay(cfg, x0 + mw + 0.3, x1 - mw - 0.3, -4.5 + mw, -0.3, mz + mw, mz + 2.6, rng);
    union(&[vec![rail, bottom, trough, tr_hay, hay_], ends, slats].concat())
}

/// Woven hurdle along y at x = px: a thin core panel, upright stakes that poke out at the top and
/// withies woven in and out of them in rows (alternating sides stake to stake).
fn wattle_hurdle(cfg: &Cfg, px: f64, ya: f64, yb: f64, z0: f64, z1: f64) -> Manifold {
    let cw = cfg.fdm_min(0.7, 1.0);
    let mut parts = vec![bx(px - cw / 2.0, px + cw / 2.0, ya, yb, z0, z1 - 0.6)];
    let ys = [arange(ya + 0.8, yb - 1.2, 1.8), vec![yb - 0.8]].concat();
    let (rs, rw) = (cfg.r_haft(0.55), cfg.r_haft(0.45));
    for yy in ys.iter().copied() {
        parts.push(cyl(px, yy, z0, rs, z1 - z0 + 0.6, 12));
    }
    for (row, z) in arange(z0 + 1.2, z1 - 0.8, 1.1).into_iter().enumerate() {
        for i in 0..ys.len() - 1 {
            let sg = if (i + row) % 2 == 0 { 1 } else { -1 };
            parts.push(rod(v(px + sg as f64 * 0.45, ys[i], z), v(px - sg as f64 * 0.45, ys[i + 1], z), rw, 10));
        }
    }
    union(&parts)
}

/// Standing goat, about 12 mm long and 8 mm to the back: ellipsoid body, neck, lowered head with
/// a beard and swept-back horns, a short upright tail and four legs with hooves. heading in
/// degrees (0 = facing +x); foot_z(x, y) gives the ground height under each hoof, so the legs
/// reach uneven ground and the body sits at the mean hoof height.
fn goat_figure(cfg: &Cfg, x: f64, y: f64, heading: f64, foot_z: &dyn Fn(f64, f64) -> f64) -> Manifold {
    let (c, s) = (heading.to_radians().cos(), heading.to_radians().sin());
    let feet_l = vec![[2.9, 1.0], [2.9, -1.0], [-2.9, 1.0], [-2.9, -1.0]];
    let wxy = |lx: f64, ly: f64| [x + lx * c - ly * s, y + lx * s + ly * c];
    let fz = feet_l.iter().copied().map(|f| foot_z(wxy(f[0], f[1])[0], wxy(f[0], f[1])[1])).collect::<Vec<_>>();
    let zb = fz.iter().copied().sum::<f64>() / 4.0;
    let w = |lx: f64, ly: f64, lz: f64| {
        let q = wxy(lx, ly);
        [q[0], q[1], zb + lz]
    };
    let sph = |p: [f64; 3], r: [f64; 3], seg: usize| {
        at(&sphere(1.0, cfg.seg(seg)).scale(r[0], r[1], r[2]).rotate(0.0, 0.0, heading), V3(w(p[0], p[1], p[2])))
    };
    // beard
    // tail
    let mut parts = vec![
        sph([0.0, 0.0, 6.0], [4.2, 1.9, 2.1], 32),
        rod(V3(w(3.0, 0.0, 6.9)), V3(w(4.7, 0.0, 9.3)), 1.05, 16),
        at(&sphere(1.0, cfg.seg(20)).scale(1.6, 0.85, 0.9).rotate(0.0, 30.0, heading), V3(w(5.6, 0.0, 9.3))),
        rod(V3(w(6.3, 0.0, 8.7)), V3(w(6.1, 0.0, 7.5)), cfg.pick(cfg.r_haft(0.45), 0.65), 10),
        rod(V3(w(-3.3, 0.0, 6.6)), V3(w(-4.4, 0.0, 8.1)), cfg.pick(cfg.r_haft(0.5), 0.7), 10),
    ];
    let rh = cfg.pick(cfg.r_haft(0.45), 0.65);
    // swept-back horns
    for sy in [-1.0, 1.0] {
        parts.push(rod(V3(w(5.1, sy * 0.4, 10.0)), V3(w(4.3, sy * 0.7, 11.4)), rh, 10));
        parts.push(rod(V3(w(4.3, sy * 0.7, 11.4)), V3(w(3.5, sy * 0.8, 11.1)), rh, 10));
    }
    let rl = cfg.pick(cfg.r_haft(0.65), 0.8);
    for ([lx, ly], z) in feet_l.iter().copied().zip(fz.iter().copied()) {
        let [fx, fy] = wxy(lx, ly);
        parts.push(rod(V3(w(lx * 0.95, ly * 0.9, 5.2)), v(fx, fy, z + 0.6), rl, 12));
        parts.push(cyl(fx, fy, z - 0.4, 0.75, 1.1, 16));
    }
    union(&parts)
}

/// Sloping ground plate, beveled along its front and back top edges.
fn hillside() -> Manifold {
    let h = HALF;
    let b = 0.8;
    let prof = vec![[-h, 0.0], [h, 0.0], [h, SLOPE_Z1 - b], [h - b, SLOPE_Z1], [-h + b, SLOPE_Z0], [-h, SLOPE_Z0 - b]];
    let plate = prism(&prof, -h, h);
    plate
}

/// Height of the hillside at world y (rises toward the back, +y).
fn ground_z(y: f64) -> f64 {
    let f = (y + HALF) / (2.0 * HALF);
    SLOPE_Z0 + (SLOPE_Z1 - SLOPE_Z0) * f.max(0.0).min(1.0)
}

/// Stepped foundation along a side wall (outer face at x_face, outward sign s): plinth blocks
/// whose tops step up with the hillside in 2.5 mm risers, each with a beveled top edge.
fn stepped_footing(cfg: &Cfg, x_face: f64, s: f64, y0: f64, y1: f64, step: f64) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    let mut y = y0;
    while y < y1 - 0.5 {
        let yb = (y + step).min(y1);
        let top = ((ground_z(yb) + 2.0) / 3.0).ceil() as i64 as f64 * 3.0;
        let [xa, xb] = minmax(x_face - s * 0.2, x_face + s * 3.2);
        let blk = hull(&[
            bx(xa, xb, y + 0.2, yb - 0.2, 0.0, top - 0.7),
            bx(
                (xa + (if s > 0.0 { 0.7 } else { 0.0 })).min(xb),
                (xb - (if s < 0.0 { 0.7 } else { 0.0 })).max(xa),
                y + 0.2,
                yb - 0.2,
                top - 0.01,
                top,
            ),
        ]);
        // a bed joint half way up each step block and a vertical joint, so it reads as laid stone
        let gw = cfg.pick(0.4, 0.6);
        let jx = if s > 0.0 { xb - 0.5 } else { xa - 0.5 };
        let blk = diff(
            &blk,
            &[
                bx(jx, jx + 1.0, y - 1.0, yb + 1.0, top / 2.0 - gw / 2.0, top / 2.0 + gw / 2.0),
                bx(jx, jx + 1.0, (y + yb) / 2.0 - gw / 2.0, (y + yb) / 2.0 + gw / 2.0, top / 2.0, top + 1.0),
                bx(jx, jx + 1.0, y + (yb - y) * 0.3 - gw / 2.0, y + (yb - y) * 0.3 + gw / 2.0, -1.0, top / 2.0),
            ],
        );
        out.push(blk);
        y = yb;
    }
    union(&out)
}

/// Lumpy boulder seated in the slope: a hull of a few jittered spheres, its base sunk into the ground.
fn boulder(cfg: &Cfg, x: f64, y: f64, r: f64, rng: &mut Rng, flat: f64) -> Manifold {
    let mut pts: Vec<Manifold> = Vec::new();
    for _ in 0..6 {
        let o = v(rng.normal(0.0, r * 0.35), rng.normal(0.0, r * 0.35), rng.normal(0.0, r * 0.35));
        pts.push(sphere(r * rng.uniform(0.55, 0.8), cfg.seg(20)).scale(1.0, 1.0, flat).translate(
            x + o[0],
            y + o[1],
            ground_z(y) + o[2] * flat,
        ));
    }
    let b = hull(&pts);
    &b ^ &bx(x - 3.0 * r, x + 3.0 * r, y - 3.0 * r, y + 3.0 * r, ground_z(y) - 2.5, 100.0)
}

/// Log chopping block with an axe bitten into it and split billets beside it.
fn chopping_block(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let block = cyl(x, y, z, 1.9, 3.4, cfg.seg(28));
    let rings = &cyl(x, y, z + 3.2, 1.5, 0.4, cfg.seg(28)) - &cyl(x, y, z + 3.0, 1.1, 1.0, cfg.seg(28));
    let rh = cfg.pick(cfg.r_haft(0.45), 0.7);
    let axe = vec![
        rod(v(x + 0.2, y, z + 3.5), v(x + 3.4, y + 0.4, z + 6.6), rh, 10),
        bx(x - 0.9, x + 0.9, y - 0.55, y + 0.55, z + 2.9, z + 4.4),
    ];
    let mut logs: Vec<Manifold> = Vec::new();
    for (i, [dx, dy, a]) in [[2.6, -1.4, 12.0], [2.4, 0.6, -8.0], [2.8, -0.4, 4.0]].into_iter().enumerate() {
        let h = if i < 2 { 0.0 } else { 1.1 };
        logs.push(cylinder(3.6, 0.8, 0.8, 6).rotate(0.0, 90.0, a).translate(x + dx - 1.6, y + dy, z + 0.75 + h));
    }
    union(&[vec![block, rings], axe, logs].concat())
}

/// Stave bucket with a sunken water top and a bail handle.
fn bucket(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let b = cone(x, y, z, 1.4, 1.7, 3.0, cfg.seg(24));
    let b = &b - &cyl(x, y, z + 2.6, 1.15, 1.0, cfg.seg(24));
    let hoops = [0.5, 2.2].into_iter().map(|h| cyl(x, y, z + h, 1.45 + 0.1 * h, 0.4, cfg.seg(24))).collect::<Vec<_>>();
    let rb = cfg.pick(0.45, 0.6);
    let bail = vec![
        rod(v(x - 1.6, y, z + 2.7), v(x - 1.0, y, z + 4.4), rb, 8),
        rod(v(x - 1.0, y, z + 4.4), v(x + 1.0, y, z + 4.4), rb, 8),
        rod(v(x + 1.0, y, z + 4.4), v(x + 1.6, y, z + 2.7), rb, 8),
    ];
    union(&[vec![b], hoops, bail].concat())
}

/// Goat kid: the goat figure at 0.68 scale (resin only).
fn kid(cfg: &Cfg, x: f64, y: f64, heading: f64, z: f64) -> Manifold {
    let k = 0.68;
    goat_figure(cfg, 0.0, 0.0, heading, &(|_: f64, _: f64| 0.0)).scale(k, k, k).translate(x, y, z)
}
