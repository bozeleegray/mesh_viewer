//! Two-storey watermill beside its millrace. Fieldstone ground floor (the gear floor: the wheel
//! shaft comes through the wall to a cogged pit wheel driving a lantern wallower on the upright
//! shaft; ladder up to a trap; sacks), a half-timber upper floor (the stone floor: one pair of stones
//! working under a tun with hopper and horse, a second pair opened up for dressing with the runner
//! lying face up beside its bedstone; loading door with a sack hoist above it under the west gable)
//! and a steep shingle roof. On the east side a plank millrace trough with a sluice gate carries the
//! undershot wheel, a separate print whose axle drops into notched bearing blocks.
//! Four pieces: walls, upper, roof, wheel.
use crate::geom::v;
use crate::kits::rustic_village::{hoist, win};
use crate::kits::village::{
    FLOOR, Opening, T, arange, bx, cone, cyl, cyl_x, diff, hull, linspace_open, make_room, rod, sphere, union,
};
use crate::kits::village_walls::{floor_flags, floorboards, gable_roof, lip_frame, planks, walls};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 150;
    let mut rng = Rng::new(seed as u64);
    let (w, d) = (54.0, 44.0);
    // building x: -31.2 .. 22.8; the race takes 24 .. 37.4
    let xc = -4.2;
    // east wall outer face
    let xe = xc + w / 2.0;
    // ground storey; upper storey
    let (hg, hu) = (36.0, 24.0);
    // wheel shaft height
    let za = 20.0;
    let clr = cfg.pick(0.3, 0.4);
    // ground floor (local coords: building centred on x = 0)
    let gf = vec![
        (
            "front",
            vec![
                Opening { kind: "door", u: -8.0, z0: FLOOR, w: 14.0, h: 31.0, leaf: "right", ..Default::default() },
                win(17.0, 15.0, 7.0, 9.0, true),
            ],
        ),
        ("back", vec![win(-10.0, 15.0, 7.0, 9.0, true), win(12.0, 15.0, 7.0, 9.0, true)]),
        ("left", vec![win(8.0, 14.0, 7.0, 9.0, true)]),
    ];
    let g = walls(cfg, w, d, hg, &gf, "stone", &mut rng, 0.0, 0.0, 2.4, 2.0);
    let g = &g - &floor_flags(w, d, FLOOR, &mut rng, 2.4, 5.5);
    // inner face of the east wall (local)
    let xi = w / 2.0 - T;
    let x_tun = 13.5;
    let mut gear = vec![
        pit_wheel(cfg, 19.6, za, 8.5, xi),
        lantern(cfg, x_tun, 0.0, 26.0, 4.5),
        cyl(x_tun, 0.0, FLOOR - 0.2, 1.4, hg - 0.2 - FLOOR + 0.2, 8),
    ];
    // plummer block carrying the shaft just inside the wall
    gear.push(bx(xi - 3.0, xi + 0.1, -2.2, 2.2, FLOOR - 0.2, za - 1.5));
    let lad = ladder(cfg, [-10.5, FLOOR - 0.2], [-17.5, hg - 0.4], 10.5, 15.5, 11);
    let sacks = [
        (0..3).map(|k| sack(cfg, -1.0 + 4.6 * k as f64, 17.0, FLOOR - 0.2, 2.2, 5.4, false, 0.0)).collect::<Vec<_>>(),
        vec![sack(cfg, 2.0, 12.5, FLOOR - 0.2, 2.4, 6.0, true, 15.0)],
    ]
    .concat();
    let g = union(&[vec![g.clone(), lad], gear, sacks].concat()).translate(xc, 0.0, 0.0);
    // millrace trough, bearings and sluice gate (world coords)
    let yb = 25.0;
    // floor, keyed into the wall
    let trough =
        vec![bx(xe - 0.4, 37.0, -yb, yb, 0.0, 1.2), bx(24.0, 25.4, -yb, yb, 0.0, 6.0), bx(35.6, 37.0, -yb, yb, 0.0, 6.0)];
    let mut tcuts = Vec::new();
    // plank seams on the outer faces
    for zz in [2.0, 4.0] {
        tcuts.extend([
            bx(36.75, 38.0, -yb - 1.0, yb + 1.0, zz - 0.17, zz + 0.17),
            bx(23.6, 24.25, -yb - 1.0, yb + 1.0, zz - 0.17, zz + 0.17),
        ]);
    }
    let stakes =
        [-21.0, -11.0, 11.0, 21.0].into_iter().map(|y| bx(37.0 - 0.1, 37.7, y - 0.8, y + 0.8, 0.0, 6.6)).collect::<Vec<_>>();
    let ties = [-23.6].into_iter().map(|y| bx(24.0, 37.0, y - 0.8, y + 0.8, 6.0 - 0.01, 7.2)).collect::<Vec<_>>();
    let water = bx(25.4, 35.6, -yb, 20.6, 1.19, 1.8);
    let ripples = [
        arange(-23.0, -6.5, 2.7).into_iter().map(|y| bx(25.9, 35.1, y - 0.3, y + 0.3, 1.7, 2.05)).collect::<Vec<_>>(),
        arange(7.0, 19.5, 2.9).into_iter().map(|y| bx(25.9, 35.1, y - 0.3, y + 0.3, 1.7, 2.05)).collect::<Vec<_>>(),
    ]
    .concat();
    // head water behind the gate
    let pond = bx(25.4, 35.6, 23.4, yb, 1.19, 4.2);
    let rn = 1.3 + clr;
    let brg_in = notched_block(cfg, xe - 0.4, 24.6, -2.6, 2.6, za - 4.0, za + 2.2, za, rn);
    let brg_in_k = hull(&[bx(xe - 0.4, xe, -2.2, 2.2, za - 7.0, za - 4.0), bx(xe - 0.4, 24.6, -2.2, 2.2, za - 4.01, za - 4.0)]);
    let brg_out = notched_block(cfg, 35.6, 37.4, -2.6, 2.6, 1.0, za + 2.2, za, rn);
    // rack rod and its handle
    let gate = vec![
        bx(24.0, 25.4, 20.6, 23.4, 0.0, 15.0),
        bx(35.6, 37.0, 20.6, 23.4, 0.0, 15.0),
        bx(24.0, 37.0, 20.6, 23.4, 15.0, 16.6),
        planks(25.4, 35.6, 4.0, 10.5, 21.4, 22.6, false, 2.1, 0.3),
        cyl(30.5, 22.0, 10.4, cfg.fdm_min(0.6, 1.0), 9.2, 12),
        bx(28.0, 33.0, 21.4, 22.6, 19.0, 20.0),
    ];
    let race =
        diff(&union(&[trough, stakes, ties, gate, vec![water, pond, brg_in, brg_in_k, brg_out], ripples].concat()), &tcuts);
    let walls_piece = union(&[g, race]);
    // upper floor (stone floor), drops onto the ground floor on a locating lip
    let uf = vec![
        ("front", vec![win(-14.0, 9.0, 7.0, 9.0, true), win(5.0, 9.0, 7.0, 9.0, true)]),
        ("back", vec![win(-6.0, 9.0, 7.0, 9.0, true), win(14.0, 9.0, 7.0, 9.0, true)]),
        ("left", vec![Opening { kind: "door", u: 0.0, z0: FLOOR, w: 10.0, h: 17.0, leaf: "both", ..Default::default() }]),
        ("right", vec![win(0.0, 10.0, 6.0, 7.0, true)]),
    ];
    let mut rng_u = Rng::new((seed + 3) as u64);
    let up = walls(cfg, w, d, hu, &uf, "timber", &mut rng_u, 0.0, 0.0, 2.4, 2.0);
    let up = &up - &floorboards(w, d, FLOOR, 2.4, 3.0);
    // trap over the ladder
    let (hx0, hx1, hy0, hy1) = (-22.5, -15.0, 9.5, 17.0);
    let up = &up - &bx(hx0, hx1, hy0, hy1, -1.0, FLOOR + 1.0);
    let trap = diff(
        &bx(hx0, hx1, 1.0, 8.0, FLOOR - 0.1, FLOOR + 0.8),
        &[3.3, 5.7]
            .into_iter()
            .map(|y| bx(hx0 - 1.0, hx1 + 1.0, y - 0.17, y + 0.17, FLOOR + 0.5, FLOOR + 1.0))
            .collect::<Vec<_>>(),
    );
    let ring = &cyl(hx1 - 1.6, 4.5, FLOOR + 0.7, 0.9, 0.5, 16) - &cyl(hx1 - 1.6, 4.5, FLOOR, cfg.pick(0.45, 0.3), 3.0, 12);
    let z0 = FLOOR - 0.2;
    let stones = vec![
        hopper_frame(cfg, x_tun, 0.0, z0),
        dressed_stone(cfg, -12.0, -8.0, z0, 6.5, 2.6, false),
        dressed_stone(cfg, 1.5, -9.5, z0 + 1.2, 6.0, 2.4, true),
    ];
    let blocks = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(1.5 + s * 3.5 - 1.0, 1.5 + s * 3.5 + 1.0, -14.0, -5.0, z0, z0 + 1.3))
        .collect::<Vec<_>>();
    // mill bill on the floor
    let tools = vec![
        rod(v(-5.0, -2.0, z0 + 0.5), v(-1.0, 1.5, z0 + 0.5), cfg.r_haft(0.5), cfg.seg(24)),
        bx(-5.8, -4.2, -2.8, -1.2, z0, z0 + 1.4),
    ];
    let usacks = [
        (0..3).map(|k| sack(cfg, -2.0 + 4.6 * k as f64, 16.0, z0, 2.2, 5.4, false, 0.0)).collect::<Vec<_>>(),
        vec![sack(cfg, -8.0, 3.0, z0, 2.4, 6.0, true, -30.0)],
    ]
    .concat();
    let up = union(&[vec![up.clone(), trap, ring], stones, blocks, tools, usacks].concat()).translate(xc, 0.0, hg);
    let up = &up + &lip_frame(w, d, hg + 0.2, 3.2, 2.4, 1.6, 0.0).translate(xc, 0.0, 0.0);
    // roof with the sack hoist under the west gable, over the loading door
    let mut rng_r = Rng::new((seed + 1) as u64);
    let hw = hg + hu;
    let (roof, _) = gable_roof(cfg, w, d, hw, &mut rng_r, 50.0, "shingle", 2.6, 2.0, 2.4, "plank", None, None, 3.0, None);
    let zb = hw + 13.0;
    let hoist_ = hoist(cfg, -w / 2.0, zb);
    let x_r = -w / 2.0 - 4.8 + 1.7;
    let hs = sack(cfg, 0.0, 0.0, 0.0, 2.0, 5.6, false, 0.0).translate(x_r - 1.0, 0.0, zb - 13.0 - 1.4 - 5.6);
    let roof = union(&[roof.clone(), hoist_, hs]).translate(xc, 0.0, 0.0);
    let wheel = water_wheel(cfg, 26.2, 34.8, za, 16.8, [23.0, 37.2]);
    let mut pieces = vec![("walls", walls_piece), ("upper", up), ("roof", roof), ("wheel", wheel)];
    make_room(&mut pieces, "wheel", "walls", 60.0, 80.0);
    Ok(Built { pieces, info: Vec::new() })
}

