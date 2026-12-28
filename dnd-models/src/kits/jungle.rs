use crate::geom::{V3, linspace, v};
use crate::kits::common::{arclen, gradient};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::underdark::{Area, rock, up};
use crate::kits::underdark::{PH, ball, frustum, inset, lathe, polar, turn};
use crate::kits::village::{CLEAR, arange, at, bx, cyl, cyl_x, cyl_y, cylinder, diff, hull, hull_points, minmax, rod, union};
use crate::kits::village::{G, pick_distinct};
use crate::kits::village_props::stilts_lashing;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Func, Op, add};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

pub const SIDES: &[&'static str] = &["front", "right", "back", "left"];
pub const WALL: f64 = 2.4;
pub const KERB: f64 = 1.4;

/// Face-local moulding u in (-L/2, L/2): projects p beyond the face, h tall above z, 45-degree soffit; bevel: its
/// top slopes back to the face at 45 degrees too, so it has no thin ledge.
pub fn cornice(l: f64, z: f64, p: f64, h: f64, bevel: bool) -> Manifold {
    let top = if bevel { ([-p, z + h], [0.3, z + h + p + 0.3]) } else { ([-p, z + h], [0.3, z + h]) };
    let row = |u: f64| [[0.3, z - p], [-p, z], top.0, top.1].map(|[y, q]| v(u, y, q));
    hull_points(&[row(-l / 2.0), row(l / 2.0)].concat())
}

/// Door through a front wall (wall between y0 and y1): upright jambs and a 45-degree peaked head, apex at h.
pub fn door_cut(x: f64, _y: f64, w: f64, h: f64, y0: f64, y1: f64) -> Manifold {
    let a = w / 2.0;
    let zj = h - a;
    hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|s| {
                [y0, y1]
                    .into_iter()
                    .flat_map(move |yy| [[a, -1.0], [a, zj], [0.01, h]].into_iter().map(move |[q, z]| v(x + s * q, yy, z)))
            })
            .collect::<Vec<_>>(),
    )
}

/// Pole door frame on a wall face at y_face (outward -Y): two jamb poles and a lintel pole over the peak's foot,
/// lashed at the joints.
pub fn door_frame(cfg: &Cfg, x: f64, y_face: f64, w: f64, h: f64, z0: f64, p: f64) -> Manifold {
    let r = cfg.pick(0.85, 0.95);
    let a = w / 2.0 + r;
    let zl = z0 + h - w / 2.0;
    let yf = y_face - p + r;
    let mut m = [-1.0, 1.0].into_iter().map(|s| cyl(x + s * a, yf, z0 - 0.2, r, h - w / 2.0 + 1.8, 14)).collect::<Vec<_>>();
    m.push(cyl_x(yf, zl + 0.2, r, x - a - 1.6, x + a + 1.6, 14));
    m.extend([-1.0, 1.0].into_iter().map(|s| stilts_lashing(cfg, x + s * a, yf, zl - 1.6, r, 1)));
    union(&m)
}

/// Pointed leaf lying on a surface at p with outward normal n, tip towards d: ridged, embedded foot.
pub fn leaf(cfg: &Cfg, p: V3, n: V3, d: V3, l: f64, w: f64) -> Manifold {
    let n = n / n.len();
    let mut d = d - n * d.dot(n);
    if d.len() < 1e-06 {
        d = n.cross(v(1.0, 0.3, 0.2));
    }
    d = d / d.len();
    let s = n.cross(d);
    let h = cfg.pick(0.85, 1.3);
    let q = |a: f64, b: f64, c: f64| p + d * (a * l) + s * (b * w) + n * c;
    let rim = vec![[0.62, 0.0], [0.22, 0.42], [-0.12, 0.5], [-0.38, 0.22], [-0.38, -0.22], [-0.12, -0.5], [0.22, -0.42]];
    hull_points(
        &[
            rim.iter().copied().map(|[a, b]| q(a * 0.9, b * 0.9, -0.9)).collect::<Vec<_>>(),
            rim.iter().copied().map(|[a, b]| q(a, b, h * 0.45)).collect::<Vec<_>>(),
            vec![q(-0.3, 0.0, h), q(0.3, 0.0, h)],
        ]
        .concat(),
    )
}

pub fn tube(cfg: &Cfg, pts: &[V3], rs: &[f64], seg: i64) -> Manifold {
    let b = pts
        .iter()
        .copied()
        .zip(rs.iter().copied())
        .map(|(p, r)| ball(cfg, p[0], p[1], p[2], r, [1.0, 1.0, 1.0], seg as usize))
        .collect::<Vec<_>>();
    if b.len() > 1 {
        union(&b[..b.len() - 1].iter().zip(&b[1..]).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
    } else {
        union(&b)
    }
}

/// Creeper through (u, z) points seen from direction ang, or (x, y) points seen from above (ang None),
/// with leaves alternating left and right.
pub fn vine(
    cfg: &Cfg,
    surf: &Surface,
    pts: &[[f64; 2]],
    rng: &mut Rng,
    ang: Option<f64>,
    every: i64,
    l: f64,
    step: f64,
) -> Manifold {
    let r = cfg.pick(0.6, 0.75);
    let h = surf.path(pts, ang, step);
    if h.len() < 2 {
        return Manifold::empty();
    }
    let c = h.iter().copied().map(|(q, n)| q + n * r * 0.15).collect::<Vec<_>>();
    let mut out = vec![tube(cfg, &c, &vec![r; c.len()], 10)];
    for k in (1..h.len() as i64 - 1).step_by(every as usize) {
        let t = c[(k + 1) as usize] - c[(k - 1) as usize];
        let n = h[k as usize].1;
        let s = n.cross(t);
        if s.len() < 1e-06 {
            continue;
        }
        let s = s / s.len() * ((if k / every % 2 != 0 { 1 } else { -1 }) as f64);
        let a = s + t * 0.5 / t.len() + rng.normal3(0.0, 0.15);
        let g = l * rng.uniform(0.85, 1.15);
        out.push(leaf(cfg, h[k as usize].0 + s * g * 0.34, n, a, g, g * 0.72));
    }
    union(&out)
}

/// Strangler root through (u, z) or (x, y) points on a surface, tapering from r0 to r1.
pub fn root(cfg: &Cfg, surf: &Surface, pts: &[[f64; 2]], ang: Option<f64>, r0: f64, r1: f64, step: f64, sink: f64) -> Manifold {
    let h = surf.path(pts, ang, step);
    let r1 = r1.max(cfg.pick(0.6, 0.8));
    let rs = linspace(r0, r1, h.len()).collect::<Vec<_>>();
    tube(cfg, &h.iter().copied().zip(rs.iter().copied()).map(|((q, n), r)| q - n * r * sink).collect::<Vec<_>>(), &rs, 12)
}

/// n fallen leaves on the ground inside the rectangles (x0, x1, y0, y1).
pub fn litter(cfg: &Cfg, surf: &Surface, areas: &[[f64; 4]], n: i64, rng: &mut Rng, l: [f64; 2]) -> Manifold {
    let a_ = areas.iter().copied().map(|a| (a[1] - a[0]) * (a[3] - a[2])).collect::<Vec<_>>();
    let mut xy = Vec::new();
    for _ in 0..n {
        let a = areas[rng.weighted(&a_)];
        xy.push([rng.uniform(a[0], a[1]), rng.uniform(a[2], a[3])]);
    }
    let mut out = Vec::new();
    for h in surf.down(&xy, 200.0) {
        let Some((p, n)) = h else { continue };
        if n[2] > 0.8 && p[2] < PH + 2.2 {
            let g = rng.uniform(l[0], l[1]);
            let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0);
            out.push(leaf(cfg, p, n, d, g, g * rng.uniform(0.5, 0.7)));
        }
    }
    if !out.is_empty() { union(&out) } else { Manifold::empty() }
}

/// Upright leaf blade from the origin along +Y: rises at el degrees, then droops towards a blunt tip.
pub fn blade(l: f64, w: f64, t: f64, el: f64, droop: f64) -> Manifold {
    let a = el.to_radians();
    let m = v(0.0, l * 0.58 * a.cos(), l * 0.58 * a.sin());
    let e = v(0.0, m[1] + l * 0.42 * (a - droop).cos(), m[2] + l * 0.42 * (a - droop).sin());
    // vertical thickness that gives t across the blade
    let v_ = |e: f64| t / e.cos().max(0.45);
    let row = |p: V3, w_: f64, k: f64, e: f64| {
        [
            {
                let mut list = Vec::new();
                for s in [-1.0, 1.0] {
                    for z in [-v_(e) / 2.0 - k, v_(e) / 2.0 - k] {
                        list.push(v(s * w_, p[1], p[2] + z));
                    }
                }
                list
            },
            vec![v(0.0, p[1], p[2] + v_(e) / 2.0 + 0.25)],
        ]
        .concat()
    };
    let q = v(0.0, m[1] * 0.4, m[2] * 0.4);
    union(&[
        hull_points(&[row(v(0.0, 0.0, 0.0), t * 0.5, 0.0, a), row(q, w * 0.42, 0.0, a)].concat()),
        hull_points(&[row(q, w * 0.42, 0.0, a), row(m, w * 0.5, 0.1, a)].concat()),
        hull_points(&[row(m, w * 0.5, 0.1, a), row(e, t * 0.5, 0.0, a - droop)].concat()),
    ])
}

/// Clump of broad pointed leaves on short stems, inner ones steeper.
pub fn broadleaf(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, rng: &mut Rng, n: i64, el: f64) -> Manifold {
    reeds(cfg, v(x, y, z), l, rng, n, l * 0.5, el)
}

/// The same clump with leaves w wide: narrow and steep they are reeds.
pub fn reeds(cfg: &Cfg, V3([x, y, z]): V3, l: f64, rng: &mut Rng, n: i64, w: f64, el: f64) -> Manifold {
    let t = cfg.pick(0.9, 1.6);
    let mut out = vec![lathe(cfg, &[[0.0, -0.8], [1.5, -0.8], [1.3, 0.4], [0.9, 1.2], [0.0, 1.2]], x, y, z, 12)];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..n {
        let g = l * rng.uniform(0.85, 1.1);
        out.push(
            blade(g, w, t, el + rng.uniform(-3.0, 5.0), 0.75)
                .rotate(0.0, 0.0, a0 + (360 * k) as f64 / n as f64 + rng.uniform(-8.0, 8.0))
                .translate(x, y, z + 0.4),
        );
    }
    out.push(blade(l * 0.8, w * 0.8, t, 80.0, 0.5).rotate(0.0, 0.0, a0 + 40.0).translate(x, y, z + 0.4));
    union(&out)
}

/// A plant at p: a fern (kind 1) or a broadleaf (kind 0).
pub fn plant(cfg: &Cfg, kind: f64, p: V3, l: f64, rng: &mut Rng) -> Manifold {
    if kind != 0.0 { fern(cfg, p[0], p[1], p[2], l, rng, 8) } else { broadleaf(cfg, p[0], p[1], p[2], l, rng, 6, 52.0) }
}

/// Fern crown: narrow arching fronds with stepped edges round a scaly heart.
pub fn fern(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, rng: &mut Rng, n: i64) -> Manifold {
    let t = cfg.pick(0.9, 1.2);
    let mut out = vec![ball(cfg, x, y, z + 0.5, 1.4, [1.0, 1.0, 1.1], 10)];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..n {
        let (g, el) = (l * rng.uniform(0.85, 1.1), (if k % 2 != 0 { 56.0_f64 } else { 48.0 }).to_radians());
        let (mut fr, mut p, mut a) = (Vec::new(), v(0.0, 0.0, 0.0), el);
        // shared node sections (no steps between segments), blunt notches
        let (wn, vn) = {
            let w0 = (0..4).map(|i| (t * 0.6).max(g * (0.17 - 0.03 * i as f64))).collect::<Vec<_>>();
            let w1 = (0..4).map(|i| (t * 0.5).max(g * (0.09 - 0.02 * i as f64))).collect::<Vec<_>>();
            let wn = (0..5i64)
                .map(|j| {
                    w1[j.min(3) as usize]
                        .max(w1[(j - 1).max(0) as usize])
                        .max(0.75 * w0[j.min(3) as usize].max(w0[(j - 1).max(0) as usize]))
                })
                .collect::<Vec<_>>();
            let an = [vec![el], (1..4).map(|j| el - 0.24 * j as f64 + 0.12).collect::<Vec<_>>(), vec![el - 0.24 * 3.0]].concat();
            let vn = an.iter().map(|e| t / e.cos().max(0.45)).collect::<Vec<_>>();
            (wn, vn)
        };
        for i in 0..4 {
            let q = p + v(0.0, a.cos(), a.sin()) * (g * 0.27);
            let (w0_, w1_) = ((t * 0.6).max(g * (0.17 - 0.03 * i as f64)), (t * 0.5).max(g * (0.09 - 0.02 * i as f64)));
            let v_ = t / a.cos().max(0.45);
            let mid = p * 0.55 + q * 0.45;
            let ends = if cfg.fdm {
                [(p, wn[i], vn[i]), (mid, w0_, v_), (q, wn[i + 1], vn[i + 1])]
            } else {
                [(p, w1_, v_), (mid, w0_, v_), (q, w1_, v_)]
            };
            let corners = |(c, w, h): (V3, f64, f64)| {
                [[-1.0, -1.0], [-1.0, 1.0], [1.0, -1.0], [1.0, 1.0]].map(|[s, t]| v(s * w, c[1], c[2] + t * h / 2.0))
            };
            fr.push(hull_points(&ends.map(corners).concat()));
            (p, a) = (q, a - 0.24);
        }
        out.push(union(&fr).rotate(0.0, 0.0, a0 + (360 * k) as f64 / n as f64).translate(x, y, z + 0.6));
    }
    union(&out)
}

