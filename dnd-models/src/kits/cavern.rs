use crate::geom::{interp, linspace, v, V3};
use crate::kits::underdark::{ball, crescent, crystals, lathe, polar, rock, spider, spire, turn, web_panel};
use crate::kits::village::{bx, cone, cyl, cyl_y, cylinder, diff, hull, hull_points, union};
use crate::kits::village_join::dogbone_clip;
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::sdf::{add, Op};
use crate::{Cfg, Manifold};

pub const HY: f64 = 12.5;
/// wall-walk height of the gate and every wall module
pub const WALK: f64 = 36.0;

/// Silk cable through a list of points.
pub fn cable(cfg: &Cfg, pts: &[V3], r: f64, seg: i64) -> Manifold {
    let b = pts.iter().copied().map(|p| ball(cfg, p[0], p[1], p[2], r, [1.0, 1.0, 1.0], seg as usize)).collect::<Vec<_>>();
    union(&b[..b.len() - 1].iter().zip(&b[1..]).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Cutters: joints of the flagged wall walk.
pub fn flags(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, seed: i64) -> Manifold {
    let mut rng = Rng::new(seed as u64);
    let (g, d) = (cfg.pick(0.35, 0.5), 0.35);
    let ys = linspace(y0, y1, 4).collect::<Vec<_>>();
    let mut out =
        ys[1..ys.len() - 1].iter().copied().map(|y| bx(x0, x1, y - g / 2.0, y + g / 2.0, z - d, z + 1.0)).collect::<Vec<_>>();
    for (a, b) in ys[..ys.len() - 1].iter().copied().zip(ys[1..].iter().copied()) {
        let mut x = x0 + rng.uniform(3.0, 6.0);
        while x < x1 - 2.5 {
            out.push(bx(x - g / 2.0, x + g / 2.0, a, b, z - d, z + 1.0));
            x += rng.uniform(5.5, 8.5);
        }
    }
    union(&out)
}

/// Row of fused stalagmites standing in a wall face: ops of fluted columns, their tips rising past z1 as merlons.
pub fn fused(xs: &[f64], y: f64, seed: i64, z1: f64, r: f64, amp: f64) -> Vec<Op> {
    let mut rng = Rng::new(seed as u64);
    let mut out = Vec::new();
    for (i, x) in xs.iter().copied().enumerate() {
        let h = z1 + rng.uniform(8.0, 11.5);
        let rr = r * rng.uniform(0.88, 1.1);
        out.push(add(
            spire(
                x,
                y,
                &[[0.0, rr * 1.1], [4.0, rr], [z1 - 3.0, rr * 0.72], [z1 + 2.5, rr * 0.62], [h - 3.0, rr * 0.34], [h, 0.7]],
                seed + (11 * i) as i64,
                7.0,
                amp,
                [0.0, 0.0],
            ),
            1.4,
        ));
    }
    out
}

/// Free-standing stalagmite tips (x, y, h) on the wall walk, set over the fused spires below.
pub fn merlons(cfg: &Cfg, pts: &[V3], seed: i64) -> Vec<Manifold> {
    pts.iter()
        .copied()
        .enumerate()
        .map(|(i, V3([x, y, h]))| {
            rock(
                cfg,
                &[add(
                    spire(
                        x,
                        y,
                        &[[WALK - 1.0, 2.15], [WALK + 3.0, 1.95], [WALK + h - 2.5, 1.25], [WALK + h, 0.75]],
                        seed + (7 * i) as i64,
                        6.0,
                        0.4,
                        [0.0, 0.0],
                    ),
                    0.0,
                )],
                0.25,
            )
        })
        .collect::<Vec<_>>()
}

/// Pointed recess in a front (-Y) wall face with a stepped rim. Returns (solid, cutter, contents).
pub fn niche(
    cfg: &Cfg,
    u: f64,
    z0: f64,
    w: f64,
    h: f64,
    y_face: f64,
    dep: f64,
    motif: &'static str,
    rng: &mut Rng,
) -> (Manifold, Manifold, Vec<Manifold>) {
    let fr = pointed_shape(cfg, u, z0, w, h, y_face - 0.9, y_face + dep + 1.0, 1.5, None);
    let sill = hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [
                    v(w / 2.0 + 1.9, y_face - 1.4, z0 - 1.6),
                    v(w / 2.0 + 1.9, y_face - 1.4, z0 + 0.05),
                    v(w / 2.0 + 1.9, y_face + 3.0, z0 + 0.05),
                    v(w / 2.0 + 1.2, y_face + 2.0, z0 - 3.8),
                ]
                .into_iter()
                .map(move |V3([q, y, z])| v(u + s * q, y, z))
            })
            .collect::<Vec<_>>(),
    );
    let c = pointed_shape(cfg, u, z0, w, h, y_face - 9.0, y_face + dep, 0.0, None);
    let mut inn = Vec::new();
    if motif == "web" {
        inn = vec![web_panel(cfg, w, h, z0, y_face + dep - 0.7, y_face + dep + 0.5, u, 9, 3, 0.4, None)];
    } else if motif == "spider" {
        inn = vec![spider(cfg, w * 0.36, y_face + dep - 1.0, y_face + dep + 0.3).translate(u, 0.0, z0 + h * 0.48)];
    } else if motif == "crystal" {
        inn = vec![crystals(cfg, u, y_face + dep * 0.55, z0, 5, h * 0.55, rng, 1.1, 1.8, 26.0)];
    } else if motif == "crescent" {
        inn = vec![crescent(cfg, w * 0.32, y_face + dep - 1.0, y_face + dep + 0.3, 90.0).translate(u, 0.0, z0 + h * 0.5)];
    }
    (union(&[fr, sill]), c, inn)
}

