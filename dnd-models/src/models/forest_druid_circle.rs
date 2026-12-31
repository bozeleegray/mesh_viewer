//! Druid's Grove (3x3). Pieces: base (one print; solid scenery).
//!
//! Detail pass (#2716): a wild sow scratches her flank on a standing stone, eyes shut, and the druid holds the stone up from
//! behind with his back. One piglet copies its mother on a toadstool, one sits in the offering bowl with the apple in its mouth.
use crate::geom::{linspace, modulo, rot, v, V3};
use crate::kits::folk::{face, two_bone, Local, Mouth};
use crate::kits::forest::{grove_plate, offering_bowl, rock, standing_stone, toadstool, PH};
use crate::kits::village::{at, bx, chain, cyl, diff, hull, solid, sphere, union, G};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf};
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Field, Op, Ring, Sphere};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(323);
    let hx = 1.5 * G - 0.2;
    // ancient tree at the back of the ring, its limbs spreading over the circle and out to the corners
    let (tx, ty) = (0.0, 27.0);
    let ancient = tree(
        cfg,
        tx,
        ty,
        &mut rng,
        7.0,
        30.0,
        &[
            vec![[-6.0, -2.0, 6.0], [-13.0, -4.0, 13.0], [-20.0, -8.0, 18.0], [-25.0, -12.0, 20.0]],
            vec![[6.0, -2.0, 6.0], [13.0, -3.0, 12.0], [21.0, -7.0, 17.0], [26.0, -10.0, 19.0]],
            vec![[-1.0, -5.0, 7.0], [-2.0, -11.0, 14.0], [-1.0, -17.0, 19.0], [1.0, -21.0, 22.0]],
            vec![[1.0, 3.0, 6.0], [3.0, 6.0, 13.0], [5.0, 7.0, 18.0]],
        ],
        18,
        5.0,
        Some([-90.0, PH + 11.0]),
    );
    let young = [-1.0, 1.0]
        .into_iter()
        .map(|sx| {
            tree(
                cfg,
                sx * 23.0,
                17.0,
                &mut rng,
                2.6,
                22.0,
                &[vec![[sx * 2.0, -1.0, 5.0], [sx * 5.0, -2.0, 9.0]], vec![[-sx * 2.0, 1.0, 6.0], [-sx * 3.0, 3.0, 10.0]]],
                12,
                3.4,
                None,
            )
        })
        .collect::<Vec<_>>();
    // standing stones completing the ring, an open entrance at the front
    let ring_r = 27.5;
    let stones_at = vec![
        [-62.0, 12.0, 4.6],
        [-118.0, 12.5, 4.6],
        [-22.0, 17.0, 5.6],
        [-158.0, 16.0, 5.6],
        [14.0, 18.5, 5.8],
        [166.0, 19.0, 5.8],
    ];
    let mut stones: Vec<Manifold> = Vec::new();
    for [a, h, wd] in stones_at.iter().copied() {
        let (x, y) = (ring_r * f64::to_radians(a).cos(), ring_r * f64::to_radians(a).sin());
        stones.push(standing_stone(cfg, x, y, h, wd, 3.6, &mut rng, (-y).atan2(-x).to_degrees()));
    }
    let altar_ = altar(cfg, &mut rng);
    // fairy ring of toadstools round the altar
    let mut shrooms: Vec<Manifold> = Vec::new();
    for k in 0..11 {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.2, 0.2)) / 11.0;
        if (a.to_degrees() - 270.0).abs() < 18.0 {
            continue;
        }
        let r = 13.5 + rng.uniform(-0.6, 0.6);
        shrooms.push(toadstool(cfg, r * a.cos(), r * a.sin(), PH - 0.2, rng.uniform(1.4, 2.4), rng.uniform(1.0, 1.6)));
    }
    shrooms.extend([
        toadstool(cfg, -33.0, -33.0, PH - 0.2, 2.6, 1.8),
        toadstool(cfg, -30.5, -34.5, PH - 0.2, 1.6, 1.1),
        toadstool(cfg, 33.5, -31.0, PH - 0.2, 2.2, 1.5),
    ]);
    // stepping stones in through the entrance
    let path = [
        [0.6, -34.5, 2.8, 2.0, 12.0],
        [-0.8, -29.5, 2.6, 1.9, -18.0],
        [0.5, -24.5, 3.0, 1.8, 6.0],
        [-0.3, -19.5, 2.8, 1.9, -8.0],
    ]
    .into_iter()
    .map(|[x, y, rx, ry, yaw]| rock(cfg, x, y, PH - 0.3, rx, ry, 1.0, &mut rng, yaw))
    .collect::<Vec<_>>();
    // moss cushions on the plate inside the ring
    let mut keep = vec![[0.0, 0.0, 10.0], [tx, ty, 13.0], [-23.0, 17.0, 7.0], [23.0, 17.0, 7.0], [0.0, -27.0, 5.0]];
    for [a, _, wd] in stones_at.iter().copied() {
        keep.push([ring_r * a.to_radians().cos(), ring_r * a.to_radians().sin(), wd * 0.6 + 1.0]);
    }
    for k in 0..11 {
        keep.push([13.5 * (2.0 * PI * k as f64 / 11.0).cos(), 13.5 * (2.0 * PI * k as f64 / 11.0).sin(), 2.4]);
    }
    keep.extend([[-32.0, -34.0, 3.5], [33.5, -31.0, 2.5]]);
    let plate = grove_plate(cfg, hx, hx, &mut rng, &keep, 48.0, 34.0);
    // they draw no random numbers, so everything else stays as it was
    let mut guests: Vec<Manifold> = [sow(cfg), druid(cfg), rubbing_piglet(cfg), piglet_in_the_bowl(cfg)].map(|o| sculpted(cfg, &o)).into();
    let [x, y] = own_toadstool();
    guests.push(toadstool(cfg, x, y, PH - 0.2, 2.6, 1.7));
    let base =
        &union(&[vec![plate, ancient, altar_], young, stones, shrooms, path, guests].concat()) ^ &bx(-hx, hx, -hx, hx, -1.0, 200.0);
    Ok(Built { pieces: vec![("base", base)], info: Vec::new() })
}

