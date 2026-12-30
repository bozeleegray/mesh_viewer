//! Oasis Well (2x2). Pieces: base (one print; solid scenery).
//!
//! The front trough is taken: a camel calf sits in it as in a bathtub, wedged between the rims, eyes closed, a folded cloth
//! on its head and its hind legs crossed on the far end. A thirsty fennec leans on the tub and licks the water off the
//! hoof that hangs over the rim. At the side trough a tortoise stands on another tortoise to reach the water.
use crate::geom::{linspace, modulo, rot, v, M3, V3};
use crate::kits::desert::{trough, water, PH};
use crate::kits::sculpt::vine;
use crate::kits::village::{arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, hull, jar, rod, solid, sphere, union, G};
use crate::kits::village_terrain::ripple_plate;
use crate::rng::Rng;
use crate::sdf::{add, sub, Field, Local, Op};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// Middle of the front trough (18 x 5.2 mm, rim 4.4 mm above the plate, water 1.3 mm lower).
const TUB: [f64; 2] = [0.0, -19.4];
/// The fennec sits in front of the tub and leans on it.
const FENNEC: [f64; 2] = [2.26, -23.2];
/// The lower tortoise, its nose against the side trough (x 18.6 to 23, rim 4 mm above the plate).
const TORTOISE: [f64; 2] = [15.4, -2.0];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(281);
    let hp = G - 0.2;
    let sg = cfg.seg(64);
    let (wx, wy) = (0.0, 2.0);
    let mut parts: Vec<Manifold> = Vec::new();
    // paved apron under the canopy: flagstones with grooved joints
    let apron = cyl(wx, wy, PH - 0.1, 12.0, 0.6, sg);
    let gw = cfg.pick(0.4, 0.6);
    let mut joints = [8.8]
        .into_iter()
        .map(|rr| &cyl(wx, wy, PH + 0.2, rr + gw / 2.0, 1.0, sg) - &cyl(wx, wy, PH, rr - gw / 2.0, 2.0, sg))
        .collect::<Vec<_>>();
    for j in 0..10 {
        let a = 360.0 * j as f64 / 10.0 + 9.0;
        joints.push(bx(7.5, 12.5, -gw / 2.0, gw / 2.0, PH + 0.2, PH + 1.0).rotate(0.0, 0.0, a).translate(wx, wy, 0.0));
    }
    parts.push(diff(&apron, &joints));
    // well curb: coursed stone ring with a 45-degree coping
    let (ro, ri, hc) = (7.2, 5.0, 6.0);
    let curb = &cyl(wx, wy, PH - 0.1, ro, hc, sg) - &cyl(wx, wy, PH + 0.5, ri, 20.0, sg);
    let mut cuts: Vec<Manifold> = Vec::new();
    for (k, z) in arange(PH + 1.6, PH + hc - 1.0, 1.8).into_iter().enumerate() {
        cuts.push(&cyl(wx, wy, z, ro + 1.0, gw, sg) - &cyl(wx, wy, z - 1.0, ro - cfg.pick(0.3, 0.45), 3.0, sg));
        for j in 0..9 {
            let a = 360.0 * (j as f64 + 0.5 * modulo(k as f64, 2.0)) / 9.0;
            cuts.push(bx(ro - 0.4, ro + 1.0, -gw / 2.0, gw / 2.0, z - 1.8 + gw, z).rotate(0.0, 0.0, a).translate(wx, wy, 0.0));
        }
    }
    let curb = diff(&curb, &cuts);
    let coping = &union(&[cone(wx, wy, PH + hc - 0.1, ro, ro + 0.4, 0.4, sg), cyl(wx, wy, PH + hc + 0.3, ro + 0.4, 0.9, sg)])
        - &cyl(wx, wy, PH, ri, 20.0, sg);
    let dark = cyl(wx, wy, PH + 0.4, ri + 0.05, 1.0, sg);
    // FDM: one ripple ring; the outer ring (r 3.6) is sliced near-tangentially by the 7.2 mm clip square (#507)
    parts.extend([curb, coping, dark, water(cfg, wx - 4.0, wx + 4.0, wy - 4.0, wy + 4.0, PH + 1.4, &mut rng, cfg.choose(2, 1))]);
    // pulley frame: two posts with 45-degree knee braces, a cross beam, a grooved wheel, rope and bucket
    let zbm = PH + 26.0;
    let pw = 1.0;
    for sx in [-1.0, 1.0] {
        let px = wx + sx * 8.6;
        parts.push(bx(px - pw, px + pw, wy - pw, wy + pw, PH - 0.1, zbm + 1.2));
        parts.push(rod(v(px, wy, zbm - 4.5), v(px - sx * 4.0, wy, zbm - 0.5), cfg.r_haft(0.6), cfg.seg(24)));
        // overlap the curb (r 7.2) by 0.1 mm instead of touching it along a line
        let pb = pw + 0.5;
        parts.push(bx(px - pb, px + pb, wy - pb, wy + pb, PH - 0.1, PH + 1.6));
    }
    let beam = hull(&[
        cyl_x(wy, zbm, 1.1, wx - 9.8, wx + 9.8, cfg.seg(16)),
        bx(wx - 9.8, wx + 9.8, wy - 0.05, wy + 0.05, zbm - 1.1 * 1.414, zbm - 1.1 * 1.414 + 0.01),
    ]);
    parts.push(beam);
    let wr = 2.6;
    let hw = cfg.pick(0.8, 1.3);
    let wheel = cyl_x(wy, zbm - wr - 0.6, wr, wx - hw, wx + hw, cfg.seg(32));
    let wheel = diff(
        &wheel,
        &[&cyl_x(wy, zbm - wr - 0.6, wr + 1.0, wx - 0.3, wx + 0.3, cfg.seg(32))
            - &cyl_x(wy, zbm - wr - 0.6, wr - 0.5, wx - 1.0, wx + 1.0, cfg.seg(32))],
    );
    let hub = union(&[
        bx(wx - hw - 0.8, wx - hw, wy - 0.6, wy + 0.6, zbm - wr - 1.4, zbm),
        bx(wx + hw, wx + hw + 0.8, wy - 0.6, wy + 0.6, zbm - wr - 1.4, zbm),
        cyl_x(wy, zbm - wr - 0.6, 0.8, wx - hw - 1.0, wx + hw + 1.0, cfg.seg(16)),
    ]);
    parts.extend([wheel, hub]);
    let rr = cfg.r_haft(0.45);
    let zbk = PH + 11.0;
    let ry = wy - wr + 0.4;
    parts.push(rod(v(wx, ry, zbm - wr - 0.6), v(wx, ry, zbk + 3.0), rr, cfg.seg(24)));
    // bucket hanging on the rope (open top, bail handle)
    let bt = cfg.pick(0.7, 1.1);
    let bucket = &cone(wx, ry, zbk, 1.6, 2.0, 2.6, cfg.seg(32))
        - &cone(wx, ry, zbk + 0.7, 1.6 - bt + 0.11, 2.0 - bt + 0.11 + 0.31, 2.6, cfg.seg(32));
    let bail = &rod(v(wx - 1.9, ry, zbk + 2.4), v(wx, ry, zbk + 3.4), rr, cfg.seg(24))
        + &rod(v(wx + 1.9, ry, zbk + 2.4), v(wx, ry, zbk + 3.4), rr, cfg.seg(24));
    parts.extend([bucket, bail]);
    // the other rope end runs to a cleat on the right post
    parts.push(rod(v(wx, wy + wr - 0.4, zbm - wr - 0.6), v(wx + 7.6, wy + 0.6, PH + 13.0), rr, cfg.seg(24)));
    parts.push(bx(wx + 7.4, wx + 8.0, wy - 0.4, wy + 1.4, PH + 12.0, PH + 14.0));
    // shade canopy: a 45-degree pyramid of cloth (1.2 mm thick) on four posts, scalloped valance,
    // hip seams and a knob at the apex
    let ca = 15.0;
    let z0c = PH + 28.0;
    let off = 1.2 * 2.0_f64.sqrt();
    let pyr = |a: f64, z: f64| -> Manifold {
        hull(&[bx(-a, a, -a, a, z, z + 0.001), bx(-0.01, 0.01, -0.01, 0.01, z + a - 0.01, z + a)]).translate(wx, wy, 0.0)
    };
    let canopy = &pyr(ca, z0c) - &pyr(ca, z0c - off);
    let vt = cfg.pick(1.0, 1.2);
    let val = &bx(wx - ca, wx + ca, wy - ca, wy + ca, z0c - 2.6, z0c + 0.05)
        - &bx(wx - ca + vt, wx + ca - vt, wy - ca + vt, wy + ca - vt, z0c - 4.0, z0c + 1.0);
    let mut sc: Vec<Manifold> = Vec::new();
    for u_ in arange(-ca + 2.5, ca - 1.0, 5.0) {
        sc.extend([
            cyl_y(wx + u_, z0c - 2.6, 1.6, wy - ca - 1.0, wy + ca + 1.0, cfg.seg(24)),
            cyl_x(wy + u_, z0c - 2.6, 1.6, wx - ca - 1.0, wx + ca + 1.0, cfg.seg(24)),
        ]);
    }
    let val = diff(&val, &sc);
    let seams = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(rod(
                    v(wx + sx * ca * 0.98, wy + sy * ca * 0.98, z0c + 0.6),
                    v(wx, wy, z0c + ca - 0.2),
                    cfg.r_haft(0.5),
                    cfg.seg(12),
                ));
            }
        }
        list
    };
    let knob = sphere(1.4, cfg.seg(16)).translate(wx, wy, z0c + ca - 0.3);
    parts.extend([canopy, val, knob]);
    parts.extend(seams);
    let cp = 12.6;
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            let (px, py) = (wx + sx * cp, wy + sy * cp);
            parts.push(cyl(px, py, PH - 0.1, 1.1, z0c - PH + (ca - cp) - 0.2, cfg.seg(20)));
            parts.push(cone(px, py, PH - 0.1, 1.8, 1.1, 1.2, cfg.seg(20)));
        }
    }
    // water troughs, jars, palms
    parts.push(trough(cfg, -9.0, 9.0, -22.0, -16.8, 4.4, &mut rng));
    parts.push(trough(cfg, 18.6, 23.0, -9.0, 9.0, 4.0, &mut rng));
    parts.extend([
        jar(cfg, -12.5, -20.0, PH - 0.1, 1.92, 5.44, false),
        jar(cfg, 13.0, -20.5, PH - 0.1, 2.16, 6.12, false),
        jar(cfg, 15.5, -18.0, PH - 0.1, 1.68, 4.76, false),
    ]);
    let palms = vec![
        palm(cfg, -18.5, 18.0, 44.0, 3.5, 315.0, &mut rng, 8, 6.8),
        palm(cfg, -16.5, -14.5, 34.0, 1.0, 200.0, &mut rng, 8, 6.0),
        palm(cfg, 18.5, 18.0, 40.0, 3.0, 225.0, &mut rng, 8, 7.5),
    ];
    parts.extend(palms);
    parts.extend([bather(cfg), fennec(cfg), tortoises(cfg)]);
    let keep = union(
        &[
            vec![
                cyl(wx, wy, 0.0, 12.6, 10.0, sg),
                bx(-10.0, 10.0, -23.0, -16.0, 0.0, 10.0),
                bx(18.0, 24.0, -10.0, 10.0, 0.0, 10.0),
            ],
            [[-18.5, 18.0], [-16.5, -14.5], [18.5, 18.0], [-12.5, -20.0], [13.0, -20.5], [15.5, -18.0]]
                .into_iter()
                .map(|[x, y]| cyl(x, y, 0.0, 4.0, 10.0, cfg.seg(48)))
                .collect::<Vec<_>>(),
            {
                let mut list = Vec::new();
                for sx in [-1.0, 1.0] {
                    for sy in [-1.0, 1.0] {
                        list.push(cyl(wx + sx * cp, wy + sy * cp, 0.0, 2.6, 10.0, cfg.seg(48)));
                    }
                }
                list
            },
        ]
        .concat(),
    );
    let plate = ripple_plate(cfg, hp, &mut rng, &keep, 16.0);
    let base = &union(&[vec![plate], parts].concat()) ^ &bx(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, 0.0, 200.0);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

