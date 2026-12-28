use crate::geom::{V3, linspace, v};
use crate::kits::ruin::{PH, STOREY, block, halfspace_cut};
use crate::kits::village::{CLEAR, G, bx, ccw, cone, cyl, diff, hull, rod, section, sphere, union};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use manifold_csg::{CrossSection, JoinType};
use std::f64::consts::PI;

/// plate half size
pub const H: f64 = G;
/// ground-storey wall top
pub const ZT: f64 = PH + STOREY;
/// upper floor thickness
pub const SLAB: f64 = 2.4;
/// joist and lip depth under the floor
pub const LIP: f64 = 3.0;
/// lip clearance to the wall core: the inner stones stand 0.15-0.2 mm proud
pub const FIT: f64 = CLEAR + 0.2;
/// flagged floor
pub const ZF: f64 = PH + 1.0;

/// Plan polygon extruded from z0 to z1.
pub fn plan(poly: &[[f64; 2]], z0: f64, z1: f64) -> Manifold {
    Manifold::extrude(&section(&ccw(poly)), z1 - z0).translate(0.0, 0.0, z0)
}

/// Zig-zag gap in a floor along plan points.
pub fn plan_crack(pts: &[[f64; 2]], w: f64, z0: f64, z1: f64) -> Manifold {
    let mut out = Vec::new();
    for ([xa, ya], [xb, yb]) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        let l = (xb - xa).hypot(yb - ya);
        out.push(
            bx(-w / 2.0, l + w / 2.0, -w / 2.0, w / 2.0, z0, z1)
                .rotate(0.0, 0.0, (yb - ya).atan2(xb - xa).to_degrees())
                .translate(xa, ya, 0.0),
        );
    }
    union(&out)
}

/// Face-local wall -> world: outer face on the line y = cy (front, back) or x = cx (left, right), centered on
/// the other coordinate.
pub fn place(m: &Manifold, face: &str, cx: f64, cy: f64) -> Manifold {
    let a = match face {
        "front" => 0.0,
        "right" => 90.0,
        "back" => 180.0,
        "left" => -90.0,
        _ => panic!("unknown face {face}"),
    };
    m.rotate(0.0, 0.0, a).translate(cx, cy, 0.0)
}

pub fn pebbles(cfg: &Cfg, pts: &[[f64; 2]], rng: &mut Rng, s: [f64; 2], z: f64) -> Vec<Manifold> {
    pts.iter().copied().map(|[x, y]| block(cfg, x, y, z + 0.1, rng.uniform(s[0], s[1]), rng, 15.0)).collect::<Vec<_>>()
}

pub fn pot(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = cfg.seg(24);
    let body = sphere(1.7, s).scale(1.0, 1.0, 0.9).translate(x, y, z + 1.6);
    let rim = cyl(x, y, z + 2.6, 1.5, 0.8, s);
    diff(&union(&[body, rim, cyl(x, y, z, 1.1, 1.0, s)]), &[cyl(x, y, z + 2.3, cfg.pick(0.8, 0.5), 3.0, s)])
}

pub fn campfire(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![sphere(1.0, 16).scale(2.6, 2.6, 0.8).translate(x, y, z)];
    for k in 0..8 {
        let a = 2.0 * PI * k as f64 / 8.0;
        out.push(block(cfg, x + 2.9 * a.cos(), y + 2.9 * a.sin(), z + 0.4, 1.7, rng, 25.0));
    }
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.4;
        out.push(rod(
            v(x + 2.6 * a.cos(), y + 2.6 * a.sin(), z + 0.8),
            v(x - 0.6 * a.cos(), y - 0.6 * a.sin(), z + 1.6),
            0.75,
            10,
        ));
    }
    union(&[out, vec![pot(cfg, x, y, z + 1.6)]].concat())
}