pub fn clip(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    // shown lying on the walk
    dogbone_clip(cfg, x, y, WALK + 0.01, 0.0, 2.4, 3.0, 2.6, 5.0)
}

/// Joint grooves of a round flagged floor: two rings and staggered radial joints.
pub fn paving(cfg: &Cfg, x: f64, y: f64, r: f64, z: f64, rng: &mut Rng) -> Manifold {
    let g = cfg.pick(0.3, 0.5);
    let mut out = Vec::new();
    let rs = vec![r * 0.3, r * 0.65, r + 0.5];
    for q in rs[..2].iter().copied() {
        out.push(&cyl(x, y, z - 0.35, q + g / 2.0, 1.0, cfg.seg(48)) - &cyl(x, y, z - 1.0, q - g / 2.0, 3.0, cfg.seg(48)));
    }
    for ((a, b), n) in rs[..rs.len() - 1].iter().copied().zip(rs[1..].iter().copied()).zip([7, 13].into_iter()) {
        let t0 = rng.uniform(0.0, 50.0);
        out.extend((0..n).map(|k| {
            turn(
                &bx(-g / 2.0, g / 2.0, -b, -a, z - 0.35, z + 0.6),
                x,
                y,
                t0 + 360.0 * k as f64 / n as f64 + rng.uniform(-4.0, 4.0),
            )
        }));
    }
    union(&out)
}

/// Worn stepping slabs.
pub fn path(pts: &[[f64; 2]], rng: &mut Rng, z: f64, r: [f64; 2]) -> Manifold {
    let stone = |&[x, y]: &[f64; 2]| {
        let q = rng.uniform(r[0], r[1]);
        cylinder(1.0, q, q - 0.4, 7).rotate(0.0, 0.0, rng.uniform(0.0, 50.0)).translate(x, y, z - 0.25)
    };
    union(&pts.iter().map(stone).collect::<Vec<_>>())
}

/// Angular lump of ore or rock resting at z.
pub fn lump(x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, flat: f64) -> Manifold {
    let p = (0..14).map(|_| rng.normal3(0.0, 1.0)).collect::<Vec<_>>();
    let p = p.into_iter().map(|p| {
        let p = p / p.len() * (r * rng.uniform(0.85, 1.1));
        v(x + p[0], y + p[1], z + p[2] * flat + r * flat * 0.6)
    });
    hull_points(&p.collect::<Vec<_>>())
}

/// Pile of lumps on a low cone.
pub fn heap(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng, n: i64, s: f64) -> Manifold {
    let mut out = vec![cone(x, y, z - 0.2, r, r * 0.3, r * 0.55, cfg.seg(24))];
    for k in 0..n {
        let q = r * (if k % 3 != 0 { 0.75 } else { 0.3 });
        let [px, py] = polar(x, y, q, (360 * k) as f64 / n as f64 * 2.4);
        out.push(lump(px, py, z + (r - q) * 0.45, s * rng.uniform(0.8, 1.15), rng, 0.8));
    }
    union(&out)
}

