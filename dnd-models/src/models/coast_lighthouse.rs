//! Tall stone lighthouse, 2x2: a tapering round tower of whitewashed ashlar on a battered footing
//! over a shingle plot with rocks and lobster pots. Ground floor (keeper's arched door with its leaf,
//! an east window, flagstones, a corbelled spiral stair, oil casks, the keeper's lantern on a bracket by
//! the door, an oar against the wall and an anchor on the shingle) and a watch room that lifts off it
//! (three windows, a ladder, table and lamp), topped by a corbelled gallery with a railing.
//! The lantern room is a separate print: parapet drum, mullions with diagonal glazing bars, the lens,
//! and a conical roof with ventilator ball and vane. Pieces: tower, upper (watch room), gallery (deck
//! and railing, lifts off the watch room) and lantern.
use crate::geom::{V3, v};
use crate::kits::coast::{SH, pot_stack, shingle_plate};
use crate::kits::swamp::{barrel, coil};
use crate::kits::village::{
    CLEAR, FLOOR, G, T, arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, minmax, rod, sphere, union,
};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// tower outer radius at z = 0 and its taper (mm per mm of height)
const LH_R0: f64 = 17.0;
/// tower outer radius at z = 0 and its taper (mm per mm of height)
const LH_K: f64 = 0.075;
/// ground floor / watch room split, gallery deck underside
const LH_SPLIT: f64 = 40.0;
/// ground floor / watch room split, gallery deck underside
const LH_TOP: f64 = 80.0;
/// gallery deck thickness
const LH_DECK: f64 = 1.8;
/// radius of the hatch in the deck the lantern's plug drops into
const LH_HOLE: f64 = 7.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 255;
    let mut rng = Rng::new(seed as u64);
    let (upper, gallery) = lh_upper(cfg, &mut Rng::new((seed + 1) as u64));
    let mut pieces =
        vec![("tower", lh_tower(cfg, &mut rng)), ("upper", upper), ("gallery", gallery), ("lantern", lh_lantern(cfg))];
    make_room(&mut pieces, "tower", "upper", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn lr(z: f64) -> f64 {
    LH_R0 - LH_K * z
}

fn lf(cfg: &Cfg, z0: f64, z1: f64, dr: f64) -> Manifold {
    cone(0.0, 0.0, z0, lr(z0) + dr, lr(z1) + dr, z1 - z0, cfg.seg(128))
}

/// Face-local geometry (y = 0 on the tower's outer surface at height z, -y outward) onto the tower
/// at azimuth az (0 = front / -Y, 90 = east / +X).
fn lplace(m: &Manifold, az: f64, z: f64) -> Manifold {
    m.translate(0.0, -lr(z), 0.0).rotate(0.0, 0.0, az)
}

fn lskin(cfg: &Cfg, m: &Manifold, z0: f64, z1: f64, proud: f64) -> Manifold {
    m ^ &(&lf(cfg, z0, z1, proud) - &lf(cfg, z0 - 1.0, z1 + 1.0, -T + 0.6))
}

/// Coursed whitewashed ashlar on the tapering tower: rings standing a little proud with a vertical
/// face, split by staggered joints; `clear` lists (azimuth, zc, half-width, z_lo, z_hi) areas kept
/// free for an opening's dressing (the course is cut back on a radial wedge there).
fn lstones(cfg: &Cfg, z0: f64, z1: f64, rng: &mut Rng, clear: &[[f64; 5]]) -> Manifold {
    let g = cfg.pick(0.35, 0.6);
    let pr = cfg.choose([0.35, 0.55], [0.3, 0.5]);
    let sl = cfg.choose([6.0, 9.0], [9.0, 13.0]);
    let (mut rings, mut z) = (Vec::new(), z0);
    while z < z1 - 0.8 {
        let mut ch = rng.uniform(3.4, 3.8).min(z1 - z);
        if z1 - z - ch < 2.4 {
            ch = z1 - z;
        }
        let (za, zb) = (z + g / 2.0, z + ch - g / 2.0);
        let ring =
            &cyl(0.0, 0.0, za, lr(zb) + rng.uniform(pr[0], pr[1]), zb - za, cfg.seg(128)) - &lf(cfg, za - 1.0, zb + 1.0, -1.0);
        let r = lr(z);
        let (mut slits, mut a) = (Vec::new(), rng.uniform(0.0, 360.0));
        let a_end = a + 360.0 - (sl[0] / r).to_degrees();
        while a < a_end {
            slits.push(bx(-g / 2.0, g / 2.0, -r - 3.0, -r + 1.3, z - 1.0, z + ch + 1.0).rotate(0.0, 0.0, a));
            a += (rng.uniform(sl[0], sl[1]) / r).to_degrees();
        }
        let mut cuts = Vec::new();
        for [az, zc, hw, lo, hi] in clear.iter().copied() {
            if lo < zb && hi > za {
                let f = 40.0 / lr(zc);
                cuts.push(
                    hull(&[
                        bx(-0.05, 0.05, -0.1, 0.1, za - 1.0, zb + 1.0),
                        bx(-hw * f, hw * f, -40.0, -39.9, za - 1.0, zb + 1.0),
                    ])
                    .rotate(0.0, 0.0, az),
                );
            }
        }
        let stones = diff(&ring, &[slits, cuts].concat()).decompose();
        // FDM: drop the short end stones beside openings
        let vmin = cfg.pick(2.5, 6.0) * (zb - za);
        rings.extend({
            let mut list = Vec::new();
            for st in &stones {
                if st.volume() > vmin {
                    list.push(st.clone());
                }
            }
            list
        });
        z += ch;
    }
    union(&rings)
}

fn lopening(cfg: &Cfg, az: f64, zc: f64, w: f64, h: f64, arch: bool) -> Manifold {
    let top = zc + h / 2.0 - (if arch { w / 2.0 } else { 0.0 });
    let mut c = bx(-w / 2.0, w / 2.0, -6.0, T + 6.0, zc - h / 2.0, top);
    if arch {
        c = &c + &cyl_y(0.0, top, w / 2.0, -6.0, T + 6.0, cfg.seg(48));
    }
    lplace(&c, az, zc)
}

/// Small window on the tower: (cut, dressing with a bar, clearance tuple) in world.
fn lwindow(cfg: &Cfg, az: f64, z0: f64, w: f64, h: f64) -> (Manifold, Manifold, [f64; 5]) {
    let zc = z0 + h / 2.0;
    let cut = lopening(cfg, az, zc, w, h, false);
    let mf = cfg.min_feature().max(1.0);
    let mut dress = vec![
        bx(-w / 2.0 - 1.4, w / 2.0 + 1.4, -1.0, 3.0, z0 - 1.4, z0),
        bx(-w / 2.0 - 2.0, w / 2.0 + 2.0, -0.8, 3.0, z0 + h, z0 + h + 2.4),
    ];
    for sd in [-1.0, 1.0] {
        for (k, zz) in arange(z0, z0 + h - 0.1, 3.0).into_iter().enumerate() {
            let wide = if k % 2 == 0 { 2.0 } else { 1.3 };
            let [xa, xb] = minmax(sd * w / 2.0, sd * (w / 2.0 + wide));
            dress.push(bx(xa, xb, -0.7, 3.0, zz + 0.2, (zz + 2.8).min(z0 + h)));
        }
    }
    let dress = lskin(cfg, &lplace(&union(&dress), az, zc), z0 - 2.0, z0 + h + 3.0, 1.0);
    let bar = &lplace(&bx(-mf / 2.0, mf / 2.0, -3.0, T + 3.0, z0 - 0.5, z0 + h + 0.5), az, zc) ^ &cut;
    (cut, union(&[dress, bar]), [az, zc, w / 2.0 + 2.4, z0 - 1.6, z0 + h + 2.6])
}

/// Stone stair tread corbelled out of the tower wall at azimuth az, top at z_top: its underside
/// runs back into the wall at 45 degrees, so the spiral prints without support.
fn stair_tread(cfg: &Cfg, az: f64, z_top: f64, width: f64, depth: f64) -> Manifold {
    let ri = lr(z_top) - T;
    let t = cfg.fdm_min(1.4, 1.6);
    let top = bx(-width / 2.0, width / 2.0, -ri - 0.8, -ri + depth, z_top - t, z_top);
    let foot = bx(-width / 2.0, width / 2.0, -ri - 0.8, -ri + 0.1, z_top - t - depth, z_top - t - depth + 0.01);
    hull(&[top, foot]).rotate(0.0, 0.0, az)
}

/// Ground floor: shingle plate with rocks, battered footing, tower walls with the arched keeper's
/// door and an east window, flagstone floor, door leaf, a corbelled spiral stair, oil casks and a coil.
fn lh_tower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zt = LH_SPLIT;
    let s = &lf(cfg, 0.0, zt, 0.0) - &lf(cfg, FLOOR, zt + 1.0, -T);
    let foot = hull(&[cyl(0.0, 0.0, 0.0, LH_R0 + 1.2, 2.0, cfg.seg(128)), cyl(0.0, 0.0, 2.0, lr(3.2) + 0.01, 1.2, cfg.seg(128))]);
    let fg = cfg.pick(0.17, 0.3);
    let foot = diff(
        &foot,
        &arange(5.0, 365.0, 360.0 / 28.0)
            .into_iter()
            .map(|a| bx(-fg, fg, -LH_R0 - 3.0, -LH_R0 + 2.0, -1.0, 2.0).rotate(0.0, 0.0, a))
            .collect::<Vec<_>>(),
    );
    let (dw, dh) = (12.0, 31.0);
    let zc = FLOOR + dh / 2.0;
    let door_cut = lopening(cfg, 0.0, zc, dw, dh, true);
    let at_ = FLOOR + dh - dw / 2.0;
    let mut dress = Vec::new();
    for sd in [-1.0, 1.0] {
        for (k, zz) in arange(FLOOR, at_, 3.4).into_iter().enumerate() {
            let wide = if k % 2 == 0 { 2.6 } else { 1.6 };
            let [xa, xb] = minmax(sd * dw / 2.0, sd * (dw / 2.0 + wide));
            dress.push(bx(xa, xb, -0.8, 3.0, zz + 0.2, (zz + 3.2).min(at_)));
        }
    }
    let vr = diff(
        &cyl_y(0.0, at_, dw / 2.0 + 2.6, -0.8, 3.0, cfg.seg(48)),
        &[cyl_y(0.0, at_, dw / 2.0, -2.0, 4.0, cfg.seg(48)), bx(-20.0, 20.0, -2.0, 4.0, at_ - 20.0, at_)],
    );
    let vj = arange(-67.5, 70.0, 22.5)
        .into_iter()
        .map(|a| bx(-0.17, 0.17, -2.0, 4.0, 0.0, dw).rotate(0.0, a, 0.0).translate(0.0, 0.0, at_))
        .collect::<Vec<_>>();
    dress.push(diff(&vr, &vj));
    dress.push(bx(-1.3, 1.3, -1.3, 3.0, at_ + dw / 2.0 - 0.4, at_ + dw / 2.0 + 3.0));
    let dress = lskin(cfg, &lplace(&union(&dress), 0.0, zc), 0.0, zt, 1.4);
    let door_clear = [0.0, zc, dw / 2.0 + 3.0, 0.0, at_ + dw / 2.0 + 3.2];
    let step = bx(-dw / 2.0 - 1.0, dw / 2.0 + 1.0, -lr(0.0) - 3.4, -lr(0.0) + 1.0, 0.0, FLOOR - 0.2);
    let (w_cut, w_dress, w_clear) = lwindow(cfg, 90.0, 19.0, 5.0, 8.0);
    let stones = lstones(cfg, 3.2, zt, rng, &[door_clear, w_clear]);
    let body = union(&[diff(&union(&[s, foot, stones]), &[door_cut, w_cut]), dress, w_dress, step]);
    let ri = lr(FLOOR) - T;
    let mut flags = Vec::new();
    for y in arange(-ri + 4.6, ri, 4.6) {
        flags.push(bx(-ri, ri, y - 0.2, y + 0.2, FLOOR - 0.3, FLOOR + 0.1));
        flags.extend(
            arange(-ri + rng.uniform(1.0, 4.6), ri, 4.6)
                .into_iter()
                .map(|x| bx(x - 0.2, x + 0.2, y - 4.6, y, FLOOR - 0.3, FLOOR + 0.1)),
        );
    }
    let body = &body - &(&union(&flags) ^ &cyl(0.0, 0.0, -1.0, ri - 0.05, 5.0, cfg.seg(96)));
    let xh = -dw / 2.0;
    let y_h = -((lr(zc) - T).powi(2) - xh * xh).max(0.0).sqrt() - 0.3;
    let body = &body + &wm_door_leaf(cfg, y_h, FLOOR, dw, dh);
    // spiral stair: treads climbing clockwise seen from above, from beside the door to the split
    let rise = 2.6;
    let treads = (0..((zt - FLOOR - 1.0) / rise).floor() as i64)
        .map(|k| stair_tread(cfg, -(45.0 + 24.0 * k as f64), FLOOR + rise * (k + 1) as f64, 5.2, 6.0))
        .collect::<Vec<_>>();
    let casks = vec![
        barrel(cfg, 6.5, 3.5, FLOOR - 0.2, 2.4, 6.0),
        barrel(cfg, 9.5, -1.0, FLOOR - 0.2, 2.4, 6.0),
        barrel(cfg, 7.8, 1.2, FLOOR + 5.7, 2.2, 5.4),
    ];
    let coil_ = coil(cfg, -3.0, 6.0, FLOOR - 0.1, 3.0, 3);
    // plate: shingle and a few rounded rocks
    let mut rocks = Vec::new();
    for V3([x, y, r]) in [v(-19.0, -18.0, 3.4), v(-21.0, 14.0, 2.8), v(19.5, 17.5, 3.6), v(20.5, -19.0, 2.6)] {
        rocks.push(sphere(1.0, cfg.seg(24)).scale(r, r * 0.8, r * 0.6).rotate(0.0, 0.0, rng.uniform(0.0, 180.0)).translate(
            x,
            y,
            SH - 0.3,
        ));
    }
    let rocks = &union(&rocks) ^ &bx(-G + 0.4, G - 0.4, -G + 0.4, G - 0.4, 0.0, 20.0);
    let pots = pot_stack(cfg, 15.5, -13.0, -40.0, 2.0);
    let keep = union(&[
        cyl(0.0, 0.0, -1.0, LH_R0 + 2.0, 50.0, cfg.seg(64)),
        rocks.clone(),
        pots.clone(),
        bx(-dw / 2.0 - 2.0, dw / 2.0 + 2.0, -LH_R0 - 5.0, -LH_R0, -1.0, 20.0),
    ]);
    let plate = shingle_plate(cfg, G - 0.2, G - 0.2, rng, &keep, None);
    let extra = lh_dressing(cfg);
    // the corbel of the lowest stair tread would reach through the plate: keep the underside flat
    &union(&[vec![plate, body, rocks, pots, coil_, extra], treads, casks].concat()) ^ &bx(-G, G, -G, G, 0.0, 200.0)
}