/// Direction (degrees) and distance from the middle of the stone that the sow has chosen.
const RUBBED: [f64; 2] = [-158.0, 27.5];

/// Frame of that stone: its face toward -y, z from the ground.
fn at_stone() -> Local {
    let a = RUBBED[0].to_radians();
    Local::new(v(RUBBED[1] * a.cos(), RUBBED[1] * a.sin(), PH), rot(0.0, 0.0, RUBBED[0] - 90.0), 1.0)
}

/// Ball of leaves round point c: leaves pitched up 25-40 degrees, radiating from c.
fn leaf_cluster(cfg: &Cfg, c: V3, rng: &mut Rng, n: i64, rad: f64, size: [f64; 2]) -> Manifold {
    let mut out = vec![at(&sphere(rad * 0.45, cfg.seg(16)), c)];
    for _ in 0..n {
        let yaw = rng.uniform(0.0, 360.0);
        let rr = rng.uniform(0.2, 0.6) * rad;
        let dz = rng.uniform(-0.3, 0.3) * rad;
        let p = c + v(rr * yaw.to_radians().cos() * 0.5, rr * yaw.to_radians().sin() * 0.5, dz);
        out.push(leaf(cfg, p, yaw, rng.uniform(25.0, 40.0), rng.uniform(size[0], size[1])));
    }
    union(&out)
}