fn civic_chain(pts: &[V3], rs: &[f64], seg: usize) -> Manifold {
    crate::kits::village::chain(pts, rs, seg)
}

/// Date palm: a leaning, tapering trunk with leaf-scar rings, a crown of arching fronds (midrib
/// with leaflet plates angled down either side) and a cluster of dates under the crown.
fn palm(cfg: &Cfg, x: f64, y: f64, h: f64, lean: f64, lean_deg: f64, rng: &mut Rng, n_fronds: i64, l: f64) -> Manifold {
    let th = lean_deg.to_radians();
    let (dx, dy) = (th.cos(), th.sin());
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    let n = 12;
    for k in 0..n + 1 {
        let t = k as f64 / n as f64;
        let off = lean * t.powf(1.7);
        pts.push(v(x + off * dx, y + off * dy, PH - 0.3 + h * t));
        rs.push(1.9 - 0.7 * t);
    }
    let mut parts = vec![civic_chain(&pts, &rs, cfg.seg(20)), cone(x, y, PH - 0.3, 3.0, 1.9, 2.2, cfg.seg(24))];
    for k in 1..n {
        let p = pts[k as usize];
        parts.push(at(&sphere(1.0, cfg.seg(16)).scale(rs[k as usize] * 1.2, rs[k as usize] * 1.2, 0.6), p));
    }
    let top = pts[pts.len() - 1];
    parts.push(at(&sphere(2.0, cfg.seg(20)).scale(1.0, 1.0, 0.8), top));
    // dates: a bunch of small spheres hanging below the crown
    for _ in 0..9 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let rr = rng.uniform(0.7, 1.2);
        parts.push(sphere(cfg.pick(0.7, 0.8), cfg.seg(12)).translate(
            top[0] + rr * a.cos(),
            top[1] + rr * a.sin(),
            top[2] - rng.uniform(1.8, 3.0),
        ));
    }
    let lt = cfg.pick(1.0, 1.5);
    let rib_r = cfg.r_haft(0.55);
    for j in 0..n_fronds {
        let a = 2.0 * PI * j as f64 / n_fronds as f64 + rng.uniform(-0.2, 0.2);
        let (ca, sa) = (a.cos(), a.sin());
        let lj = l * rng.uniform(0.85, 1.05);
        let mut fp: Vec<V3> = Vec::new();
        for d in linspace(0.0, lj, 7) {
            let f = d / lj;
            fp.push(top + v(d * ca, d * sa, 2.6 * (PI * f * 0.75).sin() - 4.2 * f * f));
        }
        parts.push(civic_chain(&fp, &vec![rib_r; fp.len()], cfg.seg(12)));
        // FDM: each frond is one continuous blade (1.5 mm plate, 3.6 mm tapering to 1.6 mm wide)
        // following the rib, instead of separate leaflets that leave sub-millimeter slivers
        if cfg.fdm {
            let mut segs: Vec<Manifold> = Vec::new();
            for k in 0..fp.len() {
                let f = k as f64 / (fp.len() as f64 - 1.0);
                segs.push(at(&sphere(1.0, cfg.seg(12)).scale(0.9, 1.8 - 1.0 * f, 0.75).rotate(0.0, 0.0, a.to_degrees()), fp[k]));
            }
            for (p0, p1) in segs.windows(2).map(|w| (&w[0], &w[1])) {
                parts.push(hull(&[p0.clone(), p1.clone()]));
            }
            continue;
        }
        for k in 1..fp.len() {
            let p = fp[k];
            let f = k as f64 / (fp.len() as f64 - 1.0);
            let ll = 3.4 * (1.0 - 0.55 * f);
            let w = cfg.pick(1.3, 1.8) * (1.0 - 0.3 * f);
            for side in [-1.0, 1.0] {
                let leaf = hull(&[
                    bx(0.0, 0.1, -w / 2.0, w / 2.0, -lt / 2.0, lt / 2.0),
                    bx(ll - 0.1, ll, -(w * 0.2).max(cfg.pick(0.4, 0.6)), (w * 0.2).max(cfg.pick(0.4, 0.6)), -lt / 2.0, lt / 2.0),
                ]);
                let ang = a.to_degrees() + side * 70.0;
                parts.push(at(&leaf.rotate(0.0, 35.0, 0.0).rotate(0.0, 0.0, ang), p));
            }
        }
    }
    union(&parts)
}

