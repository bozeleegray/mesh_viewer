//! Tower windmill: a tapered fieldstone tower in two pieces (ground floor with the door, and the
//! millstone floor that lifts off it), a boat-shaped cap that turns on the curb with a fantail at
//! its back, and four lattice sails on a hub that slides onto the cap's peg. Detail pass: a sack hoist
//! (beam under a hood, pulley block, rope and a hauled sack) on the east side of the millstone floor,
//! and a carved date stone over the door (resin only).
use crate::geom::{linspace, v};
use crate::kits::village::{
    CLEAR, FLOOR, T, arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, make_room, minmax, rod, sphere, union,
};
use crate::kits::village_walls::{floor_flags, planks};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// tower outer radius at z = 0 and its taper (mm per mm of height)
const WM_R0: f64 = 18.5;
/// tower outer radius at z = 0 and its taper (mm per mm of height)
const WM_K: f64 = 0.07;
/// ground floor / millstone floor split, stone top
const WM_SPLIT: f64 = 38.0;
/// ground floor / millstone floor split, stone top
const WM_TOP: f64 = 64.0;
/// timber curb ring on the stone top; the cap turns on it
const WM_CURB: f64 = 1.6;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 151;
    let mut rng = Rng::new(seed as u64);
    let mut lower = wm_tower_lower(cfg, &mut rng);
    // FDM keeps the tower as it was: the date stone's sampled area tips its thin fraction over 1%
    if !cfg.fdm {
        lower = &lower + &wm_date_stone(FLOOR + 31.0 + 4.2);
    }
    let upper = &wm_tower_upper(cfg, &mut Rng::new((seed + 1) as u64)) + &wm_sack_hoist(cfg, 0.0, 59.0);
    let (cap, zc, y_hub, rp) = wm_cap(cfg);
    let sails = wm_sails(cfg, zc, y_hub, rp);
    let mut pieces = vec![("tower", lower), ("upper", upper), ("cap", cap), ("sails", sails)];
    make_room(&mut pieces, "tower", "upper", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

fn wm_r(z: f64) -> f64 {
    WM_R0 - WM_K * z
}

fn frustum(cfg: &Cfg, z0: f64, z1: f64, dr: f64) -> Manifold {
    cone(0.0, 0.0, z0, wm_r(z0) + dr, wm_r(z1) + dr, z1 - z0, cfg.seg(128))
}

/// Face-local geometry (y = 0 on the tower's outer surface at height z, -y outwards) onto the
/// tower at azimuth az (0 = front / -Y, 90 = east / +X).
fn wm_place(m: &Manifold, az: f64, z: f64) -> Manifold {
    m.translate(0.0, -wm_r(z), 0.0).rotate(0.0, 0.0, az)
}

/// Clip face-local dressing (placed) to a skin from the wall's inner half out to `proud` beyond
/// the outer surface, so flat dressing follows the curved wall.
fn wm_skin(cfg: &Cfg, m: &Manifold, z0: f64, z1: f64, proud: f64) -> Manifold {
    m ^ &(&frustum(cfg, z0, z1, proud) - &frustum(cfg, z0 - 1.0, z1 + 1.0, -T + 0.6))
}

/// Coursed fieldstone on the tapered tower: each course is a ring with a vertical face standing
/// 0.4-0.65 mm (FDM 0.8-1.1 mm) proud at its top (a little more at its foot, where the tower is wider),
/// split by staggered vertical joints. `clear` lists (azimuth, zc, half-width, z_lo, z_hi) areas kept
/// free for an opening's dressing; a course that overlaps one is cut away over its whole height
/// there, so no sliver of a course is left above or below the dressing.
fn round_stones(cfg: &Cfg, z0: f64, z1: f64, rng: &mut Rng, clear: &[[f64; 5]]) -> Manifold {
    let g = cfg.pick(0.35, 0.6);
    let pr = cfg.choose([0.4, 0.65], [0.3, 0.5]);
    // stone lengths (FDM: longer stones, fewer joints)
    let sl = cfg.choose([5.0, 8.0], [9.0, 13.0]);
    let (mut rings, mut z) = (Vec::new(), z0);
    while z < z1 - 0.8 {
        let mut ch = rng.uniform(3.6, 4.4).min(z1 - z);
        if z1 - z - ch < 2.4 {
            ch = z1 - z;
        }
        let (za, zb) = (z + g / 2.0, z + ch - g / 2.0);
        // vertical outer face (a tapered face would leave a knife edge at the course's foot)
        let ring = &cyl(0.0, 0.0, za, wm_r(zb) + rng.uniform(pr[0], pr[1]), zb - za, cfg.seg(128))
            - &frustum(cfg, za - 1.0, zb + 1.0, -1.0);
        let r = wm_r(z);
        let (mut slits, mut a) = (Vec::new(), rng.uniform(0.0, 360.0));
        // the last stone of the course is a full stone too
        let a_end = a + 360.0 - (sl[0] / r).to_degrees();
        while a < a_end {
            slits.push(bx(-g / 2.0, g / 2.0, -r - 3.0, -r + 1.3, z - 1.0, z + ch + 1.0).rotate(0.0, 0.0, a));
            a += (rng.uniform(sl[0], sl[1]) / r).to_degrees();
        }
        let mut cuts = Vec::new();
        // a radial wedge, so no shell of a stone is left at its sides
        for [az, zc, hw, lo, hi] in clear.iter().copied() {
            if lo < zb && hi > za {
                let f = 40.0 / wm_r(zc);
                cuts.push(
                    hull(&[
                        bx(-0.05, 0.05, -0.1, 0.1, za - 1.0, zb + 1.0),
                        bx(-hw * f, hw * f, -40.0, -39.9, za - 1.0, zb + 1.0),
                    ])
                    .rotate(0.0, 0.0, az),
                );
            }
        }
        // the joints cut right through each course, so every stone is its own body: drop the
        // slivers left where a course meets an opening's clearance
        let stones = diff(&ring, &[slits, cuts].concat()).decompose();
        rings.extend({
            let mut list = Vec::new();
            for s in &stones {
                if s.volume() > 2.5 * (zb - za) {
                    list.push(s.clone());
                }
            }
            list
        });
        z += ch;
    }
    union(&rings)
}

/// Through-cut for an opening on the tower (world), centered on height zc.
fn wm_opening(cfg: &Cfg, az: f64, zc: f64, w: f64, h: f64, arch: bool) -> Manifold {
    let top = zc + h / 2.0 - (if arch { w / 2.0 } else { 0.0 });
    let mut c = bx(-w / 2.0, w / 2.0, -6.0, T + 6.0, zc - h / 2.0, top);
    if arch {
        c = &c + &cyl_y(0.0, top, w / 2.0, -6.0, T + 6.0, cfg.seg(48));
    }
    wm_place(&c, az, zc)
}

/// Small window: cut, plus a stone sill, lintel and jamb blocks and a single bar, in world.
fn wm_window(cfg: &Cfg, az: f64, z0: f64, w: f64, h: f64) -> (Manifold, Manifold, [f64; 5]) {
    let zc = z0 + h / 2.0;
    let cut = wm_opening(cfg, az, zc, w, h, false);
    let mf = cfg.min_feature().max(1.0);
    // sill
    // lintel
    let mut dress = vec![
        bx(-w / 2.0 - 1.4, w / 2.0 + 1.4, -1.0, 3.0, z0 - 1.4, z0),
        bx(-w / 2.0 - 2.0, w / 2.0 + 2.0, -0.8, 3.0, z0 + h, z0 + h + 2.4),
    ];
    for s in [-1.0, 1.0] {
        for (k, zz) in arange(z0, z0 + h - 0.1, 3.0).into_iter().enumerate() {
            let wide = if k % 2 == 0 { 2.0 } else { 1.3 };
            let [xa, xb] = minmax(s * w / 2.0, s * (w / 2.0 + wide));
            dress.push(bx(xa, xb, -0.7, 3.0, zz + 0.2, (zz + 2.8).min(z0 + h)));
        }
    }
    let dress = wm_skin(cfg, &wm_place(&union(&dress), az, zc), z0 - 2.0, z0 + h + 3.0, 1.0);
    let bar = &wm_place(&bx(-mf / 2.0, mf / 2.0, -3.0, T + 3.0, z0 - 0.5, z0 + h + 0.5), az, zc) ^ &cut;
    (cut, union(&[dress, bar]), [az, zc, w / 2.0 + 2.4, z0 - 1.6, z0 + h + 2.6])
}

/// Grain sack: a squat rounded body with a tied neck (standing) or a fat roll (lying).
fn wm_sack(cfg: &Cfg, x: f64, y: f64, z: f64, lying: bool, ang: f64) -> Manifold {
    let m;
    if lying {
        let body = sphere(1.0, cfg.seg(32)).scale(3.6, 2.3, 1.9).translate(0.0, 0.0, 1.6);
        let body = &body ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 9.0);
        let tie = cyl_x(0.0, 1.6, 1.0, 3.2, 4.6, 16);
        m = union(&[body.clone(), tie]);
    } else {
        let body = sphere(1.0, cfg.seg(32)).scale(2.5, 2.2, 3.1).translate(0.0, 0.0, 2.6);
        let body = &body ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 9.0);
        let neck = &cyl(0.0, 0.0, 4.8, 1.0, 1.8, 16) + &cyl(0.0, 0.0, 6.4, 1.35, 0.6, 16);
        m = union(&[body, neck]);
    }
    m.rotate(0.0, 0.0, ang).translate(x, y, z)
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

