//! Pottery Workshop (2x2). Pieces: base (plate, workshop walls and fittings, kiln, yard), roof.
//!
//! Detail pass (#2746): an ostrich wanted to put its head in the sand and took the potter's best jar for it. Now it is stuck and
//! runs about the yard, the potter on its back, pulling at both handles. One chick has put on a bowl, because that is how it is
//! done; the other one stares. In the nest in the corner an egg hatches, and one of the eggs is a jug.
use crate::geom::{interp, linspace, rot, v, M3};
use crate::kits::desert::{
    basket, bench, civic_vigas, course_grooves, crbox, door, heap, pointed_lattice, roof_lid, shelf, shell, works_clip,
};
use crate::kits::folk::{face, grip, two_bone, Gown, Local, Mouth};
use crate::kits::limbs::FlatCone;
use crate::kits::village::{arange, bx, cone, cyl, cyl_y, diff, jar, revolve, rod, section, solid, sphere, union, G, T};
use crate::kits::village_terrain::ripple_plate;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};

const PW_ZT: f64 = 36.0;
/// interior floor level
const ZF: f64 = 3.6;
/// workshop center
const PW_CX: f64 = -10.0;
/// workshop center
const PW_CY: f64 = 12.8;
const PW_HX: f64 = 13.0;
const PW_HY: f64 = 10.5;
const PW_R: f64 = 4.0;
/// dome springing
const K_ZS: f64 = 10.0;
/// kiln drum radius
const K_R: f64 = 8.8;
/// dome rise / radius
const K_K: f64 = 0.92;
/// sand plate top
const PH: f64 = 2.0;
/// kiln center
const KX: f64 = 14.0;
/// kiln center
const KY: f64 = 11.5;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(287);
    let zb = PW_ZT - 4.0;
    let faces = vec![
        ("front", vec![door(cfg, 1.0, ZF, 11.0, 30.5, 1.0), (None, civic_vigas(cfg, &[-7.5], zb))]),
        ("left", vec![pointed_lattice(cfg, 0.0, ZF + 13.0, 5.0, 11.0, T), (None, civic_vigas(cfg, &[-5.0, 0.0, 5.0], zb))]),
        ("back", vec![(None, civic_vigas(cfg, &[-7.5, -2.5, 2.5, 7.5], zb))]),
        ("right", vec![(None, civic_vigas(cfg, &[-4.0, 4.0], zb))]),
    ];
    let shell_ = shell(cfg, PW_CX, PW_CY, PW_HX, PW_HY, PW_R, PW_ZT, &faces);
    let kiln_ = kiln(cfg, &mut rng).translate(KX, KY, 0.0);
    let [yard, mut keep] = pw_yard(cfg, &mut rng);
    keep.extend([
        crbox(cfg, PW_HX + 1.6, PW_HY + 1.6, PW_R + 1.6, 0.0, 20.0, 0.0).translate(PW_CX, PW_CY, 0.0),
        cyl(KX, KY, 0.0, K_R + 2.6, 20.0, cfg.seg(48)),
    ]);
    let plate = ripple_plate(cfg, G - 0.2, &mut rng, &union(&keep), 10.0);
    // they draw no random numbers, so everything else stays as it was
    let guests = vec![sculpted(cfg, &ride(cfg)), sculpted(cfg, &copycat(cfg)), sculpted(cfg, &gaper(cfg)), nest(cfg)];
    let base = union(&[vec![plate, shell_, kiln_, pw_interior(cfg)], yard, guests].concat());
    // roof: flat lid with a row of bowls and two jars set out to dry
    let (roof, z1) = roof_lid(cfg, PW_HX, PW_HY, PW_R, PW_ZT, false);
    let mut ware = [-7.5, -4.2, -0.9, 2.4]
        .into_iter()
        .map(|x| pot(cfg, if cfg.fdm { "crock" } else { "bowl" }, x, 4.5, z1 - 0.05, 1.5, 1.7, None))
        .collect::<Vec<_>>();
    for x in [5.6, 8.6] {
        ware.push(jar(cfg, x, -3.0, z1 - 0.1, 1.6, 4.2, false));
    }
    let roof = union(&[vec![roof], ware].concat()).translate(PW_CX, PW_CY, 0.0);
    Ok(Built { pieces: vec![("base", works_clip(&base, 2.0, 2.0)), ("roof", roof)], info: Vec::new() })
}