/// Tree at (x, y): barked trunk of base radius r0 to height h with buttress roots, and limbs: list of
/// polylines (relative to the trunk top) each ending in a leaf cluster; leaf clusters also part-way along
/// longer limbs. hollow: (angle, z) of a knot hollow cut into the trunk.
fn tree(
    cfg: &Cfg,
    x: f64,
    y: f64,
    rng: &mut Rng,
    r0: f64,
    h: f64,
    limbs: &[Vec<[f64; 3]>],
    n_leaf: i64,
    rad: f64,
    hollow: Option<[f64; 2]>,
) -> Manifold {
    let rz = |z: f64| -> f64 {
        r0 * (0.72 + 0.28 * (-(z - PH) / 5.0).exp()) * (1.0 - 0.25 * (z - PH) / h) + 0.9 * (-(z - PH) / 2.0).exp()
    };
    let trunk = bark_trunk(cfg, x, y, PH - 0.2, PH + h, &rz, rng, ((r0 * 2.2) as i64).max(8), None);
    let roots_ = {
        let angles_a = (0..6).map(|k| k as f64 * 360.0 / 6.0 + rng.uniform(-18.0, 18.0)).collect::<Vec<_>>();
        buttress_roots(cfg, x, y, rz(PH + 2.0) - 0.4, &angles_a, rng, PH + 0.7 * r0 + 2.5, 0.9 * r0 + 2.0, 2.0)
    };
    let mut parts = vec![trunk, roots_];
    let top = v(x, y, PH + h);
    let rt = rz(PH + h);
    for path in limbs {
        let pts = [vec![top + v(0.0, 0.0, -2.0)], path.iter().copied().map(|p| top + V3(p)).collect::<Vec<_>>()].concat();
        let n = pts.len();
        let rs = (0..n).map(|k| rt * (1.0 - 0.62 * k as f64 / (n as f64 - 1.0))).collect::<Vec<_>>();
        parts.push(chain(&pts.iter().copied().map(|p| p).collect::<Vec<_>>(), &rs, cfg.seg(16)));
        parts.push(leaf_cluster(cfg, pts[pts.len() - 1] + v(0.0, 0.0, 0.8), rng, n_leaf, rad, [2.8, 3.8]));
        parts.push(leaf_cluster(
            cfg,
            (pts[pts.len() - 1] + pts[pts.len() - 2]) / 2.0 + v(0.0, 0.0, 1.2),
            rng,
            n_leaf * 2 / 3,
            rad * 0.8,
            [2.8, 3.8],
        ));
        if n > 3 {
            for q in 1..n - 2 {
                parts.push(leaf_cluster(
                    cfg,
                    (pts[q] + pts[q + 1]) / 2.0 + v(0.0, 0.0, 1.5),
                    rng,
                    n_leaf / 2,
                    rad * 0.7,
                    [2.8, 3.8],
                ));
            }
        }
    }
    let mut t = union(&parts);
    if let Some(hollow) = hollow {
        let [a, z] = hollow;
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let rr = rz(z);
        let lip = sphere(1.0, cfg.seg(24)).scale(2.6, 2.6, 3.8).translate(x + (rr - 1.4) * c, y + (rr - 1.4) * s, z);
        let hole = sphere(1.0, cfg.seg(24)).scale(2.0, 2.0, 3.0).translate(x + (rr + 0.6) * c, y + (rr + 0.6) * s, z);
        let hole =
            &hole + &sphere(1.0, cfg.seg(24)).scale(1.9, 1.9, 2.8).translate(x + (rr - 1.6) * c, y + (rr - 1.6) * s, z - 0.3);
        t = diff(&union(&[t, lip]), &[hole]);
    }
    t
}

