//! Harbor master's office, 2x2, on a low ashlar hardstanding above a strip of harbor water. Rubble
//! walls with a canted stone bay window facing the harbor (three glazed lights under a lead-roofed
//! lean-to), a stone-dressed door and small windows. On the hardstanding: a signal mast (separate
//! print on a pegged plinth) with a yard and two hoists of signal flags; on the quay face a graduated
//! tide board. Inside: floorboards, a desk with a ledger and a lantern, a stool, a chart chest, a
//! telescope on a stand in the bay, a chart rack of rolled charts, a framed harbour chart over the desk
//! and an oilskin and a sou'wester on pegs by the door. Pieces: office, mast and a removable 45-degree slate roof with a chimney.
use crate::geom::{M3, v};
use crate::kits::coast::{QZ, coping_joints, pot_stack, resin_float, rubble_walls};
use crate::kits::swamp::{WATER, coil, water_plate};
use crate::kits::village::{
    CLEAR, FLOOR, G, Opening, T, add2, arange, bx, cone, cyl, cyl_x, diff, hull, len2, make_room, minmax, prism_on, rod, scale2,
    sign, sphere, sub2, union,
};
use crate::kits::village_walls::{floorboards, gable_roof, stone_texture};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// top of the low harbor-side hardstanding the office stands on
const PZ: f64 = 6.0;
/// hardstanding face line: the harbor water lies in front of it
const HF: f64 = -17.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 254;
    let mut rng = Rng::new(seed as u64);
    let hx = G - 0.2;
    // base: water strip in front of a low ashlar hardstanding
    let plate = water_plate(cfg, 2.0, 2.0, &mut rng, &[], None, &[]);
    let g = 0.6;
    let hard = hull(&[bx(-hx, hx, HF, hx, 0.0, PZ - 1.8), bx(-hx, hx, HF - g, hx, PZ - 1.8 + g, PZ)]);
    // one course of ashlar under the coping (resin); in FDM that 1.4 mm band would be all thin edges,
    // so the face is left plain with only the coping joints
    let face = if cfg.fdm {
        None
    } else {
        Some(
            stone_texture(2.0 * hx, WATER - 0.4, PZ - 2.2, &mut rng, 0, [1.6, 1.8], [5.0, 8.0], 0.4, [0.35, 0.55], false, 0.0)
                .translate(0.0, HF, 0.0),
        )
    };
    let cuts = coping_joints(&arange(-hx + 4.0, hx - 1.0, 6.4), HF);
    let mut cuts = cuts.iter().map(|c| c.translate(0.0, 0.0, PZ - QZ)).collect::<Vec<_>>();
    // cobbles on the hardstanding: joints in staggered courses
    // FDM: larger setts, fewer shallow groove walls
    let [cy, cx] = cfg.choose([2.4, 3.0], [4.8, 6.0]);
    for (k, y) in arange(HF + 1.8 + cy, hx - 0.5, cy).into_iter().enumerate() {
        cuts.push(bx(-hx, hx, y - 0.17, y + 0.17, PZ - 0.3, PZ + 1.0));
        for xx in arange(-hx + (k % 2) as f64 * cx / 2.0, hx, cx) {
            cuts.push(bx(xx - 0.17, xx + 0.17, y - cy, y, PZ - 0.3, PZ + 1.0));
        }
    }
    let base = diff(&union(&[vec![plate, hard], face.into_iter().collect()].concat()), &cuts);
    // office
    let (w, d, hw) = (34.0, 22.0, 36.0);
    let (bx_, by) = (-5.0, 3.0);
    let yf = -d / 2.0;
    let faces = vec![
        ("front", vec![Opening { kind: "door", u: 10.5, z0: FLOOR, w: 9.0, h: 31.0, ..Default::default() }]),
        ("back", vec![Opening { kind: "window", u: -5.0, z0: 17.0, w: 6.0, h: 9.0, shutters: false, ..Default::default() }]),
        ("left", vec![Opening { kind: "window", u: 0.0, z0: 17.0, w: 6.0, h: 9.0, shutters: false, ..Default::default() }]),
        ("right", vec![Opening { kind: "window", u: -1.0, z0: 17.0, w: 5.0, h: 8.0, shutters: false, ..Default::default() }]),
    ];
    let body = &rubble_walls(cfg, w, d, hw, &faces, &mut rng, 2.4, 2.0) - &floorboards(w, d, FLOOR, 2.4, 2.8);
    // canted bay window on the front wall
    let (u0, zs, zb) = (-6.0, 13.0, 29.0);
    let outer = vec![[u0 - 8.0, yf + 0.5], [u0 + 8.0, yf + 0.5], [u0 + 4.5, yf - 5.0], [u0 - 4.5, yf - 5.0]];
    let inner = vec![[u0 - 5.6, yf + T + 0.5], [u0 + 5.6, yf + T + 0.5], [u0 + 2.6, yf - 5.0 + T], [u0 - 2.6, yf - 5.0 + T]];
    let az = M3::ID;
    let bay = prism_on(&outer, 0.0, zb, az, v(0.0, 0.0, 0.0));
    // sill band, 45-degree under
    let plinth = hull(&[
        prism_on(&outer, 0.0, zs - 1.6, az, v(0.0, 0.0, 0.0)),
        prism_on(
            &[[u0 - 8.6, yf + 0.5], [u0 + 8.6, yf + 0.5], [u0 + 4.8, yf - 5.0], [u0 - 4.8, yf - 5.0]]
                .into_iter()
                .map(|[a, b]| [a, b + (if b > yf { 0.0 } else { -0.6 })])
                .collect::<Vec<_>>(),
            zs - 1.0,
            zs,
            az,
            v(0.0, 0.0, 0.0),
        ),
    ]);
    let hollow = prism_on(&inner, zs, zb - 1.8, az, v(0.0, 0.0, 0.0));
    let through = bx(u0 - 5.6, u0 + 5.6, yf - 1.0, yf + T + 1.0, zs, zb - 1.8);
    // lights kept inside the hollow's faces, so no sliver of wall is left beside a jamb
    let wins = vec![
        bay_window(cfg, u0, yf - 1.0, outer[3], outer[2], zs + 1.2, zb - 3.4, 4.8),
        bay_window(cfg, u0, yf - 1.0, outer[0], outer[3], zs + 1.2, zb - 3.4, 2.4),
        bay_window(cfg, u0, yf - 1.0, outer[2], outer[1], zs + 1.2, zb - 3.4, 2.4),
    ];
    let lead = hull(&[
        prism_on(&outer, zb - 0.6, zb - 0.59, az, v(0.0, 0.0, 0.0)),
        prism_on(
            &[[u0 - 8.6, yf + 0.5], [u0 + 8.6, yf + 0.5], [u0 + 5.0, yf - 5.6], [u0 - 5.0, yf - 5.6]],
            zb,
            zb + 0.01,
            az,
            v(0.0, 0.0, 0.0),
        ),
        bx(u0 - 8.6, u0 + 8.6, yf + 0.2, yf + 0.5, zb + 5.2, zb + 5.21),
    ]);
    let rolls = [-3.0, 3.0]
        .into_iter()
        .map(|du| {
            rod(v(u0 + du, yf - 5.6 + 0.2, zb + 0.3), v(u0 + du * 1.6, yf + 0.3, zb + 5.3), cfg.pick(0.45, 0.6), cfg.seg(10))
        })
        .collect::<Vec<_>>();
    let body = diff(
        &union(&[body.clone(), bay, plinth]),
        &[vec![hollow, through], wins.iter().cloned().map(|(c, _)| c).collect::<Vec<_>>()].concat(),
    );
    let body = union(&[vec![body.clone(), lead], rolls, wins.iter().cloned().map(|(_, b)| b).collect::<Vec<_>>()].concat());
    // interior
    let f = FLOOR;
    let (ix, iy) = (w / 2.0 - T, d / 2.0 - T);
    let tt = cfg.fdm_min(1.2, 1.4);
    let mut inside = Vec::new();
    // desk against the back wall with a ledger and an inkpot, a stool before it
    inside.push(bx(-ix + 2.0, -ix + 14.0, iy - 6.0, iy, f + 9.0 - tt, f + 9.0));
    // drawer pedestal
    inside.push(bx(-ix + 2.0, -ix + 6.0, iy - 6.0, iy, f - 0.1, f + 9.0));
    inside.push(bx(-ix + 12.6, -ix + 14.0, iy - 6.0, iy - 4.6, f - 0.1, f + 9.0));
    // open ledger
    inside.push(bx(-ix + 7.0, -ix + 11.6, iy - 4.6, iy - 1.6, f + 9.0, f + 9.8));
    // inkpot
    inside.push(cyl(-ix + 12.6, iy - 1.4, f + 9.0, 0.7, 1.4, 16));
    // stool seat
    inside.push(cyl(-ix + 9.0, iy - 9.5, f - 0.1, 2.0, 5.6, cfg.seg(24)));
    // chart chest by the east wall
    inside.push(bx(ix - 7.0, ix, iy - 9.0, iy, f - 0.1, f + 7.0));
    inside.push(diff(&bx(ix - 7.2, ix, iy - 9.2, iy, f + 6.6, f + 7.6), &[]));
    // telescope on a stand in the bay
    let (tx, ty) = (u0, yf - 1.2);
    inside.push(cyl(tx, ty + 2.0, f - 0.1, 1.6, 0.8, 16));
    inside.push(cyl(tx, ty + 2.0, f + 0.6, cfg.r_haft(0.55), zs + 4.0 - f, 12));
    inside.push(rod(v(tx - 0.5, ty + 4.5, zs + 5.4), v(tx + 0.5, ty - 2.0, zs + 4.2), cfg.pick(0.9, 1.0), 16));
    inside.push(rod(v(tx + 0.5, ty - 2.0, zs + 4.2), v(tx + 0.9, ty - 3.6, zs + 3.9), cfg.pick(1.15, 1.2), 16));
    // chart rack on the west wall under the window, a framed chart over the desk, an oilskin and a
    // sou'wester on pegs by the door, a lantern on the desk
    inside.push(chart_rack(cfg, -ix, -8.2, -1.8, f, 12.0, 3.0));
    inside.push(framed_chart(cfg, -12.0, -2.0, iy, f + 13.0, f + 21.0));
    inside.push(oilskin_pegs(cfg, ix, -8.4, f + 19.0));
    inside.push(desk_lantern(cfg, -ix + 4.0, iy - 2.0, f + 9.0));
    let office = union(&[vec![body], inside].concat()).translate(bx_, by, PZ);
    // tide board on the quay face, and a coil and pots by the door
    let tide = tide_board(cfg, 12.0, HF - 0.6, PZ + 6.0);
    let coil_ = coil(cfg, bx_ + 10.5 + 9.0, by + yf - 5.0, PZ - 0.1, 3.0, 3);
    let pots = pot_stack(cfg, -17.5, -10.5, 4.0, PZ);
    let flt = resin_float(cfg, bx_ - 16.0, by + yf - 3.0, PZ);
    // stone footing for the mast, with the peg socket
    let (mx, my) = (18.5, -8.0);
    let foot = diff(
        &bx(mx - 4.0, mx + 4.0, my - 4.0, my + 4.0, PZ - 0.2, PZ + 1.2),
        &[cyl(mx, my, PZ - 3.2, 1.6 + CLEAR, 5.0, cfg.seg(24))],
    );
    let office_piece = union(&[base, office, tide, coil_, pots, flt, foot]);
    let mast = signal_mast(cfg, mx, my, PZ + 1.2);
    let (roof, _) = gable_roof(
        cfg,
        w,
        d,
        hw,
        &mut Rng::new((seed + 1) as u64),
        45.0,
        "slate",
        2.6,
        2.0,
        2.4,
        "stone",
        None,
        Some([w / 2.0 - T - 5.0, 3.0, 5.0]),
        3.0,
        None,
    );
    let mut pieces = vec![("office", office_piece), ("mast", mast), ("roof", roof.translate(bx_, by, PZ))];
    make_room(&mut pieces, "mast", "office", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Window in a straight bay face running p0 -> p1 (plan, outer face) of a bay centered at (cx, cy):
/// (through-cut, mullion and transom bars) in world. The bars stand in the middle of the wall.
fn bay_window(cfg: &Cfg, cx: f64, cy: f64, p0: [f64; 2], p1: [f64; 2], z0: f64, z1: f64, w: f64) -> (Manifold, Manifold) {
    let c = scale2(add2(p0, p1), 1.0 / 2.0);
    let t = scale2(sub2(p1, p0), 1.0 / len2(sub2(p1, p0)));
    let n = [-t[1], t[0]];
    // +1: local +y points outward
    let q = sub2(c, [cx, cy]);
    let s = if n[0] * q[0] + n[1] * q[1] > 0.0 { 1.0 } else { -1.0 };
    let ang = t[1].atan2(t[0]).to_degrees();
    let [ya, yb] = minmax(-s * (T + 1.5), s * 1.5);
    let cut = bx(-w / 2.0, w / 2.0, ya, yb, z0, z1);
    let mf = cfg.min_feature().max(1.0);
    let bd = cfg.pick(0.5, 0.7);
    let [yb0, yb1] = minmax(-s * (T / 2.0 - bd), -s * (T / 2.0 + bd));
    let zt = (z0 + z1) / 2.0 + 1.5;
    let mut bars = vec![bx(-w / 2.0, w / 2.0, yb0, yb1, zt - mf / 2.0, zt + mf / 2.0)];
    // a narrow light keeps only its transom
    if w >= 4.0 {
        bars.push(bx(-mf / 2.0, mf / 2.0, yb0, yb1, z0, z1));
    }
    let bars = union(&bars);
    let xf = |m: &Manifold| m.rotate(0.0, 0.0, ang).translate(c[0], c[1], 0.0);
    (xf(&cut), xf(&(&bars ^ &cut)))
}

/// Signal mast standing on a stone footing at (x, y, z): a square plinth with a locating peg
/// below, a tapering pole held by two stays, a yard (along Y) near the top with two signal hoists of
/// two flags each hanging from its arms, and a truck ball with a finial.
fn signal_mast(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let hm = 64.0;
    let (r0, r1) = (cfg.pick(1.4, 1.5), cfg.pick(0.9, 1.0));
    let seg = cfg.seg(40);
    // peg
    let mut parts = vec![
        bx(x - 3.2, x + 3.2, y - 3.2, y + 3.2, z, z + 2.0),
        cyl(x, y, z - 3.0, 1.6, 3.1, seg),
        cone(x, y, z + 1.9, r0, r1, hm - 1.9, seg),
    ];
    let zy = z + hm - 7.0;
    let rr = cfg.r_haft(0.55);
    // yard
    parts.push(rod(v(x, y - 9.0, zy), v(x, y + 9.0, zy), rr, cfg.seg(12)));
    // stays to the plinth
    for sy in [-1.0, 1.0] {
        parts.push(rod(v(x, y + sy * 2.6, z + 1.9), v(x, y, z + 30.0), cfg.r_haft(0.5), cfg.seg(12)));
    }
    // truck
    parts.push(sphere(1.5, seg).translate(x, y, z + hm + 0.6));
    parts.push(cyl(x, y, z + hm + 1.8, cfg.pick(0.5, 0.6), 2.2, 12));
    let tf = cfg.fdm_min(0.7, 1.1);
    for (k, ya) in [-8.0, 8.0].into_iter().enumerate() {
        parts.push(rod(v(x, y + ya, zy), v(x, y + ya, zy - 1.6), cfg.r_haft(0.45), cfg.seg(10)));
        let mut zl = zy - 1.6;
        for j in 0..2 {
            let (fw, fh) = (5.0, 4.0);
            let mut flag = bx(x - tf / 2.0, x + tf / 2.0, y + ya - fw / 2.0, y + ya + fw / 2.0, zl - fh, zl);
            let pat = (k as i64 + j) % 3;
            // a cross on the flag, standing proud on both faces
            if pat == 0 {
                flag = union(&[
                    flag.clone(),
                    bx(x - tf / 2.0 - 0.4, x + tf / 2.0 + 0.4, y + ya - 0.6, y + ya + 0.6, zl - fh, zl),
                    bx(
                        x - tf / 2.0 - 0.4,
                        x + tf / 2.0 + 0.4,
                        y + ya - fw / 2.0,
                        y + ya + fw / 2.0,
                        zl - fh / 2.0 - 0.6,
                        zl - fh / 2.0 + 0.6,
                    ),
                ]);
            } else if pat == 1 {
                // halved flag: the fly half stands proud
                flag = union(&[flag.clone(), bx(x - tf / 2.0 - 0.4, x + tf / 2.0 + 0.4, y + ya, y + ya + fw / 2.0, zl - fh, zl)]);
            } else {
                // bordered flag
                flag = union(&[
                    flag.clone(),
                    diff(
                        &bx(x - tf / 2.0 - 0.4, x + tf / 2.0 + 0.4, y + ya - fw / 2.0, y + ya + fw / 2.0, zl - fh, zl),
                        &[bx(x - 2.0, x + 2.0, y + ya - fw / 2.0 + 1.0, y + ya + fw / 2.0 - 1.0, zl - fh + 1.0, zl - 1.0)],
                    ),
                ]);
            }
            parts.push(flag);
            zl -= fh + 0.8;
            if j == 0 {
                parts.push(rod(v(x, y + ya, zl + 0.9), v(x, y + ya, zl - 0.1), cfg.r_haft(0.45), cfg.seg(10)));
            }
        }
        // halyard from the foot of the hoist down to a cleat on the mast
        parts.push(rod(v(x, y + ya, zl + 0.9), v(x, y + sign(ya) * 1.2, z + 12.0), cfg.r_haft(0.45), cfg.seg(10)));
    }
    // cleats
    for sy in [-1.0, 1.0] {
        let [ya0, ya1] = minmax(y + sy * (r0 - 0.3), y + sy * (r0 + 0.9));
        let [yb0, yb1] = minmax(y + sy * (r0 - 0.3), y + sy * (r0 + 0.4));
        parts.push(hull(&[
            bx(x - 0.6, x + 0.6, ya0, ya1, z + 11.0, z + 13.0),
            bx(x - 0.6, x + 0.6, yb0, yb1, z + 10.3, z + 13.7),
        ]));
    }
    // iron bands where the stays and the yard meet the mast
    for [zb, rb] in [[z + 29.0, r0 * 0.75 + 0.6], [zy - 1.2, r1 + 0.75]] {
        parts.push(cyl(x, y, zb, rb, cfg.fdm_min(0.9, 1.1), seg));
    }
    // pennant streaming from the truck: a thin tapering triangle with a slight wave
    let tp = cfg.fdm_min(0.7, 1.1);
    let zt = z + hm - 1.2;
    // height of its end
    let tip = cfg.fdm_min(0.4, 1.1);
    let mut pen = Vec::new();
    for k in 0..3 {
        let (y0, y1) = (0.6 + k as f64 * 3.0, 0.6 + (k + 1) as f64 * 3.0);
        let (h0, h1) = (2.4 * (1.0 - k as f64 / 3.0) + tip, 2.4 * (1.0 - (k + 1) as f64 / 3.0) + tip);
        let dx = 0.4 * (if k % 2 != 0 { 1 } else { -1 }) as f64;
        pen.push(hull(&[
            bx(x - tp / 2.0, x + tp / 2.0, y + y0, y + y0 + 0.01, zt - h0, zt),
            bx(x - tp / 2.0 + dx, x + tp / 2.0 + dx, y + y1, y + y1 + 0.01, zt - h1, zt),
        ]));
    }
    parts.extend(pen);
    union(&parts)
}

/// Tide board on the hardstanding face (plane y = y_face): a plank from the plate to above the
/// coping, graduated with long and short notches, standing on two iron straps.
fn tide_board(cfg: &Cfg, x: f64, y_face: f64, z_top: f64) -> Manifold {
    let tb = cfg.fdm_min(1.0, 1.2);
    let b = bx(x - 1.8, x + 1.8, y_face - tb, y_face + 0.2, 0.6, z_top);
    let mut notches = Vec::new();
    for (k, z) in arange(1.6, z_top - 1.0, 1.2).into_iter().enumerate() {
        let l = if k % 4 == 0 { 2.6 } else { 1.3 };
        notches.push(bx(x - 1.8 - 0.1, x - 1.8 + l, y_face - tb - 0.5, y_face - tb + 0.3, z - 0.2, z + 0.2));
    }
    let straps = [3.0, z_top - 2.5]
        .into_iter()
        .map(|z| bx(x - 2.4, x + 2.4, y_face - tb - cfg.pick(0.5, 1.0), y_face, z, z + cfg.fdm_min(0.8, 1.2)))
        .collect::<Vec<_>>();
    let cap = hull(&[
        bx(x - 1.8, x + 1.8, y_face - tb, y_face + 0.2, z_top - 0.01, z_top),
        bx(x - 2.4, x + 2.4, y_face - tb - 0.6, y_face + 0.2, z_top + 0.6, z_top + 1.4),
    ]);
    union(&[vec![diff(&b, &notches), cap], straps].concat())
}

/// Chart rack against the wall x = xw (rack toward +x): a carcass of 3 x 2 pigeonholes, each
/// holding two or three rolled charts lying along x.
fn chart_rack(cfg: &Cfg, xw: f64, y0: f64, y1: f64, z: f64, h: f64, depth: f64) -> Manifold {
    let ft = cfg.pick(0.6, 1.3);
    let r = cfg.pick(0.45, 0.6);
    let case = bx(xw - 0.01, xw + depth, y0, y1, z - 0.1, z + h);
    let (rows, cols) = (3, 2);
    let (ph, pw) = ((h - ft) / rows as f64, (y1 - y0 - ft) / cols as f64);
    let mut cuts = Vec::new();
    let mut rolls = Vec::new();
    for i in 0..rows {
        for j in 0..cols {
            let (za, zb) = (z + ft + i as f64 * ph, z + (i + 1) as f64 * ph);
            let (ya, yb) = (y0 + ft + j as f64 * pw, y0 + (j + 1) as f64 * pw);
            cuts.push(bx(xw + 0.6, xw + depth + 1.0, ya, yb, za, zb));
            // FDM: one thicker roll per hole (adjacent rolls would leave crevices)
            if cfg.fdm {
                rolls.push(cyl_x((ya + yb) / 2.0, za + 0.7, 0.75, xw + 0.5, xw + depth + 0.6, cfg.seg(12)));
                continue;
            }
            let n = if (i + j) % 2 == 0 { 3 } else { 2 };
            for k in 0..n {
                let yy = ya + r + 0.1 + k as f64 * (yb - ya - 2.0 * r - 0.2) / (n - 1).max(1) as f64;
                rolls.push(cyl_x(yy, za + r - 0.05, r, xw + 0.5, xw + depth + 0.6, cfg.seg(12)));
            }
        }
    }
    union(&[vec![diff(&case, &cuts)], rolls].concat())
}

/// Framed harbour chart on the wall y = yw (proud toward -y): a frame, the sheet sunk inside it,
/// and raised coast lines and a compass rose.
fn framed_chart(cfg: &Cfg, x0: f64, x1: f64, yw: f64, z0: f64, z1: f64) -> Manifold {
    let (fw, ft) = (cfg.pick(0.8, 1.3), cfg.pick(0.8, 1.1));
    let frame = &bx(x0, x1, yw - ft, yw + 0.01, z0, z1) - &bx(x0 + fw, x1 - fw, yw - ft - 1.0, yw - 0.4, z0 + fw, z1 - fw);
    // FDM: frame and sheet only (the sub-line coast relief is left out)
    if cfg.fdm {
        return frame.clone();
    }
    let lw = cfg.pick(0.5, 0.8);
    // land
    let coast = vec![
        bx(x0 + fw, x0 + fw + 3.4, yw - 0.75, yw - 0.39, z0 + fw, z1 - fw),
        bx(x0 + fw + 3.39, x0 + fw + 5.6, yw - 0.75, yw - 0.39, z0 + fw, z0 + fw + 2.6),
        bx(x0 + fw + 5.0, x1 - fw, yw - 0.75, yw - 0.39, z1 - fw - lw, z1 - fw),
    ];
    let (xc, zc) = (x1 - fw - 2.0, z0 + fw + 2.0);
    let rose = vec![
        bx(xc - lw / 2.0, xc + lw / 2.0, yw - 0.75, yw - 0.39, zc - 1.4, zc + 1.4),
        bx(xc - 1.4, xc + 1.4, yw - 0.75, yw - 0.39, zc - lw / 2.0, zc + lw / 2.0),
    ];
    union(&[vec![frame], coast, rose].concat())
}

/// Peg rail on the wall x = xw (toward -x) with an oilskin coat hanging from one peg and a
/// sou'wester hat on the other.
fn oilskin_pegs(cfg: &Cfg, xw: f64, y: f64, z: f64) -> Manifold {
    let rail = bx(xw - cfg.pick(0.8, 1.2), xw + 0.01, y - 3.4, y + 3.4, z, z + 1.2);
    let ct = cfg.pick(1.2, 1.5);
    let pw = cfg.pick(0.4, 0.5);
    let pegs = [y - 1.8, y + 1.8]
        .into_iter()
        .map(|yy| bx(xw - 2.0, xw, yy - pw, yy + pw, z + 0.6 - pw, z + 0.6 + pw))
        .collect::<Vec<_>>();
    let coat = hull(&[
        bx(xw - ct, xw + 0.01, y - 2.8, y - 0.8, z - 0.01, z + 0.6),
        bx(xw - ct - 0.4, xw + 0.01, y - 3.6, y + 0.0, z - 9.5, z - 9.0),
    ]);
    let bt = cfg.pick(0.6, 1.1);
    let hat = union(&[
        cyl_x(y + 1.8, z + 0.6, 1.7, xw - 0.4 - bt, xw - 0.4, cfg.seg(24)),
        cyl_x(y + 1.8, z + 0.9, 1.1, xw - 2.4 - cfg.pick(0.0, 0.5), xw - 0.4 - bt + 0.01, cfg.seg(24)),
    ]);
    union(&[vec![rail, coat, hat], pegs].concat())
}

/// Hurricane lantern standing on a desk: foot, glass body, cap and a ring handle stub.
fn desk_lantern(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    // FDM: one turned body (foot and cap rims are below the line width)
    if cfg.fdm {
        return union(&[cyl(x, y, z - 0.01, 0.9, 2.3, cfg.seg(16)), cone(x, y, z + 2.28, 0.9, 0.45, 0.9, cfg.seg(16))]);
    }
    union(&[
        cyl(x, y, z - 0.01, 0.9, 0.5, cfg.seg(16)),
        cyl(x, y, z + 0.49, 0.7, 1.8, cfg.seg(16)),
        cone(x, y, z + 2.28, 0.9, 0.4, 0.5, cfg.seg(16)),
        cyl(x, y, z + 2.77, 0.3, 0.6, cfg.seg(12)),
    ])
}