/// Domed mud-brick kiln centerd on the origin, firing mouth facing -Y.
fn kiln(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let sg = cfg.seg(128);
    let zt = K_ZS + K_R * K_K;
    let drum = cyl(0.0, 0.0, PH - 0.3, K_R, K_ZS - PH + 0.31, sg);
    let dome = (&sphere(K_R, sg).scale(1.0, 1.0, K_K) ^ &bx(-K_R - 1.0, K_R + 1.0, -K_R - 1.0, K_R + 1.0, 0.0, K_R + 1.0))
        .translate(0.0, 0.0, K_ZS);
    let plinth = union(&[cyl(0.0, 0.0, PH - 0.3, K_R + 1.0, 2.3, sg), cone(0.0, 0.0, PH + 1.99, K_R + 1.0, K_R, 1.0, sg)]);
    // plaster band at the springing, with a 45-degree underside
    let band = union(&[cone(0.0, 0.0, K_ZS - 1.4, K_R, K_R + 0.7, 0.7, sg), cyl(0.0, 0.0, K_ZS - 0.71, K_R + 0.7, 0.9, sg)]);
    // flue collar on the crown
    let collar = union(&[cyl(0.0, 0.0, zt - 1.2, 2.9, 2.8, cfg.seg(32)), cone(0.0, 0.0, zt + 1.59, 2.9, 2.3, 0.6, cfg.seg(32))]);
    let mut cuts = course_grooves(cfg, K_R, PH + 2.4, K_ZS - 1.6, rng, 2.2);
    // open flue
    cuts.push(cyl(0.0, 0.0, zt - 1.0, 1.5, 4.0, cfg.seg(24)));
    // three spy holes in the dome, each in a raised clay ring
    let mut rims: Vec<Manifold> = Vec::new();
    for a in [55.0_f64, 150.0, 235.0] {
        let pol = 50.0_f64.to_radians();
        let mut d_ = v(pol.sin() * a.to_radians().sin(), -pol.sin() * a.to_radians().cos(), pol.cos() * K_K);
        d_ = d_ / d_.len();
        let p = v(0.0, 0.0, K_ZS) + d_ * K_R * 0.97;
        let rh = cfg.pick(0.7, 0.8);
        rims.push(rod(p - d_ * 1.0, p + d_ * 0.9, rh + cfg.pick(0.8, 1.1), cfg.seg(20)));
        cuts.push(rod(p - d_ * 1.6, p + d_ * 2.0, rh, cfg.seg(16)));
    }
    // firing mouth: blind pointed recess through the plinth, raised frame, coals
    let (mw, mh) = (6.0, 9.0);
    let mouth = pointed_shape(cfg, 0.0, PH, mw, mh, -K_R - 3.0, -K_R + 4.0, 0.0, None);
    let frame = &pointed_shape(cfg, 0.0, PH, mw, mh, -K_R - 1.0, -K_R + 1.6, 1.3, None)
        - &pointed_shape(cfg, 0.0, PH - 1.0, mw, mh + 1.0, -K_R - 4.0, -K_R + 5.0, 0.0, None);
    let kiln = diff(&union(&[vec![drum, dome, plinth, band, collar, frame], rims].concat()), &[cuts, vec![mouth]].concat());
    let coals = [[-1.6, 0.0, 0.0], [0.0, 0.3, 0.0], [1.6, 0.0, 0.0], [-0.8, -0.6, 0.8], [0.8, -0.4, 0.8], [0.0, -1.6, 0.0]]
        .into_iter()
        .map(|[dx, dy, dz]| sphere(1.0, cfg.seg(12)).scale(1.1, 0.8, 0.7).translate(dx, -K_R + 3.0 + dy, PH + 0.5 + dz))
        .collect::<Vec<_>>();
    union(&[vec![kiln], coals].concat())
}