pub fn wooden_crate(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, s: f64) -> Manifold {
    let e = cfg.pick(0.7, 1.0);
    let m = bx(-s / 2.0, s / 2.0, -s / 2.0, s / 2.0, 0.0, s);
    let p = 0.35;
    let mut pan = (0..4)
        .map(|k| bx(-s / 2.0 + e, s / 2.0 - e, -s, -s / 2.0 + p, e, s - e).rotate(0.0, 0.0, 90.0 * k as f64))
        .collect::<Vec<_>>();
    pan.push(bx(-s / 2.0 + e, s / 2.0 - e, -s / 2.0 + e, s / 2.0 - e, s - p, s + 1.0));
    let br = (0..4)
        .map(|k| {
            bx(-s * 0.62, s * 0.62, -s / 2.0 + 0.05, -s / 2.0 + p + 0.3, -e / 2.0, e / 2.0)
                .rotate(0.0, 45.0, 0.0)
                .translate(0.0, 0.0, s / 2.0)
                .rotate(0.0, 0.0, 90.0 * k as f64)
        })
        .collect::<Vec<_>>();
    union(&[diff(&m, &pan), &union(&br) ^ &bx(-s / 2.0, s / 2.0, -s / 2.0, s / 2.0, 0.0, s)]).rotate(0.0, 0.0, a).translate(
        x,
        y,
        z - 0.05,
    )
}

pub fn barrel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, broken: bool) -> Manifold {
    let s = cfg.seg(32);
    let b = union(&[cone(0.0, 0.0, 0.0, r * 0.82, r, h / 2.0, s), cone(0.0, 0.0, h / 2.0 - 0.01, r, r * 0.82, h / 2.0, s)]);
    let hoop =
        [[h * 0.16, 0.9], [h * 0.7, 0.93]].into_iter().map(|[zz, f]| cyl(0.0, 0.0, zz, r * f + 0.3, 0.8, s)).collect::<Vec<_>>();
    let mut b =
        diff(&union(&[vec![b.clone()], hoop].concat()), &[cyl(0.0, 0.0, h - 0.6, r * 0.82 - cfg.pick(0.65, 1.0), 2.0, s)]);
    if broken {
        b = diff(&b, &[halfspace_cut(v(0.6, 0.0, h * 0.62), v(0.8, 0.3, 1.0), 20.0)]);
    }
    b.translate(x, y, z - 0.05)
}

pub fn arch_poly(w: f64, h: f64, n: i64) -> Vec<[f64; 2]> {
    [
        vec![[-w / 2.0, 0.0], [w / 2.0, 0.0]],
        linspace(0.0, PI, n as usize).map(|t| [w / 2.0 * t.cos(), h - w / 2.0 + w / 2.0 * t.sin()]).collect::<Vec<_>>(),
    ]
    .concat()
}

pub fn jar(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, broken: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(24);
    let mut m = union(&[
        cone(x, y, z - 0.1, r * 0.8, r, h * 0.6, s),
        cone(x, y, z + h * 0.6 - 0.11, r, r * 0.6, h * 0.3, s),
        cyl(x, y, z + h * 0.85, r * 0.75, h * 0.2, s),
    ]);
    if broken != 0.0 && !cfg.fdm {
        let a = rng.uniform(0.0, 2.0 * PI);
        m = diff(&m, &[halfspace_cut(v(x, y, z + h * 0.45), v(a.cos() * 0.7, a.sin() * 0.7, 1.0), 20.0)]);
    }
    m
}

/// Polylines [(x, y), ...] as a CrossSection of strokes w wide.
pub fn strokes(lines: &[Vec<[f64; 2]>], w: f64) -> CrossSection {
    let mut out = CrossSection::empty();
    for pts in lines {
        for ([xa, ya], [xb, yb]) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            let l = (xb - xa).hypot(yb - ya);
            let (nx, ny) = ((ya - yb) / l * w / 2.0, (xb - xa) / l * w / 2.0);
            let bar = section(&[[xa + nx, ya + ny], [xa - nx, ya - ny], [xb - nx, yb - ny], [xb + nx, yb + ny]]);
            let dot = CrossSection::circle(w / 2.0, 12);
            out = &(&(&out + &bar) + &dot.translate(xa, ya)) + &dot.translate(xb, yb);
        }
    }
    out
}