/// Altar stone at the center: a rough rectangular block (16 x 9, top flat at PH + 7.5) with a band of
/// cut runes on the front face, an offering bowl of fruit and two candles on top.
fn altar(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zt = PH + 7.5;
    let j = |rng: &mut Rng| rng.uniform(-0.35, 0.35);
    let blk = hull(&[
        bx(-8.0 + j(rng), 8.0 + j(rng), -4.4 + j(rng), 4.4 + j(rng), PH - 0.4, PH + 0.8),
        bx(-7.6 + j(rng), 7.6 + j(rng), -3.9 + j(rng), 3.9 + j(rng), zt - 1.6, zt - 0.6),
        bx(-7.0, 7.0, -3.4, 3.4, zt - 0.01, zt),
    ]);
    // worn top rim
    let blk = diff(&blk, &[&bx(-9.0, 9.0, -6.0, 6.0, zt - 0.25, zt + 1.0) - &bx(-6.6, 6.6, -3.0, 3.0, zt - 1.0, zt + 2.0)]);
    // foot stones
    let feet = [[-1.0, -1.0], [1.0, 1.0], [1.0, -0.6], [-1.0, 0.8]]
        .into_iter()
        .map(|[sx, sy]| {
            let yaw_a = rng.uniform(0.0, 90.0);
            rock(cfg, sx * 7.2, sy * 3.6, PH - 0.4, 1.8, 1.4, 2.0, rng, yaw_a)
        })
        .collect::<Vec<_>>();
    // runes cut on the front (-Y) face: short vertical and slanted strokes
    let (gw, gd) = (cfg.pick(0.5, 0.9), cfg.fdm_min(0.5, 0.7));
    let yf = -4.15;
    let zr = PH + 4.0;
    let mut runes: Vec<Manifold> = Vec::new();
    for (k, xk) in linspace(-5.0, 5.0, 6).enumerate() {
        runes.push(bx(xk - gw / 2.0, xk + gw / 2.0, yf - 3.0, yf + gd, zr - 1.4, zr + 1.4));
        let sl = if k % 2 != 0 { 1 } else { -1 };
        runes.push(bx(-gw / 2.0, gw / 2.0, yf - 3.0, yf + gd, -0.8, 0.8).rotate(0.0, sl as f64 * 40.0, 0.0).translate(
            xk + 0.6 * sl as f64,
            0.0,
            zr + 0.5 - 0.6 * modulo(k as f64, 3.0),
        ));
    }
    let blk = diff(&blk, &runes);
    let bowl = offering_bowl(cfg, 1.5, 0.3).translate(0.0, 0.0, zt - PH);
    let mut candles: Vec<Manifold> = Vec::new();
    for [cx, cy] in [[-4.6, 1.2], [-5.4, -1.6]] {
        candles.push(cyl(cx, cy, zt - 0.2, 0.9, 3.4, cfg.seg(16)));
        candles.push(sphere(1.0, cfg.seg(12)).scale(0.6, 0.6, 1.0).translate(cx, cy, zt + 4.0));
        candles.push(cyl(cx, cy, zt - 0.2, 1.3, 0.8, cfg.seg(16)));
    }
    union(&[vec![blk, bowl], feet, candles].concat())
}

// ---------------------------------------------------------------- the sow and the stone
fn sculpted(cfg: &Cfg, ops: &[Op]) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(0.1), 0.6))
}