/// Detail pass: the keeper's lantern on an iron bracket beside the door, an oar leaning against the
/// tower, and a small anchor lying on the shingle.
fn lh_dressing(cfg: &Cfg) -> Manifold {
    let mut parts = Vec::new();
    // wall lantern right of the door: a wall plate, a scrolled arm and a hooded lantern hanging from it
    let zl = FLOOR + 24.0;
    let xl = 9.6;
    let yl = -(lr(zl).powi(2) - xl * xl).sqrt();
    let nrm = v(xl, yl, 0.0) / xl.hypot(yl);
    // wall plate
    parts.push(
        bx(-0.9, 0.9, -0.6, 0.4, -1.6, 1.6).rotate(0.0, 0.0, nrm[1].atan2(nrm[0]).to_degrees() + 90.0).translate(xl, yl, zl),
    );
    let tip = v(xl, yl, zl) + nrm * 3.6 + v(0.0, 0.0, 0.6);
    let ar = cfg.pick(0.4, 0.5);
    // arm
    parts.push(rod(v(xl, yl, zl + 0.4), tip, ar, cfg.seg(24)));
    // brace
    parts.push(rod(v(xl, yl, zl - 1.4), v(xl, yl, zl) + nrm * 2.2 + v(0.0, 0.0, 0.4), ar, cfg.seg(24)));
    let lc = tip + v(0.0, 0.0, -3.4);
    // hanger
    parts.push(rod(tip, lc + v(0.0, 0.0, 1.6), ar, cfg.seg(24)));
    // glazed body
    parts.push(cyl(lc[0], lc[1], lc[2] - 1.4, 1.1, 2.6, cfg.seg(8)));
    // hood
    parts.push(cone(lc[0], lc[1], lc[2] + 1.2, 1.4, 0.4, 0.9, cfg.seg(8)));
    // base
    parts.push(cyl(lc[0], lc[1], lc[2] - 1.8, 1.3, 0.5, cfg.seg(8)));
    // an oar leaning against the tower on the left of the door
    let ob = v(-12.6, -15.2, SH - 0.1);
    let ot = v(-9.2, -11.4, SH + 21.0);
    let od = (ot - ob) / (ot - ob).len();
    parts.push(rod(ob + od * 5.0, ot, cfg.pick(0.55, 0.6), cfg.seg(24)));
    let blade = bx(-1.3, 1.3, -cfg.pick(0.35, 0.5), cfg.pick(0.35, 0.5), 0.0, 6.0);
    let yaw = od[1].atan2(od[0]).to_degrees();
    let tilt = od[2].acos().to_degrees();
    parts.push(at(&blade.rotate(0.0, tilt, yaw), ob));
    // a small anchor lying flat on the shingle at the front left
    let ac = v(-16.5, -5.5, SH + 0.5);
    let th = (-35.0_f64).to_radians();
    let u = v(th.cos(), th.sin(), 0.0);
    let v_ = v(-u[1], u[0], 0.0);
    let sr = 0.6;
    // shank
    parts.push(rod(ac - u * 4.0, ac + u * 4.0, sr, cfg.seg(24)));
    // stock
    parts.push(rod(ac + u * 3.2 - v_ * 2.6, ac + u * 3.2 + v_ * 2.6, sr * 0.9, cfg.seg(24)));
    // ring
    let rc = ac + u * 4.6;
    parts.push(&cyl(rc[0], rc[1], ac[2] - 0.5, 1.0, 1.0, cfg.seg(16)) - &cyl(rc[0], rc[1], ac[2] - 1.0, 0.45, 3.0, cfg.seg(16)));
    for sd in [-1.0, 1.0] {
        let a0 = ac - u * 4.0;
        let a1 = a0 + u * 1.2 + v_ * sd * 2.4;
        let a2 = a1 + u * 1.6 + v_ * sd * 0.6;
        parts.extend([rod(a0, a1, sr, cfg.seg(24)), rod(a1, a2, sr * 0.85, cfg.seg(24)), at(&sphere(sr, cfg.seg(12)), a1)]);
        // fluke
        parts.push(hull(&[at(&sphere(0.5, cfg.seg(10)), a2), at(&sphere(0.5, cfg.seg(10)), a2 - u * 1.4 + v_ * sd * 0.3)]));
    }
    union(&parts)
}