/// Hooped cask, standing on z, or lying along local Y (head to local -Y) in a cradle with its lowest stave at z.
pub fn cask(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, ang: f64, lying: bool, tap: bool) -> Manifold {
    let prof = vec![[0.0, 0.0], [r * 0.84, 0.0], [r, h * 0.35], [r, h * 0.65], [r * 0.84, h], [0.0, h]];
    let hw = cfg.fdm_min(0.8, 1.1);
    // sunk heads inside the chime
    let rh = r * 0.84 - (r * 0.18).max(cfg.pick(0.0, 0.8));
    let mut m = vec![lathe(cfg, &prof, 0.0, 0.0, 0.0, 32)];
    for q in [0.12, 0.38, 0.62, 0.88] {
        let rr = interp(q, &[0.0, 0.35, 0.65, 1.0], &[r * 0.84, r, r, r * 0.84]);
        m.push(cyl(0.0, 0.0, q * h - hw / 2.0, rr + 0.3, hw, cfg.seg(32)));
    }
    let m = diff(
        &union(&m),
        &[
            vec![cyl(0.0, 0.0, h - 0.5, rh, 2.0, cfg.seg(32))],
            if lying { vec![cyl(0.0, 0.0, -1.0, rh, 1.5, cfg.seg(32))] } else { Vec::new() },
        ]
        .concat(),
    );
    if !lying {
        return turn(&m.translate(0.0, 0.0, z - 0.05), x, y, ang);
    }
    let mut m = vec![m.translate(0.0, 0.0, -h / 2.0).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, z + r)];
    m.extend([-h * 0.3, h * 0.3].into_iter().map(|q| {
        hull(&[
            bx(-r * 0.95, r * 0.95, q - 0.7, q + 0.7, z - 0.3, z + 0.3),
            bx(-r * 0.8, r * 0.8, q - 0.7, q + 0.7, z + 0.6, z + 0.9),
        ])
    }));
    if tap {
        m.extend([
            cyl_y(0.0, z + r * 0.62, 0.6, -h / 2.0 - 1.5, -h / 2.0 + 1.0, 12),
            cyl(0.0, -h / 2.0 - 1.1, z + r * 0.62, 0.5, 1.4, 12),
        ]);
    }
    turn(&union(&m), x, y, ang)
}

pub fn skull(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, ang: f64) -> Manifold {
    let m = union(&[
        ball(cfg, 0.0, 0.0, z + r * 1.15, r, [0.88, 1.1, 0.95], 20),
        hull(&[
            bx(-r * 0.5, r * 0.5, -r * 1.05, 0.0, z - 0.1, z + 0.1),
            bx(-r * 0.6, r * 0.6, -r * 0.95, 0.0, z + r * 0.8, z + r * 0.9),
        ]),
    ]);
    let m = diff(
        &m,
        &[
            [-1.0, 1.0]
                .into_iter()
                .map(|s| ball(cfg, s * r * 0.4, -r * 1.0, z + r * 1.05, r * 0.3, [1.0, 1.0, 1.0], 12))
                .collect::<Vec<_>>(),
            vec![ball(cfg, 0.0, -r * 1.1, z + r * 0.55, r * 0.16 + 0.08, [1.0, 1.0, 1.0], 10)],
        ]
        .concat(),
    );
    turn(&m, x, y, ang)
}

/// Silk-wrapped bundle, spiral bands round a spindle.
pub fn cocoon(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, ang: f64, tilt: f64) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[[0.0, 0.0], [r * 0.55, 0.0], [r * 0.95, h * 0.3], [r, h * 0.55], [r * 0.7, h * 0.85], [r * 0.25, h], [0.0, h]],
        0.0,
        0.0,
        0.0,
        24,
    )];
    for (k, q) in [0.25, 0.45, 0.65].into_iter().enumerate() {
        let rr = r * interp(q, &[0.0, 0.3, 0.55, 0.85], &[0.55, 0.95, 1.0, 0.7]);
        m.push(cyl(0.0, 0.0, -0.45, rr + 0.22, 0.9, 24).rotate(14.0 * (-1.0_f64).powf(k as f64), 0.0, 0.0).translate(
            0.0,
            0.0,
            q * h,
        ));
    }
    union(&m).rotate(tilt, 0.0, 0.0).rotate(0.0, 0.0, ang).translate(x, y, z)
}
