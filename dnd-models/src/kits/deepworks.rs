use crate::geom::v;
use crate::kits::underdark::turn;
use crate::kits::underdark::PH;
use crate::kits::underdark::{ball, frustum, inset, lean_in};
use crate::kits::village::{arange, bx, cyl, diff, hull_points, minmax, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Cfg, Manifold};

/// Place a face-local solid (u along the face, outward -Y, face plane y = 0) on a side of rectangle r.
pub fn on_side(m: &Manifold, side: &'static str, r: [f64; 4]) -> Manifold {
    let [x0, x1, y0, y1] = r;
    let (xc, yc) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    match side {
        "front" => turn(m, xc, y0, 0.0),
        "right" => turn(m, x1, yc, 90.0),
        "back" => turn(m, xc, y1, 180.0),
        "left" => turn(m, x0, yc, -90.0),
        _ => panic!("no side {side}"),
    }
}

pub fn side_len(side: &'static str, r: [f64; 4]) -> f64 {
    if matches!(side, "front" | "back") {
        r[1] - r[0]
    } else {
        r[3] - r[2]
    }
}

pub fn rivet(cfg: &Cfg, u: f64, z: f64, y: f64, r: f64) -> Manifold {
    ball(cfg, u, y, z, r, [1.0, 0.8, 1.0], 12)
}

/// Opening or panel with chamfered upper corners (45 degrees), foot at z0.
pub fn oct_slab(u: f64, z0: f64, w: f64, h: f64, y0: f64, y1: f64, grow: f64, c: Option<f64>) -> Manifold {
    let c = c.unwrap_or(w * 0.3);
    let (a, t) = (w / 2.0 + grow, z0 + h + grow);
    let c = c + grow * 0.6;
    hull_points(
        &[y0, y1]
            .into_iter()
            .flat_map(|y| {
                [-1.0, 1.0]
                    .into_iter()
                    .flat_map(move |sx| [[a, z0], [a, t - c], [a - c, t]].into_iter().map(move |[q, z]| v(u + sx * q, y, z)))
            })
            .collect::<Vec<_>>(),
    )
}

/// Riveted iron strap along a face.
pub fn straps(cfg: &Cfg, l: f64, z: f64, h: f64, slope: f64, zb: f64, p: f64, step: f64, ends: bool) -> Manifold {
    let n = (((l - 3.0) / step).round_ties_even() as i64).max(2);
    let mut m = vec![
        bx(-l / 2.0 - p * f64::from(ends), l / 2.0 + p * f64::from(ends), -p, 1.5, z, z + h),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [[-p, z], [0.2, z], [0.2, z - p - 0.2], [1.5, z - p - 0.2], [1.5, z]]
                        .into_iter()
                        .map(move |[y, q]| v(sx * (l / 2.0 + p * f64::from(ends)), y, q))
                })
                .collect::<Vec<_>>(),
        ),
    ];
    m.extend((0..n + 1).map(|k| rivet(cfg, -l / 2.0 + 1.5 + (l - 3.0) * k as f64 / n as f64, z + h / 2.0, -p, 0.75)));
    lean_in(&union(&m), zb, slope)
}

/// Cutters: open joints between great slabs, courses staggered; none in the u ranges of `skip`.
pub fn slab_joints(cfg: &Cfg, l: f64, z0: f64, z1: f64, slope: f64, rng: &mut Rng, pitch: f64, skip: &[[f64; 2]]) -> Manifold {
    let (g, dep) = (cfg.pick(0.4, 0.6), cfg.pick(0.45, 0.4));
    let mut out = Vec::new();
    let n = (((z1 - z0) / 10.5).round_ties_even() as i64).max(1);
    for k in 0..n {
        let (za, zb) = (z0 + (z1 - z0) * k as f64 / n as f64, z0 + (z1 - z0) * (k + 1) as f64 / n as f64);
        if k != 0 {
            out.push(bx(-l / 2.0 - 2.0, l / 2.0 + 2.0, -1.0, dep, za - g / 2.0, za + g / 2.0));
        }
        let m = ((l / pitch).round_ties_even() as i64).max(1);
        for j in 0..m {
            let u = -l / 2.0 + l * (j as f64 + 0.5 * (1 + k % 2) as f64) / m as f64 + rng.uniform(-0.9, 0.9);
            if u.abs() < l / 2.0 - 2.5 && !skip.iter().copied().any(|[a, b]| a - 0.8 < u && u < b + 0.8) {
                out.push(bx(u - g / 2.0, u + g / 2.0, -1.0, dep, za, zb));
            }
        }
    }
    lean_in(&union(&out), z0, slope)
}