/// Watch room and gallery, returned as (upper, gallery). Watch room: walls from the split to the
/// gallery seat, floor slab with a locating lip and a trap over the stair head, three windows, a ladder,
/// a table and stool. Gallery: corbelled deck with its railing and the hatch the lantern drops into.
fn lh_upper(cfg: &Cfg, rng: &mut Rng) -> (Manifold, Manifold) {
    let (z0, zt) = (LH_SPLIT, LH_TOP);
    let zf = z0 + FLOOR;
    // watch room wall top: the gallery piece seats here
    let zs = zt - 5.5;
    let s = &lf(cfg, z0, zs, 0.0) - &lf(cfg, zf, zs + 1.0, -T);
    let ri0 = lr(z0) - T - CLEAR;
    let lip = &cyl(0.0, 0.0, z0 - 3.0, ri0, 3.01, cfg.seg(96)) - &cyl(0.0, 0.0, z0 - 4.0, ri0 - 1.6, 5.0, cfg.seg(96));
    // trap over the head of the stair (the last tread ends at about azimuth -333)
    // trap over the head of the stair; a radial wedge, so it leaves no sliver of the lip at its sides
    let rt = lr(zf) - T;
    let trap = (&(&bx(-3.6, 3.6, -rt - 0.5, -rt + 7.0, zf - 4.0, zf + 1.0)
        + &hull(&[bx(-0.05, 0.05, -0.1, 0.1, z0 - 4.0, zf - 3.9), bx(-6.0, 6.0, -rt - 2.0, -rt - 1.9, z0 - 4.0, zf - 3.9)]))
        ^ &bx(-20.0, 20.0, -rt - 2.0, -rt + 7.0, z0 - 4.0, zf + 1.0))
        .rotate(0.0, 0.0, -350.0);
    let wins = vec![lwindow(cfg, 180.0, 50.0, 5.0, 8.0), lwindow(cfg, 300.0, 62.0, 4.5, 7.0), lwindow(cfg, 40.0, 56.0, 4.5, 7.0)];
    let stones = lstones(cfg, z0 - cfg.pick(0.17, 0.3), zs, rng, &wins.iter().cloned().map(|w| w.2).collect::<Vec<_>>());
    let body =
        diff(&union(&[s, stones, lip]), &[vec![trap], wins.iter().cloned().map(|w| w.0.clone()).collect::<Vec<_>>()].concat());
    let body = union(&[vec![body.clone()], wins.iter().cloned().map(|w| w.1.clone()).collect::<Vec<_>>()].concat());
    let ri = lr(zf) - T;
    let fb = union(
        &arange(-ri + 2.8, ri, 2.8).into_iter().map(|y| bx(-ri, ri, y - 0.15, y + 0.15, zf - 0.3, zf + 0.1)).collect::<Vec<_>>(),
    );
    let body = &body - &(&fb ^ &cyl(0.0, 0.0, zf - 1.0, ri - 0.05, 2.0, cfg.seg(96)));
    // gallery (separate print): corbel ring with a steeper-than-45-degree underside, deck slab, hatch,
    // railing; inside, a 45-degree cone up to the hatch (no flat ceiling) and a locating lip below
    let rd = lr(zt) + 5.0;
    let ri_s = lr(zs) - T;
    let corbel = hull(&[cyl(0.0, 0.0, zs, lr(zs), 0.01, cfg.seg(128)), cyl(0.0, 0.0, zt, rd, LH_DECK, cfg.seg(128))]);
    let corbel = &corbel
        - &union(&[
            cone(0.0, 0.0, zs - 0.01, ri_s, LH_HOLE, ri_s - LH_HOLE + 0.01, cfg.seg(96)),
            cyl(0.0, 0.0, zs + ri_s - LH_HOLE, LH_HOLE, zt - zs, cfg.seg(96)),
        ]);
    let rl = ri_s - CLEAR;
    // the lip runs 1 mm up into the ceiling cone so it joins the gallery
    let glip = &cyl(0.0, 0.0, zs - 3.0, rl, 4.0, cfg.seg(96)) - &cyl(0.0, 0.0, zs - 4.0, rl - 1.6, 6.0, cfg.seg(96));
    let corbel = diff(
        &corbel,
        &arange(0.0, 360.0, 20.0)
            .into_iter()
            .map(|a| bx(-0.2, 0.2, -rd - 1.0, -rd + 4.5, zs + 0.6, zt + 0.6).rotate(0.0, 0.0, a))
            .collect::<Vec<_>>(),
    );
    let hatch = hull(&[
        cyl(0.0, 0.0, zt - 0.01, LH_HOLE, 0.01, cfg.seg(96)),
        cyl(0.0, 0.0, zt + LH_DECK, LH_HOLE + LH_DECK, 0.01, cfg.seg(96)),
    ]);
    let deck_j = arange(10.0, 370.0, 30.0)
        .into_iter()
        .map(|a| bx(-0.17, 0.17, -rd - 1.0, -LH_HOLE - LH_DECK, zt + LH_DECK - 0.3, zt + LH_DECK + 1.0).rotate(0.0, 0.0, a))
        .collect::<Vec<_>>();
    let zd = zt + LH_DECK;
    let rr = rd - 1.0;
    let rp = cfg.r_haft(0.5);
    // kerb
    let mut rail = vec![
        &cyl(0.0, 0.0, zd - 0.1, rd, cfg.fdm_min(0.6, 1.0), cfg.seg(128)) - &cyl(0.0, 0.0, zd - 1.0, rd - 1.6, 3.0, cfg.seg(128)),
    ];
    for a in arange(0.0, 360.0, 360.0 / 20.0) {
        rail.push(cyl(0.0, 0.0, zd - 0.1, rp, 6.8, 12).translate(0.0, -rr, 0.0).rotate(0.0, 0.0, a));
    }
    let rt_ = cfg.fdm_min(0.9, 1.1);
    for [zr, hgt] in [[zd + 6.0, rt_ + 0.3], [zd + 3.2, rt_]] {
        rail.push(
            &cyl(0.0, 0.0, zr, rr + rt_ / 2.0 + 0.1, hgt, cfg.seg(128))
                - &cyl(0.0, 0.0, zr - 1.0, rr - rt_ / 2.0 - 0.1, hgt + 2.0, cfg.seg(128)),
        );
    }
    let deck = diff(&union(&[corbel, glip]), &[vec![hatch], deck_j].concat());
    // ladder to the hatch, table, stool and a lamp-oil can
    let mut lad = Vec::new();
    let lr_ = cfg.r_haft(0.55);
    for x in [-2.4, 2.4] {
        lad.push(rod(v(x, 4.5, zf - 0.2), v(x, lr(zf + 24.0) - T - 0.4, zf + 24.0), lr_, cfg.seg(12)));
    }
    for zz in arange(zf + 3.0, zf + 22.5, 3.2) {
        let f = (zz - zf) / 24.0;
        let yy = 4.5 + f * (lr(zf + 24.0) - T - 0.4 - 4.5);
        lad.push(rod(v(-2.4, yy, zz), v(2.4, yy, zz), cfg.r_haft(0.45), cfg.seg(12)));
    }
    // against the west wall
    let lad = lad.iter().map(|m| m.rotate(0.0, 0.0, 90.0)).collect::<Vec<_>>();
    let tt = cfg.fdm_min(1.2, 1.4);
    // lamp on the table
    let furn = vec![
        cyl(2.5, -4.0, zf + 8.0 - tt, 3.6, tt, cfg.seg(32)),
        cyl(2.5, -4.0, zf - 0.1, 0.9, 8.0, 16),
        cyl(2.5, -4.0, zf - 0.1, 2.2, cfg.fdm_min(0.9, 1.3), 16),
        cyl(-2.5, -6.5, zf - 0.1, 1.8, 5.0, cfg.seg(24)),
        cyl(5.5, 3.0, zf - 0.1, 1.6, 4.0, cfg.seg(24)),
        cyl(5.5, 3.0, zf + 3.9, 0.6, 1.4, 12),
        cyl(2.0, -3.5, zf + 8.0, 1.0, 1.8, 16),
        cyl(2.0, -3.5, zf + 9.8, 0.6, 1.0, 16),
    ];
    (union(&[vec![body], lad, furn].concat()), union(&[vec![deck], rail].concat()))
}