/// Frame of an animal that stands at (x, y, z) and faces `turn` degrees from -Y.
fn stand(x: f64, y: f64, z: f64, turn: f64) -> Local {
    Local { c: v(x, y, z), r: rot(0.0, 0.0, turn), s: 1.0 }
}

/// The solid of an animal, cut off just below the sand.
fn body(cfg: &Cfg, ops: &[Op]) -> Manifold {
    &solid(Field::from_ops(ops, cfg.vox(0.1), 0.6)) ^ &bx(-40.0, 40.0, -40.0, 40.0, PH - 0.3, PH + 40.0)
}

/// The camel calf in the front trough, its back against the left end, and the water it has spilled. Heights are those of
/// the building: rim 6.4, water 5.1.
fn bather(cfg: &Cfg) -> Manifold {
    let l = stand(TUB[0], TUB[1], 0.0, 0.0);
    let line = cfg.pick(0.16, 0.25);
    let mut o = vec![
        // the seat fills the trough from wall to wall, so that no hollow is left under the back
        add(l.cone(v(-6.6, 0.0, 5.6), v(1.5, 0.0, 5.6), 1.4, 1.4), 0.0),
        add(l.cone(v(0.8, 0.0, 6.6), v(-4.2, 0.0, 9.6), 2.5, 2.3), 0.2),
        // the round belly, and the hump as a cushion on the end wall
        add(l.sphere(v(-1.25, 0.0, 8.9), 2.4), 0.4),
        add(l.cone(v(-4.8, 0.0, 8.6), v(-9.0, 0.0, 7.7), 2.2, 1.4), 0.5),
        add(vine(&[v(-4.4, 0.0, 10.8), v(-3.9, 0.0, 12.8), v(-4.5, 0.0, 15.0), v(-4.6, 0.0, 16.7)].map(|q| l.p(q)), &[1.8, 1.3, 1.1, 1.1]), 0.5),
    ];
    // the near foreleg hangs over the rim, the far one lies on the belly
    for (pts, k) in [
        ([v(-3.6, -1.7, 9.6), v(-2.4, -3.0, 7.4), v(-1.95, -3.1, 5.4)], 0.3),
        ([v(-3.6, 1.6, 10.2), v(-1.6, 2.5, 11.4), v(0.0, 1.0, 11.2)], 0.15),
    ] {
        o.push(add(l.cone(pts[0], pts[1], 1.1, 0.7), k));
        o.push(add(l.sphere(pts[1], 0.85), 0.1));
        o.push(add(l.cone(pts[1], pts[2], 0.7, 0.6), 0.1));
    }
    o.push(add(l.ball(v(-1.9, -3.2, 4.9), v(0.85, 0.8, 0.6)), 0.1));
    o.push(add(l.ball(v(0.3, 0.7, 11.0), v(0.7, 0.85, 0.7)), 0.1));
    // the hind legs, crossed on the right end, the left one on top
    for (hip, knee, heel, pad) in [
        (v(1.4, -1.4, 7.4), v(4.0, -1.5, 8.6), v(9.2, 0.4, 6.7), v(9.6, 0.5, 7.4)),
        (v(1.4, 1.4, 7.6), v(4.1, 1.6, 9.9), v(9.4, -0.5, 7.9), v(9.8, -0.6, 8.6)),
    ] {
        o.push(add(l.cone(hip, knee, 1.5, 0.9), 0.3));
        o.push(add(l.cone(knee, heel, 0.8, 0.65), 0.15));
        // two toes on a broad pad, the sole to the right
        o.push(add(l.ball(pad, v(0.55, 0.95, 1.15)), 0.12));
        o.push(sub(l.cone(pad + v(0.45, 0.0, 0.2), pad + v(0.35, 0.0, 1.5), line, line + 0.1), 0.04));
    }
    // the head, turned to the front and tipped back
    let h = Local { c: l.p(v(-4.7, 0.0, 17.0)), r: rot(-15.0, 0.0, 50.0), s: 1.0 };
    o.push(add(h.ball(V3::default(), v(1.2, 1.5, 1.25)), 0.25));
    o.push(add(h.ball(v(0.0, -2.3, -0.35), v(0.95, 1.9, 0.85)), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(h.cone(v(0.9 * s, 0.7, 0.6), v(2.1 * s, 1.1, 0.9), 0.55, cfg.r_feature(0.4)), 0.1));
        // a closed eye: the lid, and the lashes as a line that sags in the middle
        let eye = v(0.95 * s, -0.75, 0.35);
        o.push(add(h.sphere(eye, 0.55), 0.05));
        let lashes = [v(0.35 * s, -0.9, 0.1), v(0.75 * s, -0.55, -0.35), v(1.0 * s, 0.15, 0.05)];
        o.push(sub(vine(&lashes.map(|q| h.p(eye + q.unit() * 0.55)), &[line; 3]), 0.02));
        o.push(sub(h.sphere(v(0.42 * s, -3.95, -0.05), cfg.pick(0.2, 0.28)), 0.04));
    }
    // the smile runs round the muzzle and up both cheeks
    let half = [v(0.93, -0.8, -0.3), v(0.76, -1.4, -0.65), v(0.89, -2.3, -0.68), v(0.74, -3.3, -0.65)];
    let left = half.map(|q| h.p(v(-q[0], q[1], q[2])));
    let mouth: Vec<V3> =
        half.map(|q| h.p(q)).into_iter().chain([h.p(v(0.0, -4.08, -0.65))]).chain(left.into_iter().rev()).collect();
    o.push(sub(vine(&mouth, &[line; 9]), 0.03));
    // the folded cloth
    o.push(add(h.cuboid(v(0.0, 0.15, 1.3), v(1.25, 0.95, 0.4), 0.2, M3::ID), 0.0));
    o.push(sub(h.cone(v(-1.3, -0.82, 1.32), v(1.3, -0.82, 1.32), line, line), 0.02));

    // foam between the legs, drops down the front of the trough, the puddle below
    for (x, y, r) in [(3.6, -0.6, 0.75), (4.7, 0.5, 0.85), (5.7, -0.5, 0.7), (6.6, 0.4, 0.8)] {
        o.push(add(l.sphere(v(x, y, 5.2), r), 0.05));
    }
    for (x, z) in [(-5.6, 4.6), (-3.9, 3.7), (4.9, 4.2), (6.2, 3.3)] {
        o.push(add(l.cone(v(x, -2.45, 6.1), v(x, -2.5, z), 0.3, 0.55), 0.05));
    }
    o.push(add(l.ball(v(-2.6, -4.0, PH), v(4.4, 1.4, 0.4)), 0.05));
    body(cfg, &o)
}