/// Grain sack: upright (a squat bag with a tied neck and tuft) or lying on its side along X,
/// rotated by ang degrees about Z.
fn sack(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, lying: bool, ang: f64) -> Manifold {
    let seg = cfg.seg(32);
    let m;
    if lying {
        let body = sphere(1.0, seg).scale(h * 0.5, r, r * 0.78).translate(0.0, 0.0, r * 0.62);
        let neck = cyl_x(0.0, r * 0.62, r * 0.42, h * 0.42, h * 0.62, seg);
        let tuft = sphere(1.0, 16).scale(0.6, r * 0.5, r * 0.5).translate(h * 0.64, 0.0, r * 0.62);
        m = &union(&[body.clone(), neck.clone(), tuft.clone()]) ^ &bx(-h, h, -2.0 * r, 2.0 * r, 0.0, 3.0 * r);
    } else {
        let body = sphere(1.0, seg).scale(r, r * 0.85, h * 0.46).translate(0.0, 0.0, h * 0.4);
        let neck = cone(0.0, 0.0, h * 0.78, r * 0.42, r * 0.36, h * 0.16, seg);
        let tuft = sphere(1.0, 16).scale(r * 0.5, r * 0.45, 0.7).translate(0.0, 0.0, h * 0.95);
        m = &union(&[body, neck, tuft]) ^ &bx(-2.0 * r, 2.0 * r, -2.0 * r, 2.0 * r, 0.0, 2.0 * h);
    }
    m.rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Millstone with its grinding face up: eight harps, each a leading furrow tangent to a small
/// circle round the eye plus two shorter furrows parallel to it, and the eye through the middle.
fn dressed_stone(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, band: bool) -> Manifold {
    let seg = cfg.seg(64);
    let disc = cyl(x, y, z, r, h, seg);
    let (gw, gd, sp) = (cfg.pick(0.5, 1.0), cfg.pick(0.45, 0.6), cfg.pick(1.4, 2.4));
    let mut cuts = Vec::new();
    for k in 0..8 {
        let a = 360.0 * k as f64 / 8.0;
        for (j, x0) in [r * 0.22, r * 0.5, r * 0.72].into_iter().enumerate() {
            let off = r * 0.2 + j as f64 * sp;
            // FDM: leading furrows only, so no thin wedges where harps converge
            if cfg.fdm && j != 0 {
                continue;
            }
            let g = bx(x0, r + 1.0, off - gw / 2.0, off + gw / 2.0, z + h - gd, z + h + 1.0);
            cuts.push(g.rotate(0.0, 0.0, a).translate(x, y, 0.0));
        }
    }
    // the eye goes right through; the runner stone stands on blocks, so a 0.6 mm eye floor is a membrane
    // over air (#507, #511)
    cuts.push(cyl(x, y, z - 1.0, r * 0.2, h + 1.6, cfg.seg(32)));
    let mut st = diff(&disc, &cuts);
    // iron hoop round the runner stone (too shallow to print on FDM)
    if band && !cfg.fdm {
        st = &st + &(&cyl(x, y, z + h * 0.35, r + 0.35, h * 0.3, seg) - &cyl(x, y, z, r - 0.5, h + 1.0, seg));
    }
    st
}

/// Undershot wheel in the YZ plane, axle along X at (y = 0, z = za): two rims, sixteen radial
/// floats between them, eight spokes on each side, an iron-banded hub and the axle pin whose ends
/// (pin = (xa, xb)) drop into the bearing notches.
fn water_wheel(cfg: &Cfg, x0: f64, x1: f64, za: f64, r: f64, pin: [f64; 2]) -> Manifold {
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
fn notched_block(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64, za: f64, rn: f64) -> Manifold {
    diff(
        &bx(x0, x1, y0, y1, z0, z1),
        &[cyl_x(0.0, za, rn, x0 - 1.0, x1 + 1.0, cfg.seg(32)), bx(x0 - 1.0, x1 + 1.0, -rn, rn, za, z1 + 1.0)],
    )
}

/// Pit wheel inside the mill on the wheel shaft: rim, crossed arms, hub and face cogs on its -X
/// face, the shaft running out to the inner face of the wall at x_wall.
fn pit_wheel(cfg: &Cfg, xc: f64, za: f64, r: f64, x_wall: f64) -> Manifold {
    let seg = cfg.seg(64);
    let th = 1.6;
    let rim = &cyl_x(0.0, za, r, xc - th / 2.0, xc + th / 2.0, seg) - &cyl_x(0.0, za, r - 1.5, xc - 2.0, xc + 2.0, seg);
    let arms = [0.0, 90.0]
        .into_iter()
        .map(|a| bx(xc - 0.7, xc + 0.7, -r + 0.8, r - 0.8, -0.8, 0.8).rotate(a, 0.0, 0.0).translate(0.0, 0.0, za))
        .collect::<Vec<_>>();
    let hub = cyl_x(0.0, za, 2.2, xc - 1.2, xc + 1.2, cfg.seg(32));
    let cog = cfg.fdm_min(1.0, 1.2);
    let cogs = (0..20)
        .map(|k| {
            bx(xc - th / 2.0 - 1.2, xc - th / 2.0 + 0.1, -cog / 2.0, cog / 2.0, r - 1.4, r - 1.4 + cog)
                .rotate(360.0 * k as f64 / 20.0, 0.0, 0.0)
                .translate(0.0, 0.0, za)
        })
        .collect::<Vec<_>>();
    let shaft = cyl_x(0.0, za, 1.6, xc, x_wall + 0.3, cfg.seg(16));
    union(&[vec![rim, hub, shaft], arms, cogs].concat())
}

/// Wallower as a lantern pinion: two discs joined by ten round staves.
fn lantern(cfg: &Cfg, x: f64, y: f64, z0: f64, r: f64) -> Manifold {
    let seg = cfg.seg(48);
    let st = cfg.fdm_min(0.6, 1.0);
    let discs = vec![cyl(x, y, z0, r, 1.0, seg), cyl(x, y, z0 + 4.0, r, 1.0, seg)];
    let staves = linspace_open(0.0, 2.0 * PI, 10)
        .map(|a| cyl(x + (r - 0.8) * a.cos(), y + (r - 0.8) * a.sin(), z0 + 0.5, st, 4.0, 12))
        .collect::<Vec<_>>();
    union(&[discs, staves].concat())
}

fn ladder(cfg: &Cfg, p0: [f64; 2], p1: [f64; 2], y0: f64, y1: f64, n: i64) -> Manifold {
    let rr = cfg.r_haft(0.6);
    let mut parts =
        [y0, y1].into_iter().map(|y| rod(v(p0[0], y, p0[1]), v(p1[0], y, p1[1]), rr, cfg.seg(24))).collect::<Vec<_>>();
    for k in 1..n {
        let f = k as f64 / n as f64;
        let (xx, zz) = (p0[0] + f * (p1[0] - p0[0]), p0[1] + f * (p1[1] - p0[1]));
        parts.push(rod(v(xx, y0, zz), v(xx, y1, zz), cfg.r_haft(0.45), cfg.seg(24)));
    }
    union(&parts)
}

/// Stone tun (stave casing round the working pair), horse frame on its lid, grain hopper and a
/// feed shoe, plus the meal spout running down to a sack. z0 = floor top.
fn hopper_frame(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let seg = cfg.seg(64);
    let (rt, ht) = (7.0, 4.6);
    let tun = cyl(x, y, z0, rt, ht, seg);
    let stv = if !cfg.fdm {
        arange(0.0, 360.0, 360.0 / 28.0)
            .into_iter()
            .map(|a| bx(rt - 0.35, rt + 1.0, -0.17, 0.17, z0 + 0.4, z0 + ht - 0.4).rotate(0.0, 0.0, a).translate(x, y, 0.0))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let (hp, hh) = (cfg.pick(0.3, 0.5), cfg.pick(0.7, 1.1));
    let hoops = [z0 + 0.9, z0 + ht - 0.9 - hh].into_iter().map(|zz| cyl(x, y, zz, rt + hp, hh, seg)).collect::<Vec<_>>();
    let lid = cyl(x, y, z0 + ht, rt - 0.6, 0.6, seg);
    let zt = z0 + ht + 0.6;
    let legs = [-1.0, 1.0]
        .into_iter()
        .flat_map(|sx| {
            [-1.0, 1.0].into_iter().map(move |sy| {
                rod(
                    v(x + sx * 4.2, y + sy * 4.2, zt - 0.1),
                    v(x + sx * 3.2, y + sy * 3.2, zt + 5.0),
                    cfg.r_haft(0.55),
                    cfg.seg(24),
                )
            })
        })
        .collect::<Vec<_>>();
    let zh = zt + 5.0;
    let hop = hull(&[
        bx(x - 1.4, x + 1.4, y - 1.4, y + 1.4, zh - 0.5, zh - 0.49),
        bx(x - 4.8, x + 4.8, y - 4.8, y + 4.8, zh + 4.6, zh + 4.61),
    ]);
    let wt = cfg.fdm_min(0.8, 1.2);
    let hop_in = hull(&[
        bx(x - 1.4 + wt, x + 1.4 - wt, y - 1.4 + wt, y + 1.4 - wt, zh + 0.4, zh + 0.41),
        bx(x - 4.8 + wt, x + 4.8 - wt, y - 4.8 + wt, y + 4.8 - wt, zh + 4.7, zh + 4.71),
    ]);
    let grain = &sphere(1.0, cfg.seg(32)).scale(3.6, 3.6, 1.6).translate(x, y, zh + 3.4)
        ^ &bx(x - 5.0, x + 5.0, y - 5.0, y + 5.0, zh, zh + 4.2);
    let hopper = union(&[diff(&hop, &[hop_in]), grain]);
    let shoe = rod(v(x, y, zh - 0.3), v(x, y, zt), 1.0, cfg.seg(24));
    // meal spout from the side of the tun down to a sack on the floor
    let spout = rod(v(x + 1.0, y - rt + 0.3, z0 + 1.6), v(x + 2.2, y - rt - 2.6, z0 + 3.6), cfg.fdm_min(0.8, 1.0), cfg.seg(24));
    let sack_ = sack(cfg, x + 2.2, y - rt - 3.4, z0, 2.2, 5.2, false, 0.0);
    union(&[vec![diff(&tun, &stv), lid, shoe, hopper, spout, sack_], hoops, legs].concat())
}
