//! `crates` (1x1): a dragon's egg was shipped in the top crate and has hatched on the way. The wyrmling looks out
//! with the lid still on its head, its claws over the rim and its tail down the side. Half the eggshell has come to lie
//! on the crate below; a coil of rope on the small crate, the crowbar leaning against the stack.
use crate::geom::{M3, V3, linspace, v};
use crate::kits::village::{at, bx, chain, diff, hull_points, relief_slab, solid, sphere, torus, union};
use crate::kits::village_base::{PH, S, plate};
use crate::noise::Noise2;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Manifold, Result};

/// Side of the open crate, and the height of its rim above its foot.
const TOP_S: f64 = 8.0;
/// Depth of the floor of the open crate below its rim.
const DEEP: f64 = 2.0;

fn crate_box(cfg: &Cfg, s: f64) -> Manifold {
    let h = s / 2.0;
    let core = bx(-h, h, -h, h, 0.0, s);
    let mut g = Vec::new();
    for k in 1..4 {
        let z = s * k as f64 / 4.0;
        g.extend([
            bx(-h - 1.0, h + 1.0, -h - 0.2, -h + 0.25, z - 0.15, z + 0.15),
            bx(-h - 1.0, h + 1.0, h - 0.25, h + 0.2, z - 0.15, z + 0.15),
            bx(-h - 0.2, -h + 0.25, -h - 1.0, h + 1.0, z - 0.15, z + 0.15),
            bx(h - 0.25, h + 0.2, -h - 1.0, h + 1.0, z - 0.15, z + 0.15),
        ]);
        let x = -h + s * k as f64 / 4.0;
        g.push(bx(x - 0.15, x + 0.15, -h - 1.0, h + 1.0, s - 0.25, s + 0.2));
    }
    let core = diff(&core, &g);
    let (e, p) = (1.0, 0.4);
    let mut edges = Vec::new();
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            edges.push(bx(
                (sx * (h - e + 0.1)).min(sx * (h + p)),
                (sx * (h - e + 0.1)).max(sx * (h + p)),
                (sy * (h - e + 0.1)).min(sy * (h + p)),
                (sy * (h - e + 0.1)).max(sy * (h + p)),
                0.0,
                s,
            ));
        }
    }
    for z0 in [0.0, s - e] {
        edges.push(&bx(-h - p, h + p, -h - p, h + p, z0, z0 + e) - &bx(-h + e, h - e, -h + e, h - e, z0 - 1.0, z0 + e + 1.0));
    }
    // diagonal braces on two faces
    for sy in [-1.0, 1.0] {
        let l = (s - 2.0 * e).hypot(s - 2.0 * e);
        let br = bx(-l / 2.0, l / 2.0, -0.5, 0.5, -0.5, 0.5).rotate(0.0, -45.0, 0.0).translate(0.0, sy * (h + p - 0.5), s / 2.0);
        edges.push(&br ^ &bx(-h, h, -h - p - 1.0, h + p + 1.0, e - 0.1, s - e + 0.1));
    }
    // nail heads at the corners of the front
    if !cfg.fdm {
        for x in [-h + 0.35, h - 0.35] {
            for z in [e / 2.0, s - e / 2.0] {
                edges.push(at(&sphere(0.32, 12), v(x, -h - p, z)));
            }
        }
    }
    union(&[vec![core], edges].concat())
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let c1 = crate_box(cfg, 9.0).translate(-5.0, -3.0, PH);
    let c2 = crate_box(cfg, 9.0).rotate(0.0, 0.0, 8.0).translate(5.2, -2.6, PH);
    let c4 = crate_box(cfg, 7.0).rotate(0.0, 0.0, 25.0).translate(3.5, 6.5, PH);
    let top = open_crate(cfg).rotate(0.0, 0.0, -12.0).translate(0.0, -2.8, PH + 9.0);
    let mut parts = vec![plate(S, S), c1, c2, c4, top, eggshell(cfg)];
    parts.extend(rope_coil(cfg));
    parts.extend(crowbar(cfg));
    parts.extend(straw_on_ground(cfg));
    Ok(Built { pieces: vec![("prop", union(&parts))], info: Vec::new() })
}

/// The top crate without its lid, straw in it and the wyrmling in the straw. In its own frame: the middle of its foot
/// at the origin, its front toward -Y.
fn open_crate(cfg: &Cfg) -> Manifold {
    let h = TOP_S / 2.0;
    let inner = h - 1.0;
    let floor = TOP_S - DEEP;
    let hollow = diff(&crate_box(cfg, TOP_S), &[bx(-inner, inner, -inner, inner, floor, TOP_S + 1.0)]);
    let n = Noise2::new(0.7, 17);
    let xs: Vec<f64> = linspace(-inner - 0.1, inner + 0.1, 30).collect();
    let straw = relief_slab(&xs, &xs, floor - 0.3, |x, y| floor + 0.7 + (0.55 * n.at(x, y)).clamp(-0.5, 0.6));
    let dragon = solid(Field::from_ops(&wyrmling(cfg), cfg.vox(0.1), 0.5));
    let mut parts = vec![hollow, straw, dragon, lid(cfg)];
    parts.extend(wings(cfg));
    // straw hanging over the rim
    let r = cfg.r_feature(0.3);
    for (a, b) in [(-0.9, -1.2), (0.4, 0.9), (3.0, 3.4)] {
        parts.push(chain(&[v(a, -2.6, floor + 0.8), v(b, -4.15, TOP_S + 0.1), v(b + 0.4, -4.5, TOP_S - 1.6)], &[r], 10));
    }
    union(&parts)
}