/// The fennec: more ears than fox. It sits against the tub with its tongue on the calf's hoof.
fn fennec(cfg: &Cfg) -> Manifold {
    let l = stand(FENNEC[0], FENNEC[1], PH, -98.0);
    let mut o = vec![
        add(l.ball(v(0.0, 0.5, 1.2), v(1.3, 1.5, 1.3)), 0.0),
        add(l.cone(v(0.0, -0.1, 1.7), v(0.0, -0.9, 3.0), 1.1, 0.8), 0.3),
        add(l.sphere(v(0.0, -1.3, 3.4), 1.1), 0.15),
        add(l.cone(v(0.0, -2.0, 3.2), v(0.0, -2.7, 3.2), 0.65, cfg.r_feature(0.42)), 0.15),
        add(l.ball(v(0.0, -3.2, 2.95), v(0.45, 0.85, cfg.pick(0.35, 0.5))), 0.05),
        // the brush lies on the sand behind it
        add(vine(&[v(0.0, 1.5, 0.7), v(0.0, 2.9, 0.7), v(0.0, 4.2, 0.8), v(0.0, 5.3, 1.3)].map(|q| l.p(q)), &[0.55, 0.8, 0.85, 0.5]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.cone(v(0.55 * s, -0.8, 2.0), v(0.6 * s, -1.4, 0.4), 0.55, cfg.r_haft(0.45)), 0.1));
        o.push(add(l.ball(v(0.6 * s, -1.65, 0.2), v(0.5, 0.75, 0.45)), 0.08));
        o.push(add(l.ball(v(1.0 * s, 0.2, 0.8), v(0.6, 1.2, 0.9)), 0.1));
        // the ears: broad blades, hollow in front
        let tilt = rot(0.0, 24.0 * s, 0.0);
        let mid = v(1.15 * s, -0.95, 5.4);
        o.push(add(l.ell(mid, v(0.85, cfg.pick(0.5, 0.65), 1.75), tilt), 0.12));
        o.push(sub(l.ell(mid + v(0.0, -0.55, 0.1), v(0.45, 0.3, 1.1), tilt), 0.05));
        o.push(add(l.sphere(v(0.6 * s, -2.1, 3.8), cfg.pick(0.32, 0.5)), 0.02));
    }
    body(cfg, &o)
}