/// Ground (meal) floor of the tower: walls, door, east window, flagstone floor, ladder, sacks.
fn wm_tower_lower(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zt = WM_SPLIT;
    let s = &frustum(cfg, 0.0, zt, 0.0) - &frustum(cfg, FLOOR, zt + 1.0, -T);
    // battered footing: a wider stone course with a 45-degree weathering top
    let foot =
        hull(&[cyl(0.0, 0.0, 0.0, WM_R0 + 1.2, 2.0, cfg.seg(128)), cyl(0.0, 0.0, 2.0, wm_r(3.2) + 0.01, 1.2, cfg.seg(128))]);
    let fg = cfg.pick(0.17, 0.3);
    let foot = diff(
        &foot,
        &arange(5.0, 365.0, 360.0 / 26.0)
            .into_iter()
            .map(|a| bx(-fg, fg, -WM_R0 - 3.0, -WM_R0 + 2.0, -1.0, 2.0).rotate(0.0, 0.0, a))
            .collect::<Vec<_>>(),
    );
    // door: arched, 13 x 31 mm, with a stone surround and a step
    let (dw, dh) = (13.0, 31.0);
    let zc = FLOOR + dh / 2.0;
    let door_cut = wm_opening(cfg, 0.0, zc, dw, dh, true);
    let at_ = FLOOR + dh - dw / 2.0;
    let mut dress = Vec::new();
    for sd in [-1.0, 1.0] {
        for (k, zz) in arange(FLOOR, at_, 3.4).into_iter().enumerate() {
            let wide = if k % 2 == 0 { 2.6 } else { 1.6 };
            let [xa, xb] = minmax(sd * dw / 2.0, sd * (dw / 2.0 + wide));
            dress.push(bx(xa, xb, -0.8, 3.0, zz + 0.2, (zz + 3.2).min(at_)));
        }
    }
    // voussoirs: a ring of wedge stones round the arch, with a proud keystone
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
    let dress = wm_skin(cfg, &wm_place(&union(&dress), 0.0, zc), 0.0, zt, 1.4);
    let door_clear = [0.0, zc, dw / 2.0 + 3.0, 0.0, at_ + dw / 2.0 + 3.2];
    let step = bx(-dw / 2.0 - 1.0, dw / 2.0 + 1.0, -wm_r(0.0) - 3.2, -wm_r(0.0) + 1.0, 0.0, FLOOR - 0.2);
    // east window
    let (w_cut, w_dress, w_clear) = wm_window(cfg, 90.0, 19.0, 5.0, 8.0);
    let stones = round_stones(cfg, 3.2, zt, rng, &[door_clear, w_clear]);
    let body = diff(&union(&[s, foot, stones]), &[door_cut, w_cut]);
    let body = union(&[body.clone(), dress, w_dress, step]);
    // flagstone floor, clipped to the room
    let ri = wm_r(FLOOR) - T;
    let flags = &floor_flags(2.0 * ri + 2.0 * T, 2.0 * ri + 2.0 * T, FLOOR, rng, 2.4, 4.6)
        ^ &cyl(0.0, 0.0, -1.0, ri - 0.05, 5.0, cfg.seg(96));
    let body = &body - &flags;
    // door leaf swung in against the left jamb
    let xh = -dw / 2.0;
    let y_h = -((wm_r(zc) - T).powi(2) - xh * xh).max(0.0).sqrt() - 0.3;
    let body = &body + &wm_door_leaf(cfg, y_h, FLOOR, dw, dh);
    // ladder leaning on the back wall up to the trap in the millstone floor
    let rr = cfg.r_haft(0.6);
    let mut lad = Vec::new();
    for x in [-2.6, 2.6] {
        let y_top = ((wm_r(zt - 1.0) - T).powi(2) - x * x).sqrt() - 0.2;
        lad.push(rod(v(x, 8.4, FLOOR - 0.2), v(x, y_top, zt - 1.0), rr, cfg.seg(24)));
    }
    for zz in arange(FLOOR + 3.5, zt - 2.0, 3.6) {
        let f = (zz - FLOOR) / (zt - 1.0 - FLOOR);
        let yy = 8.4 + f * (((wm_r(zt - 1.0) - T).powi(2) - 6.8).sqrt() - 0.2 - 8.4);
        lad.push(rod(v(-2.6, yy, zz), v(2.6, yy, zz), cfg.r_haft(0.45), cfg.seg(24)));
    }
    // sacks along the west wall and a plank meal bin on the east side
    let sacks = vec![
        wm_sack(cfg, -10.0, 3.0, FLOOR - 0.2, false, 20.0),
        wm_sack(cfg, -9.0, 8.0, FLOOR - 0.2, false, -15.0),
        wm_sack(cfg, -7.5, -5.0, FLOOR - 0.2, true, 70.0),
    ];
    let bt = cfg.fdm_min(1.0, 1.2);
    let bin = diff(
        &bx(6.0, 12.0, -1.0, 6.0, FLOOR - 0.2, FLOOR + 8.0),
        &[bx(6.0 + bt, 12.0 - bt, -1.0 + bt, 6.0 - bt, FLOOR + 1.5, FLOOR + 9.0)],
    );
    let bin = diff(
        &bin,
        &[FLOOR + 2.6, FLOOR + 5.2].into_iter().map(|z| bx(5.0, 13.0, -1.3, -0.7, z - 0.17, z + 0.17)).collect::<Vec<_>>(),
    );
    let meal = bx(6.0 + bt - 0.05, 12.0 - bt + 0.05, -1.0 + bt - 0.05, 6.0 - bt + 0.05, FLOOR + 1.4, FLOOR + 5.5);
    union(&[vec![body, bin, meal], lad, sacks].concat())
}