/// Head, neck, back, forelegs and tail of the hatchling.
fn wyrmling(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        add(Ellipsoid(v(0.0, 0.8, 6.8), v(2.4, 2.2, 1.8), M3::ID), 0.0),
        add(Cone(v(0.0, 0.6, 7.4), v(0.3, -0.9, 9.9), 1.35, 1.05), 0.5),
        add(Ellipsoid(v(0.3, -1.4, 10.6), v(1.8, 1.7, 1.45), M3::ID), 0.3),
        add(Cone(v(0.3, -2.4, 10.3), v(0.4, -4.1, 10.0), 1.1, 0.75), 0.25),
    ];
    for s in [-1.0, 1.0] {
        // mouth
        o.push(sub(Cone(v(0.3 + 1.25 * s, -2.9, 9.8), v(0.4, -4.95, 9.75), 0.18, 0.18), 0.05));
        // eye with a slit, under its brow
        let eye = v(0.3 + 1.1 * s, -2.6, 11.1);
        o.push(add(Sphere(eye, 0.55), 0.04));
        o.push(add(Cone(v(0.3 + 0.5 * s, -2.85, 11.7), v(0.3 + 1.65 * s, -2.0, 11.7), 0.35, 0.35), 0.15));
        // horns, swept back
        let horn = [v(0.3 + 0.9 * s, -0.6, 11.7), v(0.3 + 1.45 * s, 0.5, 12.6), v(0.3 + 1.65 * s, 1.7, 12.9)];
        o.push(add(Cone(horn[0], horn[1], 0.55, 0.42), 0.1));
        o.push(add(Cone(horn[1], horn[2], 0.42, cfg.r_feature(0.22)), 0.05));
        // frill behind the cheek
        o.push(add(Ellipsoid(v(0.3 + 1.85 * s, -0.7, 10.5), v(0.85, cfg.pick(0.34, 0.5), 0.75), M3::ID), 0.15));
        if !cfg.fdm {
            o.push(sub(Sphere(v(0.4 + 0.35 * s, -4.68, 10.33), 0.2), 0.03)); // nostril
            o.push(sub(Cone(eye + v(0.1 * s, -0.55, -0.35), eye + v(0.1 * s, -0.55, 0.35), 0.13, 0.13), 0.02));
        }
        // foreleg to the front rim, paw and claws hooked over it
        let paw = v(2.3 * s, -3.7, 8.35);
        o.push(add(Cone(v(1.4 * s, 0.0, 7.2), paw + v(0.0, 0.4, 0.1), 0.85, 0.65), 0.2));
        o.push(add(Ellipsoid(paw, v(0.8, 0.85, 0.55), M3::ID), 0.15));
        for x in cfg.choose(vec![-0.52, 0.0, 0.52], vec![-0.45, 0.45]) {
            let root = paw + v(x, -0.5, -0.05);
            o.push(add(Cone(root, v(root[0], -4.65, 7.35), cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.04));
        }
    }
    // spines down the neck
    for (y, z) in [(0.3, 11.6), (0.9, 10.3), (1.4, 9.2), (2.2, 8.4)] {
        o.push(add(Cone(v(0.2, y - 0.5, z - 0.6), v(0.2, y + 0.35, z + 0.35), 0.45, cfg.r_feature(0.2)), 0.1));
    }
    // tail over the left rim and down the side, ending in a spade
    let tail = [v(-0.5, 2.0, 7.0), v(-3.0, 1.4, 8.6), v(-4.7, 0.6, 8.1), v(-4.55, -0.3, 6.2), v(-4.45, -1.1, 4.0), v(-4.4, -2.0, 2.4), v(-4.6, -2.8, 2.9)];
    let thick = [1.0, 0.9, 0.75, 0.65, 0.55, 0.48, cfg.r_haft(0.45)];
    for i in 1..tail.len() {
        o.push(add(Cone(tail[i - 1], tail[i], thick[i - 1], thick[i]), 0.1));
    }
    o.push(add(Ellipsoid(v(-4.6, -3.1, 3.25), v(cfg.pick(0.4, 0.55), 0.6, 0.9), M3::ID), 0.1));
    o
}

/// The lid, worn as a hat: three boards and two cleats, tipped to the right.
fn lid(cfg: &Cfg) -> Manifold {
    let seam = cfg.pick(0.3, 0.6);
    let boards = diff(
        &bx(-2.6, 2.6, -2.6, 2.6, -0.45, 0.45),
        &[-0.87, 0.87].map(|x| bx(x - seam / 2.0, x + seam / 2.0, -3.0, 3.0, 0.15, 1.0)),
    );
    let cleats = [-1.6, 1.6].map(|y| bx(-2.4, 2.4, y - 0.45, y + 0.45, 0.3, 0.8));
    union(&[vec![boards], cleats.to_vec()].concat()).rotate(0.0, 14.0, 0.0).translate(0.5, 0.6, 12.25)
}