/// Lantern room (separate print): a plug with 45-degree flanks that seats in the deck hatch over a
/// locating ring, a low iron parapet drum, eight mullions with diagonal glazing bars across every
/// pane, the lens on its pedestal, and a 45-degree conical roof with a ventilator ball and vane.
fn lh_lantern(cfg: &Cfg) -> Manifold {
    let zb = LH_TOP;
    let zd = zb + LH_DECK;
    let rp = LH_HOLE - CLEAR;
    let seg = cfg.seg(96);
    let plug = hull(&[cyl(0.0, 0.0, zb, rp, 0.01, seg), cyl(0.0, 0.0, zd + 0.7, rp + LH_DECK + 0.7, 0.01, seg)]);
    let floor = cyl(0.0, 0.0, zd + 0.7, 9.6, 1.2, seg);
    let plug = union(&[
        plug.clone(),
        hull(&[
            cyl(0.0, 0.0, zd + 0.7, rp + LH_DECK + 0.7, 0.01, seg),
            cyl(0.0, 0.0, zd + 0.7 + (9.6 - rp - LH_DECK - 0.7), 9.6, 0.01, seg),
        ]),
        floor,
    ]);
    let lip = &cyl(0.0, 0.0, zb - 2.5, rp, 2.51, seg) - &cyl(0.0, 0.0, zb - 3.0, rp - 1.6, 4.0, seg);
    let zf = zd + 0.7 + (9.6 - rp - LH_DECK - 0.7);
    let zf = zf.max(zd + 1.9);
    let drum_h = 4.0;
    let drum = &cyl(0.0, 0.0, zf - 0.1, 9.3, drum_h + 0.1, seg) - &cyl(0.0, 0.0, zf, 9.3 - T, drum_h + 1.0, seg);
    let drum = diff(
        &drum,
        &arange(22.5, 382.0, 45.0)
            .into_iter()
            .map(|a| bx(-0.17, 0.17, -10.0, -8.6, zf + 0.6, zf + drum_h + 1.0).rotate(0.0, 0.0, a))
            .collect::<Vec<_>>(),
    );
    let (zg0, zg1) = (zf + drum_h, zf + drum_h + 11.0);
    let rm = 8.4;
    let mw = cfg.fdm_min(1.0, 1.2);
    let mut mull = Vec::new();
    let mut bars = Vec::new();
    let rb = if cfg.fdm { cfg.r_haft(0.4) } else { 0.4 };
    let mut pts = Vec::new();
    for k in 0..8 {
        let a = (45.0 * k as f64).to_radians();
        pts.push([rm * a.sin(), -rm * a.cos()]);
        mull.push(bx(-mw / 2.0, mw / 2.0, -rm - mw / 2.0, -rm + mw / 2.0, zg0 - 0.2, zg1 + 0.2).rotate(
            0.0,
            0.0,
            45.0 * k as f64,
        ));
    }
    for k in 0..8 {
        let [xa, ya] = pts[k as usize];
        let [xb, yb] = pts[((k + 1) % 8) as usize];
        bars.push(rod(v(xa, ya, zg0), v(xb, yb, zg1), rb, cfg.seg(10)));
        bars.push(rod(v(xb, yb, zg0), v(xa, ya, zg1), rb, cfg.seg(10)));
    }
    let ent = &cyl(0.0, 0.0, zg1, 9.4, 1.6, seg) - &cyl(0.0, 0.0, zg1 - 1.0, rm - mw / 2.0 - 0.4, 4.0, seg);
    // roof: 45-degree flare off the entablature, then a 45-degree cone; hollow cone underside
    let zr = zg1 + 1.6;
    let (rr0, rr1) = (10.6, 1.6);
    let roof = union(&[
        hull(&[cyl(0.0, 0.0, zr - 0.01, 9.4, 0.01, seg), cyl(0.0, 0.0, zr + 1.2, rr0, 0.4, seg)]),
        cone(0.0, 0.0, zr + 1.6, rr0, rr1, rr0 - rr1, seg),
    ]);
    let roof = &roof - &cone(0.0, 0.0, zr - 0.02, rm - mw / 2.0 - 0.4, 0.01, rm - mw / 2.0 - 0.4, seg);
    let rw = cfg.fdm_min(0.6, 1.0) / 2.0;
    let rib_band = &cone(0.0, 0.0, zr + 1.6, rr0 + 0.4, rr1 + 0.4, rr0 - rr1 + 0.4, seg)
        - &cone(0.0, 0.0, zr + 1.5, rr0 - 0.05, rr1 - 0.05, rr0 - rr1 + 0.1, seg);
    let ribs = arange(0.0, 360.0, 45.0)
        .into_iter()
        .map(|a| &bx(-rw, rw, -rr0 + 0.6, -rr1 - 1.0, zr + 2.2, zr + 1.6 + rr0 - rr1 - 1.0).rotate(0.0, 0.0, a) ^ &rib_band)
        .collect::<Vec<_>>();
    let zt = zr + 1.6 + rr0 - rr1;
    let ball = sphere(2.2, cfg.seg(32)).translate(0.0, 0.0, zt + 1.8);
    let spike = cyl(0.0, 0.0, zt + 3.6, cfg.pick(0.5, 0.6), 4.6, 12);
    let vt = cfg.fdm_min(0.6, 1.0);
    let vane =
        hull(&[bx(-3.0, -2.2, -vt / 2.0, vt / 2.0, zt + 6.0, zt + 7.6), bx(1.6, 2.5, -vt / 2.0, vt / 2.0, zt + 6.4, zt + 7.2)]);
    let vane = union(&[vane.clone(), bx(1.8, 3.2, -vt / 2.0, vt / 2.0, zt + 5.8, zt + 7.8)]);
    // lens: pedestal, a cylinder ringed with prism bands, domed top
    let ped = &cyl(0.0, 0.0, zf - 0.1, 1.6, 2.6, 24)
        + &hull(&[cyl(0.0, 0.0, zf + 2.4, 1.6, 0.01, 24), cyl(0.0, 0.0, zf + 4.0, 3.2, 0.01, seg)]);
    let lens = cyl(0.0, 0.0, zf + 4.0, 3.2, 6.8, seg);
    let bands = arange(zf + 4.3, zf + 10.0, 1.3)
        .into_iter()
        .map(|z| {
            hull(&[
                cyl(0.0, 0.0, z, 3.2, 0.01, seg),
                cyl(0.0, 0.0, z + 0.45, 3.65, 0.3, seg),
                cyl(0.0, 0.0, z + 1.2, 3.2, 0.01, seg),
            ])
        })
        .collect::<Vec<_>>();
    let dome = sphere(3.2, seg).scale(1.0, 1.0, 0.6).translate(0.0, 0.0, zf + 10.8);
    union(&[vec![plug, lip, drum, ent, roof, ball, spike, vane, ped, lens, dome], mull, bars, ribs, bands].concat())
}