/// Millstone floor: tower walls from the split to the stone top, the floor slab with a locating
/// lip (gapped over the ladder), a trap with its hatch thrown open, the back window, the timber
/// curb the cap turns on, and the stones (staved tun, horse and hopper) with two sacks.
fn wm_tower_upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (z0, zt) = (WM_SPLIT, WM_TOP);
    let zf = z0 + FLOOR;
    let s = &frustum(cfg, z0, zt, 0.0) - &frustum(cfg, zf, zt + 1.0, -T);
    // locating lip under the slab: drops inside the ground floor's wall top; gap over the ladder
    let ri0 = wm_r(z0) - T - CLEAR;
    let lip = &cyl(0.0, 0.0, z0 - 3.0, ri0, 3.01, cfg.seg(96)) - &cyl(0.0, 0.0, z0 - 4.0, ri0 - 1.6, 5.0, cfg.seg(96));
    let lip = &lip
        - &hull(&[
            bx(-0.1, 0.1, 0.0, 0.1, z0 - 5.0, z0 + 1.0),
            bx(-ri0 * 0.7, ri0 * 0.7, ri0 * 1.5, ri0 * 1.5 + 0.1, z0 - 5.0, z0 + 1.0),
        ]);
    // trap over the ladder with its hatch standing open
    let trap = bx(-3.6, 3.6, 6.8, 12.2, z0 - 1.0, zf + 1.0);
    let ht = cfg.pick(1.4, 1.6);
    let hatch = planks(-3.4, 3.4, zf, zf + 5.2, 0.0, ht, true, cfg.pick(2.2, 2.6), 0.3).translate(0.0, 6.8 - ht, 0.0);
    // back window and stonework
    let (w_cut, w_dress, w_clear) = wm_window(cfg, 180.0, 47.0, 5.0, 8.0);
    let stones = round_stones(cfg, z0, zt, rng, &[w_clear]);
    let body = diff(&union(&[s, stones, lip]), &[w_cut, trap]);
    let body = union(&[body.clone(), w_dress, hatch]);
    // floorboards
    let ri = wm_r(zf) - T;
    let fb = union(
        &arange(-ri + 2.8, ri, 2.8).into_iter().map(|y| bx(-ri, ri, y - 0.15, y + 0.15, zf - 0.3, zf + 0.1)).collect::<Vec<_>>(),
    );
    let body =
        &body - &(&(&fb ^ &cyl(0.0, 0.0, zf - 1.0, ri - 0.05, 2.0, cfg.seg(96))) - &bx(-5.0, 5.0, 5.4, 14.0, zf - 2.0, zf + 2.0));
    // curb: a timber ring on the stone top, scarf joints every 45 degrees
    let rt = wm_r(zt);
    let curb =
        &cyl(0.0, 0.0, zt, rt + 0.8, WM_CURB, cfg.seg(128)) - &cyl(0.0, 0.0, zt - 1.0, rt - T, WM_CURB + 2.0, cfg.seg(128));
    let curb = diff(
        &curb,
        &arange(22.5, 380.0, 45.0)
            .into_iter()
            .map(|a| bx(-0.17, 0.17, -rt - 2.0, -rt + 1.0, zt + 0.4, zt + WM_CURB + 1.0).rotate(0.0, 0.0, a))
            .collect::<Vec<_>>(),
    );
    // the stones: staved tun (casing) round the runner, a horse and hopper over it, a meal spout
    let (cx, cy) = (-2.0, -3.5);
    let (tr, tz) = (6.4, 4.2);
    let mut tun = cyl(cx, cy, zf - 0.1, tr, tz + 0.1, cfg.seg(64));
    // FDM: two proud hoops instead of stave grooves
    if cfg.fdm {
        tun = union(
            &[
                vec![tun.clone()],
                [zf + 0.6, zf + tz - 1.7].into_iter().map(|zz| cyl(cx, cy, zz, tr + 0.6, 1.1, cfg.seg(64))).collect::<Vec<_>>(),
            ]
            .concat(),
        );
    } else {
        tun = diff(
            &tun,
            &arange(0.0, 360.0, 15.0)
                .into_iter()
                .map(|a| {
                    bx(-0.17, 0.17, -tr - 1.0, -tr + 0.3, zf + 0.6, zf + tz + 1.0).rotate(0.0, 0.0, a).translate(cx, cy, 0.0)
                })
                .collect::<Vec<_>>(),
        );
    }
    let lid = cyl(cx, cy, zf + tz, tr - 0.6, 0.6, cfg.seg(64));
    let eye = cyl(cx, cy, zf + tz + 0.6, 1.4, 0.4, 24);
    let (hz0, hz1) = (zf + tz + 3.6, zf + tz + 8.0);
    let (hb, htp) = (1.8, 5.2);
    let hw = cfg.pick(1.3, 1.7);
    // hopper filled with grain: solid, with the grain heaped a little below the rim
    // vertical rim board round the top
    let hop = &hull(&[
        bx(cx - hb, cx + hb, cy - hb, cy + hb, hz0, hz0 + 0.01),
        bx(cx - htp, cx + htp, cy - htp, cy + htp, hz1 - 1.5, hz1 - 1.49),
    ]) + &bx(cx - htp, cx + htp, cy - htp, cy + htp, hz1 - 1.5, hz1);
    let hop = &hop - &bx(cx - htp + hw, cx + htp - hw, cy - htp + hw, cy + htp - hw, hz1 - 0.8, hz1 + 1.0);
    let grain = &sphere(1.0, cfg.seg(32)).scale(htp - hw, htp - hw, 1.2).translate(cx, cy, hz1 - 0.8)
        ^ &bx(cx - htp + hw, cx + htp - hw, cy - htp + hw, cy + htp - hw, hz1 - 0.9, hz1 + 2.0);
    let shoe = bx(cx - 0.9, cx + 0.9, cy - 0.9, cy + 0.9, zf + tz + 0.5, hz0 + 0.2);
    let legs = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0].into_iter().map(move |sy| {
                rod(
                    v(cx + sx * 4.2, cy + sy * 4.2, zf + tz + 0.4),
                    v(cx + sx * 3.6, cy + sy * 3.6, hz0 + 2.0),
                    cfg.r_haft(0.5),
                    cfg.seg(24),
                )
            })
        })
        .collect::<Vec<_>>();
    let spout = rod(v(cx + tr - 0.6, cy, zf + 2.4), v(cx + tr + 3.0, cy, zf + 0.8), cfg.r_haft(0.8), cfg.seg(24));
    let sacks = vec![wm_sack(cfg, 7.5, -4.0, zf - 0.2, false, 10.0), wm_sack(cfg, 8.0, 1.5, zf - 0.2, true, 95.0)];
    union(&[vec![body, curb, tun, lid, eye, hop, grain, shoe, spout], legs, sacks].concat())
}