/// The sow inside the ring, her right flank against the stone, her snout in the air.
fn sow(cfg: &Cfg) -> Vec<Op> {
    // she faces -x of the stone's frame, toward the entrance; the stone is on the side of her -x
    let t = at_stone();
    let k = Local::new(t.p(0.6, -4.0, 0.0), t.r * rot(0.0, 0.0, -90.0), 1.0);
    let thin = cfg.r_feature(0.32);
    let mut o = vec![
        add(k.ell([0.0, 0.0, 4.9], [2.5, 4.7, 2.6]), 0.0),
        add(k.ell([0.0, -2.7, 5.3], [2.35, 2.3, 2.7]), 0.5),
        add(k.ell([0.0, 3.0, 4.9], [2.3, 2.2, 2.5]), 0.5),
        // curly tail
        add(k.vine(&[[0.0, 4.9, 6.0], [0.4, 5.9, 6.2], [1.1, 5.8, 5.4], [0.7, 5.6, 4.6]], &[0.6, 0.48, 0.45, 0.45]), 0.1),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.cone([1.3 * s, -2.8, 3.8], [1.3 * s, -2.9, 0.9], 1.15, 0.65), 0.3));
        o.push(add(k.cone([1.3 * s, 3.2, 4.0], [1.4 * s, 3.9, 2.3], 1.5, 0.85), 0.3));
        o.push(add(k.cone([1.4 * s, 3.9, 2.3], [1.35 * s, 3.4, 0.9], 0.8, 0.62), 0.12));
        for y in [-2.95, 3.35] {
            o.push(add(k.disc([1.32 * s, y - 0.15, -0.3], [1.32 * s, y, 1.1], 0.85, 0.68, 0.1), 0.05));
        }
    }
    // bristles along the back
    for i in 0..7 {
        let y = -3.6 + 1.05 * f64::from(i);
        let z = 7.6 - 0.05 * f64::from(i * i) / 2.0;
        o.push(add(k.cone([0.0, y, z - 0.7], [0.0, y + 0.8, z + 0.7], 0.75, cfg.r_feature(0.36)), 0.12));
    }
    // the head thrown back
    let h = Local::new(k.p(0.0, -5.2, 6.6), k.r * rot(-24.0, 0.0, 0.0), 1.0);
    let g = cfg.pick(0.15, 0.24);
    o.extend([
        add(h.ell([0.0, 0.3, 0.0], [1.95, 2.3, 2.1]), 0.5),
        add(h.cone([0.0, -1.2, -0.3], [0.0, -3.7, -0.7], 1.4, 0.95), 0.35),
        add(h.disc([0.0, -3.6, -0.65], [0.0, -4.5, -0.75], 1.0, 1.05, 0.2), 0.08),
        // blissful mouth
        sub(h.vine(&[[-1.35, -1.6, -0.75], [-1.1, -2.6, -1.25], [-0.85, -3.5, -1.3]], &[g; 3]), 0.03),
        sub(h.vine(&[[1.35, -1.6, -0.75], [1.1, -2.6, -1.25], [0.85, -3.5, -1.3]], &[g; 3]), 0.03),
    ]);
    for s in [-1.0, 1.0] {
        o.push(add(h.vine(&[[1.2 * s, 0.2, 1.3], [2.1 * s, 0.0, 2.5], [2.5 * s, -0.3, 3.5]], &[0.75, 0.75, thin]), 0.12));
        o.push(add(h.cone([0.8 * s, -2.9, -1.1], [1.25 * s, -3.0, -0.1], cfg.r_feature(0.36), thin), 0.05));
        // shut eye
        o.push(add(h.sphere([1.2 * s, -1.0, 0.9], 0.58), 0.08));
        if !cfg.fdm {
            o.push(sub(h.vine(&[[0.95 * s, -1.6, 0.85], [1.4 * s, -1.52, 1.1], [1.75 * s, -1.1, 0.85]], &[0.13; 3]), 0.03));
            o.push(sub(h.sphere([0.4 * s, -4.6, -0.7], 0.24), 0.03));
        }
    }
    o
}