fn arc(cx: f64, cy: f64, r: f64, a0: f64, a1: f64, n: usize) -> Vec<[f64; 2]> {
    linspace(a0, a1, n).map(|a| [cx + r * a.to_radians().cos(), cy + r * a.to_radians().sin()]).collect()
}

/// The seven worn signs, each a list of strokes in a field 2 wide and 3 high.
fn marks() -> Vec<Vec<Vec<[f64; 2]>>> {
    vec![
        vec![arc(1.0, 3.0, 0.95, 195.0, 345.0, 9), arc(1.0, 0.75, 0.65, 0.0, 360.0, 17)],
        vec![arc(1.0, 2.05, 0.9, 0.0, 360.0, 21), vec![[0.75, 1.15], [0.1, 0.0]], vec![[1.25, 1.15], [1.9, 0.0]]],
        vec![vec![[0.0, 1.7], [1.0, 2.9], [2.0, 1.7]], vec![[0.0, 0.1], [1.0, 1.3], [2.0, 0.1]]],
        vec![vec![[0.0, 2.2], [0.55, 2.8], [1.45, 1.9], [2.0, 2.5]], vec![[0.0, 0.5], [0.55, 1.1], [1.45, 0.2], [2.0, 0.8]]],
        vec![vec![[1.0, 3.0], [1.9, 2.0], [1.0, 1.0], [0.1, 2.0], [1.0, 3.0]], vec![[0.3, 0.1], [1.7, 0.1]]],
        vec![arc(1.0, 1.5, 1.0, -20.0, 250.0, 14), vec![[1.0, 1.5], [1.0, 0.0]]],
        vec![vec![[0.0, 1.5], [2.0, 1.5]], vec![[1.0, 3.0], [1.0, 2.4]], vec![[1.0, 0.6], [1.0, 0.0]]],
    ]
}

/// Cutter for worn marks on the face plane y (front): rows of MARKS from z0 upward, h high, unevenly deep,
/// some lost.
pub fn inscription(cfg: &Cfg, u0: f64, u1: f64, z0: f64, rows: i64, rng: &mut Rng, h: f64, y: f64) -> Manifold {
    let w = cfg.pick(0.42, 0.6);
    let s = h / 3.0;
    let step = 2.0 * s + cfg.pick(1.15, 1.6);
    let n = ((u1 - u0 + step - 2.0 * s) / step) as i64;
    let off = (u1 - u0 - (n as f64 * step - (step - 2.0 * s))) / 2.0;
    let signs = marks();
    let mut out = Vec::new();
    for r in 0..rows {
        let k0 = rng.integers(0, signs.len() as i64);
        for i in 0..n {
            if rng.unit() < 0.1 {
                continue;
            }
            let sign = &signs[(k0 + 3 * i + r) as usize % signs.len()];
            let lines = sign.iter().map(|p| p.iter().map(|q| [q[0] * s, q[1] * s]).collect()).collect::<Vec<Vec<_>>>();
            let cs = strokes(&lines, w);
            let d = rng.uniform(0.28, 0.5);
            let m = Manifold::extrude(&cs, d + 1.0).rotate(90.0, 0.0, 0.0).translate(
                u0 + off + i as f64 * step,
                y + d,
                z0 + r as f64 * (h + 1.3),
            );
            out.push(m);
        }
    }
    union(&out)
}