/// Five-petalled flower on a surface point p facing n.
pub fn bloom(cfg: &Cfg, p: V3, n: V3, r: f64) -> Manifold {
    let n = n / n.len();
    let mut u = n.cross(if n[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) });
    u = u / u.len();
    let v_ = n.cross(u);
    let p = p;
    let pt = (0..5)
        .map(f64::from)
        .map(|q| q * 2.0)
        .map(|q| q * PI)
        .map(|q| q / 5.0)
        .map(|q| q + 0.3)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|a| {
            let p = p + (u * a.cos() + v_ * a.sin()) * (r * 0.62);
            ball(cfg, p[0], p[1], p[2], r * 0.52, [1.0, 1.0, 1.0], 10)
        })
        .collect::<Vec<_>>();
    union(
        &[
            pt,
            vec![{
                let p = p + n * r * 0.3;
                ball(cfg, p[0], p[1], p[2], r * 0.55, [1.0, 1.0, 1.0], 12)
            }],
        ]
        .concat(),
    )
}

/// Cord of buds through points, with a flower facing n at every `every`-th point.
pub fn garland(cfg: &Cfg, pts: &[V3], n: V3, every: i64) -> Manifold {
    let r = cfg.pick(0.65, 0.75);
    let every = every as usize;
    let mut out = vec![tube(cfg, pts, &vec![r; pts.len()], 8)];
    out.extend(pts.iter().step_by(every).map(|&p| bloom(cfg, p, n, 1.35)));
    out.extend(pts.iter().skip(1).step_by(every).map(|p| ball(cfg, p[0], p[1], p[2], r * 1.4, [1.0; 3], 10)));
    union(&out)
}

/// Cutters: joints of a flagged floor whose top is at z.
pub fn flags(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng, size: f64, dep: f64) -> Manifold {
    let g = cfg.pick(0.35, 0.55);
    let n = (((y1 - y0) / size).round_ties_even() as i64).max(1);
    let ys = linspace(y0, y1, (n + 1) as usize).collect::<Vec<_>>();
    let mut out =
        ys[1..ys.len() - 1].iter().copied().map(|y| bx(x0, x1, y - g / 2.0, y + g / 2.0, z - dep, z + 1.0)).collect::<Vec<_>>();
    for (a, b) in ys[..ys.len() - 1].iter().copied().zip(ys[1..].iter().copied()) {
        let mut x = x0 + rng.uniform(0.45, 1.0) * size;
        while x < x1 - 0.4 * size {
            out.push(bx(x - g / 2.0, x + g / 2.0, a, b, z - dep, z + 1.0));
            x += rng.uniform(0.8, 1.35) * size;
        }
    }
    if !out.is_empty() { union(&out) } else { Manifold::empty() }
}

/// Cutters: block joints in a face (face-local), which may recede by slope per mm of height.
pub fn course_joints(
    cfg: &Cfg,
    l: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    course: f64,
    length: f64,
    dep: f64,
    slope: f64,
) -> Manifold {
    let g = cfg.pick(0.35, 0.55);
    let n = (((z1 - z0) / course).round_ties_even() as i64).max(1);
    let zs = linspace(z0, z1, (n + 1) as usize).collect::<Vec<_>>();
    let gy = |z: f64| slope * (z - z0);
    let bar = |ua: f64, ub: f64, za: f64, zb: f64| {
        hull_points(&{
            let mut list = Vec::new();
            for u in [ua, ub] {
                for z in [za, zb] {
                    for y in [-1.5, dep] {
                        list.push(v(u, y + gy(z), z));
                    }
                }
            }
            list
        })
    };
    let mut out = zs[1..zs.len() - 1]
        .iter()
        .copied()
        .map(|z| bar(-l / 2.0 - 1.0, l / 2.0 + 1.0, z - g / 2.0, z + g / 2.0))
        .collect::<Vec<_>>();
    for (i, (a, b)) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()).enumerate() {
        let mut u = -l / 2.0 + length * (if i % 2 != 0 { 0.5 } else { 0.95 }) * rng.uniform(0.85, 1.15);
        while u < l / 2.0 - 2.2 {
            out.push(bar(u - g / 2.0, u + g / 2.0, a, b));
            u += length * rng.uniform(0.85, 1.2);
        }
    }
    if !out.is_empty() { union(&out) } else { Manifold::empty() }
}

/// Cutters: block joints round a cylindrical wall of radius r.
pub fn ring_joints(
    cfg: &Cfg,
    x: f64,
    y: f64,
    r: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    course: f64,
    n: i64,
    dep: f64,
) -> Manifold {
    let g = cfg.pick(0.35, 0.55);
    let k = (((z1 - z0) / course).round_ties_even() as i64).max(1);
    let zs = linspace(z0, z1, (k + 1) as usize).collect::<Vec<_>>();
    // FDM: V joints, as in course_joints
    if cfg.fdm {
        let d = dep.max(0.45);
        let mut out = zs[1..zs.len() - 1]
            .iter()
            .copied()
            .map(|z| lathe(cfg, &[[r - d, z], [r + 2.0, z - 2.0 - d], [r + 2.0, z + 2.0 + d]], x, y, 0.0, 96))
            .collect::<Vec<_>>();
        for (i, (a, b)) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()).enumerate() {
            for j in 0..n {
                out.push(turn(
                    &hull_points(
                        &[a, b]
                            .into_iter()
                            .flat_map(|zz| {
                                [[-r + d, 0.0], [-r - 2.0, -2.0 - d], [-r - 2.0, 2.0 + d]]
                                    .into_iter()
                                    .map(move |[q, e]| v(e, q, zz))
                            })
                            .collect::<Vec<_>>(),
                    ),
                    x,
                    y,
                    360.0 / n as f64 * (j as f64 + 0.5 * (i % 2) as f64) + rng.uniform(-3.0, 3.0),
                ));
            }
        }
        return union(&out);
    }
    let mut out = zs[1..zs.len() - 1]
        .iter()
        .copied()
        .map(|z| &cyl(x, y, z - g / 2.0, r + 2.0, g, cfg.seg(96)) - &cyl(x, y, z - g, r - dep, 2.0 * g, cfg.seg(96)))
        .collect::<Vec<_>>();
    for (i, (a, b)) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()).enumerate() {
        for j in 0..n {
            out.push(turn(
                &bx(-g / 2.0, g / 2.0, -r - 2.0, -r + dep, a, b),
                x,
                y,
                360.0 / n as f64 * (j as f64 + 0.5 * (i % 2) as f64) + rng.uniform(-3.0, 3.0),
            ));
        }
    }
    union(&out)
}

/// Stepped hook motif, about 2 s wide and 1.6 s tall, centered on (u, z).
pub fn step_fret(cfg: &Cfg, u: f64, z: f64, s: f64, y0: f64, y1: f64, flip: f64) -> Manifold {
    let b = |a0: f64, a1: f64, c0: f64, c1: f64| {
        bx(u + (flip * a0).min(flip * a1) * s, u + (flip * a0).max(flip * a1) * s, y0, y1, z + c0 * s, z + c1 * s)
    };
    // too small for three bars: two
    if 0.5 * s < cfg.pick(0.7, 1.1) {
        return union(&[b(-1.0, 1.0, -0.8, 0.05), b(0.1, 1.0, 0.04, 0.8)]);
    }
    union(&[b(-1.0, 1.0, -0.8, -0.3), b(-0.35, 1.0, -0.31, 0.22), b(0.35, 1.0, 0.21, 0.8)])
}

/// Platform step on rectangle r from z0 to z1: sloped, jointed base; projecting panel with a sunk field of
/// carved studs or stepped hooks. skip: {side: (u0, u1)} stretches left plain behind a stair.
pub fn tier(
    cfg: &Cfg,
    r: [f64; 4],
    z0: f64,
    z1: f64,
    motif: &'static str,
    rng: &mut Rng,
    skip: &[(&'static str, [f64; 2])],
    talud: f64,
    sides: &[&'static str],
) -> Manifold {
    let h = z1 - z0;
    let zt = z0 + talud * h;
    let a = 0.45 * (zt - z0);
    let (rb, rt) = (inset(r, a), inset(r, (a - 0.9).max(0.0)));
    let m = union(&[
        bx(r[0], r[1], r[2], r[3], z0 - 0.3, z0 + 0.8),
        frustum(&r, z0 + 0.79, &rb, zt),
        frustum(&rb, zt - 0.01, &rt, zt + 0.9),
        bx(rt[0], rt[1], rt[2], rt[3], zt + 0.89, z1),
    ]);
    let mut cuts = Vec::new();
    let mut adds = Vec::new();
    let (za, zb) = (zt + 1.8, z1 - 1.2);
    for s in sides.iter().copied() {
        let l = side_len(s, rt);
        let mut spans = vec![[-l / 2.0 + 1.5, l / 2.0 - 1.5]];
        if let Some(&(_, [c, d])) = skip.iter().find(|q| q.0 == s) {
            spans = vec![[-l / 2.0 + 1.5, c], [d, l / 2.0 - 1.5]];
        }
        cuts.push(on_side(&course_joints(cfg, side_len(s, r), z0 + 0.8, zt, rng, 99.0, 7.5, 0.35, a / (zt - z0 - 0.8)), s, r));
        for [c, d] in spans.iter().copied() {
            if d - c < 4.0 {
                continue;
            }
            cuts.push(on_side(&bx(c, d, -1.0, 0.7, za, zb), s, rt));
            let k = (((d - c) / ((zb - za) * 2.0)).round_ties_even() as i64).max(1);
            for i in 0..k {
                let u = c + (i as f64 + 0.5) * (d - c) / k as f64;
                let q = (zb - za) / 2.0;
                let fret = motif == "fret" || (motif == "mixed" && i % 2 != 0);
                // FDM: hooks with bars under 1 mm become studs
                let mut p;
                if fret && 0.76 * q / 0.8 * 0.98 >= cfg.pick(0.0, 1.05) {
                    p = step_fret(cfg, u, (za + zb) / 2.0, q / 0.8 * 0.98, 0.1, 1.0, if u > 0.0 { 1.0 } else { -1.0 });
                } else {
                    p = cyl_y(u, (za + zb) / 2.0, q * 0.86, 0.1, 1.0, 20);
                    if 0.5 * q > cfg.pick(0.65, 1.05) {
                        p = &p - &cyl_y(u, (za + zb) / 2.0, q * 0.36, -1.0, 0.45, 12);
                    }
                }
                adds.push(on_side(&p, s, rt));
            }
        }
    }
    union(&[vec![diff(&m, &cuts)], adds].concat())
}

/// Stair rising towards +Y from (y0, z0) to (y1, z1) in n steps, w wide between sloped balustrades.
pub fn stair(cfg: &Cfg, x: f64, w: f64, y0: f64, z0: f64, y1: f64, z1: f64, n: i64, bal: f64, up: f64) -> Manifold {
    let (dy, dz) = ((y1 - y0) / n as f64, (z1 - z0) / n as f64);
    let nose = cfg.pick(0.3, 0.4);
    let st = (0..n)
        .map(|k| bx(x - w / 2.0 - 0.1, x + w / 2.0 + 0.1, y0 + k as f64 * dy, y1 + 0.5, z0 - 0.4, z0 + (k + 1) as f64 * dz))
        .collect::<Vec<_>>();
    let cut = (0..n - 1)
        .map(|k| {
            bx(
                x - w / 2.0,
                x + w / 2.0,
                y0 + (k + 1) as f64 * dy - nose,
                y0 + (k + 1) as f64 * dy,
                z0 + (k + 1) as f64 * dz - 0.3,
                z0 + (k + 1) as f64 * dz + 0.01,
            )
        })
        .collect::<Vec<_>>();
    let mut out = vec![if dy > 1.9 { diff(&union(&st), &cut) } else { union(&st) }];
    for s in [-1.0, 1.0] {
        let [a, b] = minmax(x + s * w / 2.0, x + s * (w / 2.0 + bal));
        out.push(hull_points(
            &[a, b]
                .into_iter()
                .flat_map(|q| {
                    [
                        [y0 - 0.8, z0 - 0.4],
                        [y0 - 0.8, z0 + dz + up],
                        [y1 - 2.0, z1 + up],
                        [y1 + 0.5, z1 + up],
                        [y1 + 0.5, z0 - 0.4],
                    ]
                    .into_iter()
                    .map(move |[y, z]| v(q, y, z))
                })
                .collect::<Vec<_>>(),
        ));
        let c = (a + b) / 2.0;
        // raised spine
        out.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|q| {
                    [[y0 + 0.4, z0 + dz + up], [y1 - 2.0, z1 + up]]
                        .into_iter()
                        .flat_map(move |[y, z]| [-0.5, 0.45].into_iter().map(move |e| v(c + q * 0.6, y, z + e)))
                })
                .collect::<Vec<_>>(),
        ));
    }
    union(&out)
}