/// Boat-shaped cap (world): battened boards, a planked front breast with the windshaft's poll end
/// and the hub peg, a finial, a plug ring that drops into the curb so the cap turns, and a
/// fantail on its stage at the back.
fn wm_cap(cfg: &Cfg) -> (Manifold, f64, f64, f64) {
    let zb = WM_TOP + WM_CURB;
    let (ax, ay, az) = (15.2, 18.0, 10.0);
    let yf = -12.5;
    let ell = sphere(1.0, cfg.seg(96)).scale(ax, ay, az);
    let body = &ell ^ &bx(-30.0, 30.0, yf, 30.0, 0.0, 30.0);
    // half-round battens over the board joints, running front to back along the curve
    let rb = cfg.pick(0.55, 0.65);
    let mut bat = Vec::new();
    for a in arange(-72.0, 73.0, 12.0).into_iter().map(f64::to_radians).collect::<Vec<_>>() {
        let k = 1.0 / ((a.sin() / ax).powi(2) + (a.cos() / az).powi(2)).sqrt();
        let mut pts = Vec::new();
        for y in linspace(yf + 0.4, ay - 2.0, 14) {
            let rho = k * (1.0 - (y / ay).powi(2)).max(0.0).sqrt();
            pts.push(v(rho * a.sin(), y, rho * a.cos()));
        }
        let balls = pts.iter().copied().map(|q| at(&sphere(rb, 12), q)).collect::<Vec<_>>();
        bat.extend((0..balls.len() as i64 - 1).map(|i| hull(&[balls[i as usize].clone(), balls[(i + 1) as usize].clone()])));
    }
    let body = union(&[body.clone(), &union(&bat) ^ &bx(-30.0, 30.0, yf, 30.0, 0.8, 30.0)]);
    // front breast: vertical planks and a weather beam
    let body = diff(
        &body,
        &arange(-12.0, 12.5, 2.4).into_iter().map(|x| bx(x - 0.17, x + 0.17, yf - 1.0, yf + 0.3, 2.4, 20.0)).collect::<Vec<_>>(),
    );
    let wb = &bx(-20.0, 20.0, yf - 0.7, yf + 0.5, 0.0, 2.2) ^ &sphere(1.0, cfg.seg(96)).scale(ax + 0.7, ay + 0.7, az + 0.7);
    let skirt = &(&sphere(1.0, cfg.seg(96)).scale(ax + 0.6, ay + 0.6, az) ^ &bx(-30.0, 30.0, yf, 30.0, 0.0, 1.6))
        - &bx(-30.0, 30.0, -30.0, 30.0, 1.6, 2.0);
    let zh = 4.5;
    let poll = cyl_y(0.0, zh, 3.0, yf - 5.0, yf + 0.2, cfg.seg(48));
    let bands = [yf - 1.6, yf - 4.6]
        .into_iter()
        .map(|y0| cyl_y(0.0, zh, 3.3, y0, y0 + cfg.fdm_min(0.8, 1.1), cfg.seg(48)))
        .collect::<Vec<_>>();
    let rp = cfg.pick(1.5, 1.8);
    let peg = cyl_y(0.0, zh, rp, yf - 9.2, yf - 4.9, cfg.seg(32));
    let finial = &cyl(0.0, 2.0, az - 0.6, 0.8, 2.2, 16) + &sphere(1.3, 24).translate(0.0, 2.0, az + 2.0);
    // plug: a ring that drops into the curb (the cap turns in it)
    let rp_o = wm_r(WM_TOP) - T - CLEAR;
    let plug = &cyl(0.0, 0.0, -3.0, rp_o, 3.01, cfg.seg(96)) - &cyl(0.0, 0.0, -4.0, rp_o - 1.6, 5.0, cfg.seg(96));
    // fantail: two sheers run back from under the cap to a stage with posts, an axle and six blades
    let (yfan, zfan) = (20.0, 12.0);
    let mut stage = Vec::new();
    for s in [-1.0, 1.0] {
        let [xa, xb] = minmax(s * 2.2, s * 3.4);
        stage.push(bx(xa, xb, 6.0, yfan + 0.6, 0.0, 1.6));
        stage.push(bx(xa, xb, yfan - 0.6, yfan + 0.6, 0.0, zfan + 1.2));
        stage.push(rod(v((xa + xb) / 2.0, yfan - 0.5, zfan - 1.0), v((xa + xb) / 2.0, 12.0, 6.6), cfg.r_haft(0.55), cfg.seg(24)));
    }
    let axle = cyl_x(yfan, zfan, 0.8, -3.0, 3.0, 16);
    let hubf = cyl_x(yfan, zfan, 1.6, -1.5, 1.5, 24);
    let bt = cfg.pick(0.8, 1.1);
    let blades = (0..6)
        .map(|k| {
            bx(-1.3, 1.3, -bt / 2.0, bt / 2.0, 1.2, 5.0)
                .rotate(0.0, 0.0, 30.0)
                .rotate(k as f64 * 60.0, 0.0, 0.0)
                .translate(0.0, yfan, zfan)
        })
        .collect::<Vec<_>>();
    let cap = union(&[vec![body, wb, skirt, poll, peg, finial, plug, axle, hubf], bands, stage, blades].concat());
    (cap.translate(0.0, 0.0, zb), zb + zh, yf - 4.9, rp)
}

