//! Parts first modeled for the Underdark City.
use crate::geom::v;
use crate::kits::village::{arange, bx, cyl_y, hull_points, revolve, section, solid, sphere, union, CLEAR};
use crate::rng::Rng;
use crate::sdf::{Field, Op};
use crate::{Cfg, Manifold};

/// ground plate top
pub const PH: f64 = 2.0;

/// Place a solid built at the front (-Y side) of the origin onto a round wall about (x, y).
pub fn turn(m: &Manifold, x: f64, y: f64, ang: f64) -> Manifold {
    m.rotate(0.0, 0.0, ang).translate(x, y, 0.0)
}

pub fn ball(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, s: [f64; 3], seg: usize) -> Manifold {
    sphere(r, cfg.seg(seg)).scale(s[0], s[1], s[2]).translate(x, y, z)
}

pub fn lathe(cfg: &Cfg, prof: &[[f64; 2]], x: f64, y: f64, z: f64, seg: usize) -> Manifold {
    revolve(&section(prof), cfg.seg(seg)).translate(x, y, z)
}

pub fn polar(x: f64, y: f64, r: f64, ang: f64) -> [f64; 2] {
    let a = ang.to_radians();
    [x + r * a.sin(), y - r * a.cos()]
}

/// Mesh an op list [(op, prim, k), ...].
pub fn rock(cfg: &Cfg, ops: &[Op], h: f64) -> Manifold {
    solid(Field::from_ops(ops, cfg.vox(h), 0.8))
}

/// Molten channel: a swirled glowing surface under drifting plates of dark crust.
pub fn lava(x0: f64, x1: f64, y0: f64, y1: f64, z: f64, rng: &mut Rng) -> Manifold {
    let mut out = vec![bx(x0, x1, y0, y1, PH - 0.3, z)];
    let p = 3.5;
    for (i, x) in arange(x0 + 0.9, x1, p).into_iter().enumerate() {
        for y in arange(y0 + 0.6 + (if i % 2 != 0 { p / 2.0 } else { 0.0 }), y1, p) {
            let r = rng.uniform(1.6, 1.95);
            let (cx, cy, h) = (x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), rng.uniform(0.5, 0.85));
            let a0 = rng.uniform(0.0, 72.0);
            let pts = (0..6).map(|k| polar(cx, cy, r * rng.uniform(0.78, 1.12), a0 + 60.0 * k as f64)).collect::<Vec<_>>();
            let tl = [rng.uniform(-0.12, 0.12), rng.uniform(-0.12, 0.12)];
            out.push(hull_points(
                &[
                    pts.iter().copied().map(|[a, b]| v(a, b, z - 0.3)).collect::<Vec<_>>(),
                    pts.iter()
                        .copied()
                        .map(|[a, b]| v(cx + (a - cx) * 0.93, cy + (b - cy) * 0.93, z + h + tl[0] * (a - cx) + tl[1] * (b - cy)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ));
        }
    }
    &union(&out) ^ &bx(x0, x1, y0, y1, 0.0, z + 3.0)
}

pub fn inset(r: [f64; 4], g: f64) -> [f64; 4] {
    [r[0] + g, r[1] - g, r[2] + g, r[3] - g]
}

/// Hull of rectangle a = (x0, x1, y0, y1) at z0 and rectangle b at z1.
pub fn frustum(a: &[f64], z0: f64, b: &[f64], z1: f64) -> Manifold {
    hull_points(
        &[
            {
                let mut list = Vec::new();
                for x in a[..2].iter().copied() {
                    for y in a[2..].iter().copied() {
                        list.push(v(x, y, z0));
                    }
                }
                list
            },
            {
                let mut list = Vec::new();
                for x in b[..2].iter().copied() {
                    for y in b[2..].iter().copied() {
                        list.push(v(x, y, z1));
                    }
                }
                list
            },
        ]
        .concat(),
    )
}

/// Room cutter whose top opens at 45 degrees by g: the seat of a lift-off roof.
pub fn seat_hole(inn: [f64; 4], z0: f64, z1: f64, g: f64) -> Vec<Manifold> {
    vec![bx(inn[0], inn[1], inn[2], inn[3], z0, z1 + 5.0), frustum(&inn, z1 - g, &inset(inn, -g - 0.5), z1 + 0.5)]
}

pub fn seat_plate(inn: [f64; 4], z: f64, g: f64) -> Manifold {
    let c = CLEAR;
    frustum(&inset(inn, c), z - g, &inset(inn, -g + c), z + 0.02)
}

/// Pair of wall chains with open cuffs, hanging on a wall whose face is y (outward -Y at ang 0).
pub fn shackles(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, ang: f64) -> Manifold {
    let t = cfg.pick(0.7, 0.8);
    let mut m = vec![
        bx(-2.6, 2.6, -0.8, 0.8, z - 0.9, z + 0.9),
        ball(cfg, -1.8, -0.8, z, 0.7, [1.0, 1.0, 1.0], 12),
        ball(cfg, 1.8, -0.8, z, 0.7, [1.0, 1.0, 1.0], 12),
    ];
    for s in [-1.0, 1.0] {
        let u_ = s * 1.5;
        let k = (l / 1.6) as i64;
        // links lying on the wall, turned in turn
        for i in 0..k {
            let zz = z - 1.4 - 1.6 * i as f64;
            m.push(ball(
                cfg,
                u_ + s * 0.12 * i as f64,
                -0.35,
                zz,
                1.0,
                if i % 2 != 0 { [0.62, 0.9, 1.05] } else { [0.95, 0.75, 1.0] },
                12,
            ));
        }
        let zz = z - 1.6 - 1.6 * k as f64;
        let cu = &cyl_y(0.0, 0.0, 1.7, -t - 0.5, 0.6, 24) - &cyl_y(0.0, 0.0, cfg.pick(0.95, 0.75), -9.0, 9.0, 20);
        m.push(cu.translate(u_ + s * 0.12 * k as f64, 0.0, zz));
    }
    turn(&union(&m), x, y, ang)
}