/// The druid outside the ring, his back against the stone and both hands on its edges, heels in the moss.
fn druid(cfg: &Cfg) -> Vec<Op> {
    // he faces away from the grove; the stone is at y = 0
    let t = at_stone();
    let k = Local::new(t.p(0.0, 0.0, 0.0), t.r * rot(0.0, 0.0, 180.0), 1.0);
    let thin = cfg.r_feature(0.36);
    let mut o = vec![
        // robe: chest, waist, and the skirt over the thighs
        add(k.ell([0.0, -3.0, 11.0], [2.7, 1.85, 2.2]), 0.0),
        add(k.cone([0.0, -3.2, 10.6], [0.0, -4.5, 6.6], 2.0, 2.0), 0.4),
        add(k.cone([0.0, -4.7, 6.4], [0.0, -6.3, 3.4], 2.1, 2.5), 0.4),
        add(Ring(k.p(0.0, -4.1, 7.8), k.dir(0.0, -0.31, 0.95), 1.9, cfg.pick(0.4, 0.5)), 0.05),
        add(k.cone([0.0, -3.0, 12.6], [0.0, -3.2, 14.4], 1.0, 0.95), 0.3),
    ];
    if !cfg.fdm {
        for x in [-1.6, -0.55, 0.55, 1.6] {
            o.push(sub(k.cone([0.7 * x, -6.4, 6.6], [x, -8.5, 2.6], 0.12, 0.2), 0.05)); // folds
        }
    }
    for s in [-1.0, 1.0] {
        let (hip, ankle) = (k.p(1.0 * s, -4.8, 6.2), k.p(1.5 * s, -8.4, 1.0));
        let (knee, _) = two_bone(hip, ankle, 3.8, 3.6, k.dir(0.2 * s, -0.4, 1.0));
        o.push(add(Cone(hip, knee, 1.5, 1.3), 0.3));
        o.push(add(Cone(knee, ankle, 0.95, 0.7), 0.15));
        // sandal on its heel, toes up
        o.push(add(k.sphere([1.5 * s, -8.4, 0.4], 0.8), 0.1));
        o.push(add(k.cone([1.5 * s, -8.5, 0.4], [1.75 * s, -10.2, 1.3], 0.62, 0.68), 0.15));
        // arm in a wide sleeve, the hand round the edge of the stone
        let (shoulder, wrist) = (k.p(2.5 * s, -2.9, 12.0), k.p(2.9 * s, -0.9, 9.4));
        let (elbow, _) = two_bone(shoulder, wrist, 2.9, 2.7, k.dir(s, -0.5, -0.2));
        o.push(add(Sphere(shoulder, 1.2), 0.3));
        o.push(add(Cone(shoulder, elbow, 1.15, 1.05), 0.2));
        o.push(add(Cone(elbow, elbow.lerp(wrist, 0.75), 1.05, 1.25), 0.15));
        o.push(add(Cone(elbow, wrist, 0.7, 0.65), 0.05));
        o.push(add(k.ell([2.55 * s, -0.2, 9.3], [0.75, 1.0, 0.85]), 0.15));
        for z in cfg.choose(vec![8.7, 9.3, 9.9], vec![8.8, 9.8]) {
            o.push(add(k.cone([2.6 * s, 0.1, z], [2.1 * s, 1.3, z], thin, thin), 0.05));
        }
    }
    // the head: teeth clenched, eyes up, a beard and a wreath with antlers
    let h = Local::new(k.p(0.0, -3.6, 16.2), k.r * rot(-8.0, 0.0, 0.0), 0.95);
    o.extend(face(cfg, &h, Mouth::Grit, (0.0, 0.18), (0.6, 0.55), 0.4));
    for (x, l) in [(-1.3, 3.4), (-0.65, 4.8), (0.0, 5.4), (0.65, 4.7), (1.3, 3.3)] {
        o.push(add(h.cone([0.95 * x, -1.35, -1.9], [0.75 * x, -1.7, -l], 0.6, cfg.r_feature(0.38)), 0.12));
    }
    o.push(add(h.ell([0.0, 0.7, -0.2], [2.05, 1.7, 2.1]), 0.1)); // hair
    o.push(add(Ring(h.p(0.0, 0.1, 1.2), h.dir(0.0, -0.1, 1.0), 1.85, cfg.pick(0.4, 0.5)), 0.05));
    for s in [-1.0, 1.0] {
        let beam = [[1.1 * s, 0.1, 1.7], [2.1 * s, 0.3, 3.0], [2.2 * s, 0.1, 4.6]];
        let r = cfg.pick(0.42, 0.55);
        o.push(add(h.vine(&beam, &[r + 0.1, r, r]), 0.08));
        o.push(add(h.cone([2.0 * s, 0.3, 2.9], [3.2 * s, 0.0, 3.7], r, thin), 0.06));
        for a in [25.0_f64, 75.0, 125.0] {
            let (n, c) = a.to_radians().sin_cos();
            o.push(add(h.ell([1.95 * s * n, 0.1 - 1.95 * c, 1.45], [0.6, 0.6, 0.45]), 0.05)); // leaves of the wreath
        }
    }
    o
}