/// Plank drying board lying on the ground, planks along X (grooves on resin only).
fn board(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64) -> (Manifold, f64) {
    let th = cfg.pick(0.8, 1.0);
    let mut b = bx(x0, x1, y0, y1, z - 0.1, z + th);
    if !cfg.fdm {
        b = diff(
            &b,
            &arange(y0 + 2.4, y1 - 0.8, 2.4)
                .into_iter()
                .map(|y| bx(x0 - 1.0, x1 + 1.0, y - 0.15, y + 0.15, z + th - 0.3, z + th + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    (b, z + th)
}

fn pottery_revolve(cfg: &Cfg, prof: &[[f64; 2]], seg: usize) -> Manifold {
    revolve(&section(prof), cfg.seg(seg))
}

/// Thrown pot standing at (x, y, z): a smooth body of revolution through the kind's control points
/// (radius scaled by r, height by h) with a dished mouth, a throwing-ring groove (resin) and, for
/// handle = angle in degrees, a strap handle from the shoulder to the belly on that side.
fn pot(cfg: &Cfg, kind: &str, x: f64, y: f64, z: f64, r: f64, h: f64, handle: Option<f64>) -> Manifold {
    // (r, z) control points: foot, belly, shoulder, neck, rim (z as a fraction of the height)
    let pts = match kind {
        "jar" => vec![[0.55, 0.0], [1.0, 0.45], [0.8, 0.8], [0.55, 0.9], [0.62, 1.0]],
        "jug" => vec![[0.6, 0.0], [1.0, 0.35], [0.75, 0.7], [0.5, 0.88], [0.58, 1.0]],
        "bowl" => vec![[0.5, 0.0], [0.85, 0.45], [1.0, 0.85], [1.0, 1.0]],
        "crock" => vec![[0.85, 0.0], [1.0, 0.3], [1.0, 0.8], [0.92, 1.0]],
        _ => vec![[0.5, 0.0], [0.95, 0.3], [0.6, 0.65], [0.45, 0.85], [0.7, 1.0]],
    };
    let zs = linspace(0.0, 1.0, 14).collect::<Vec<_>>();
    let (zp, rp) = (pts.iter().copied().map(|p| p[1]).collect::<Vec<_>>(), pts.iter().copied().map(|p| p[0]).collect::<Vec<_>>());
    let rs = zs.iter().copied().map(|zz| interp(zz, &zp, &rp)).collect::<Vec<_>>();
    // soften the corners
    let rs = (0..14)
        .map(|k| {
            if matches!(k, 0 | 13) {
                rs[k as usize]
            } else {
                0.25 * rs[(k - 1) as usize] + 0.5 * rs[k as usize] + 0.25 * rs[(k + 1) as usize]
            }
        })
        .collect::<Vec<_>>();
    let prof = [
        vec![[0.0, 0.0]],
        rs.iter().copied().zip(zs.iter().copied()).map(|(rr, zz)| [(rr * r).max(0.5), zz * h]).collect::<Vec<_>>(),
        vec![[0.0, h]],
    ]
    .concat();
    let body = pottery_revolve(cfg, &prof, 48);
    let wall = cfg.fdm_min(0.7, 1.1);
    let rim = pts[pts.len() - 1][0] * r;
    let mut cuts: Vec<Manifold> = Vec::new();
    // dished mouth, tapering down so the floor and lower walls stay thick
    if rim - wall > 0.45 {
        let depth = (h * 0.4).min(0.6 + (rim - wall) * 1.0);
        let rm = rim - wall;
        cuts.push(
            &cone(0.0, 0.0, h - depth, (rm * 0.55).max(0.3), rm, depth + 0.01, cfg.seg(32))
                + &cyl(0.0, 0.0, h, rm, 1.0, cfg.seg(32)),
        );
    }
    // one throwing ring round the belly
    if !cfg.fdm && r > 1.4 {
        let zr = h * 0.5;
        let rr = interp(0.5, &zs, &rs) * r;
        cuts.push(&cyl(0.0, 0.0, zr - 0.12, rr + 1.0, 0.24, cfg.seg(48)) - &cyl(0.0, 0.0, zr - 1.0, rr - 0.2, 2.0, cfg.seg(48)));
    }
    let mut parts = vec![diff(&body, &cuts)];
    if let Some(handle) = handle {
        let hw = cfg.fdm_min(0.9, 1.1);
        let rb = interp(0.4, &zs, &rs) * r;
        let ro = (h * 0.24).max(hw + 0.5);
        let ring = &cyl(0.0, 0.0, -hw / 2.0, ro, hw, cfg.seg(24)) - &cyl(0.0, 0.0, -1.0, ro - hw, hw + 2.0, cfg.seg(24));
        let ring = ring.rotate(90.0, 0.0, 0.0).translate(rb + 0.1, 0.0, h * 0.58);
        let ring = &ring - &cyl(0.0, 0.0, -1.0, rb - 0.2, h + 2.0, cfg.seg(48));
        parts.push(ring.rotate(0.0, 0.0, handle));
    }
    union(&parts).translate(x, y, z)
}

/// Front yard: two drying boards with rows of unfired pots, two big fired storage jars, a stack of
/// kiln wood. Returns (parts, keep-out Manifold for the sand ripples).
fn pw_yard(cfg: &Cfg, rng: &mut Rng) -> [Vec<Manifold>; 2] {
    let (mut parts, mut keep) = (Vec::new(), Vec::new());
    let kinds = ["jar", "jug", "vase", "crock"];
    let (b, zt) = board(cfg, -23.0, -12.0, -22.5, -7.5, PH);
    parts.push(b);
    keep.push(bx(-24.2, -10.8, -23.7, -6.3, 0.0, 20.0));
    for (i, y) in [-20.0, -15.0, -10.0].into_iter().enumerate() {
        for (j, x) in [-20.6, -17.5, -14.4].into_iter().enumerate() {
            let k = kinds[(i + j) % 4];
            parts.push(pot(cfg, k, x, y, zt - 0.05, rng.uniform(1.4, 1.7), rng.uniform(4.0, 5.2), (k == "jug").then_some(90.0)));
        }
    }
    let (b, zt) = board(cfg, 0.5, 13.5, -22.5, -13.5, PH);
    parts.push(b);
    keep.push(bx(-0.7, 14.7, -23.7, -12.3, 0.0, 20.0));
    for (i, y) in [-20.0, -16.0].into_iter().enumerate() {
        for (j, x) in [2.4, 5.4, 8.4, 11.4].into_iter().enumerate() {
            let k = ["bowl", "jar", "crock", "vase"][(i * 2 + j) % 4];
            parts.push(pot(cfg, k, x, y, zt - 0.05, 1.35, if k == "bowl" { 1.8 } else { rng.uniform(3.4, 4.4) }, None));
        }
    }
    for [x, y, r, h] in [[5.5, -5.0, 2.4, 6.6], [9.6, -7.4, 2.0, 5.6]] {
        parts.push(jar(cfg, x, y, PH - 0.1, r, h, false));
        keep.push(cyl(x, y, 0.0, r + 1.4, 20.0, cfg.seg(48)));
    }
    let mut logs: Vec<Manifold> = Vec::new();
    for (row, n) in [4, 3, 2].into_iter().enumerate() {
        for j in 0..n {
            let x = 16.0 + 2.1 * j as f64 + 1.05 * row as f64;
            logs.push(cyl_y(x, PH + 0.9 + 1.8 * row as f64, 1.1, -7.2, -1.8, cfg.seg(16)));
        }
    }
    parts.extend(logs);
    keep.push(bx(14.0, 25.4, -8.4, -0.6, 0.0, 20.0));
    [parts, keep]
}

/// Kick wheel: a heavy flywheel on a step bearing, an upright shaft, a wheel head with a pot being
/// thrown on it, a square splash tray round the head on four legs and the potter's seat plank on the
/// -x side.
fn kick_wheel(cfg: &Cfg, x: f64, y: f64, z0: f64) -> Manifold {
    let mut fly = cyl(x, y, z0 + 1.4, 5.0, cfg.fdm_min(1.4, 1.6), cfg.seg(48));
    // spokes in relief on the flywheel top
    if !cfg.fdm {
        fly = &fly
            + &union(
                &[0.0, 60.0, 120.0]
                    .into_iter()
                    .map(|a| bx(-4.6, 4.6, -0.4, 0.4, 0.0, 0.35).rotate(0.0, 0.0, a).translate(x, y, z0 + 2.8))
                    .collect::<Vec<_>>(),
            );
        fly = &fly + &(&cyl(x, y, z0 + 2.8, 5.0, 0.35, cfg.seg(48)) - &cyl(x, y, z0, 4.3, 5.0, cfg.seg(48)));
    }
    let bearing = cyl(x, y, z0 - 0.1, 1.6, 1.6, cfg.seg(24));
    let shaft = cyl(x, y, z0, cfg.fdm_min(0.7, 0.8), 11.2, cfg.seg(16));
    let head = cyl(x, y, z0 + 11.0, 3.0, 1.0, cfg.seg(48));
    // tray: a plank frame on four legs, with a crossbar that steadies the shaft
    let tz = z0 + 8.6;
    let tt = cfg.fdm_min(1.0, 1.2);
    let tray = &bx(x - 5.5, x + 5.5, y - 5.5, y + 5.5, tz, tz + tt) - &cyl(x, y, tz - 1.0, 3.8, 3.0, cfg.seg(32));
    let ri = 5.5 - cfg.fdm_min(0.9, 1.2);
    let rim = &bx(x - 5.5, x + 5.5, y - 5.5, y + 5.5, tz, tz + tt + 1.4)
        - &bx(x - ri, x + ri, y - ri, y + ri, tz + tt - 0.01, tz + 5.0);
    let rl = cfg.r_haft(0.55);
    let legs = {
        let mut list = Vec::new();
        for sx in [-1.0, 1.0] {
            for sy in [-1.0, 1.0] {
                list.push(rod(v(x + sx * 4.8, y + sy * 4.8, tz + 0.2), v(x + sx * 5.4, y + sy * 5.4, z0 - 0.3), rl, cfg.seg(24)));
            }
        }
        list
    };
    let bar = &bx(x - 5.0, x + 5.0, y - 0.6, y + 0.6, tz - 0.05, tz + tt) + &cyl(x, y, tz - 0.05, 1.2, tt, cfg.seg(16));
    let seat = bx(x - 11.5, x - 6.2, y - 2.4, y + 2.4, z0 + 7.0, z0 + 7.0 + cfg.fdm_min(1.2, 1.4));
    let seat_legs = [-1.0, 1.0]
        .into_iter()
        .map(|s| rod(v(x - 10.0, y + s * 1.6, z0 + 7.2), v(x - 10.6, y + s * 2.2, z0 - 0.3), rl, cfg.seg(24)))
        .collect::<Vec<_>>();
    let clay = pot(cfg, "crock", x, y, z0 + 11.9, 1.7, 4.0, None);
    union(&[vec![fly, bearing, shaft, head, tray, rim, bar, seat, clay], legs, seat_legs].concat())
}

/// Workshop fittings in world coordinates: kick wheel, wedging bench with clay, two shelves of pots
/// on the back wall, a clay basket and a water jar.
fn pw_interior(cfg: &Cfg) -> Manifold {
    let (ix0, ix1) = (PW_CX - PW_HX + T, PW_CX + PW_HX - T);
    let (iy0, iy1) = (PW_CY - PW_HY + T, PW_CY + PW_HY - T);
    let mut parts = vec![kick_wheel(cfg, -5.0, 15.5, ZF)];
    parts.push(bench(ix0 - 0.2, ix0 + 4.6, iy0 - 0.2, iy0 + 5.8, ZF, 6.0));
    parts.push(heap(cfg, ix0 + 2.3, iy0 + 2.8, ZF + 5.9, 1.8, 1.5));
    parts.push(heap(cfg, ix0 + 2.0, iy0 + 5.0, ZF + 5.9, 1.2, 1.0));
    for z in [ZF + 12.0, ZF + 20.0] {
        parts.push(shelf(ix0 + 0.2, ix0 + 8.6, iy1, z, -1.0, 3.0));
        let kinds = ["jar", "vase", "jug", "bowl"];
        for (j, x) in arange(ix0 + 1.5, ix0 + 8.0, 2.6).into_iter().enumerate() {
            let k = kinds[(j as i64 + z as i64).rem_euclid(4) as usize];
            parts.push(pot(cfg, k, x, iy1 - 1.5, z + 0.85, 1.05, if k == "bowl" { 1.6 } else { 3.0 }, None));
        }
    }
    parts.push(basket(cfg, ix0 + 1.8, 15.0, ZF, 1.9, 2.0, true));
    parts.push(jar(cfg, ix1 - 1.8, iy0 + 1.5, ZF - 0.1, 1.8, 5.0, false));
    union(&parts)
}

// ---------------------------------------------------------------- the ostrich
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The ostrich between the drying boards, on the run to the front right.
fn ostrich() -> Local {
    Local::new(v(-6.0, -10.5, PH), rot(0.0, 0.0, 35.0), 1.0)
}

/// The jar on its head, upside down: the mouth at z = 0, the foot at the top.
fn helmet() -> Local {
    let k = ostrich();
    Local::new(k.p(0.0, -5.0, 20.6), k.r * rot(0.0, 10.0, 0.0), 1.0)
}

/// Ostrich, jar and potter, who hold on to each other.
fn ride(cfg: &Cfg) -> Vec<Op> {
    let mut o = stuck_jar(cfg);
    o.extend(bird(cfg));
    o.extend(potter(cfg));
    o
}

fn stuck_jar(cfg: &Cfg) -> Vec<Op> {
    let j = helmet();
    let jar = || Gown {
        rows: [[0.0, 1.95], [0.7, 1.75], [1.4, 1.4], [2.2, 1.65], [3.6, 2.55], [4.9, 2.7], [6.3, 2.1], [7.2, 1.5]].map(|[z, r]| [z, r, r, 0.0, 0.0]).to_vec(),
        folds: |_: f64, _: f64| 0.0,
        frame: j,
    };
    let mut o = vec![add(jar(), 0.0)];
    if !cfg.fdm {
        // two lines and a zigzag round the belly
        for z in [3.7, 5.9] {
            o.push(sub(jar().band(0.0, 360.0, z, 0.0, 0.14), 0.03));
        }
        let zigzag: Vec<(f64, f64)> = (0..=72).map(|i| (5.0 * f64::from(i), 4.3 + f64::from((i % 6 - 3_i32).abs()) / 3.0)).collect();
        let points = jar().line(&zigzag, 0.0);
        o.extend(points.windows(2).map(|w| sub(Cone(w[0], w[1], 0.13, 0.13), 0.02)));
    }
    // the mouth is wider than the neck in it
    o.push(sub(j.cone([0.0, 0.0, -0.6], [0.0, 0.0, 0.3], 1.35, 1.2), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(j.vine(&[[1.2 * s, 0.0, 1.3], [2.5 * s, 0.0, 0.8], [3.2 * s, 0.0, 1.9], [2.2 * s, 0.0, 3.4]], &[cfg.pick(0.45, 0.55)]), 0.08));
    }
    o
}

/// The ostrich: a long stride, both feet on the ground, wings out for balance.
fn bird(cfg: &Cfg) -> Vec<Op> {
    let k = ostrich();
    let j = helmet();
    let b = Local::new(k.p(0.0, 0.3, 12.2), k.r * rot(-8.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        add(b.ell([0.0, 0.0, 0.0], [3.2, 5.0, 3.3]), 0.1),
        add(k.ell([0.0, -2.8, 12.8], [2.5, 2.4, 2.7]), 0.6),
    ];
    // bare neck, swung forward and up into the jar
    let throat = [[0.0, -3.6, 13.6], [0.0, -6.0, 14.7], [-0.2, -6.6, 17.2], [0.0, -5.6, 19.4], k.local(j.p(0.0, 0.0, 0.6)).0, k.local(j.p(0.0, 0.0, 2.2)).0];
    o.push(add(k.vine(&throat, &[1.9, 1.35, 1.0, 0.9, 0.85, 0.85]), 0.3));
    // thigh, shin, foot with two toes
    let shank = cfg.pick(0.65, 0.75);
    for (knee, heel, foot) in [
        ([2.1, -2.2, 8.2], [2.0, -0.9, 4.7], [1.9, -3.6, 0.5]),
        ([-2.1, 0.6, 7.9], [-2.0, 3.6, 4.6], [-1.9, 2.6, 0.5]),
    ] {
        let s = f64::signum(knee[0]);
        o.push(add(k.cone([1.5 * s, 0.2, 10.6], knee, 1.9, 1.6), 0.4));
        o.push(add(k.cone(knee, heel, 1.45, shank + 0.1), 0.2));
        o.push(add(k.sphere(heel, shank + 0.2), 0.1));
        o.push(add(k.cone(heel, foot, shank, shank), 0.1));
        let [x, y, _] = foot;
        o.push(add(k.cone([x, y + 0.2, 0.45], [x - 0.15 * s, y - 2.1, 0.25], 0.75, 0.55), 0.12));
        o.push(add(k.cone([x, y, 0.4], [x + 0.95 * s, y - 1.1, 0.25], 0.6, 0.45), 0.1));
    }
    // plumage: tufts on the flanks and the rump, below the seat of the potter, tips to the back
    let tip = cfg.r_feature(0.35);
    for (i, y) in [-2.6_f64, -0.9, 0.8, 2.5, 3.9].into_iter().enumerate() {
        let q = (1.0 - (y / 5.0).powi(2)).sqrt();
        for a in [58.0_f64, 84.0, 110.0, 136.0, 162.0] {
            let (n, c) = (a + 13.0 * (i % 2) as f64).to_radians().sin_cos();
            for s in [-1.0, 1.0] {
                let root = [3.0 * q * n * s, y, 3.1 * q * c];
                o.push(add(b.cone(root, [root[0] + 0.45 * n * s, y + 1.6, root[2] - 0.55], 0.75, tip), 0.1));
            }
        }
    }
    // tail: a fan of plumes that curl over at the tips
    for i in 0..7 {
        let (n, c) = (22.0 * (f64::from(i) - 3.0)).to_radians().sin_cos();
        let plume = [[0.5 * n, 3.9, 12.6], [2.0 * n, 6.3, 12.7 + 2.2 * c], [3.3 * n, 7.6, 12.6 + 3.6 * c], [3.9 * n, 8.6, 12.0 + 3.5 * c]];
        o.push(add(k.vine(&plume, &[0.85, 0.8, 0.85, 0.6]), 0.1));
    }
    for s in [-1.0, 1.0] {
        let (root, wrist) = (k.p(2.2 * s, 1.6, 13.6), k.p(6.0 * s, 2.4, 15.6));
        o.push(add(Cone(root, wrist, 1.05, 0.7), 0.3));
        for i in 0..6 {
            let t = f64::from(i) / 5.0;
            let from = root.lerp(wrist, 0.2 + 0.8 * t);
            // every second one a little lower, so that the edges show
            let run = k.r * v((0.3 + 1.7 * t) * s, 3.7 - 0.6 * t, -2.1 + 1.0 * t - 0.35 * f64::from(i % 2));
            let across = k.dir(0.0, 0.5, 1.0).cross(run.unit());
            o.push(add(FlatCone::new(from, from + run, 0.75, 0.62, cfg.pick(0.8, 1.0), across), 0.08));
        }
    }
    o
}

/// The potter astride in front of the wings, a fist on each handle, leaning past the jar to see where they are going.
fn potter(cfg: &Cfg) -> Vec<Op> {
    let (k, j) = (ostrich(), helmet());
    let thin = cfg.r_feature(0.34);
    let mut o = vec![
        // shirt spread over the back of the bird, sash, chest, neck
        add(k.ell([0.0, 1.5, 15.7], [2.7, 2.4, 1.3]), 0.15),
        add(k.cone([0.0, 1.4, 16.4], [-0.4, 1.9, 19.6], 2.0, 1.85), 0.35),
        add(k.ell([-0.6, 2.0, 20.2], [2.5, 1.7, 1.8]), 0.4),
        add(Ring(k.p(-0.2, 1.6, 17.8), k.dir(-0.12, 0.15, 1.0), 1.85, cfg.pick(0.45, 0.55)), 0.05),
        add(k.cone([-0.7, 2.0, 21.2], [-1.6, 1.9, 23.4], 1.0, 0.95), 0.3),
    ];
    for s in [-1.0, 1.0] {
        // knees pressed into the flanks, slippers with turned-up toes
        let (hip, knee, ankle) = ([1.3 * s, 1.0, 16.2], [3.3 * s, -1.9, 14.7], [3.45 * s, -1.5, 11.0]);
        o.push(add(k.cone(hip, knee, 1.45, 1.2), 0.25));
        o.push(add(k.cone(knee, ankle, 1.1, 0.72), 0.12));
        o.push(add(k.vine(&[[3.45 * s, -1.2, 10.6], [3.6 * s, -2.9, 10.4], [3.75 * s, -3.9, 10.8], [3.75 * s, -4.1, 11.6]], &[0.85, 0.85, 0.6, thin]), 0.1));
    }
    // the head: teeth clenched, a mustache, the turban over one ear
    let h = Local::new(k.p(-2.0, 1.8, 24.7), k.r * rot(-4.0, -12.0, -18.0), 0.95);
    o.extend(face(cfg, &h, Mouth::Grit, (0.1, -0.05), (0.7, 0.6), 0.2));
    for s in [-1.0, 1.0] {
        o.push(add(h.vine(&[[0.1 * s, -2.25, -0.9], [0.9 * s, -2.05, -0.95], [1.6 * s, -1.6, -0.5]], &[0.4, 0.38, thin]), 0.05));
        o.push(add(h.cone([0.25 * s, -2.0, 0.6], [1.2 * s, -1.5, 0.95], thin, thin), 0.06));
    }
    let t = Local::new(h.p(0.0, 0.2, 1.35), h.r * rot(-12.0, -8.0, 0.0), h.s);
    o.push(add(t.ell([0.0, 0.0, 0.3], [1.9, 2.0, 1.4]), 0.05));
    for (z, r, lean) in [(0.0, 1.8, 0.0), (0.55, 1.6, 0.2), (1.1, 1.15, -0.2)] {
        o.push(add(Ring(t.p(0.0, 0.0, z), t.dir(lean, 0.1, 1.0), r * t.s, cfg.pick(0.5, 0.6)), 0.05));
    }
    for s in [-1.0, 1.0] {
        let fist = j.p(3.1 * s, 0.0, 1.8);
        let hold = fist + k.r * v(0.2 * s, 0.9, -0.1);
        let shoulder = k.p(-0.6 + 2.2 * s, 1.9, 20.8);
        let (elbow, wrist) = two_bone(shoulder, hold, 4.0, 3.9, k.dir(0.7 * s, 0.0, -0.8));
        o.push(add(Sphere(shoulder, 1.15), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.1, 0.95), 0.2));
        // sleeve pushed up to the elbow
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.3), 0.98, 1.12), 0.1));
        o.push(add(Cone(elbow, wrist, 0.75, 0.62), 0.1));
        o.extend(grip(cfg, fist, j.dir(0.0, 0.0, 1.0), k.dir(0.35 * s, 1.0, 0.0), cfg.pick(0.45, 0.55), 0.9, 1.0));
    }
    o
}