/// Four lattice (common) sails in the X pose on a hub that slides onto the cap's peg. Each sail:
/// a whip, a leading board, sail bars and two hemlocks, with the sailcloth furled along the whip.
fn wm_sails(cfg: &Cfg, zc: f64, y_hub: f64, rp: f64) -> Manifold {
    // hub front / back faces
    let (y0, y1) = (y_hub - 4.3, y_hub - 0.3);
    let hub = cyl_y(0.0, 0.0, 4.5, y0, y1, cfg.seg(48));
    let boss = cyl_y(0.0, 0.0, 2.8, y0 - 0.9, y0 + 0.1, cfg.seg(32));
    let bw = cfg.pick(0.8, 1.0);
    // lattice depth
    let (ya, yb) = (y0 + 0.4, y0 + 1.6);
    let mut sails = Vec::new();
    for k in 0..4 {
        // (u, v, depth) -> (x, z, y)
        let bx_ = |u0: f64, u1: f64, v0: f64, v1: f64, d0: f64, d1: f64| bx(u0, u1, d0, d1, v0, v1);
        // whip
        // leading board
        let mut parts =
            vec![bx_(2.0, 29.0, -0.9, 0.9, y0 - 0.2, y0 + 1.8), bx_(8.0, 28.0, -2.2, -0.8, ya, ya + cfg.fdm_min(0.9, 1.1))];
        for u in arange(8.4, 28.2, 2.45) {
            // sail bars
            parts.push(bx_(u - bw / 2.0, u + bw / 2.0, -0.9, 6.0, ya, yb));
        }
        for v0 in [2.8, 5.2] {
            // hemlocks
            parts.push(bx_(8.0, 28.4, v0, v0 + cfg.pick(0.8, 1.0), ya, yb));
        }
        // tip bar
        parts.push(bx_(28.4 - cfg.pick(0.9, 1.3), 28.4, -2.2, 6.0, ya, yb));
        let roll = rod(v(9.0, y0 - 0.2, -1.6), v(26.5, y0 - 0.2, -1.6), 0.85, 16);
        let tw = cfg.pick(0.35, 0.55);
        let ties = [12.0, 18.5, 25.0].into_iter().map(|u| cyl_x(y0 - 0.2, -1.6, 1.1, u - tw, u + tw, 16)).collect::<Vec<_>>();
        let sail = union(&[parts, vec![roll], ties].concat());
        // local frame: u along +X, v along +Z; swing it to 45 + 90k degrees about the windshaft (Y)
        sails.push(sail.rotate(0.0, -(45.0 + 90.0 * k as f64), 0.0));
    }
    let out = union(&[vec![hub, boss], sails].concat());
    // blind: the boss caps the peg
    let out = &out - &cyl_y(0.0, 0.0, rp + cfg.pick(0.3, 0.4), y0, y1 + 2.0, cfg.seg(32));
    out.translate(0.0, 0.0, zc)
}

