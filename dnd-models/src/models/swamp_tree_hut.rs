//! Cypress Tree Hut (2x2). Pieces: base, hut, roof, crown.
use crate::geom::{linspace, v};
use crate::kits::swamp::{WATER, footing, jar, lily_pad, reed_mat, reeds, round_pile, sack, socket, water_plate};
use crate::kits::village::{CLEAR, G, T, arange, at, bx, cone, cyl, diff, hull, revolve, rod, section, sphere, union};
use crate::kits::village_organic::{cradle, woven_wall};
use crate::kits::village_props::{cross_brace, deck, pin, walks_rope};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// trunk axis
const TC: [f64; 2] = [-7.8, 8.8];
/// trunk top (crown seat)
const Z_T: f64 = 84.0;
/// bark ridges stand this far proud of r(z)
const RIDGE: f64 = 0.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 303;
    let mut rng = Rng::new(seed);
    let z_p = 20.0;
    let pr = 1.8;
    let pile_xy = vec![[-14.7, -8.5], [0.0, -17.0], [14.7, -8.5], [14.7, 8.5], [6.0, 16.5]];
    // hut wall outer / inner radius
    let (rw, ri) = (22.4, 22.4 - T);
    // platform radius
    let rp = 24.6;
    let hw = 33.0;
    // clearance hole round the trunk
    let hole = trunk_r(z_p) + RIDGE + 0.4;
    // base
    let plate = water_plate(
        cfg,
        2.0,
        2.0,
        &mut rng,
        &[pile_xy.iter().map(|&[x, y]| [x, y, pr]).collect::<Vec<_>>(), vec![[TC[0], TC[1], 12.0]]].concat(),
        None,
        &[],
    );
    let piles = pile_xy.iter().copied().map(|[x, y]| round_pile(cfg, x, y, 0.6, z_p, pr, &mut rng, true)).collect::<Vec<_>>();
    let feet = pile_xy.iter().copied().map(|[x, y]| footing(cfg, x, y, WATER, pr, &mut rng, "mud")).collect::<Vec<_>>();
    let braces = vec![
        cross_brace(cfg, pile_xy[0], pile_xy[1], 5.0, 16.0, pr, true),
        cross_brace(cfg, pile_xy[1], pile_xy[2], 5.0, 16.0, pr, true),
        cross_brace(cfg, pile_xy[2], pile_xy[3], 5.0, 16.0, pr, false),
    ];
    let trunk_ = trunk(cfg, &mut rng);
    // four limbs cradle the platform between the piles, clear of the pegs and the trapdoor
    let limbs = cradle(cfg, TC[0], TC[1], &trunk_r, z_p, &[-42.0, -98.0, 82.0, 152.0], 12.0, &mut rng.spawn(), 1.6, 26.0, 0.1);
    let roots_ = roots(cfg, &mut rng, [20.0, 85.0, 150.0, 205.0, 260.0, 320.0]);
    let mut knees = Vec::new();
    for [x, y, h, r] in [
        [-20.0, -14.0, 5.5, 1.9],
        [-12.0, -20.0, 4.0, 1.6],
        [8.0, -8.0, 6.5, 2.1],
        [19.5, 1.0, 4.5, 1.7],
        [-21.0, 19.0, 6.0, 1.8],
        [-1.0, 21.5, 4.2, 1.6],
        [21.0, 20.0, 5.0, 1.8],
        [-4.0, -8.0, 3.6, 1.5],
    ] {
        knees.push(knee(cfg, x, y, h, r, &mut rng));
    }
    // spiral ladder: pegs driven into the trunk, winding up to the trapdoor, tied by a hand rope
    let a_top = 40.0;
    let zs = arange(z_p - 1.6, 4.5, -2.6).iter().rev().copied().collect::<Vec<_>>();
    let mut pegs = Vec::new();
    let mut tips = Vec::new();
    let prr = cfg.r_haft(0.7);
    for (k, z) in zs.iter().copied().enumerate() {
        let a = (a_top - 55.0 * (zs.len() as i64 - 1 - k as i64) as f64).to_radians();
        let (c, s) = (a.cos(), a.sin());
        let (r0, r1) = (trunk_r(z) - 1.0, trunk_r(z) + 5.2);
        let p0 = v(TC[0] + r0 * c, TC[1] + r0 * s, z);
        let p1 = v(TC[0] + r1 * c, TC[1] + r1 * s, z);
        pegs.push(rod(p0, p1, prr, cfg.seg(24)));
        pegs.push(at(&sphere(prr * 1.3, cfg.seg(16)), p1));
        tips.push(v(p1[0], p1[1], z + prr * 1.1));
    }
    let rope = tips[..tips.len() - 1]
        .iter()
        .copied()
        .zip(tips[1..].iter().copied())
        .map(|(a_, b)| walks_rope(cfg, a_.0, b.0, 0.4, cfg.r_haft(0.45), 2.5))
        .collect::<Vec<_>>();
    let deco = vec![
        reeds(cfg, -21.0, -2.0, 6, &mut rng, 2.4, 1.5, [6.0, 10.0]),
        reeds(cfg, 20.0, -20.0, 6, &mut rng, 2.4, 1.5, [6.0, 10.0]),
        reeds(cfg, 12.0, 21.0, 5, &mut rng, 2.4, 1.2, [6.0, 9.0]),
        lily_pad(cfg, -9.0, -14.0, 2.4, &mut rng),
        lily_pad(cfg, 10.0, -20.5, 2.0, &mut rng),
        lily_pad(cfg, 20.5, 12.0, 2.0, &mut rng),
        lily_pad(cfg, -21.5, 7.0, 1.8, &mut rng),
    ];
    let hx = G - 0.05;
    let base = &union(&[vec![plate], piles, feet, braces, vec![trunk_, limbs, roots_], knees, pegs, rope, deco].concat())
        ^ &bx(-hx, hx, -hx, hx, -1.0, Z_T + 5.0);
    // the build number is engraved in Python
    let base = union(&[base, pin(cfg, TC[0], TC[1], Z_T)]);
    // hut: round platform, round woven wall, doorway, windows, trapdoor, furnishings
    let (deck_, zt) = deck(cfg, &[(-rp, rp, -rp, rp, "y", vec!["x0", "x1", "y0", "y1"])], &mut rng, z_p, &pile_xy);
    let mut deck_ = &deck_ ^ &cyl(0.0, 0.0, z_p - 1.0, rp, 10.0, cfg.seg(128));
    if !cfg.fdm {
        deck_ = diff(
            &deck_,
            &[&cyl(0.0, 0.0, zt - 0.3, rp - 1.2 + 0.17, 1.0, cfg.seg(128))
                - &cyl(0.0, 0.0, zt - 1.0, rp - 1.2 - 0.17, 3.0, cfg.seg(128))],
        );
    }
    // trapdoor centre, over the top peg
    let td_r = trunk_r(z_p) + 5.0;
    let ta = a_top.to_radians();
    let (tdx, tdy) = (TC[0] + td_r * ta.cos(), TC[1] + td_r * ta.sin());
    let tds = 5.4;
    let trap =
        bx(-tds / 2.0, tds / 2.0, -tds / 2.0, tds / 2.0, z_p - 1.0, zt + 1.0).rotate(0.0, 0.0, a_top).translate(tdx, tdy, 0.0);
    let deck_ = diff(&deck_, &[cyl(TC[0], TC[1], z_p - 1.0, hole, 10.0, cfg.seg(64)), trap]);
    // trapdoor rim and the plank lid standing open on its outer edge
    let fr = cfg.pick(0.9, 1.1);
    let rim = (&bx(-tds / 2.0 - fr, tds / 2.0 + fr, -tds / 2.0 - fr, tds / 2.0 + fr, zt - 0.1, zt + 0.5)
        - &bx(-tds / 2.0, tds / 2.0, -tds / 2.0, tds / 2.0, zt - 1.0, zt + 1.0))
        .rotate(0.0, 0.0, a_top)
        .translate(tdx, tdy, 0.0);
    let lt = cfg.pick(0.9, 1.1);
    let lid = bx(tds / 2.0 + fr - lt, tds / 2.0 + fr, -tds / 2.0, tds / 2.0, zt, zt + tds)
        .rotate(0.0, 0.0, a_top)
        .translate(tdx, tdy, 0.0);
    // wall (hut-local z from 0 at the floor)
    let seg = cfg.seg(128);
    let wall = &cyl(0.0, 0.0, 0.0, rw, hw, seg) - &cyl(0.0, 0.0, -1.0, ri, hw + 2.0, seg);
    let tex = woven_wall(cfg, rw, 0.0, hw - 0.4, 28);
    let (door_w, door_h) = (14.0, 30.5);
    let mut cuts = vec![bx(-door_w / 2.0, door_w / 2.0, -rw - 3.0, -ri + 1.5, -0.5, door_h)];
    let win_a = [10.0_f64, 200.0];
    for a in win_a {
        cuts.push(bx(-3.6, 3.6, ri - 1.5, rw + 3.0, 14.0, 22.0).rotate(0.0, 0.0, a - 90.0));
    }
    let mut posts = Vec::new();
    for a in [-55.0_f64, 45.0, 80.0, 120.0, 165.0, 235.0, 300.0] {
        posts.push(cyl((rw + 0.2) * a.to_radians().cos(), (rw + 0.2) * a.to_radians().sin(), 0.0, 1.4, hw - 0.6, cfg.seg(20)));
    }
    let mut dress = Vec::new();
    let xp = door_w / 2.0 + 1.1;
    let yp = -(rw.powi(2) - xp.powi(2)).sqrt() + 0.2;
    dress.extend([-1.0, 1.0].into_iter().map(|s| cyl(s * xp, yp, 0.0, 1.2, door_h + 2.2, cfg.seg(20))));
    dress.push(rod(v(-xp - 1.6, -rw + 1.0, door_h + 1.2), v(xp + 1.6, -rw + 1.0, door_h + 1.2), 1.2, cfg.seg(24)));
    let br = cfg.r_haft(0.5);
    for a in win_a {
        let f = |m: &Manifold| m.rotate(0.0, 0.0, a - 90.0);
        let yc = ri + T / 2.0;
        dress.push(f(&union(&[
            rod(v(-5.4, rw + 0.4, 13.2), v(5.4, rw + 0.4, 13.2), 0.9, cfg.seg(24)),
            rod(v(-5.4, rw + 0.4, 22.8), v(5.4, rw + 0.4, 22.8), 0.9, cfg.seg(24)),
            rod(v(0.0, yc, 13.6), v(0.0, yc, 22.4), br, cfg.seg(24)),
            rod(v(-4.0, yc, 18.0), v(4.0, yc, 18.0), br, cfg.seg(24)),
        ])));
    }
    let walls = diff(&union(&[vec![wall, tex], posts].concat()), &cuts);
    let walls = union(&[vec![walls], dress].concat());
    // furnishings: sleeping mat with pillow, jars, sacks, a stump stool, a bundle of herbs on the wall
    let inner = vec![
        reed_mat(cfg, -16.0, -10.0, -9.0, 0.0),
        sphere(1.0, cfg.seg(24)).scale(2.6, 1.6, 1.0).translate(-13.0, -1.8, 0.9),
        jar(cfg, 12.5, 9.0, -0.1, 1.9, 5.2),
        jar(cfg, 15.0, 5.8, -0.1, 1.6, 4.4),
        jar(cfg, 9.8, 12.0, -0.1, 1.4, 3.8),
        sack(cfg, -16.5, 4.0, -0.1, 1.9),
        sack(cfg, -15.0, 7.4, -0.1, 1.7),
        cone(-11.0, -12.5, -0.1, 1.9, 1.7, 4.6, cfg.seg(24)),
    ];
    let hut = union(&[vec![walls], inner].concat()).translate(0.0, 0.0, zt);
    let hut = union(&[deck_, hut, rim, lid]);
    // roof: conical thatch shell with a 45-degree underside, locating lip ring, collar round the trunk
    let z_e = zt + hw;
    let (re, p) = (rp, 45.0_f64);
    let tp = p.to_radians().tan();
    let th = 3.5;
    let rin = re - th / p.to_radians().sin();
    let a_tip = 2.4;
    let z_ap = z_e + (re - a_tip) * tp;
    let mut courses = Vec::new();
    let (mut z, mut k) = (z_e, 0.0);
    while z < z_ap - 1e-06 {
        let z1 = (z + 2.4).min(z_ap);
        let lo = re - (z - z_e) / tp + (if k != 0.0 { 0.45 } else { 0.0 });
        let hi = re - (z1 - z_e) / tp;
        let lip = cfg.pick(0.8, 1.2).min((z1 - z) * 0.5);
        courses.push(union(&[cyl(0.0, 0.0, z, lo, lip, seg), cone(0.0, 0.0, z + lip - 0.01, lo, hi, z1 - z - lip + 0.01, seg)]));
        (z, k) = (z1, k + 1.0);
    }
    let shell = union(&courses);
    let shell = diff(&shell, &[cone(0.0, 0.0, z_e - 0.01, rin, 0.01, rin * tp, seg)]);
    let lip = &cyl(0.0, 0.0, z_e - 3.0, ri - CLEAR, 3.5, seg) - &cyl(0.0, 0.0, z_e - 4.0, ri - CLEAR - 1.6, 6.0, seg);
    let rh = trunk_r(z_e) + RIDGE + 0.5;
    let cone_out = cone(0.0, 0.0, z_e, re + 1.5, 0.01, (re + 1.5) * tp, seg);
    let collar = &cyl(TC[0], TC[1], z_e, rh + 1.8, 40.0, cfg.seg(48)) ^ &cone_out;
    let finial = union(&[
        cone(0.0, 0.0, z_ap - 1.6, a_tip + 1.0, 1.2, 2.6, cfg.seg(32)),
        sphere(1.5, cfg.seg(24)).translate(0.0, 0.0, z_ap + 1.4),
    ]);
    let roof = union(&[shell, lip, collar, finial]);
    let roof = diff(&roof, &[cyl(TC[0], TC[1], z_e - 5.0, rh, 60.0, cfg.seg(48))]);
    // crown: flat-topped cypress canopy on a short stub, seated on the trunk-top pin
    let zc = Z_T;
    let rs = trunk_r(Z_T) + 0.2;
    let stub = cone(TC[0], TC[1], zc, rs, rs - 0.6, 4.5, cfg.seg(32));
    let mut pads = Vec::new();
    let mut limbs = Vec::new();
    let n = 9;
    for j in 0..n {
        let a = 2.0 * PI * (j as f64 + rng.uniform(-0.25, 0.25)) / n as f64;
        let rr = if j % 2 != 0 { rng.uniform(6.0, 9.5) } else { rng.uniform(8.0, 10.0) };
        let (c, s) = (a.cos(), a.sin());
        let (px, py) = (TC[0] + rr * c, TC[1] + rr * s);
        limbs.push(rod(
            v(TC[0] + 1.5 * c, TC[1] + 1.5 * s, zc + 2.5),
            v(TC[0] + (rr - 1.0) * c, TC[1] + (rr - 1.0) * s, zc + 8.5),
            cfg.r_haft(1.0),
            cfg.seg(24),
        ));
        pads.push(
            sphere(1.0, cfg.seg(32))
                .scale(rng.uniform(4.2, 5.6), rng.uniform(3.6, 4.6), rng.uniform(2.1, 2.6))
                .rotate(0.0, 0.0, a.to_degrees() + rng.uniform(-25.0, 25.0))
                .translate(px, py, zc + 9.0 + rng.uniform(-0.6, 0.4)),
        );
    }
    pads.push(sphere(1.0, cfg.seg(32)).scale(7.0, 6.5, 2.8).translate(TC[0], TC[1], zc + 9.0));
    let z_cut = zc + 10.4;
    let mut tufts = Vec::new();
    if !cfg.fdm {
        for _ in 0..40 {
            let a = rng.uniform(0.0, 2.0 * PI);
            let rr = rng.uniform(1.5, 6.0);
            tufts.push(sphere(rng.uniform(1.0, 1.5), cfg.seg(16)).translate(
                TC[0] + rr * a.cos(),
                TC[1] + rr * a.sin(),
                zc + 7.2,
            ));
        }
    }
    let canopy = &union(&[pads, tufts].concat()) ^ &bx(-G, G, -G, G, zc + 5.6, z_cut);
    let crown = diff(
        &(&union(&[vec![stub, canopy], limbs].concat()) ^ &bx(-G + 0.1, G - 0.1, -G + 0.1, G - 0.1, zc - 1.0, z_cut)),
        &[socket(cfg, TC[0], TC[1], zc)],
    );
    Ok(Built { pieces: vec![("base", base), ("hut", hut), ("roof", roof), ("crown", crown)], info: Vec::new() })
}