/// Chick standing in the frame k, without a head: downy body, neck up to z 5.9, legs in a small step.
fn chick(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.2, 3.4], [1.5, 1.9, 1.5]), 0.0),
        add(k.vine(&[[0.0, -0.9, 3.9], [0.0, -1.5, 4.9], [0.0, -1.5, 5.9]], &[0.85, 0.6, 0.6]), 0.3),
    ];
    let (leg, thin) = (cfg.pick(0.5, 0.58), cfg.r_feature(0.35));
    for s in [-1.0, 1.0] {
        let y = 0.1 - 0.7 * s;
        o.push(add(k.cone([0.7 * s, 0.2, 2.6], [0.8 * s, y, 0.3], leg + 0.25, leg), 0.15));
        for dx in [-0.45, 0.45] {
            o.push(add(k.cone([0.8 * s, y, 0.35], [0.8 * s + dx, y - 1.2, 0.25], leg, 0.42), 0.1));
        }
        // stub of a wing, held out
        o.push(add(k.cone([1.2 * s, 0.0, 3.8], [2.2 * s, 0.7, 4.0], 0.65, cfg.r_feature(0.4)), 0.12));
    }
    // down that stands on end
    for (x, y, z) in [(0.0, 1.9, 4.3), (0.8, 1.6, 4.0), (-0.8, 1.6, 4.0), (0.5, 0.6, 4.9), (-0.5, 0.5, 4.9), (0.0, 1.2, 4.9), (0.0, 2.2, 3.4)] {
        o.push(add(k.cone([0.75 * x, 0.75 * y, 3.4 + 0.65 * (z - 3.4)], [1.2 * x, 1.2 * y + 0.2, 3.4 + 1.25 * (z - 3.4)], 0.65, thin), 0.08));
    }
    o
}