/// Two small wings, still half folded.
fn wings(cfg: &Cfg) -> Vec<Manifold> {
    let t = cfg.pick(0.32, 0.5);
    let (bone, tip) = (cfg.r_haft(0.45), cfg.r_feature(0.25));
    let mut out = Vec::new();
    for s in [-1.0, 1.0] {
        let root = v(1.2 * s, 1.6, 7.4);
        let elbow = v(2.4 * s, 2.4, 10.8);
        let end = v(3.9 * s, 3.0, 9.0);
        let low = v(2.2 * s, 2.2, 7.3);
        let pts: Vec<V3> = [root, elbow, end, low].into_iter().flat_map(|p| [p + v(0.0, t, 0.0), p - v(0.0, t, 0.0)]).collect();
        out.push(hull_points(&pts));
        out.push(chain(&[root, elbow], &[bone + 0.15, bone], 12));
        out.push(chain(&[elbow, end], &[bone, tip], 12));
        out.push(chain(&[elbow, elbow + v(0.1 * s, 0.0, 0.9)], &[bone, tip], 12)); // thumb claw
    }
    out
}

/// The lower half of the egg, its edge jagged, on the right-hand crate.
fn eggshell(cfg: &Cfg) -> Manifold {
    let seg = cfg.seg(40);
    let c = v(7.5, -2.4, PH + 9.0 + 1.6);
    let wall = cfg.pick(0.6, 1.0);
    let ball = |less: f64| at(&sphere(1.0, seg).scale(1.9 - less, 1.9 - less, 2.2 - less), c);
    let shell = &ball(0.0) - &ball(wall);
    let mut keep = vec![bx(c[0] - 3.0, c[0] + 3.0, c[1] - 3.0, c[1] + 3.0, PH + 8.8, c[2])];
    for i in 0..6 {
        let (deg, rise) = (60.0 * f64::from(i), if i % 2 == 0 { 1.5 } else { 0.9 });
        let ray = |d: f64, r: f64, z: f64| {
            let (s, k) = d.to_radians().sin_cos();
            c + v(r * k, r * s, z)
        };
        keep.push(hull_points(&[
            ray(deg - 32.0, 3.0, -0.1),
            ray(deg + 32.0, 3.0, -0.1),
            ray(deg - 32.0, 0.2, -0.1),
            ray(deg + 32.0, 0.2, -0.1),
            ray(deg, 2.2, rise),
        ]));
    }
    &shell ^ &union(&keep)
}

/// Two turns of rope and a loose end on the small crate.
fn rope_coil(cfg: &Cfg) -> Vec<Manifold> {
    let (seg, z) = (cfg.seg(48), PH + 7.0);
    let r = 0.55;
    let mut out = vec![
        at(&torus(2.1, r, 10, seg), v(3.5, 6.5, z + r - 0.15)),
        at(&torus(1.8, r, 10, seg), v(3.6, 6.4, z + 3.0 * r - 0.35)),
    ];
    let end = [v(5.6, 6.5, z + 0.4), v(6.0, 5.2, z + 0.4), v(5.2, 4.0, z + 0.35)];
    out.push(chain(&end, &[r, r, cfg.r_haft(0.4)], 12));
    out
}

/// The crowbar that was not needed, leaning against the front of the left-hand crate.
fn crowbar(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.r_haft(0.5);
    let line = [v(-9.4, -10.6, PH + 0.3), v(-7.2, -8.1, PH + 7.4), v(-6.8, -7.8, PH + 8.1), v(-6.2, -7.75, PH + 7.8)];
    vec![
        chain(&line, &[r, r, r, cfg.r_feature(0.3)], cfg.seg(16)),
        // flattened foot
        hull_points(&[
            line[0] + v(-0.8, -0.3, -0.4),
            line[0] + v(0.5, -0.8, -0.4),
            line[0] + v(-0.3, 0.6, 0.3),
            line[0] + v(0.7, 0.2, 0.3),
        ]),
    ]
}

/// Straw that has fallen on the plate in front of the stack.
fn straw_on_ground(cfg: &Cfg) -> Vec<Manifold> {
    let r = cfg.r_feature(0.3);
    let z = PH + 0.15;
    [
        ([-3.6, -9.0], [-1.2, -10.2]),
        ([-2.8, -10.4], [-1.9, -8.6]),
        ([-0.9, -9.3], [1.6, -9.9]),
        ([3.4, -10.6], [5.0, -9.0]),
        ([4.0, -9.2], [6.3, -10.1]),
        ([-9.8, 4.0], [-7.6, 5.3]),
        ([-8.9, 5.8], [-8.0, 3.4]),
    ]
    .into_iter()
    .map(|(a, b)| chain(&[v(a[0], a[1], z), v(b[0], b[1], z)], &[r], 10))
    .collect()
}