/// Corbelled opening: jambs, then n courses stepping in (2 up for 1.2 in at least) under a flat capstone.
pub fn corbel(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, y0: f64, y1: f64, grow: f64, mut n: i64, top: Option<f64>) -> Manifold {
    let a = w / 2.0 + grow;
    let top = top.unwrap_or(w * 0.3) / 2.0 + grow * 0.6;
    // FDM: no courses narrower than 0.8 mm
    if cfg.fdm {
        n = n.min(((a - top) / 0.8) as i64).max(1);
    }
    let dx = (a - top) / n as f64;
    let dz = (1.35 * dx).max(1.2);
    let zj = z0 + h - n as f64 * dz;
    let mut m = vec![bx(u - a, u + a, y0, y1, z0, zj + grow * 0.5)];
    // each step's soffit is chamfered at 45 degrees
    for k in 0..n {
        let (o, i) = (a - k as f64 * dx, a - (k + 1) as f64 * dx);
        let zk = zj + k as f64 * dz + grow * 0.5;
        m.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [y0, y1].into_iter().flat_map(move |y| {
                        [[o, zk - 0.01], [o, zk + dz - dx], [i, zk + dz]].into_iter().map(move |[q, z]| v(u + s * q, y, z))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    if grow == 0.0 { union(&m) } else { union(&[m, vec![bx(u - top, u + top, y0, y1, z0, z0 + h + grow)]].concat()) }
}

/// Raised block surround of a corbelled opening, with joints and a carved lintel disc; cut the opening after.
pub fn corbel_frame(cfg: &Cfg, u: f64, z0: f64, w: f64, h: f64, y0: f64, y1: f64, p: f64, t: f64, sill: bool) -> Manifold {
    let m = corbel(cfg, u, z0, w, h, y0 - p, y1, t, 4, None);
    let g = cfg.pick(0.35, 0.55);
    let js = arange(z0 + 4.4, z0 + h - w * 0.35, 4.4)
        .into_iter()
        .map(|z| bx(u - w, u + w, y0 - p - 1.0, y0 - p + 0.4, z - g / 2.0, z + g / 2.0))
        .collect::<Vec<_>>();
    let m = diff(&m, &js);
    if sill {
        union(&[m.clone(), bx(u - w / 2.0 - t - 0.6, u + w / 2.0 + t + 0.6, y0 - p - 0.5, y1, z0 - 1.6, z0 + 0.02)])
    } else {
        m
    }
}

/// Sun: blunt rays round a rim, and a calm face with heavy lids and a ring in the nose.
pub fn sun_disk(cfg: &Cfg, u: f64, z: f64, r: f64, y0: f64, y1: f64, rays: i64) -> Manifold {
    let mut m = vec![cyl_y(u, z, r * 0.74, y0 + 0.4, y1, cfg.seg(48))];
    let wm = cfg.pick(0.5, 0.75);
    let rays = rays.min(2 * (PI * 0.75 * r / (3.4 * wm)) as i64);
    for k in 0..rays {
        let a = 2.0 * PI * k as f64 / rays as f64;
        let l = if k % 2 == 0 { r } else { r * 0.9 };
        let wd = r * (if k % 2 == 0 { 0.13 } else { 0.1 });
        let wd = wd.max(wm);
        let (c, s) = (a.cos(), a.sin());
        // FDM: blunter tips
        let wt = wd * cfg.pick(0.72, 0.95);
        m.push(hull_points(
            &[y0 + 0.5, y1]
                .into_iter()
                .flat_map(|y| {
                    [[r * 0.6, wd * 1.2], [r * 0.6, -wd * 1.2], [l, wt], [l, -wt]]
                        .into_iter()
                        .map(move |[q, e]| v(u + q * c - e * s, y, z + q * s + e * c))
                })
                .collect::<Vec<_>>(),
        ));
    }
    m.push(
        &cyl_y(u, z, r * 0.74, y0, y1, cfg.seg(48))
            - &cyl_y(u, z, r * 0.74 - cfg.pick(0.75, 1.1).max(r * 0.1), y0 - 1.0, y1 + 1.0, cfg.seg(48)),
    );
    // small suns: a plain boss for the face
    if r < cfg.pick(3.2, 5.6) {
        return union(&[m.clone(), vec![ball(cfg, u, y0 + 0.5, z, r * 0.36, [1.0, 0.8, 1.0], 16)]].concat());
    }
    let f = (r * 0.075).max(cfg.pick(0.45, 0.6));
    // FDM: brows at least 1.2 mm tall
    let bt = (cfg.pick(0.0, 1.2) / r - 0.1).max(0.0);
    // brows
    let mut e = [-1.0, 1.0]
        .into_iter()
        .map(|s| {
            hull_points(
                &[y0 - 0.2, y1]
                    .into_iter()
                    .flat_map(|y| {
                        [[0.1, 0.2], [0.42, 0.26], [0.42, 0.36 + bt], [0.1, 0.34 + bt]]
                            .into_iter()
                            .map(move |[a, b]| v(u + s * a * r, y, z + b * r))
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    e.extend([-1.0, 1.0].into_iter().map(|s| cyl_y(u + s * r * 0.26, z + r * 0.06, f * 1.3, y0 - 0.2, y1, 14)));
    e.push(hull_points(
        &[y0 - 0.4, y1]
            .into_iter()
            .flat_map(|y| {
                [[-0.07, 0.24], [0.07, 0.24], [0.13, -0.16], [-0.13, -0.16]]
                    .into_iter()
                    .map(move |[a, b]| v(u + a * r, y, z + b * r))
            })
            .collect::<Vec<_>>(),
    ));
    e.push(bx(u - r * 0.26, u + r * 0.26, y0 - 0.1, y1, z - r * 0.42, z - r * 0.42 + 2.0 * f));
    union(&[m, e].concat())
}

/// Jaguar face, about 2 s wide: round ears, heavy brow, spotted cheeks, open snarl with fangs.
pub fn jaguar_mask(cfg: &Cfg, u: f64, z: f64, s: f64, y0: f64, y1: f64) -> Manifold {
    // chin under the snarl: at least 1.2 mm in FDM
    let cb = -0.76 - (cfg.pick(0.0, 1.2) / s).max(0.14);
    let mut m = vec![hull_points(
        &[y0 + 0.5, y1]
            .into_iter()
            .flat_map(|y| {
                [[-0.9, 0.55], [0.9, 0.55], [1.0, -0.1], [0.6, cb], [-0.6, cb], [-1.0, -0.1]]
                    .into_iter()
                    .map(move |[a, b]| v(u + a * s, y, z + b * s))
            })
            .collect::<Vec<_>>(),
    )];
    m.extend([-1.0, 1.0].into_iter().map(|q| cyl_y(u + q * s * 0.78, z + s * 0.72, s * 0.33, y0 + 0.4, y1, 18)));
    if 0.2 * s > cfg.pick(0.6, 1.05) {
        m = vec![diff(
            &union(&m),
            &[-1.0, 1.0]
                .into_iter()
                .map(|q| cyl_y(u + q * s * 0.78, z + s * 0.74, s * 0.13, y0 - 1.0, y0 + 0.9, 12))
                .collect::<Vec<_>>(),
        )];
    }
    let bh = (cfg.pick(0.35, 0.55) - 0.1 * s).max(0.0) / s;
    // brows
    m.extend([-1.0, 1.0].into_iter().map(|q| {
        hull_points(
            &[y0, y1]
                .into_iter()
                .flat_map(|y| {
                    [[0.14, 0.22 + bh], [0.8, 0.46 + bh], [0.8, 0.26 - bh], [0.14, 0.0 - bh]]
                        .into_iter()
                        .map(move |[a, b]| v(u + q * a * s, y, z + b * s))
                })
                .collect::<Vec<_>>(),
        )
    }));
    // muzzle
    m.push(hull_points(
        &[[y0 - 0.5, 1.0], [y1, 1.1]]
            .into_iter()
            .flat_map(|[y, k]| {
                [[-0.3 * k, 0.05], [0.3 * k, 0.05], [0.42 * k, -0.36], [-0.42 * k, -0.36]]
                    .into_iter()
                    .map(move |[a, b]| v(u + a * s, y, z + b * s))
            })
            .collect::<Vec<_>>(),
    ));
    // eyes
    m.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|q| ball(cfg, u + q * s * 0.44, y0 + 0.3, z + s * 0.02, (s * 0.13).max(0.55), [1.0, 1.0, 1.0], 12)),
    );
    // FDM: small masks keep a closed snarl and no spots
    let small = cfg.fdm && s < 3.2;
    m.extend(if small {
        Vec::new()
    } else {
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|q| {
                [[0.76, -0.2], [0.62, -0.52]].into_iter().map(move |[a, b]| {
                    ball(cfg, u + q * a * s, y0 + 0.5, z + b * s, cfg.pick(0.5, 0.65).max(s * 0.1), [1.0, 0.8, 1.0], 10)
                })
            })
            .collect::<Vec<_>>()
    });
    let mouth = hull_points(
        &[y0 - 2.0, y0 + 1.0]
            .into_iter()
            .flat_map(|y| {
                [[-0.44, -0.44], [0.44, -0.44], [0.34, -0.76], [-0.34, -0.76]]
                    .into_iter()
                    .map(move |[a, b]| v(u + a * s, y, z + b * s))
            })
            .collect::<Vec<_>>(),
    );
    let fw = (0.13 * s).max(cfg.pick(0.5, 0.65));
    let fang = [-1.0, 1.0]
        .into_iter()
        .map(|q| {
            hull_points(
                &[y0 + 0.1, y1]
                    .into_iter()
                    .flat_map(|y| {
                        [[-1.0, -0.4], [1.0, -0.4], [0.8, -0.78], [-0.8, -0.78]]
                            .into_iter()
                            .map(move |[a, b]| v(u + q * 0.3 * s + a * fw, y, z + b * s))
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    union(
        &[
            vec![if small { union(&m) } else { diff(&union(&m), &[mouth]) }],
            if s > cfg.pick(1.6, 3.0) { fang } else { Vec::new() },
        ]
        .concat(),
    )
}

/// Undulating serpent relief filling a strip u0..u1, h tall and centered on z, head at the u1 end (flip = 1).
pub fn serpent_band(cfg: &Cfg, u0: f64, u1: f64, z: f64, h: f64, y0: f64, y1: f64, flip: f64) -> Manifold {
    let l = u1 - u0;
    let r = (h * 0.17).max(cfg.pick(0.6, 0.75));
    let k = ((l / (h * 1.9)).round_ties_even() as i64).max(1);
    let t = linspace(0.0, 1.0, (12 * k + 1) as usize).collect::<Vec<_>>();
    let pt = t
        .iter()
        .copied()
        .map(|q| {
            [
                if flip > 0.0 { u0 + r + (l - 2.6 * r) * q } else { u1 - r - (l - 2.6 * r) * q },
                z + (h / 2.0 - r) * (2.0 * PI * k as f64 * q + 0.3).sin(),
            ]
        })
        .collect::<Vec<_>>();
    let seg = pt.iter().copied().map(|[a, b]| cyl_y(a, b, r, y0, y1, 12)).collect::<Vec<_>>();
    let mut m = seg[..seg.len() - 1].iter().zip(&seg[1..]).map(|(a, b)| hull(&[a.clone(), b.clone()])).collect::<Vec<_>>();
    let [a, b] = pt[pt.len() - 1];
    m.push(hull_points(
        &[y0 - 0.4, y1]
            .into_iter()
            .flat_map(|y| {
                [[-1.4, -1.5], [-1.4, 1.7], [0.4, 1.5], [1.5, 0.5], [1.5, -0.9], [0.0, -1.5]]
                    .into_iter()
                    .map(move |[c, e]| v(a + flip * c * r, y, b + e * r))
            })
            .collect::<Vec<_>>(),
    ));
    m.push(ball(cfg, a - flip * 0.2 * r, y0 - 0.3, b + 0.5 * r, (0.4 * r).max(0.45), [1.0, 1.0, 1.0], 10));
    union(&m)
}

/// Serpent head at the foot of a balustrade, snout towards local -Y: open jaws, fangs, plumed crest. The foot
/// of the neck is at y, about 6 s long, 5 s wide and 6 s tall.
pub fn serpent_head(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let p = |pts: &[V3]| {
        hull_points(&{
            let mut list = Vec::new();
            for q in [-1.0, 1.0] {
                for V3([a, b, c]) in pts.iter().copied() {
                    list.push(v(q * a * s, b * s, c * s));
                }
            }
            list
        })
    };
    // skull and neck
    // lower jaw
    // upper jaw
    // tongue and throat
    let mut m = vec![
        p(&[v(2.0, 1.5, -0.3), v(2.0, 1.5, 5.0), v(2.0, -1.2, 5.2), v(2.2, -1.6, 2.4), v(2.2, -1.6, -0.3)]),
        p(&[v(2.0, -1.0, -0.3), v(1.6, -5.4, -0.3), v(1.6, -5.4, 0.9), v(2.0, -1.0, 1.5)]),
        p(&[v(2.0, -1.0, 5.0), v(2.1, -1.0, 2.6), v(1.7, -4.6, 2.7), v(1.5, -5.6, 3.3), v(1.3, -5.6, 4.6), v(1.6, -3.0, 4.7)]),
        p(&[v(1.2, -1.0, 1.0), v(1.2, -1.0, 3.0), v(0.8, -3.2, 2.9), v(0.8, -4.0, 0.7)]),
    ];
    m.extend([-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 1.75 * s, -2.2 * s, 4.5 * s, 0.85 * s, [1.0, 1.0, 1.0], 14)));
    m.extend([-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 0.7 * s, -5.2 * s, 4.6 * s, 0.6 * s, [1.0, 1.0, 1.0], 12)));
    m.extend([-1.0, 1.0].into_iter().map(|q| {
        hull_points(
            &[
                v(-0.45, -5.2, 3.2),
                v(0.45, -5.2, 3.2),
                v(-0.45, -4.3, 3.0),
                v(0.45, -4.3, 3.0),
                v(-0.35, -5.1, 0.6),
                v(0.35, -5.1, 0.6),
                v(0.35, -4.5, 0.6),
                v(-0.35, -4.5, 0.6),
            ]
            .into_iter()
            .map(|V3([a, b, c])| v((q * 1.25 + a) * s, b * s, c * s))
            .collect::<Vec<_>>(),
        )
    }));
    // crest plumes
    for [a, h] in [[-62.0, 2.6], [-31.0, 3.2], [0.0, 3.6], [31.0, 3.2], [62.0, 2.6]].into_iter() {
        m.push(
            hull_points(
                &[
                    v(-0.6, -0.4, 0.0),
                    v(0.6, -0.4, 0.0),
                    v(-0.6, 1.2, 0.0),
                    v(0.6, 1.2, 0.0),
                    v(-0.75, 0.1, h * 0.65),
                    v(0.75, 0.1, h * 0.65),
                    v(-0.75, 1.3, h * 0.65),
                    v(0.75, 1.3, h * 0.65),
                    v(0.0, 0.6, h),
                    v(0.0, 1.3, h),
                ]
                .into_iter()
                .map(|V3([w, b, c])| v(w, b, c))
                .collect::<Vec<_>>(),
            )
            .rotate(0.0, a, 0.0)
            .scale(s, s, s)
            .translate(0.0, 0.0, 3.9 * s),
        );
    }
    turn(&union(&m).translate(0.0, 0.0, 0.0), 0.0, 0.0, ang).translate(x, y, z)
}

/// Offering bowl heaped with fruit or maize dough balls.
pub fn bowl(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, _fill: &'static str) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.3], [r * 0.62, -0.3], [r * 0.6, 0.3], [r, h * cfg.pick(0.6, 0.35)], [r, h], [0.0, h]],
        x,
        y,
        z,
        20,
    )];
    let q = (r * 0.42).max(cfg.pick(0.6, 0.75));
    m.extend(
        (0..4)
            .map(f64::from)
            .map(|q| q * PI)
            .map(|q| q / 2.0)
            .map(|q| q + 0.4)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|a| ball(cfg, x + 0.48 * r * a.cos(), y + 0.48 * r * a.sin(), z + h + q * 0.25, q, [1.0, 1.0, 1.0], 10)),
    );
    m.extend([ball(cfg, x, y, z + h + q * 0.95, q, [1.0, 1.0, 1.0], 10)]);
    union(&m)
}

/// Painted jar: round belly, two carved bands, thick lip.
pub fn jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    // straight collar: no flared lip, bands or mouth thinner than 1 mm
    if cfg.fdm {
        return lathe(
            cfg,
            &[
                [0.0, -0.3],
                [r * 0.6, -0.3],
                [r * 0.95, h * 0.28],
                [r, h * 0.45],
                [r * 0.85, h * 0.68],
                [r * 0.62, (h * 0.72).max(h - 1.2)],
                [r * 0.62, h],
                [0.0, h],
            ],
            x,
            y,
            z,
            24,
        );
    }
    let m = lathe(
        cfg,
        &[
            [0.0, -0.3],
            [r * 0.6, -0.3],
            [r * 0.95, h * 0.28],
            [r, h * 0.45],
            [r * 0.85, h * 0.68],
            [r * 0.55, h * 0.8],
            [r * 0.6, h * 0.9],
            [r * 0.78, h],
            [0.0, h],
        ],
        x,
        y,
        z,
        24,
    );
    diff(
        &m,
        &[
            (if h * 0.22 > 1.0 { [0.34, 0.56].to_vec() } else { vec![0.42] })
                .into_iter()
                .map(|c| &cyl(x, y, z + h * c, r * 2.0, 0.35, 24) - &cyl(x, y, z + h * c - 1.0, r - 0.25, 3.0, 24))
                .collect::<Vec<_>>(),
            vec![lathe(cfg, &[[0.0, 0.0], [r * 0.3, 0.0], [r * 0.42, 1.3], [0.0, 1.3]], x, y, z + h - 1.0, 14)],
        ]
        .concat(),
    )
}

/// Stone brazier: waisted pedestal, bowl with a studded rim, blunt flame tongues.
pub fn brazier(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r: f64) -> Manifold {
    let mut m = vec![lathe(
        cfg,
        &[
            [0.0, -0.3],
            [r * 0.8, -0.3],
            [r * 0.8, 0.8],
            [r * 0.5, 1.6],
            [r * 0.5, h - r * 0.75],
            [r, h - r * 0.2],
            [r, h + 0.7],
            [0.0, h + 0.7],
        ],
        x,
        y,
        z,
        24,
    )];
    m.extend((0..360).step_by(60).map(|a| {
        let p = polar(x, y, r, a as f64);
        ball(cfg, p[0], p[1], z + h + 0.2, cfg.pick(0.55, 0.7), [1.0, 1.0, 1.0], 10)
    }));
    for (_k, V3([a, d, f])) in
        [v(0.0, 0.0, 5.6), v(20.0, 0.42, 3.8), v(140.0, 0.42, 4.4), v(260.0, 0.42, 3.4)].into_iter().enumerate()
    {
        let [px, py] = polar(x, y, d * r, a);
        let [qx, qy] = polar(x, y, d * r * 1.35, a + 50.0);
        m.push(hull(&[
            ball(cfg, px, py, z + h + 0.7, 1.15, [1.0, 1.0, 1.0], 10),
            ball(cfg, (px + qx) / 2.0, (py + qy) / 2.0, z + h + 0.7 + f * 0.5, 1.0, [1.0, 1.0, 1.0], 10),
            ball(cfg, qx * 0.4 + px * 0.6, qy * 0.4 + py * 0.6, z + h + 0.7 + f, cfg.pick(0.45, 0.6), [1.0, 1.0, 1.0], 8),
        ]));
    }
    union(&m)
}

/// Points at height z of the plan outline offset by d from the core rectangle |x| <= ax, |y| <= ay (centered on
/// (cx, cy)): a rounded rectangle for d > 0 (a stadium when ay = 0), the shrunk rectangle for d < 0.
pub fn rring(cx: f64, cy: f64, ax: f64, ay: f64, d: f64, z: f64, k: i64) -> Vec<V3> {
    if d <= 0.0 {
        let (bx_, by) = ((ax + d).max(0.0), (ay + d).max(0.0));
        return [-1.0, 1.0]
            .into_iter()
            .flat_map(|sx| [-1.0, 1.0].into_iter().map(move |sy| v(cx + sx * bx_, cy + sy * by, z)))
            .collect::<Vec<_>>();
    }
    let mut out = Vec::new();
    for V3([sx, sy, a0]) in [v(1.0, 1.0, 0.0), v(-1.0, 1.0, 90.0), v(-1.0, -1.0, 180.0), v(1.0, -1.0, 270.0)] {
        for i in 0..k + 1 {
            let a = (a0 + (90 * i) as f64 / k as f64).to_radians();
            out.push(v(cx + sx * ax + d * a.cos(), cy + sy * ay + d * a.sin(), z));
        }
    }
    out
}

/// (x, y, nx, ny) samples about `step` apart round the outline rring(..., d), with outward normals.
pub fn rpath(cx: f64, cy: f64, ax: f64, ay: f64, d: f64, step: f64) -> Vec<[f64; 4]> {
    let mut segs = Vec::new();
    for V3([sx, sy, a0]) in [v(1.0, 1.0, 0.0), v(-1.0, 1.0, 90.0), v(-1.0, -1.0, 180.0), v(1.0, -1.0, 270.0)] {
        segs.push(("arc", sx * ax, sy * ay, a0));
    }
    let mut out = Vec::new();
    for (i, (_, x0, y0, a0)) in segs.iter().copied().enumerate() {
        let n = ((d * PI / 2.0 / step).round_ties_even() as i64).max(1);
        for j in 0..n {
            let a = (a0 + (90 * j) as f64 / n as f64).to_radians();
            out.push([cx + x0 + d * a.cos(), cy + y0 + d * a.sin(), a.cos(), a.sin()]);
        }
        let a1 = (a0 + 90.0).to_radians();
        let (nx, ny) = (a1.cos(), a1.sin());
        let (_, x1, y1, _) = segs[(i + 1) % 4];
        let l = (x1 - x0).hypot(y1 - y0);
        let m = (l / step).floor() as i64;
        for j in 0..m {
            let t = (j as f64 + 0.5) / m as f64;
            out.push([cx + x0 + (x1 - x0) * t + d * nx, cy + y0 + (y1 - y0) * t + d * ny, nx, ny]);
        }
    }
    out
}

pub fn slab(cx: f64, cy: f64, ax: f64, ay: f64, d: f64, z0: f64, z1: f64, k: i64) -> Manifold {
    hull_points(&[rring(cx, cy, ax, ay, d, z0, k), rring(cx, cy, ax, ay, d, z1, k)].concat())
}

/// Steep palm-thatch roof over a wall whose inner face is rring(..., ri) and whose top is at zw (wall >= 2.8 thick).
/// Returns (roof, kerb, height of the ridge). kerb: ring to add on the wall top (1.4 wide, upright to 1.0 mm, then a 45-degree
/// chamfer); the roof's hollow fits over it and then keeps narrowing at 45 degrees, so the roof centers itself and
/// prints upright. The eave soffit rises at 45 degrees from the wall face; the roof is laid in sawtooth courses whose
/// butts are bevelled underneath at 45 degrees and end in a short upright drip face. H: eave to ridge. top: outline offset at the
/// ridge (default: a 1 mm ridge round the core, or a blunt point over a square core). fronds: spacing of palm leaflets laid
/// down-slope on each course (0 = none).
pub fn palm_thatch(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    ax: f64,
    ay: f64,
    ri: f64,
    zw: f64,
    h: f64,
    rng: &mut Rng,
    wall: f64,
    oe: f64,
    course: f64,
    fronds: f64,
) -> (Manifold, Manifold, f64) {
    let g = CLEAR + 0.1;
    let ro = ri + wall;
    let kb = 1.4;
    let kerb = &union(&[
        slab(cx, cy, ax, ay, ri + kb, zw - 0.01, zw + 1.0, 8),
        hull_points(&[rring(cx, cy, ax, ay, ri + kb, zw + 0.99, 8), rring(cx, cy, ax, ay, ri + kb - 0.4, zw + 1.4, 8)].concat()),
    ]) - &slab(cx, cy, ax, ay, ri, zw - 1.0, zw + 2.0, 8);
    let rh = ri + kb + g;
    let (ze, re) = (zw + oe, ro + oe);
    let rt = 1.0 - ax.min(ay);
    let zr = ze + h;
    // butt overhang, upright drip face
    let (a, dr) = (0.9, cfg.pick(0.5, 0.8));
    // thatch under the butts; the butts reach out to re
    let s = |z: f64| re - a + (rt - re) * (z - ze) / h;
    let core = hull_points(
        &[
            if oe > 0.0 { rring(cx, cy, ax, ay, ro, zw, 8) } else { Vec::new() },
            rring(cx, cy, ax, ay, s(ze), ze, 8),
            rring(cx, cy, ax, ay, rt, zr, 8),
        ]
        .concat(),
    );
    let n = ((h / cfg.pick(course, course + 0.6)).round_ties_even() as i64).max(2);
    let zs = (0..n + 1).map(|i| ze + h * i as f64 / n as f64).collect::<Vec<_>>();
    let mut crs = Vec::new();
    // 45-degree bevel, drip face, then up to the next course
    for (z0, z1) in zs[..zs.len() - 2].iter().copied().zip(zs[1..zs.len() - 1].iter().copied()) {
        crs.push(hull_points(
            &[
                rring(cx, cy, ax, ay, s(z0), z0, 8),
                rring(cx, cy, ax, ay, s(z0) + a, z0 + a, 8),
                rring(cx, cy, ax, ay, s(z0) + a, z0 + a + dr, 8),
                rring(cx, cy, ax, ay, s(z1), z1, 8),
            ]
            .concat(),
        ));
    }
    let cut = Vec::new();
    let hol = union(&[
        slab(cx, cy, ax, ay, rh, zw - 1.0, zw + 1.0, 8),
        hull_points(
            &[rring(cx, cy, ax, ay, rh, zw + 0.99, 8), rring(cx, cy, ax, ay, -ax.min(ay) + 0.0, zw + 1.0 + rh + ax.min(ay), 8)]
                .concat(),
        ),
    ]);
    let mut lv = Vec::new();
    if fronds != 0.0 {
        for (z0, z1) in zs[..zs.len() - 2].iter().copied().zip(zs[1..zs.len() - 1].iter().copied()) {
            let (d_r, d_z) = (s(z0) + a - s(z1), z1 - (z0 + a + dr));
            let (rm, zm) = ((s(z0) + a + s(z1)) / 2.0 - 0.15, (z0 + a + dr + z1) / 2.0);
            if rm <= 0.6 {
                continue;
            }
            let k = d_r.hypot(d_z);
            for [x, y, nx, ny] in rpath(cx, cy, ax, ay, rm, fronds) {
                let n = v(nx * d_z / k, ny * d_z / k, d_r / k);
                let d = v(nx * d_r + rng.normal(0.0, 0.15), ny * d_r + rng.normal(0.0, 0.15), -d_z);
                lv.push(leaf(
                    cfg,
                    v(x - nx * 0.08 * d_r, y - ny * 0.08 * d_r, zm + 0.12 * d_z),
                    n,
                    d,
                    k * 0.7,
                    cfg.pick(1.9, 2.3),
                ));
            }
        }
    }
    let roof = diff(&union(&[vec![core], crs, lv].concat()), &[cut, vec![hol]].concat());
    (roof, kerb, zr)
}

/// Pole-and-daub wall between outlines ri and ro from z0 to z1: smooth daub with fallen patches below, a band of
/// bare upright poles under the eave, pole ribs on the inner face. keep(x, y): False where no rib groove may go (doors).
pub fn pole_daub_wall(
    cfg: &Cfg,
    cx: f64,
    cy: f64,
    ax: f64,
    ay: f64,
    ri: f64,
    ro: f64,
    z0: f64,
    z1: f64,
    rng: &mut Rng,
    band: f64,
    keep: Option<&dyn Fn(f64, f64) -> bool>,
) -> Manifold {
    let m = &slab(cx, cy, ax, ay, ro, z0, z1, 8) - &slab(cx, cy, ax, ay, ri, z0 - 1.0, z1 + 1.0, 8);
    let rp = cfg.pick(0.75, 0.85);
    let zb = z1 - band;
    let mut cuts = vec![
        &slab(cx, cy, ax, ay, ro + 2.0, zb, z1 + 1.0, 8) - &slab(cx, cy, ax, ay, ro - 2.0 * rp + 0.2, zb - 1.0, z1 + 2.0, 8),
    ];
    let poles = rpath(cx, cy, ax, ay, ro, 2.0 * rp + cfg.pick(0.35, 0.5))
        .into_iter()
        .map(|[x, y, nx, ny]| cyl(x - nx * rp, y - ny * rp, zb - 0.5, rp, z1 - zb + 0.5, 12))
        .collect::<Vec<_>>();
    // pole ribs inside: grooves between them
    for [x, y, nx, ny] in rpath(cx, cy, ax, ay, ri, cfg.pick(2.4, 3.0)) {
        if keep.is_some_and(|keep| !keep(x, y)) {
            continue;
        }
        let g = cfg.pick(0.4, 0.55);
        cuts.push(hull_points(
            &[-1.0, 0.35]
                .into_iter()
                .flat_map(|e| {
                    [-g / 2.0, g / 2.0].into_iter().flat_map(move |w| {
                        [z0 + 0.4, z1 - 0.6].into_iter().map(move |z| v(x + nx * e - ny * w, y + ny * e + nx * w, z))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    let pts = rpath(cx, cy, ax, ay, ro, 9.0);
    // daub fallen away in patches
    for i in pick_distinct(rng, pts.len(), pts.len().min(5)) {
        let [x, y, nx, ny] = pts[i];
        let zc = rng.uniform(z0 + 4.0, zb - 4.0);
        let (w, h) = (rng.uniform(2.4, 3.6), rng.uniform(2.2, 3.4));
        let rim = [[-1.0, 0.0], [-0.5, 0.8], [0.6, 0.9], [1.0, 0.1], [0.4, -0.8], [-0.6, -0.7]];
        let side = |e: f64| rim.map(|[a, b]| v(x + nx * e - ny * a * w, y + ny * e + nx * a * w, zc + b * h));
        cuts.push(hull_points(&[side(-0.5), side(1.0)].concat()));
    }
    union(&[vec![diff(&m, &cuts)], poles].concat())
}

/// Three hearth stones round a bed of ash and embers, a clay griddle resting on them.
pub fn three_stone_hearth(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, rng: &mut Rng) -> Manifold {
    let mut m = vec![cyl(x, y, z - 0.3, r * 0.95, 0.75, 24)];
    let a0 = rng.uniform(0.0, 120.0);
    m.extend((0..3).map(|k| {
        let p = polar(x, y, r * 0.78, a0 + (120 * k) as f64);
        ball(cfg, p[0], p[1], z + 0.9, 1.25, [1.1, 1.0, 1.0], 14)
    }));
    m.extend((0..4).map(|_| {
        ball(cfg, x + rng.uniform(-1.0, 1.0), y + rng.uniform(-1.0, 1.0), z + 0.3, cfg.pick(0.55, 0.7), [1.0, 1.0, 1.0], 8)
    }));
    // griddle
    m.push(lathe(cfg, &[[0.0, 0.0], [r * 0.9, 0.0], [r * 0.95, 0.7], [r * 0.85, 1.4], [0.0, 1.2]], x, y, z + 2.0, 28));
    union(&m)
}

/// Grinding stone on three stubby legs with its hand stone lying on it, rising towards the back.
pub fn metate(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64, l: f64) -> Manifold {
    let s = hull_points(
        &[
            v(-l / 2.0, -2.4, 1.6),
            v(l / 2.0, -2.4, 1.6),
            v(-l / 2.0, 2.4, 2.4),
            v(l / 2.0, 2.4, 2.4),
            v(-l / 2.0 + 0.5, -2.0, 0.2),
            v(l / 2.0 - 0.5, -2.0, 0.2),
            v(-l / 2.0 + 0.5, 2.0, 0.8),
            v(l / 2.0 - 0.5, 2.0, 0.8),
        ]
        .into_iter()
        .map(|V3([a, b, c])| v(a, b, c))
        .collect::<Vec<_>>(),
    );
    let legs = [[-l / 2.0 + 1.2, -1.4], [l / 2.0 - 1.2, -1.4], [0.0, 1.6]]
        .into_iter()
        .map(|[q, w]| lathe(cfg, &[[0.0, -0.2], [1.0, -0.2], [0.8, 1.6], [0.0, 1.6]], q, w, 0.0, 12))
        .collect::<Vec<_>>();
    let mano = hull(&[
        ball(cfg, -l / 2.0 + 0.6, 0.2, 2.7, 0.85, [1.0, 1.0, 1.0], 12),
        ball(cfg, l / 2.0 - 0.6, 0.2, 2.7, 0.85, [1.0, 1.0, 1.0], 12),
    ]);
    union(&[vec![s], legs, vec![mano]].concat()).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Forest floor of nx x ny squares. flat: areas level at PH. ops: extra SDF ops in the same mesh. dips: (x, y, rx,
/// ry, depth) shallow pools or ruts. h: voxel edge of the mesh (finer for carved ops such as a face).
#[allow(clippy::too_many_arguments)]
pub fn jungle_plate(
    cfg: &Cfg,
    nx: f64,
    ny: f64,
    seed: i64,
    flat: &[Area],
    ops: Vec<Op>,
    rough: f64,
    margin: f64,
    dips: &[[f64; 5]],
    h: f64,
) -> Manifold {
    let (hx, hy) = (nx * G / 2.0 - margin, ny * G / 2.0 - margin);
    let (n1, n2) = (Noise3::new(6.0, seed as u64), Noise3::new(2.4, seed as u64 + 1));
    let (flat, dips) = (flat.to_vec(), dips.to_vec());
    let f = move |V3([gx, gy, gz]): V3| {
        let b = rough * (0.6 + 0.7 * n1.at(v(gx, gy, 0.0)) + 0.35 * n2.at(v(gx, gy, 0.0)));
        let b = flat.iter().fold(b, |b, f| b * (f.dist(gx, gy) / 1.6).clamp(0.0, 1.0));
        let h = dips.iter().fold(PH + b, |h, &[x, y, rx, ry, dep]| {
            let q = (((gx - x) / rx).powi(2) + ((gy - y) / ry).powi(2)).sqrt();
            let s = ((1.12 - q) / 0.24).clamp(0.0, 1.0);
            h * (1.0 - s) + (PH - dep) * s
        });
        let ed = (hx - gx.abs()).min(hy - gy.abs());
        ((gz - h) * 0.8).max((gz - (PH - 0.8) - ed) * 0.7).max(-ed)
    };
    let mut all = vec![add(Func(f, v(-hx, -hy, -1.0), v(hx, hy, PH + 2.0)), 0.0)];
    all.extend(ops);
    &rock(cfg, &all, h) ^ &bx(-hx, hx, -hy, hy, 0.0, 400.0)
}

/// A line in space with points at most `step` apart
fn dense3(pts: &[V3], step: f64) -> Vec<V3> {
    let mut out = vec![pts[0]];
    for (a, b) in pts[..pts.len() - 1].iter().zip(&pts[1..]) {
        let k = (((*b - *a).len() / step).ceil() as i64).max(1);
        out.extend((1..=k).map(|i| *a + (*b - *a) * i as f64 / k as f64));
    }
    out
}

/// Points along a rope from a to b that hangs `drop` low in the middle.
pub fn sag(a: V3, b: V3, drop: f64, k: i64) -> Vec<V3> {
    linspace(0.0, 1.0, (k + 1) as usize).map(|t| a + (b - a) * t - v(0.0, 0.0, 4.0 * drop * t * (1.0 - t))).collect::<Vec<_>>()
}

/// Twisted liana cable through 3D points: `strands` strands twisted round the path, about 2 r thick. Each strand is
/// at least 1.0 mm thick in FDM mode and the strands overlap, so the cable is one body.
pub fn liana(cfg: &Cfg, pts: &[V3], strands: i64, pitch: f64, step: f64, seg: i64) -> Manifold {
    let r = cfg.pick(0.95, 1.1);
    let rs = (0.6 * r).max(cfg.pick(0.45, 0.55));
    let off = (r - rs).max(0.2);
    let p = dense3(pts, step);
    let t = gradient(&p).into_iter().map(|t| t / t.len().max(1e-9)).collect::<Vec<_>>();
    let s = arclen(&p);
    let mut out = Vec::new();
    for k in 0..strands {
        let mut q = Vec::new();
        for ((&p, &t), &s) in p.iter().zip(&t).zip(&s) {
            let e1 = t.cross(if t[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) });
            let e1 = e1 / e1.len();
            let e2 = t.cross(e1);
            let a = 2.0 * PI * (s / pitch + k as f64 / strands as f64);
            q.push(p + (e1 * a.cos() + e2 * a.sin()) * off);
        }
        out.push(tube(cfg, &q, &vec![rs; q.len()], seg));
    }
    union(&out)
}

/// Carved stone head (original design) with its chin at z, face to local -Y (turned by ang), about 2.2 s wide and
/// 2.4 s tall: broad flat face, helmet with a studded forehead band and ear flaps with spools, heavy brows, sunken
/// almond eyes, a broad nose and thick lips.
pub fn stone_head(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    // face plane
    let fy = -0.84 * s;
    // brow height, at least 1.1 mm in FDM
    let bh = (cfg.pick(0.65, 1.1) / s).max(0.2);
    // brow top: the brow stays clear of the eyes
    let bt = (1.34 + bh).max(1.52);
    let mut m = vec![&ball(cfg, 0.0, 0.0, 1.15 * s, s, [0.98, 0.9, 1.18], 40) ^ &bx(-2.0 * s, 2.0 * s, fy, 2.0 * s, -s, 3.0 * s)];
    let cap = &ball(cfg, 0.0, 0.04 * s, 1.2 * s, s, [1.06, 0.98, 1.16], 40)
        ^ &bx(-2.0 * s, 2.0 * s, -2.0 * s, 2.0 * s, 1.62 * s, 3.0 * s);
    // helmet, rim chamfered
    m.push(hull(&[cap, &m[0] ^ &bx(-2.0 * s, 2.0 * s, -2.0 * s, 2.0 * s, 1.3 * s, 1.63 * s)]));
    // forehead band
    m.push(
        &bx(-0.94 * s, 0.94 * s, fy - 0.18 * s, 0.0, 1.52 * s, 1.92 * s)
            ^ &ball(cfg, 0.0, 0.0, 1.2 * s, s, [1.08, 1.06, 1.2], 40),
    );
    let rs = (0.11 * s).max(cfg.pick(0.4, 0.55));
    m.extend(
        [-0.32, 0.0, 0.32]
            .into_iter()
            .map(|u| ball(cfg, u * s, -0.95 * s + 0.08 * u.abs() * s, 1.72 * s, rs, [1.0, 0.8, 1.0], 12)),
    );
    for q in [-1.0, 1.0] {
        // ear flap
        m.push(hull_points(
            &[0.8, 1.13]
                .into_iter()
                .flat_map(|a| {
                    [[-0.46, 1.5], [0.4, 1.5], [0.36, 0.62], [-0.2, 0.44], [-0.46, 0.62]]
                        .into_iter()
                        .map(move |[b, c]| v(q * a * s, b * s, c * s))
                })
                .collect::<Vec<_>>(),
        ));
        // spool
        m.push(
            cylinder((0.14 * s).max(cfg.pick(0.6, 1.0)), 0.26 * s, 0.26 * s, cfg.seg(24)).rotate(0.0, 90.0 * q, 0.0).translate(
                q * 1.11 * s,
                -0.04 * s,
                1.0 * s,
            ),
        );
        // brow
        m.push(hull_points(
            &[fy - 0.22 * s, fy + 0.1]
                .into_iter()
                .flat_map(|y_| {
                    [[0.08, bt - bh], [0.8, bt - bh], [0.8, bt], [0.08, bt]]
                        .into_iter()
                        .map(move |[a, b]| v(q * a * s, y_, b * s))
                })
                .collect::<Vec<_>>(),
        ));
    }
    let nose = [-1.0, 1.0]
        .into_iter()
        .flat_map(|q| {
            [v(0.12, 0.05, 1.38), v(0.12, -0.12, 1.3), v(0.36, -0.4, 0.8), v(0.38, 0.05, 0.72), v(0.2, -0.36, 0.7)]
                .into_iter()
                .map(move |V3([a, b, c])| v(q * a * s, fy + b * s, c * s))
        })
        .collect::<Vec<_>>();
    m.push(hull_points(&nose));
    let up = [-1.0, 1.0]
        .into_iter()
        .flat_map(|q| {
            [v(0.48, 0.08, 0.56), v(0.36, -0.24, 0.64), v(0.06, -0.3, 0.68), v(0.3, -0.22, 0.5), v(0.44, 0.08, 0.48)]
                .into_iter()
                .map(move |V3([a, b, c])| v(q * a * s, fy + b * s, c * s))
        })
        .collect::<Vec<_>>();
    let lo = [-1.0, 1.0]
        .into_iter()
        .flat_map(|q| {
            [v(0.42, 0.08, 0.48), v(0.3, -0.24, 0.48), v(0.06, -0.28, 0.46), v(0.24, -0.2, 0.28), v(0.36, 0.08, 0.26)]
                .into_iter()
                .map(move |V3([a, b, c])| v(q * a * s, fy + b * s, c * s))
        })
        .collect::<Vec<_>>();
    let parted = !cfg.fdm && s >= 4.5;
    // lips
    m.extend(if parted { vec![hull_points(&up), hull_points(&lo)] } else { vec![hull_points(&[up, lo].concat())] });
    // jaw: a flat lower face
    m.push(hull_points(
        &[-1.0, 1.0]
            .into_iter()
            .flat_map(|q| {
                [
                    v(0.62, -0.84, 0.1),
                    v(0.66, -0.84, 1.05),
                    v(0.92, -0.2, 0.3),
                    v(0.95, -0.2, 1.05),
                    v(0.6, 0.4, 0.0),
                    v(0.7, 0.4, 0.9),
                ]
                .into_iter()
                .map(move |V3([a, b, c])| v(q * a * s, b * s, c * s))
            })
            .collect::<Vec<_>>(),
    ));
    // chin
    m.push(ball(cfg, 0.0, fy + 0.2 * s, 0.2 * s, 0.32 * s, [1.3, 0.8, 0.7], 20));
    // neck
    m.push(hull(&[
        &m[0] ^ &bx(-2.0 * s, 2.0 * s, -2.0 * s, 2.0 * s, 0.25 * s, 0.5 * s),
        bx(-0.75 * s, 0.75 * s, -0.7 * s, 0.7 * s, -0.3 * s, -0.29 * s),
    ]));
    let g = cfg.pick(0.35, 0.55);
    // lips parted (closed in FDM and on small heads)
    let mut cut = if !parted {
        Vec::new()
    } else {
        vec![bx(-0.42 * s, 0.42 * s, fy - s, fy + 0.15 * s, 0.49 * s - g / 2.0, 0.49 * s + g / 2.0)]
    };
    // FDM: raised almond eyes instead of sunken ones with pupils
    if !cfg.fdm {
        // sunken eyes
        cut.extend([-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 0.4 * s, fy, 1.18 * s, 0.26 * s, [1.3, 0.75, 0.55], 20)));
    }
    if 0.09 * s > cfg.pick(0.3, 0.5) && !cfg.fdm {
        // nostrils
        cut.extend(
            [-1.0, 1.0].into_iter().map(|q| ball(cfg, q * 0.21 * s, fy - 0.37 * s, 0.74 * s, 0.09 * s, [1.0, 1.0, 1.0], 10)),
        );
    }
    let head = diff(&union(&m), &cut);
    if cfg.fdm {
        let eyes = [-1.0, 1.0].map(|q| ball(cfg, q * 0.4 * s, fy, 1.18 * s, 0.24 * s, [1.3, 0.6, 0.6], 20));
        return turn(&union(&[vec![head], eyes.to_vec()].concat()), x, y, ang).translate(0.0, 0.0, z);
    }
    // pupils
    let head = union(
        &[
            vec![head.clone()],
            [-1.0, 1.0]
                .into_iter()
                .map(|q| ball(cfg, q * 0.4 * s, fy + 0.16 * s, 1.18 * s, (0.1 * s).max(cfg.pick(0.35, 0.5)), [1.1, 0.8, 1.0], 12))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    turn(&head, x, y, ang).translate(0.0, 0.0, z)
}

/// Locating kerb on the inner edge of a wall ring with outside B and top zw.
pub fn kerb(b: [f64; 4], zw: f64, wall: f64) -> Manifold {
    let i = inset(b, wall);
    &union(&[
        {
            let p = inset(i, -KERB);
            bx(p[0], p[1], p[2], p[3], zw - 0.3, zw + 0.7)
        },
        frustum(&inset(i, -KERB), zw + 0.69, &inset(i, -KERB + 0.3), zw + 1.0),
    ]) - &bx(i[0], i[1], i[2], i[3], zw - 1.0, zw + 2.0)
}

/// Palm-thatch hip roof resting on the wall ring B at zw: overlapping courses with frond grooves, a bound ridge
/// bundle with crossed poles, hollow inside at the roof pitch.
pub fn thatch_roof(
    cfg: &Cfg,
    b: [f64; 4],
    zw: f64,
    rng: &mut Rng,
    over: f64,
    pitch: f64,
    wall: f64,
    hc: f64,
    gap: f64,
) -> Manifold {
    let tp = pitch.to_radians().tan();
    let r0 = inset(b, -over);
    let hd = (r0[1] - r0[0]).min(r0[3] - r0[2]) / 2.0;
    let h = (hd - 1.6) * tp;
    let n = ((h / hc).round_ties_even() as i64).max(2);
    let zs = linspace(zw, zw + h, (n + 1) as usize).collect::<Vec<_>>();
    let a = |z: f64| inset(r0, (z - zw) / tp);
    let (lip, drip) = (cfg.pick(0.9, 1.1), 0.5);
    let (sp, dep) = (cfg.pick(1.9, 3.0), cfg.pick(0.4, 0.45));
    let mut body = Vec::new();
    let mut cut = Vec::new();
    for (k, (a_, b_)) in zs[..zs.len() - 1].iter().copied().zip(zs[1..].iter().copied()).enumerate() {
        let (lo, hi) = (if k != 0 { inset(a(a_), -drip) } else { r0 }, a(b_));
        body.extend([frustum(&lo, a_, &lo, a_ + lip), frustum(&lo, a_ + lip - 0.01, &hi, b_)]);
        let d = hi[0] - lo[0];
        for s in SIDES.iter().copied() {
            let l = side_len(s, lo);
            let m = ((l / sp) as i64).max(1);
            for i in 0..m {
                let u = -l / 2.0 + (i as f64 + 0.5) * l / m as f64 + rng.uniform(-0.25, 0.25) * sp;
                let v_ = u + rng.uniform(-0.5, 0.5);
                if u.abs() > l / 2.0 - 0.9 || v_.abs() > l / 2.0 - d - 0.4 {
                    continue;
                }
                let e = dep + 0.35;
                let sec = |w: f64, y: f64, z: f64| vec![v(w - e, y - 0.35, z), v(w + e, y - 0.35, z), v(w, y + dep, z)];
                cut.push(on_side(
                    &union(&[
                        hull_points(&[sec(u, 0.0, a_ - 0.1), sec(u, 0.0, a_ + lip)].concat()),
                        hull_points(&[sec(u, 0.0, a_ + lip), sec(v_, d, b_)].concat()),
                    ]),
                    s,
                    lo,
                ));
            }
        }
    }
    let h0 = inset(b, wall - KERB - gap);
    let dv = (h0[1] - h0[0]).min(h0[3] - h0[2]) / 2.0 - 0.5;
    let hollow =
        vec![bx(h0[0], h0[1], h0[2], h0[3], zw - 1.0, zw + 1.3), frustum(&h0, zw + 1.29, &inset(h0, dv), zw + 1.3 + dv * tp)];
    // ridge: bound bundle and crossed poles along the long side
    let zt = zw + h;
    let (xc, yc) = ((r0[0] + r0[1]) / 2.0, (r0[2] + r0[3]) / 2.0);
    let along_x = r0[1] - r0[0] >= r0[3] - r0[2];
    let hl = (r0[1] - r0[0] - (r0[3] - r0[2])).abs() / 2.0 + 1.6;
    let mut c = [
        vec![cyl_x(0.0, zt + 0.2, 1.9, -hl - 0.8, hl + 0.8, 24)],
        linspace(-hl + 0.4, hl - 0.4, ((hl / 2.4) as i64).max(2) as usize)
            .map(|u| cyl_x(0.0, zt + 0.2, 2.35, u - 0.6, u + 0.6, 24))
            .collect::<Vec<_>>(),
    ]
    .concat();
    let q = cfg.pick(0.65, 0.8);
    for u in
        if hl > 4.0 { linspace(-hl + 2.4, hl - 2.4, ((hl / 3.4) as i64).max(2) as usize).collect::<Vec<_>>() } else { vec![0.0] }
    {
        c.extend([-1.0, 1.0].into_iter().map(|s| rod(v(u, s * 2.6, zt - 1.6), v(u, -s * 2.4, zt + 4.8), q, 12)));
    }
    let c = if along_x { union(&c) } else { union(&c).rotate(0.0, 0.0, 90.0) };
    union(&[diff(&union(&body), &[hollow, cut].concat()), c.translate(xc, yc, 0.0)])
}

/// Cutters: V-grooves between upright canes (face-local). skip: (u, half width) stretches left plain at openings.
pub fn cane_cuts(cfg: &Cfg, l: f64, z0: f64, z1: f64, skip: &[[f64; 2]]) -> Manifold {
    let (p, d) = (cfg.pick(2.1, 4.0), 0.4);
    let n = ((l / p).round_ties_even() as i64).max(1);
    union(&{
        let mut list = Vec::new();
        for u in arange(1.0, n as f64, 1.0).iter().map(|q| l / n as f64 * q).map(|q| -l / 2.0 + q).collect::<Vec<_>>() {
            if skip.iter().copied().all(|[c, w]| (u - c).abs() > w) {
                list.push(hull_points(
                    &[z0, z1]
                        .into_iter()
                        .flat_map(|z| [[-d - 0.3, -0.3], [d + 0.3, -0.3], [0.0, d]].into_iter().map(move |[a, y]| v(u + a, y, z)))
                        .collect::<Vec<_>>(),
                ));
            }
        }
        list
    })
}

/// Corners of the rectangle (x0, x1, y0, y1) at height z.
pub fn rect_at([x0, x1, y0, y1]: [f64; 4], z: f64) -> [V3; 4] {
    [v(x0, y0, z), v(x0, y1, z), v(x1, y0, z), v(x1, y1, z)]
}

/// Horizontal binding cord on a face, with 45-degree edges.
pub fn lash(l: f64, z: f64, p: f64, h: f64) -> Manifold {
    hull_points(
        &[-l / 2.0, l / 2.0]
            .into_iter()
            .flat_map(|u| {
                [[0.2, -h / 2.0 - p], [-p, -h / 2.0], [-p, h / 2.0], [0.2, h / 2.0 + p]]
                    .into_iter()
                    .map(move |[y, e]| v(u, y, z + e))
            })
            .collect::<Vec<_>>(),
    )
}

pub fn plinth(cfg: &Cfg, b: [f64; 4], z0: f64, z1: f64, rng: &mut Rng, grow: f64) -> Manifold {
    let r = inset(b, -grow);
    let m = union(&[frustum(&r, z0 - 0.3, &r, z1 - 0.5), frustum(&r, z1 - 0.51, &inset(r, 0.5), z1)]);
    diff(
        &m,
        &SIDES
            .iter()
            .copied()
            .map(|s| on_side(&course_joints(cfg, side_len(s, r), z0, z1, rng, 99.0, 6.5, 0.35, 0.0), s, r))
            .collect::<Vec<_>>(),
    )
}

/// Cane walls on a coursed stone foot, outside B, floor zf, top zw. door: (side, u); wins: (side, u, sill height).
pub fn cane_house(
    cfg: &Cfg,
    b: [f64; 4],
    zf: f64,
    zw: f64,
    rng: &mut Rng,
    door: (&'static str, f64),
    wins: &[(&'static str, f64, f64)],
    dado: f64,
) -> Manifold {
    let i = inset(b, WALL);
    let walls = &bx(b[0], b[1], b[2], b[3], zf - 0.3, zw) - &bx(i[0], i[1], i[2], i[3], zf, zw + 1.0);
    let zd = zf + dado;
    let ops = |s: &str| {
        let mut o = if s == door.0 { vec![[door.1, 7.4]] } else { vec![] };
        o.extend(wins.iter().filter(|w| w.0 == s).map(|w| [w.1, 4.0]));
        o
    };
    let mut cu = Vec::new();
    for s in SIDES.iter().copied() {
        cu.push(on_side(&cane_cuts(cfg, side_len(s, b), zd + 0.8, zw - 1.6, &[]), s, b));
        cu.push(on_side(&course_joints(cfg, side_len(s, b), zf, zd, rng, 4.0, 7.0, 0.35, 0.0), s, b));
        let inner = cane_cuts(cfg, side_len(s, i) - 1.6, zf + 1.0, zw - 1.6, &ops(s));
        cu.push(on_side(&inner.mirror([0.0, 1.0, 0.0]), s, i));
    }
    let mut ad = Vec::new();
    for s in SIDES.iter().copied() {
        ad.extend([zd + 0.2, (zd + zw) / 2.0, zw - 1.6].into_iter().map(|z| on_side(&lash(side_len(s, b), z, 0.5, 1.0), s, b)));
        ad.extend(
            [(zf + zw) / 2.0 + 1.0]
                .into_iter()
                .map(|z| on_side(&lash(side_len(s, i), z, 0.4, 1.0).mirror([0.0, 1.0, 0.0]), s, i)),
        );
    }
    ad.extend(
        [b[0] + 1.3, b[1] - 1.3]
            .into_iter()
            .flat_map(|x| [b[2] + 1.3, b[3] - 1.3].into_iter().map(move |y| cyl(x, y, zf - 0.3, 1.7, zw - zf + 0.3, 20))),
    );
    let (ds, du) = door;
    ad.push(on_side(&corbel_frame(cfg, du, zf, 11.4, 31.0, 0.0, 1.0, 1.0, 2.0, false), ds, b));
    let mut op = vec![on_side(&corbel(cfg, du, zf, 11.4, 31.0, -2.5, 4.0, 0.0, 4, None), ds, b)];
    for (s, u, h) in wins.iter().copied() {
        ad.push(on_side(&corbel_frame(cfg, u, zf + h, 4.6, 11.0, 0.0, 1.0, cfg.pick(0.9, 1.1), cfg.pick(1.8, 2.2), true), s, b));
        op.push(on_side(&corbel(cfg, u, zf + h, 4.6, 11.0, -2.5, 4.0, 0.0, 4, None), s, b));
    }
    union(&[
        &diff(&union(&[vec![diff(&walls, &cu)], ad].concat()), &op) ^ &bx(-200.0, 200.0, -200.0, 200.0, 0.0, zw),
        kerb(b, zw, WALL),
    ])
}

/// Upright feather in the XZ plane, foot at the origin: quill, broad vane, blunt tip, raised midrib on the larger ones.
pub fn feather(cfg: &Cfg, l: f64, w: f64, t: f64) -> Manifold {
    let v_ = hull_points(
        &[-t / 2.0, t / 2.0]
            .into_iter()
            .flat_map(|q| {
                [[-0.25 * w, -0.3], [0.25 * w, -0.3], [-0.5 * w, 0.6 * l], [0.5 * w, 0.6 * l], [-0.28 * w, l], [0.28 * w, l]]
                    .into_iter()
                    .map(move |[a, b]| v(a, q, b))
            })
            .collect::<Vec<_>>(),
    );
    // small feathers and FDM: no rib, its edges would be under the minimum
    if cfg.fdm || w < 1.75 {
        return v_.clone();
    }
    let r = 0.35;
    union(&[v_, bx(-r, r, -t / 2.0 - 0.25, t / 2.0 + 0.25, 0.0, 0.9 * l)])
}

/// Round shield hung on a face (face-local): domed disc, rim, device, and a fringe of feathers below.
pub fn feather_shield(cfg: &Cfg, u: f64, z: f64, r: f64, kind: f64, y0: f64) -> Manifold {
    let t = cfg.pick(1.0, 1.3);
    // rooted under the grooves of a cane wall
    let yb = 0.7;
    let mut m = vec![
        cyl_y(u, z, r, y0 + cfg.pick(0.5, 0.35), yb, 36),
        &cyl_y(u, z, r, y0, yb, 36) - &cyl_y(u, z, r - cfg.pick(0.7, 1.1), y0 - 1.0, yb + 0.1, 36),
    ];
    let k = r * 0.56;
    if kind == 0.0 {
        m.push(sun_disk(cfg, u, z, k * 1.15, y0 - 0.1, 0.2, 16));
    } else if kind == 1.0 {
        m.push(step_fret(cfg, u, z, k * 0.8, y0 - 0.1, 0.2, 1.0));
    } else if kind == 2.0 {
        m.push(&cyl_y(u, z, k, y0 - 0.1, 0.2, 24) - &cyl_y(u, z, k * 0.45, y0 - 1.0, y0 + 0.5, 16));
    } else {
        m.push(jaguar_mask(cfg, u, z, k * 0.95, y0 - 0.1, 0.2));
    }
    m.extend(cfg.choose(vec![-34.0_f64, -11.0, 11.0, 34.0], vec![-32.0, 0.0, 32.0]).into_iter().map(|a| {
        feather(cfg, r * 1.25, r * cfg.pick(0.55, 0.75), t).rotate(0.0, 180.0 + a, 0.0).translate(
            u - 0.9 * r * a.to_radians().sin(),
            0.35 - t / 2.0,
            z - 0.8 * r * a.to_radians().cos(),
        )
    }));
    union(&m)
}

/// Ridged cacao pod lying on z.
pub fn pod(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64, ang: f64) -> Manifold {
    let b = hull(&[
        ball(cfg, 0.0, 0.0, r, r, [1.0, 1.25, 1.0], 14),
        ball(cfg, 0.0, l * 0.42, r * 0.9, r * 0.55, [1.0, 1.0, 1.0], 12),
        ball(cfg, 0.0, -l * 0.36, r, r * 0.7, [1.0, 1.0, 1.0], 12),
    ]);
    let rib = if cfg.fdm {
        Vec::new()
    } else {
        [[-0.6, 0.95 * r], [0.6, 0.95 * r], [0.0, 1.15 * r]]
            .into_iter()
            .map(|[q, h]| {
                hull_points(
                    &[v(q - 0.2, -0.5, 0.0), v(q + 0.2, -0.5, 0.0), v(q, -0.5, h), v(q, 0.9, h * 0.9)]
                        .into_iter()
                        .map(|V3([a, b_, c])| v(a * 1.02, b_, r + c))
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    union(&[vec![b], rib].concat()).rotate(0.0, 0.0, ang).translate(x, y, z - 0.15)
}

/// Ribbed basket, heaped solid: pods, beans or feathers.
pub fn basket(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, fill: &'static str) -> Manifold {
    let n = 10;
    let mut m = vec![lathe(
        cfg,
        &[[0.0, -0.3], [r * 0.8, -0.3], [r, h - 0.6], [r + 0.3, h - 0.3], [r + 0.3, h + 0.5], [r - 0.5, h + 0.5], [0.0, h + 0.5]],
        x,
        y,
        z,
        28,
    )];
    if !cfg.fdm {
        m = vec![diff(
            &union(&m),
            &(0..n)
                .map(|i| {
                    turn(
                        &hull_points(
                            &[[0.2, 0.83], [h - 0.8, 1.0]]
                                .into_iter()
                                .flat_map(|[c, k]| {
                                    [[-0.5, -r * k - 0.4], [0.5, -r * k - 0.4], [0.0, -r * k + 0.35]]
                                        .into_iter()
                                        .map(move |[a, b]| v(a, b, c))
                                })
                                .collect::<Vec<_>>(),
                        ),
                        0.0,
                        0.0,
                        360.0 / n as f64 * i as f64,
                    )
                    .translate(x, y, z)
                })
                .collect::<Vec<_>>(),
        )];
    }
    if fill == "pods" {
        m.extend([[20.0, 0.0], [140.0, 0.1], [260.0, 0.2]].into_iter().map(|[a, e]| {
            let p = polar(x, y, r * 0.42, a);
            pod(cfg, p[0], p[1], z + h + 0.1 + e, r * 1.1, r * 0.4, 90.0 + a)
        }));
    } else if fill == "beans" {
        m.extend([(0.0, 1), (0.52, 6)].into_iter().flat_map(|(d, k)| {
            (0..k).map(move |i| f64::from(i) * 360.0 / f64::from(k)).map(move |a| {
                let p = polar(x, y, d * r, a);
                ball(cfg, p[0], p[1], z + h + 0.6 + (if d < 0.3 { 0.5 } else { 0.0 }), cfg.pick(0.6, 0.75), [1.0, 1.2, 0.9], 10)
            })
        }));
        m.push(ball(cfg, x, y, z + h + 0.2, r * 0.7, [1.0, 1.0, 0.45], 16));
    } else {
        let t = cfg.pick(1.0, 1.3);
        m.extend([[14.0, 0.0], [14.0, 72.0], [14.0, 144.0], [14.0, 216.0], [14.0, 288.0]].into_iter().map(|[q, a]| {
            at(
                &feather(cfg, r * 2.4, r * 0.8, t).rotate(q, 0.0, 0.0).rotate(0.0, 0.0, a),
                up(polar(x, y, 0.25 * r, a), z + h * 0.7),
            )
        }));
    }
    union(&m)
}

/// Stack of folded cloths.
pub fn folded(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, d: f64, n: i64) -> Manifold {
    let h = cfg.pick(1.1, 1.3);
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b, c) = (w / 2.0 - 0.15 * (k % 2) as f64, d / 2.0 - 0.15 * (k % 2) as f64, z + k as f64 * h);
        out.push(hull_points(
            &[-1.0, 1.0]
                .into_iter()
                .flat_map(|s| {
                    [-1.0, 1.0].into_iter().flat_map(move |q| {
                        [[0.3, -0.1], [0.0, 0.3], [0.0, h - 0.3], [0.3, h]]
                            .into_iter()
                            .map(move |[e, g]| v(x + s * (a - e), y + q * (b - e), c + g))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    union(&out)
}

/// A small plant; left out in FDM mode, where its leaf tips would be under the minimum.
pub fn small(cfg: &Cfg, plant: impl FnOnce() -> Manifold) -> Manifold {
    if cfg.fdm { Manifold::empty() } else { plant() }
}

/// Fallen leaves on a roof over rectangle r.
pub fn litter_on(cfg: &Cfg, sf: &Surface, r: [f64; 4], n: i64, rng: &mut Rng) -> Manifold {
    let xy = (0..n).map(|_| [rng.uniform(r[0], r[1]), rng.uniform(r[2], r[3])]).collect::<Vec<_>>();
    let mut out = Vec::new();
    for (p, n) in sf.down(&xy, 200.0).into_iter().flatten() {
        if 0.4 < n[2] && n[2] < 0.95 {
            let d = v(rng.normal(0.0, 1.0), rng.normal(0.0, 1.0), 0.0);
            out.push(leaf(cfg, p, n, d, 3.0, 1.9));
        }
    }
    if out.is_empty() { Manifold::empty() } else { union(&out) }
}

/// Ripple height on water flowing along Y: crests across the flow, broken up by noise.
pub fn ripples(x: f64, y: f64, n: &Noise3, amp: f64) -> f64 {
    let crest = (2.0 * PI * (y + 1.6 * n.at(v(x * 0.6, y, 0.0))) / 3.8).sin();
    amp * crest * (0.65 + 0.35 * (x * 0.37 + y * 0.11).cos())
}

/// A point of a surface with the normal there
pub type Hit = (V3, V3);

/// Casts rays at a solid. side(...) looks at it horizontally from a face, down(...) from above.
pub struct Surface {
    faces: Vec<([V3; 3], V3)>,
}

impl Surface {
    pub fn new(m: &Manifold) -> Surface {
        let (props, np, tris) = m.to_mesh_f32();
        let at = |i: usize| v(props[i * np] as f64, props[i * np + 1] as f64, props[i * np + 2] as f64);
        let face = |t: &[u32]| {
            let p = [at(t[0] as usize), at(t[1] as usize), at(t[2] as usize)];
            let n = (p[1] - p[0]).cross(p[2] - p[0]);
            (p, n / n.len().max(1e-12))
        };
        Surface { faces: tris.chunks_exact(3).map(face).collect() }
    }

    /// First hit of each parallel ray from the origins `from` along d, if any.
    pub fn cast(&self, from: &[V3], d: V3) -> Vec<Option<Hit>> {
        let d = d / d.len();
        let e = d.cross(if d[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) });
        let e = e / e.len();
        let f = d.cross(e);
        let turned = |p: V3| v(p.dot(e), p.dot(f), p.dot(d));
        let seen: Vec<([V3; 3], V3)> =
            self.faces.iter().filter(|(_, n)| n.dot(d) < -1e-6).map(|&(t, n)| (t.map(turned), n)).collect();
        let boxes: Vec<(V3, V3)> = seen.iter().map(|(t, _)| (t[0].min(t[1]).min(t[2]), t[0].max(t[1]).max(t[2]))).collect();
        let one = |&o: &V3| {
            let q = turned(o);
            let mut best: Option<(f64, V3)> = None;
            for ((t, n), (lo, hi)) in seen.iter().zip(&boxes) {
                if lo[0] > q[0] || hi[0] < q[0] || lo[1] > q[1] || hi[1] < q[1] {
                    continue;
                }
                let (u, w, r) = (t[1] - t[0], t[2] - t[0], q - t[0]);
                let det = u[0] * w[1] - u[1] * w[0];
                let det = if det.abs() < 1e-12 { 1e-12 } else { det };
                let (a, b) = ((r[0] * w[1] - r[1] * w[0]) / det, (u[0] * r[1] - u[1] * r[0]) / det);
                let z = t[0][2] + a * (t[1][2] - t[0][2]) + b * (t[2][2] - t[0][2]);
                if a >= -1e-9 && b >= -1e-9 && a + b <= 1.0 + 1e-9 && z > q[2] && best.is_none_or(|(c, _)| z < c) {
                    best = Some((z, *n));
                }
            }
            best.map(|(z, n)| (o + d * (z - q[2]), n))
        };
        from.iter().map(one).collect()
    }

    /// pts: (u, z) in the face-local frame of the view direction ang (0 = front, 90 = right side).
    pub fn side(&self, pts: &[[f64; 2]], ang: f64, far: f64) -> Vec<Option<Hit>> {
        let (s, c) = ang.to_radians().sin_cos();
        let from: Vec<V3> = pts.iter().map(|&[u, z]| v(c * u + s * far, s * u - c * far, z)).collect();
        self.cast(&from, v(-s, c, 0.0))
    }

    pub fn down(&self, pts: &[[f64; 2]], top: f64) -> Vec<Option<Hit>> {
        self.cast(&pts.iter().map(|&p| up(p, top)).collect::<Vec<_>>(), v(0.0, 0.0, -1.0))
    }

    /// Dense hits along a polyline of (u, z) seen from ang, or (x, y) from above; where a side view jumps over a
    /// ledge, extra points follow the ledge.
    pub fn path(&self, pts: &[[f64; 2]], ang: Option<f64>, step: f64) -> Vec<Hit> {
        let pts = dense(pts, step);
        let Some(ang) = ang else {
            return self.down(&pts, 200.0).into_iter().flatten().collect();
        };
        let hits: Vec<Hit> = self.side(&pts, ang, 80.0).into_iter().flatten().collect();
        if hits.len() < 2 {
            return hits;
        }
        let mut out = vec![hits[0]];
        for w in hits.windows(2) {
            let (a, b) = (w[0].0, w[1].0);
            let gap = (b[0] - a[0]).hypot(b[1] - a[1]);
            if gap > 1.5 * step {
                let k = (gap / step).ceil() as i64;
                let (z, low) = (a[2].max(b[2]) + 0.4, a[2].min(b[2]) - 1.5);
                let from: Vec<V3> = (1..k)
                    .map(|i| {
                        let p = a + (b - a) * i as f64 / k as f64;
                        v(p[0], p[1], z)
                    })
                    .collect();
                out.extend(self.cast(&from, v(0.0, 0.0, -1.0)).into_iter().flatten().filter(|h| h.0[2] > low));
            }
            out.push(w[1]);
        }
        out
    }
}

/// A polyline with points at most `step` apart
fn dense(pts: &[[f64; 2]], step: f64) -> Vec<[f64; 2]> {
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        let ([ax, ay], [bx, by]) = (w[0], w[1]);
        let k = (((bx - ax).hypot(by - ay) / step).ceil() as i64).max(1);
        out.extend((1..=k).map(|i| [ax + (bx - ax) * i as f64 / k as f64, ay + (by - ay) * i as f64 / k as f64]));
    }
    out
}

/// Moss cushions: clusters of n soft lumps round each surface hit of pts ((x, y) from above, or (u, z) seen from
/// direction ang), sunk to about half their size.
#[allow(clippy::too_many_arguments)]
pub fn moss(
    cfg: &Cfg,
    sf: &Surface,
    pts: &[[f64; 2]],
    rng: &mut Rng,
    ang: Option<f64>,
    r: [f64; 2],
    n: i64,
    spread: f64,
) -> Manifold {
    let mut out = Vec::new();
    for c in pts {
        let q = (0..n).map(|_| [c[0] + rng.normal(0.0, spread * 0.5), c[1] + rng.normal(0.0, spread * 0.5)]).collect::<Vec<_>>();
        let hits = match ang {
            None => sf.down(&q, 200.0),
            Some(ang) => sf.side(&q, ang, 80.0),
        };
        for (p, n) in hits.into_iter().flatten() {
            let rr = rng.uniform(r[0], r[1]);
            let p = p - n * rr * 0.45;
            out.push(ball(cfg, p[0], p[1], p[2], rr, [1.0, 1.0, 1.0], 12));
        }
    }
    union(&out)
}

/// Ground plant: broad arching leaves round a short stem, the blades at least 1.1 mm thick (1.6 in FDM).
pub fn tuft(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, rng: &mut Rng, n: i64, el: f64) -> Manifold {
    let t = cfg.pick(1.1, 1.6);
    let mut out = vec![lathe(cfg, &[[0.0, -0.8], [1.5, -0.8], [1.3, 0.4], [0.9, 1.2], [0.0, 1.2]], x, y, z, 12)];
    let a0 = rng.uniform(0.0, 360.0);
    for k in 0..n {
        let g = l * rng.uniform(0.85, 1.1);
        out.push(
            blade(g, l * 0.55, t, el + rng.uniform(-4.0, 6.0), 0.7)
                .rotate(0.0, 0.0, a0 + (360 * k) as f64 / n as f64 + rng.uniform(-8.0, 8.0))
                .translate(x, y, z + 0.4),
        );
    }
    out.push(blade(l * 0.75, l * 0.45, t, 78.0, 0.45).rotate(0.0, 0.0, a0 + 36.0).translate(x, y, z + 0.4));
    union(&out)
}

/// Carved skull in face-local relief, about 1.1 s wide and 1.3 s tall, centered on (u, z): domed cranium, deep
/// eye sockets, a nose hole and a jaw.
pub fn skull_relief(cfg: &Cfg, u: f64, z: f64, s: f64, y0: f64, y1: f64) -> Manifold {
    let rz = 0.55 * s;
    let mut m = vec![
        &ball(cfg, u, y1, z + 0.18 * s, rz, [1.0, (y1 - y0) / rz, 0.95], 20) ^ &bx(u - s, u + s, y0 - 1.0, y1, z - s, z + s),
    ];
    m.push(hull_points(
        &[y0 + 0.25 * (y1 - y0), y1]
            .into_iter()
            .flat_map(|y| {
                [[-0.36, -0.2], [0.36, -0.2], [0.3, -0.62], [-0.3, -0.62]]
                    .into_iter()
                    .map(move |[a, b]| v(u + a * s, y, z + b * s))
            })
            .collect::<Vec<_>>(),
    ));
    let er = (0.15 * s).max(cfg.pick(0.4, 0.45));
    let mut cut = [-1.0, 1.0]
        .into_iter()
        .map(|q| ball(cfg, u + q * cfg.pick(0.24, 0.3) * s, y0 - 0.15, z + 0.08 * s, er, [1.0, 1.0, 1.1], 12))
        .collect::<Vec<_>>();
    // nose hole (FDM: the bridge to the eyes would be too thin)
    if !cfg.fdm {
        cut.push(hull_points(
            &[y0 - 1.0, y0 + 0.45]
                .into_iter()
                .flat_map(|y| {
                    [[-0.08, -0.12], [0.08, -0.12], [0.0, 0.0]].into_iter().map(move |[a, b]| v(u + a * s, y, z + b * s))
                })
                .collect::<Vec<_>>(),
        ));
    }
    diff(&union(&m), &cut)
}