/// Two tortoises at the side trough: the lower one is the step, the upper one drinks over the rim.
fn tortoises(cfg: &Cfg) -> Manifold {
    let l = stand(TORTOISE[0], TORTOISE[1], PH, 90.0);
    let mut low = shell(cfg, &l, v(0.0, 0.0, 1.5), v(1.9, 2.5, 1.5));
    low.push(add(l.cone(v(0.0, -2.0, 1.3), v(0.0, -2.5, 1.3), 0.7, 0.7), 0.1));
    low.push(add(l.ball(v(0.0, -2.7, 1.4), v(0.75, 0.85, 0.75)), 0.1));
    for s in [-1.0, 1.0] {
        low.push(add(l.sphere(v(0.62 * s, -2.7, 1.85), cfg.pick(0.3, 0.5)), 0.02));
        for y in [-1.6, 1.6] {
            low.push(add(l.cone(v(1.2 * s, y, 1.0), v(1.75 * s, 1.2 * y, 0.2), 0.8, 0.75), 0.1));
        }
    }
    let mut high = shell(cfg, &l, v(0.0, -0.3, 4.05), v(1.7, 2.2, 1.5));
    // over the rim and down to the water
    let neck = [v(0.0, -2.0, 4.2), v(0.0, -3.4, 4.6), v(0.0, -4.5, 4.5), v(0.0, -5.2, 3.8)];
    high.push(add(vine(&neck.map(|q| l.p(q)), &[0.7, 0.6, 0.6, 0.6]), 0.1));
    high.push(add(l.ball(v(0.0, -5.3, 3.5), v(0.7, 0.75, 0.95)), 0.1));
    for s in [-1.0, 1.0] {
        high.push(add(l.sphere(v(0.58 * s, -5.45, 3.85), cfg.pick(0.3, 0.5)), 0.02));
        // the forefeet on the rim, the hind feet in the air
        high.push(add(l.cone(v(1.0 * s, -1.6, 3.9), v(1.4 * s, -3.3, 3.95), 0.7, 0.55), 0.1));
        high.push(add(l.cone(v(1.0 * s, 1.2, 3.6), v(1.8 * s, 2.2, 2.9), 0.7, 0.55), 0.1));
    }
    high.push(add(l.cone(v(0.0, 1.6, 3.8), v(0.0, 2.5, 3.5), 0.55, cfg.r_feature(0.4)), 0.08));
    union(&[body(cfg, &low), body(cfg, &high)])
}

/// A tortoise's shell: an ellipsoid with the joints of its plates.
fn shell(cfg: &Cfg, l: &Local, c: V3, r: V3) -> Vec<Op> {
    let on = |x: f64, y: f64| l.p(c + v(x * r[0], y * r[1], r[2] * (1.0 - x * x - y * y).sqrt()));
    let line = cfg.pick(0.16, 0.25);
    let mut o = vec![add(l.ball(c, r), 0.0)];
    let mut joint = |pts: Vec<V3>| o.push(sub(vine(&pts, &vec![line; pts.len()]), 0.03));
    for s in [-1.0, 1.0] {
        joint([-0.8, -0.4, 0.0, 0.4, 0.8].map(|y| on(0.4 * s, y)).to_vec());
        for y in [-0.55, 0.0, 0.55] {
            joint([0.4, 0.6, 0.78].map(|x| on(x * s, y)).to_vec());
        }
    }
    for y in [-0.3, 0.3] {
        joint([-0.4, 0.0, 0.4].map(|x| on(x, y)).to_vec());
    }
    o
}