/// The god's sign as relief on the face plane y = 0, proud by p: an eye in a ring, weeping three drops. Centred on
/// the origin; the drops hang below the ring.
pub fn eye(cfg: &Cfg, r: f64, p: f64, tears: bool) -> Manifold {
    let w = (0.16 * r).max(cfg.pick(0.6, 1.1));
    let ring = &CrossSection::circle(r, 48) - &CrossSection::circle(r - w, 48);
    // lens: two circles through (+-a, 0), q high
    let (a, mut q) = (r - w * 0.7, 0.62 * r);
    let r_ = (a * a + q * q) / (2.0 * q);
    let lens = &CrossSection::circle(r_, 96).translate(0.0, q - r_) ^ &CrossSection::circle(r_, 96).translate(0.0, r_ - q);
    let lw = w * 0.9;
    // a plain raised eye
    let mut cs;
    if cfg.fdm {
        cs = &ring + &lens.offset(-0.12 * r, JoinType::Round, 2.0, 0);
    } else if r < 3.0 {
        // small: a raised eye with a drilled pupil
        cs = &(&ring + &lens.offset(-0.18 * r, JoinType::Round, 2.0, 0)) - &CrossSection::circle((0.2 * r).max(0.45), 20);
    } else {
        cs = &(&ring + &(&lens - &lens.offset(-lw, JoinType::Round, 2.0, 0))) + &CrossSection::circle(0.26 * r, 24);
    }
    if tears {
        q = cfg.pick(0.5, 0.64) * r;
        for [x, l] in [[-q, 0.75], [0.0, 1.05], [q, 0.75]] {
            let t = (0.17 * r).max(cfg.pick(0.34, 0.76));
            let z = -(r * r - x * x).sqrt() + 0.1;
            cs = &(&cs + &strokes(&[vec![[x, z], [x, z - l * 0.8 * r]]], 1.5 * t))
                + &CrossSection::circle(t * cfg.pick(1.25, 1.05), 16).translate(x, z - l * 0.8 * r);
        }
    }
    Manifold::extrude(&cs, p + 0.3).rotate(90.0, 0.0, 0.0).translate(0.0, 0.3, 0.0)
}

/// Human skull on z, facing -Y, about 1.9 s wide. Too small for separate teeth.
pub fn skull(x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let b = |u: f64, v_: f64, w: f64, r: f64, k: V3| sphere(r * s, 20).scale(k[0], k[1], k[2]).translate(u * s, v_ * s, w * s);
    let m = union(&[
        b(0.0, 0.15, 1.25, 1.0, v(0.92, 1.08, 0.92)),
        hull(&[
            b(-0.42, -0.62, 0.95, 0.3, v(1.0, 1.0, 1.0)),
            b(0.42, -0.62, 0.95, 0.3, v(1.0, 1.0, 1.0)),
            b(-0.28, -0.62, 0.22, 0.24, v(1.0, 1.0, 1.0)),
            b(0.28, -0.62, 0.22, 0.24, v(1.0, 1.0, 1.0)),
            b(0.0, 0.1, 0.45, 0.4, v(1.0, 1.0, 1.0)),
        ]),
    ]);
    let m = diff(
        &m,
        &[
            [-1.0, 1.0].into_iter().map(|q| b(q * 0.38, -0.95, 1.12, 0.27, v(1.0, 1.3, 0.95))).collect::<Vec<_>>(),
            vec![hull(&[
                b(0.0, -1.0, 0.82, 0.1, v(1.0, 1.0, 1.0)),
                b(-0.09, -1.0, 0.62, 0.09, v(1.0, 1.0, 1.0)),
                b(0.09, -1.0, 0.62, 0.09, v(1.0, 1.0, 1.0)),
            ])],
        ]
        .concat(),
    );
    m.rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Cutters for a broken-off end: k half-spaces scattered around the normal n at the point p.
pub fn fracture(p: V3, n: V3, rng: &mut Rng, k: i64, spread: f64, drop: f64) -> Vec<Manifold> {
    let n = n / n.len();
    let mut e = n.cross(v(0.31, 0.77, 0.55));
    e = e / e.len();
    let g = n.cross(e);
    let a = rng.uniform(0.0, 2.0 * PI);
    (0..k)
        .map(|i| {
            halfspace_cut(
                p - n * rng.uniform(0.0, drop),
                n + (e * (a + (i * 2) as f64 * PI / k as f64).cos() + g * (a + (i * 2) as f64 * PI / k as f64).sin()) * spread,
                80.0,
            )
        })
        .collect::<Vec<_>>()
}