/// Trunk radius at height z: a flared foot easing to 5.2 mm, then a gentle taper above the hut floor.
fn trunk_r(z: f64) -> f64 {
    5.2 + 7.3 * (-(z - WATER) / 5.0).exp() - 0.02 * (z - 24.0).max(0.0)
}

fn trunk(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zs = [linspace(0.6, 12.0, 12).collect::<Vec<_>>(), linspace(14.0, Z_T, 16).collect::<Vec<_>>()].concat();
    let prof =
        [vec![[0.0, zs[0]]], zs.iter().copied().map(|z| [trunk_r(z), z]).collect::<Vec<_>>(), vec![[0.0, zs[zs.len() - 1]]]]
            .concat();
    let body = revolve(&section(&prof), cfg.seg(72)).translate(TC[0], TC[1], 0.0);
    let mut ridges = Vec::new();
    let rr = cfg.r_haft(0.7);
    let n = 18;
    for k in 0..n {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.25, 0.25)) / n as f64;
        let z0 = WATER + rng.uniform(0.0, 3.0);
        let z1 = Z_T - rng.uniform(1.0, 6.0);
        let mut pts = Vec::new();
        for z in linspace(z0, z1, 14) {
            let r = trunk_r(z) + RIDGE - rr;
            let aa = a + 0.04 * (z * 0.15 + k as f64).sin();
            pts.push(v(TC[0] + r * aa.cos(), TC[1] + r * aa.sin(), z));
        }
        let s = cfg.seg(12);
        ridges.extend(pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()).map(|(p, q)| rod(p, q, rr, s)));
        ridges.extend(pts[1..pts.len() - 1].iter().copied().map(|p| at(&sphere(rr, s), p)));
    }
    union(&[vec![body], ridges].concat())
}