/// Arrow slit: riveted plate, pointed slit, splayed reveal. Returns (solid, cutter).
pub fn slit(cfg: &Cfg, u: f64, z: f64, h: f64, w: f64, t: f64) -> (Manifold, Manifold) {
    let gw = 1.9;
    let pl = diff(&oct_slab(u, z - 2.2, w + 2.0 * gw, h + 4.6, -0.8, 1.5, 0.0, Some(1.6)), &[]);
    let pl = union(
        &[
            vec![pl.clone()],
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [z - 1.1, z + h * 0.45, z + h - 1.0]
                        .into_iter()
                        .map(move |q| rivet(cfg, u + sx * (w / 2.0 + 1.0), q, -0.8, 0.6))
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let c = union(&[
        pointed_shape(cfg, u, z, w, h, -4.0, t, 0.0, None),
        hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|sx| {
                    [[w / 2.0, 1.2], [w / 2.0 + 2.0, t]]
                        .into_iter()
                        .flat_map(move |[q, y]| [z, z + h - 1.6 - 0.0 * q].into_iter().map(move |zz| v(u + sx * q, y, zz)))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    (pl, c)
}

/// Squat riveted door surround with a hammer-and-anvil keystone. Returns (solid, cutter).
pub fn slab_door(cfg: &Cfg, u: f64, w: f64, h: f64, z0: f64, y1: f64) -> (Manifold, Manifold) {
    let a = oct_slab(u, z0 - 0.4, w, h + 0.4, -1.2, y1, 2.6, None);
    let b = oct_slab(u, z0 - 0.4, w, h + 0.4, -0.4, y1, 4.2, None);
    let mut out = vec![a, b];
    for s in [-1.0, 1.0] {
        out.push(frustum(
            &[u + s * (w / 2.0 + 2.4) - 2.6, u + s * (w / 2.0 + 2.4) + 2.6, -2.0, y1],
            z0 - 0.4,
            &[u + s * (w / 2.0 + 2.4) - 2.0, u + s * (w / 2.0 + 2.4) + 2.0, -1.3, y1],
            z0 + 4.6,
        ));
        out.extend(arange(z0 + 7.0, z0 + h - 3.5, 4.6).into_iter().map(|z| rivet(cfg, u + s * (w / 2.0 + 1.4), z, -1.2, 0.75)));
    }
    let zt = z0 + h + 1.2;
    out.extend([
        hull_points(
            &[-2.0, 1.5]
                .into_iter()
                .flat_map(|y| {
                    [[-2.4, zt - 1.0], [2.4, zt - 1.0], [-3.4, zt + 3.6], [3.4, zt + 3.6]]
                        .into_iter()
                        .map(move |[q, z]| v(u + q, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        hull_points(
            &[[-2.0, 0.0], [1.0, -3.0]]
                .into_iter()
                .flat_map(|[y, dz]| {
                    [-2.4, 2.4]
                        .into_iter()
                        .flat_map(move |q| [zt - 1.0 + dz * f64::from(y > 0.0), zt].into_iter().map(move |z| v(u + q, y, z)))
                })
                .collect::<Vec<_>>(),
        ),
    ]);
    let hm = vec![bx(u - 0.55, u + 0.55, -2.7, -1.8, zt - 0.4, zt + 2.0), bx(u - 1.7, u + 1.7, -2.8, -1.8, zt + 1.6, zt + 3.1)];
    (union(&[out, hm].concat()), oct_slab(u, z0, w, h, -6.0, y1 + 3.0, 0.0, None))
}

/// Opening of a side of `fort`, at u along it: a door, or an arrow slit from its foot at z, h high.
#[derive(Clone, Copy)]
pub enum Face {
    Door(f64),
    Slit { u: f64, z: f64, h: f64 },
}

/// Battered slab house: outer rectangle r at z0 leaning in by `batter` at z1, vertical inner faces, wall t thick
/// at the top. faces: openings by side. Returns (solid, cutters, inner rectangle).
pub fn fort(
    cfg: &Cfg,
    r: [f64; 4],
    z0: f64,
    z1: f64,
    batter: f64,
    t: f64,
    rng: &mut Rng,
    faces: &[(&'static str, Vec<Face>)],
    joints: bool,
) -> (Manifold, Vec<Manifold>, [f64; 4]) {
    let top = inset(r, batter);
    let inn = inset(top, t);
    let s = batter / (z1 - z0);
    let (mut add_, mut cut) = (vec![frustum(&r, z0, &top, z1)], Vec::new());
    for side in ["front", "right", "back", "left"] {
        let l = side_len(side, r);
        let ops = faces.iter().find(|f| f.0 == side).map_or(&[][..], |f| &f.1);
        let mut skip = Vec::new();
        let mut fa = Vec::new();
        let mut fc = Vec::new();
        for o in ops {
            let (a, c) = match *o {
                Face::Slit { u, z, h } => {
                    skip.push([u - 3.2, u + 3.2]);
                    let (a, c) = slit(cfg, u, z, h, 2.0, batter + t + 3.0);
                    (lean_in(&a, z0, s), lean_in(&c, z0, s))
                }
                Face::Door(u) => {
                    skip.push([u - 11.0, u + 11.0]);
                    slab_door(cfg, u, 12.0, 31.0, PH, batter + t + 0.5)
                }
            };
            fa.push(a);
            fc.push(c);
        }
        if joints {
            add_[0] = &add_[0] - &on_side(&slab_joints(cfg, l, z0, z1, s, rng, 9.0, &skip), side, r);
        }
        fa.push(straps(cfg, l - 2.0 * s * (z1 - 0.8 - z0), z1 - 3.4, 2.6, s, z0, 0.7, 5.2, true));
        let door = ops.iter().find_map(|o| if let Face::Door(u) = o { Some(*u) } else { None });
        if let Some(door) = door {
            for [a, b] in [[-l / 2.0, door - 10.2], [door + 10.2, l / 2.0]] {
                fa.push(straps(cfg, b - a, z0 + 5.4, 2.4, s, z0, 0.7, 5.2, false).translate((a + b) / 2.0, 0.0, 0.0));
            }
        } else {
            fa.push(straps(cfg, l - 0.4, z0 + 1.6, 2.4, s, z0, 0.7, 5.2, true));
        }
        // low strap broken by the door
        add_.extend(fa.iter().map(|m| on_side(m, side, r)));
        cut.extend(fc.iter().map(|m| on_side(m, side, r)));
    }
    // riveted corner plates
    for (x, y) in [(0usize, 2usize), (1, 2), (0, 3), (1, 3)] {
        let (sx, sy) = (if x == 0 { 1.0 } else { -1.0 }, if y == 2 { 1.0 } else { -1.0 });
        let foot = |r: [f64; 4]| {
            let ([xa, xb], [ya, yb]) = (minmax(r[x] - sx * 0.55, r[x] + sx * 4.2), minmax(r[y] - sy * 0.55, r[y] + sy * 4.2));
            [xa, xb, ya, yb]
        };
        let (q0, q1) = (foot(r), foot(top));
        add_.push(frustum(&q0, z0, &q1, z1 - 0.8));
        for q in arange(0.2, 0.85, 0.16) {
            let z = z0 + (z1 - z0) * q;
            let b = batter * q;
            add_.extend([
                ball(cfg, r[x] + sx * (b + 2.3), r[y] + sy * (b - 0.5), z, 0.75, [1.0, 1.0, 1.0], 12),
                ball(cfg, r[x] + sx * (b - 0.5), r[y] + sy * (b + 2.3), z, 0.75, [1.0, 1.0, 1.0], 12),
            ]);
        }
    }
    (union(&add_), cut, inn)
}

/// Hanging chain: a cord with link beads (alternating links would fall below the minimum feature).
pub fn chain(cfg: &Cfg, x: f64, y: f64, z0: f64, z1: f64) -> Manifold {
    let r = cfg.pick(0.5, 0.6);
    let n = (((z1 - z0) / 2.0) as i64).max(2);
    union(
        &[
            vec![cyl(x, y, z0, r, z1 - z0, 10)],
            (0..n)
                .map(|k| {
                    ball(
                        cfg,
                        x,
                        y,
                        z0 + (z1 - z0) * (k as f64 + 0.5) / n as f64,
                        r + 0.42,
                        if k % 2 != 0 { [1.0, 0.7, 1.1] } else { [0.7, 1.0, 1.1] },
                        10,
                    )
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}