/// Head of a chick in the frame h, beak toward -Y.
fn chick_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![add(h.sphere([0.0, 0.0, 0.0], 1.05), 0.15)];
    // the beak stands open
    for (z, y) in [(0.3, -1.95), (-0.65, -1.7)] {
        o.push(add(h.ell([0.0, 0.5 * y - 0.3, 0.5 * z - 0.05], [0.62, 0.8, 0.36]), 0.08));
        o.push(add(h.cone([0.0, -0.8, 0.4 * z], [0.0, y, z], 0.42, cfg.r_feature(0.32)), 0.05));
    }
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.7 * s, -0.55, 0.42], cfg.pick(0.38, 0.44)), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.9 * s, -0.86, 0.5], 0.15), 0.02));
        }
    }
    o
}

/// The chick that does as its mother does: a bowl over its head, on the run in the same direction.
fn copycat(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-3.4, -19.8, PH), rot(0.0, 0.0, 35.0), 1.0);
    let bowl = Local::new(k.p(0.0, -1.5, 5.1), k.r * rot(8.0, 6.0, 0.0), 1.0);
    let mut o = vec![
        add(Gown { rows: [[0.0, 1.95], [0.5, 1.95], [1.3, 1.65], [2.1, 1.0], [2.6, 0.95]].map(|[z, r]| [z, r, r, 0.0, 0.0]).to_vec(), folds: |_: f64, _: f64| 0.0, frame: bowl }, 0.0),
        sub(bowl.cone([0.0, 0.0, -1.2], [0.0, 0.0, -0.5], 1.5, 1.0), 0.05),
    ];
    if !cfg.fdm {
        o.push(sub(Ring(bowl.p(0.0, 0.0, 0.75), bowl.dir(0.0, 0.0, 1.0), 1.95, 0.13), 0.03));
    }
    o.extend(chick(cfg, &k));
    o
}