fn roots(cfg: &Cfg, rng: &mut Rng, angles: [f64; 6]) -> Manifold {
    let mut out = Vec::new();
    for a in angles {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let l = rng.uniform(13.5, 15.5);
        let inner = sphere(2.4, cfg.seg(20)).translate(TC[0] + 6.5 * c, TC[1] + 6.5 * s, 8.5);
        let mid = sphere(1.0, cfg.seg(20)).scale(2.4, 2.4, 1.6).translate(TC[0] + 10.5 * c, TC[1] + 10.5 * s, WATER + 1.2);
        let tip = sphere(1.0, cfg.seg(20)).scale(1.6, 1.6, 1.0).translate(TC[0] + l * c, TC[1] + l * s, WATER - 0.2);
        out.extend([hull(&[inner, mid.clone()]), hull(&[mid, tip])]);
    }
    union(&out)
}

/// Cypress knee: a lumpy cone standing out of the water with a rounded top.
fn knee(cfg: &Cfg, x: f64, y: f64, h: f64, r: f64, rng: &mut Rng) -> Manifold {
    let k = cone(x, y, WATER - 0.6, r, r * 0.45, h + 0.6, cfg.seg(24));
    let top = sphere(r * 0.55, cfg.seg(20)).scale(1.0, 1.0, 0.8).translate(x, y, WATER + h);
    let bump = sphere(r * 0.5, cfg.seg(16)).translate(
        x + r * 0.5 * rng.uniform(-1.0, 1.0),
        y + r * 0.5 * rng.uniform(-1.0, 1.0),
        WATER + h * 0.35,
    );
    union(&[k, top, bump])
}