/// Detail pass: a sack hoist on the side of the millstone floor: a timber beam run out through the
/// wall under a little hood, a pulley block at its end, and a rope with a full sack hauled up under it
/// (kept above the upper piece's base, so nothing hangs past it).
fn wm_sack_hoist(cfg: &Cfg, th: f64, zb: f64) -> Manifold {
    let (c, s) = (th.cos(), th.sin());
    let o = v(c, s, 0.0);
    let t = v(-s, c, 0.0);
    let r = wm_r(zb);
    let b0 = o * (r - 1.5) + v(0.0, 0.0, zb);
    let b1 = o * (r + 5.0) + v(0.0, 0.0, zb);
    let bw = cfg.pick(1.1, 1.3);
    let beam = at(&bx(-bw, bw, -bw, bw, 0.0, (b1 - b0).len()).rotate(0.0, 90.0, th.to_degrees()), b0);
    let ht = cfg.fdm_min(0.8, 1.1);
    let hood = hull(&[
        at(&bx(-2.2, 2.2, -0.6, 0.6, 0.0, ht).rotate(0.0, 0.0, th.to_degrees() + 90.0), o * (r - 1.2) + v(0.0, 0.0, zb + 2.2)),
        at(
            &bx(-2.4, 2.4, -0.6, 0.6, 0.0, ht).rotate(0.0, 0.0, th.to_degrees() + 90.0),
            o * (r + 2.6) + v(0.0, 0.0, zb + bw - 0.2),
        ),
    ]);
    let pc = o * (r + 4.0) + v(0.0, 0.0, zb - bw - 0.9);
    // pulley sheave
    let pul = at(&cyl(0.0, 0.0, -0.5, 1.0, 1.0, cfg.seg(20)).rotate(90.0, 0.0, th.to_degrees() + 90.0), pc);
    let strap = rod(pc + v(0.0, 0.0, 0.9), pc + v(0.0, 0.0, bw + 0.9), cfg.pick(0.35, 0.5), cfg.seg(24));
    let rope_bot = pc + v(0.0, 0.0, -6.5);
    // off the sheave's rim
    let rope = rod(pc + t * 0.9, rope_bot + t * 0.9, cfg.pick(0.3, 0.5), cfg.seg(24));
    let sack = at(&sphere(1.0, cfg.seg(24)).scale(1.8, 1.6, 2.4), rope_bot + t * 0.9 + v(0.0, 0.0, -1.8));
    let top = rope_bot + t * 0.9;
    let neck = cyl(top[0], top[1], rope_bot[2] - 0.6, 0.7, 1.0, cfg.seg(16));
    union(&[beam, hood, pul, strap, rope, sack, neck])
}

/// Detail pass: a carved date stone set in the wall over the door: a proud panel with a raised border.
fn wm_date_stone(z: f64) -> Manifold {
    let r = wm_r(z);
    let panel = bx(-3.6, 3.6, -r - 0.9, -r + 1.5, z, z + 3.0);
    let border = diff(&bx(-3.6, 3.6, -r - 1.25, -r - 0.8, z, z + 3.0), &[bx(-3.0, 3.0, -r - 2.0, -r, z + 0.55, z + 2.45)]);
    union(&[panel, border])
}