/// The chick that stares up at its mother.
fn gaper(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(-9.0, -20.2, PH), rot(0.0, 0.0, 105.0), 1.0);
    let mut o = chick(cfg, &k);
    o.extend(chick_head(cfg, &Local::new(k.p(0.0, -1.6, 6.5), k.r * rot(-32.0, 0.0, 0.0), 1.0)));
    o
}

/// The nest in the front right corner: a ring of sand, four eggs, one of them hatching, and a jug.
fn nest(cfg: &Cfg) -> Manifold {
    let k = Local::new(v(19.4, -15.6, PH), M3::ID, 1.0);
    let mut o = vec![
        add(Ring(k.p(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 3.55, 0.95), 0.0),
        add(k.ell([0.0, 0.0, -0.1], [3.6, 3.6, 0.5]), 0.3),
    ];
    for (a, tilt) in [(15.0, 70.0), (80.0, 80.0), (145.0, 65.0)] {
        let m = rot(0.0, 0.0, a) * rot(0.0, tilt, 0.0);
        let q = rot(0.0, 0.0, a) * v(2.2, 0.0, 1.35);
        o.push(add(k.ell_r(q.0, [1.25, 1.25, 1.6], m), 0.04));
    }
    // the fourth egg stands on end at the front; the chick has its head out and the lid of the shell on it
    let (x, y) = (0.9, -1.9);
    o.push(add(k.ell([x, y, 1.4], [1.35, 1.35, 1.6]), 0.04));
    let h = Local::new(k.p(x, y, 3.4), rot(0.0, 0.0, -12.0), 1.0);
    for i in 0..7 {
        // broken edge of the shell
        let (n, c) = (360.0 / 7.0 * f64::from(i)).to_radians().sin_cos();
        o.push(add(k.cone([x + 1.05 * n, y + 1.05 * c, 2.0], [x + 1.15 * n, y + 1.15 * c, 2.8], 0.45, cfg.r_feature(0.3)), 0.04));
    }
    o.extend(chick_head(cfg, &h));
    o.push(add(h.ell_r([0.1, 0.15, 0.85], [1.15, 1.15, 0.8], rot(0.0, 14.0, 0.0)), 0.03));
    &sculpted(cfg, &o) + &pot(cfg, "jug", 19.4 - 1.7, -15.6 - 1.2, PH + 0.2, 1.45, 4.4, Some(200.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each group is one body that stands in the sand inside the tile, clear of the ware, the workshop and the others.
    #[test]
    fn the_ostrich_has_the_jar() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let groups = [
                ("ride", sculpted(cfg, &ride(cfg))),
                ("copycat", sculpted(cfg, &copycat(cfg))),
                ("gaper", sculpted(cfg, &gaper(cfg))),
                ("nest", nest(cfg)),
            ];
            let yard = union(&pw_yard(cfg, &mut Rng::new(1))[0]);
            // the front wall with its door frame, and the kiln
            let walls = &bx(-23.5, 3.5, 1.0, 24.0, PH, 40.0) + &cyl(KX, KY, PH, K_R + 1.6, 20.0, 48);
            for (i, (name, m)) in groups.iter().enumerate() {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > 0.4 - G && b[1] > 0.4 - G && b[3] < G - 0.4 && b[4] < G - 0.4, "{name} {b:?}, fdm {fdm}");
                assert!(b[2] < PH - 0.1 && b[2] > 0.5, "{name} {b:?}, fdm {fdm}");
                assert!((m ^ &yard).is_empty(), "{name} in the ware, fdm {fdm}");
                assert!((m ^ &walls).is_empty(), "{name} in the wall, fdm {fdm}");
                for (other, n) in &groups[i + 1..] {
                    assert!((m ^ n).is_empty(), "{name} and {other}, fdm {fdm}");
                }
            }
        }
    }
}