/// Arch-topped plank door swung 90 degrees into the tower against the left jamb (world).
/// Planks show on its +X face; two ledges and a ring handle.
fn wm_door_leaf(cfg: &Cfg, y_h: f64, z0: f64, w: f64, h: f64) -> Manifold {
    let th = cfg.pick(1.2, 1.4);
    let x1 = -w / 2.0 + th;
    let top = z0 + h - w / 2.0 - 0.3;
    let shape = &bx(-w / 2.0, x1, y_h, y_h + w - 0.3, z0, top)
        + &cyl_x(y_h + (w - 0.3) / 2.0, top, (w - 0.3) / 2.0, -w / 2.0, x1, cfg.seg(48));
    let grooves = arange(y_h + 2.6, y_h + w - 1.0, 2.6)
        .into_iter()
        .map(|y| bx(x1 - 0.3, x1 + 0.1, y - 0.17, y + 0.17, z0 - 1.0, z0 + h + 1.0))
        .collect::<Vec<_>>();
    let leaf = diff(&shape, &grooves);
    let lt = cfg.fdm_min(1.1, 1.2);
    let ledges = [z0 + 4.0, z0 + 20.0]
        .into_iter()
        .map(|zz| bx(x1 - 0.1, x1 + cfg.pick(0.7, 1.0), y_h + 0.4, y_h + w - 0.8, zz, zz + lt))
        .collect::<Vec<_>>();
    let ring = cyl_x(y_h + w - 2.4, z0 + h * 0.45, 0.8, x1, x1 + 1.4, 16);
    union(&[vec![leaf, ring], ledges].concat())
}