/// Piglet in the frame k: feet at the origin, facing -y, 4 units high, with stripes on its back.
fn piglet(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.ell([0.0, 0.0, 1.9], [1.2, 1.9, 1.2]), 0.0),
        add(k.sphere([0.0, -2.0, 2.4], 1.1), 0.2),
        add(k.cone([0.0, -2.4, 2.2], [0.0, -3.3, 2.0], 0.65, 0.55), 0.12),
        add(k.vine(&[[0.0, 1.7, 2.4], [0.2, 2.3, 2.7], [0.6, 2.3, 2.2]], &[0.45; 3]), 0.05),
    ];
    for s in [-1.0, 1.0] {
        for y in [-1.05, 1.05] {
            o.push(add(k.cone([0.6 * s, y, 1.4], [0.65 * s, y, 0.2], 0.55, 0.48), 0.12));
        }
        o.push(add(k.cone([0.6 * s, -1.7, 3.1], [1.05 * s, -1.8, 4.0], 0.5, cfg.r_feature(0.36)), 0.06));
        o.push(add(k.sphere([0.62 * s, -2.75, 2.85], cfg.r_feature(0.3)), 0.03));
        if !cfg.fdm {
            for x in [0.3, 0.8] {
                let top = |y: f64| 1.9 + 1.2 * (1.0 - (x / 1.2_f64).powi(2) - (y / 1.9_f64).powi(2)).sqrt();
                o.push(sub(k.vine(&[[x * s, -0.8, top(-0.8)], [x * s, 0.2, top(0.2)], [x * s, 1.1, top(1.1)]], &[0.13; 3]), 0.03));
            }
        }
    }
    o
}

/// Where the toadstool of the first piglet stands.
fn own_toadstool() -> [f64; 2] {
    let p = at_stone().p(4.6, -8.6, 0.0);
    [p[0], p[1]]
}

/// The first piglet, its flank against the toadstool.
fn rubbing_piglet(cfg: &Cfg) -> Vec<Op> {
    let t = at_stone();
    let r = t.r * rot(0.0, 0.0, -90.0);
    let c = t.p(4.6, -8.6 - 1.6, -0.15);
    piglet(cfg, &Local::new(c, r, cfg.pick(1.0, 1.15)))
}

/// The second piglet on the fruit in the bowl of the altar, the apple in its mouth.
fn piglet_in_the_bowl(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(1.6, 0.7, PH + 7.5 + 2.4), rot(0.0, 0.0, -20.0), cfg.pick(1.0, 1.15));
    let mut o = piglet(cfg, &k);
    o.push(add(k.sphere([0.0, -3.75, 1.75], 0.85), 0.03));
    o.push(add(k.cone([0.0, -3.85, 2.4], [0.15, -3.95, 3.1], cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.03));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::village::bounds;

    /// Each guest is one body on its place; sow and druid both touch the stone and not each other.
    #[test]
    fn the_stone_stands() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let (hx, t) = (1.5 * G - 0.2, at_stone());
            let stone = standing_stone(cfg, t.c[0], t.c[1], 16.0, 5.6, 3.6, &mut Rng::new(1), RUBBED[0] + 180.0);
            let [sow, druid, rubs, feasts] =
                [sow(cfg), druid(cfg), rubbing_piglet(cfg), piglet_in_the_bowl(cfg)].map(|o| sculpted(cfg, &o));
            for (name, m) in [("sow", &sow), ("druid", &druid), ("piglet", &rubs), ("piglet in the bowl", &feasts)] {
                m.status().unwrap();
                assert_eq!(m.decompose().iter().filter(|b| b.volume() > 0.01).count(), 1, "{name}, fdm {fdm}");
                let b = bounds(m);
                assert!(b[0] > -hx && b[1] > -hx, "{name} {b:?}, fdm {fdm}");
                if name != "piglet in the bowl" {
                    assert!(b[2] < PH - 0.1 && b[2] > 0.5, "{name} {b:?}, fdm {fdm}");
                }
            }
            assert!(!(&sow ^ &stone).is_empty() && !(&druid ^ &stone).is_empty(), "the stone, fdm {fdm}");
            assert!((&sow ^ &druid).is_empty() && (&sow ^ &rubs).is_empty(), "fdm {fdm}");
            let [x, y] = own_toadstool();
            assert!(!(&rubs ^ &toadstool(cfg, x, y, PH - 0.2, 2.6, 1.7)).is_empty(), "toadstool, fdm {fdm}");
            assert!(!(&feasts ^ &offering_bowl(cfg, 1.5, 0.3).translate(0.0, 0.0, 7.5)).is_empty(), "bowl, fdm {fdm}");
        }
    }
}
