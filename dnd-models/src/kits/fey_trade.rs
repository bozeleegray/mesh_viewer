//! Feywild Court (#1582), batch 4: things for sale and for work: masks, cages, bottled voices, heaps of fruit, dress forms, spools,
//! mirrors, awnings; goblin traders and silk spiders. (Rust only; the rest of the set's parts are in `kits::fey`.)
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::fey::creeper;
use crate::kits::folk::Local;
use crate::kits::forest::lantern;
use crate::kits::goblin::{self, Mood};
use crate::kits::infernal::bottle;
use crate::kits::jungle::{leaf, sag};
use crate::kits::underdark::{ball, crescent, lathe};
use crate::kits::village::{bx, chain, cyl, cyl_y, diff, hull, section, sphere, torus, union};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// Awning folded over a ridge along Y at x = 0 and height z: both halves fall at 45 degrees. `plan`: its outline from above; t: its
/// thickness.
pub fn peaked(plan: &[[f64; 2]], z: f64, t: f64) -> Manifold {
    let w = plan.iter().map(|p| p[0].abs()).fold(0.0, f64::max) + 1.0;
    let q = t * 2f64.sqrt();
    // the ridge is blunt, so that it is as thick as the rest
    let line = [[0.0, z], [-w, z - w], [-w, z - w - q], [0.0, z - q], [w, z - w - q], [w, z - w]];
    let [y0, y1] = [f64::min, f64::max].map(|f| plan.iter().map(|p| p[1]).reduce(f).unwrap_or(0.0));
    let sheet = Manifold::extrude(&section(&line), y1 - y0 + 2.0).rotate(90.0, 0.0, 0.0).translate(0.0, y1 + 1.0, 0.0);
    &sheet ^ &Manifold::extrude(&section(plan), z + 10.0)
}

/// Mask that hangs on a wall at y = 0 and looks toward -Y, about 5 s high. kind: 0 hare, 1 face of leaves, 2 moon.
pub fn mask(cfg: &Cfg, kind: usize, s: f64) -> Manifold {
    let w = cfg.pick(0.35, 0.55) / s;
    let half = bx(-9.0, 9.0, -9.0, 0.35 / s, -9.0, 9.0);
    let oval = |x: f64, y: f64, z: f64, r: f64, e: [f64; 3]| ball(cfg, x, y, z, r, e, 24);
    let mut m = vec![oval(0.0, 0.0, 0.0, 2.2, [0.86, 0.62, 1.12])];
    let mut cut = Vec::new();
    for q in [-1.0, 1.0] {
        cut.push(oval(q * 0.85, -1.45, 0.45, 0.5, [1.2, 1.4, [0.8, 1.0, 0.55][kind]]));
        match kind {
            0 => {
                // ears, a cleft lip
                m.push(hull(&[oval(q * 0.7, -0.1, 1.8, 0.75, [1.0, 0.7, 1.0]), oval(q * 1.5, 0.0, 5.4, 0.55, [1.0, 0.8, 1.0])]));
                m.push(oval(q * 0.5, -1.15, -1.1, 0.75, [1.0, 0.8, 0.8]));
            }
            1 => {
                for (x, z, dx, dz) in [(1.3, 1.5, 0.8, 1.0), (1.7, 0.0, 1.0, 0.25), (1.2, -1.5, 0.7, -1.0)] {
                    m.push(leaf(cfg, v(q * x, -0.35, z), v(q * 0.25, -1.0, 0.0), v(q * dx, 0.0, dz), 3.0, 2.0));
                }
            }
            _ => m.push(chain(&[v(q * 0.35, -1.45, 1.2), v(q * 1.0, -1.3, 1.45), v(q * 1.6, -0.8, 1.1)], &[w], 10)),
        }
    }
    match kind {
        0 => m.push(oval(0.0, -1.5, -0.55, 0.5, [1.0, 0.8, 0.7])),
        1 => {
            m.push(leaf(cfg, v(0.0, -0.6, 2.0), v(0.0, -1.0, 0.0), UP, 3.2, 2.2));
            m.push(chain(&[v(0.0, -1.35, 0.9), v(0.0, -1.95, -0.6)], &[w, 0.5], 12));
        }
        _ => {
            m.push(crescent(cfg, 2.9, -0.7, 0.3, 20.0).translate(-0.7, 0.0, 0.0));
            m.push(oval(0.0, -1.5, -0.4, 0.45, [0.9, 1.1, 1.3]));
        }
    }
    cut.push(oval(0.0, -1.65, -1.55, 0.42, [1.6, 1.2, 0.7]));
    diff(&(&union(&m) ^ &half), &cut).scale(s, s, s)
}

/// Cage of radius r, h high to its ring, that stands on z. In it sits a shadow: a ragged shape without a body.
pub fn cage(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let b = cfg.pick(0.45, 0.6);
    let n = if r > 3.0 { 10 } else { 7 };
    let top = h - r + 0.2;
    let mut m = vec![
        cyl(0.0, 0.0, -0.2, r + 0.5, 1.2, cfg.seg(40)),
        torus(r, b * 1.2, 10, cfg.seg(40)).translate(0.0, 0.0, 0.55 * top),
        ball(cfg, 0.0, 0.0, h, 1.0, [1.0; 3], 14),
        torus(0.9, b, 10, 20).rotate(90.0, 0.0, 0.0).translate(0.0, 0.0, h + 1.4),
    ];
    for k in 0..n {
        let (s, c) = (2.0 * PI * k as f64 / n as f64).sin_cos();
        let at = |q: f64, z: f64| v(q * c, q * s, z);
        // the bars close at 45 degrees
        m.push(chain(&[at(r, 0.8), at(r, top), at(0.0, h)], &[b], cfg.seg(10)));
    }
    let q = r - b - cfg.pick(0.5, 0.7);
    let shade = lathe(cfg, &[[0.0, 0.8], [q, 0.8], [0.72 * q, 0.24 * h], [0.62 * q, 0.4 * h], [0.68 * q, 0.5 * h], [0.4 * q, 0.62 * h], [cfg.pick(0.3, 0.5), 0.72 * h], [0.0, 0.73 * h]], 0.0, 0.0, 0.0, 24);
    let eyes = [-1.0, 1.0].map(|s| ball(cfg, 0.25 * s * q, -0.68 * q, 0.47 * h, 0.17 * q + 0.1, [1.0, 1.4, 0.8], 12));
    m.push(diff(&shade, &eyes));
    union(&m).translate(x, y, z)
}

/// Bottled voice on z: a stoppered bottle with a pair of parted lips on its belly toward -Y.
pub fn voice(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, kind: usize) -> Manifold {
    let q = [1.0, 0.9, 0.85][kind];
    let zm = 0.32 * h;
    let lips = torus(0.36 * r, cfg.pick(0.24, 0.32), 10, 20).scale(1.35, 0.9, 1.0).rotate(90.0, 0.0, 0.0).translate(0.0, -q * r + 0.05, zm);
    let gape = ball(cfg, 0.0, -q * r - 0.1, zm, 0.3 * r, [1.2, 1.3, 0.7], 14);
    diff(&union(&[bottle(cfg, 0.0, 0.0, 0.0, r, h, kind as f64), lips]), &[gape]).translate(x, y, z)
}

/// Heap of fruit of radius r on z, `n` along its lowest row, with a stalk and a leaf on the topmost.
pub fn heap(cfg: &Cfg, x: f64, y: f64, z: f64, n: usize, r: f64) -> Manifold {
    let mut out = Vec::new();
    for k in 0..n {
        let c = n - k;
        for i in 0..c {
            for j in 0..c {
                let at = |i: usize| (i as f64 - 0.5 * (c - 1) as f64) * 1.84 * r;
                out.push(ball(cfg, at(i), at(j), 0.8 * r + 1.22 * r * k as f64, r, [1.0, 1.0, 0.95], 18));
            }
        }
    }
    let top = 0.8 * r + 1.22 * r * (n - 1) as f64 + 0.8 * r;
    out.push(chain(&[v(0.0, 0.0, top), v(0.3, 0.0, top + 1.2)], &[cfg.pick(0.35, 0.5)], 10));
    out.push(leaf(cfg, v(0.5, 0.0, top + 0.4), v(-0.4, 0.0, 1.0), v(1.0, 0.0, 0.3), 2.2, 1.6));
    let w = (n - 1) as f64 * 0.92 * r;
    out.push(hull(&[-1.0, 1.0].iter().flat_map(|a| [-1.0, 1.0].map(|b| cyl(a * w, b * w, -0.2, 0.9 * r, 0.9 * r + 0.2, 16))).collect::<Vec<_>>()));
    union(&out).translate(x, y, z)
}

/// Goblin trader, 13 high with his cap, that stands on z = 0 of l behind a counter and faces -Y; his hands lie on it at height 6.
pub fn trader(cfg: &Cfg, l: &Local, mood: Mood) -> Vec<Op> {
    let mut o = vec![
        add(l.cone([0.0, 0.3, 0.2], [0.0, 0.2, 6.0], 2.7, 1.9), 0.1),
        add(l.tube(&[[-2.0, 0.2, 6.3], [0.0, 0.3, 6.8], [2.0, 0.2, 6.3]], &[1.1]), 0.5),
        add(l.tube(&[[-1.6, -1.4, 5.6], [0.0, -2.1, 4.8], [1.6, -1.4, 5.6]], &[0.5]), 0.3),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 2.3, 0.0, 6.4], [s * 3.3, -1.2, 5.6], [s * 2.6, -3.4, 6.2]], &[0.9, 0.85, 0.7]), 0.3));
        for dx in [-0.6, 0.0, 0.6] {
            o.push(add(l.cone([s * 2.6 + 0.4 * dx, -3.4, 6.2], [s * 2.6 + dx, -4.5, 6.0], 0.45, cfg.pick(0.32, 0.45)), 0.1));
        }
    }
    let k = Local(l.p(0.0, -0.7, 9.0), l.r * rot(6.0, 0.0, 0.0), 0.95 * l.s);
    o.extend(goblin::head(cfg, &k, mood, [3.6, 1.0, 1.9]));
    // a cap whose tip falls to one side
    o.push(add(k.tube(&[[0.0, 0.5, 1.3], [0.2, 0.7, 2.9], [1.0, 0.9, 4.1], [2.3, 1.0, 4.0]], &[1.75, 1.2, 0.8, 0.45]), 0.25));
    o.push(add(k.sphere([2.6, 1.0, 3.8], 0.62), 0.05));
    o
}

/// Silk spider on a wall: it lies in the plane z = 0 of l, its head toward +Y, its back toward +Z; 7 s across its legs.
pub fn silk_spider(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let f = |r: f64| cfg.pick(r, r.max(0.52 / l.s));
    let mut o = vec![
        add(l.ell([0.0, -1.5, 1.35], [1.35, 1.75, 1.3]), 0.1),
        add(l.ell([0.0, 0.7, 0.9], [0.95, 1.05, 0.8]), 0.2),
        // it is of the trade: a cross of thread on its back
        add(l.tube(&[[0.0, -2.9, 2.2], [0.0, -1.5, 2.6], [0.0, -0.3, 2.2]], &[f(0.22)]), 0.08),
        add(l.tube(&[[-0.9, -1.4, 2.25], [0.0, -1.4, 2.62], [0.9, -1.4, 2.25]], &[f(0.22)]), 0.08),
    ];
    for s in [-1.0, 1.0] {
        o.push(sub(l.sphere([0.4 * s, 1.55, 1.3], cfg.pick(0.22, 0.3)), 0.04));
        for (y0, kx, ky, tx, ty) in [(1.1, 1.7, 2.5, 1.5, 3.9), (0.8, 2.3, 1.7, 3.4, 2.5), (0.5, 2.3, 0.0, 3.5, -0.9), (0.2, 1.9, -1.4, 2.7, -3.4)] {
            o.push(add(l.tube(&[[0.5 * s, y0, 0.9], [kx * s, ky, 1.7], [tx * s, ty, 0.0]], &[f(0.42), f(0.4), f(0.36)]), 0.1));
        }
    }
    o
}

/// Tailor's dummy of height h on z: a turned foot, a waist, a bust without head or arms; `gown`: it wears a dress of petals.
pub fn dress_form(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, gown: bool) -> Manifold {
    let s = h / 17.0;
    let prof = [
        [0.0, -0.2], [2.2, -0.2], [2.2, 0.5], [0.95, 1.6], [0.8, 4.6], [2.3, 6.4], [2.6, 7.6], [1.75, 10.2], [2.25, 12.4], [2.3, 13.4], [1.0, 14.8], [0.9, 15.6], [1.15, 16.0], [0.6, 16.8], [0.0, 17.0],
    ];
    let mut m = vec![lathe(cfg, &prof, 0.0, 0.0, 0.0, 32).scale(1.0, 0.82, 1.0)];
    let r = cfg.pick(0.35, 0.5) / s;
    if gown {
        // a skirt of petals, each over the next, and a sash
        for (n, z0, q0, z1, q1, w) in [(8, 1.4, 3.5, 8.6, 1.9, 3.2), (6, 4.4, 3.3, 9.6, 1.6, 3.2)] {
            for k in 0..n {
                let (si, c) = (2.0 * PI * (k as f64 + if n == 6 { 0.5 } else { 0.0 }) / n as f64).sin_cos();
                let (a, b) = (v(q0 * c, q0 * si, z0), v(q1 * c, q1 * si, z1));
                let d = (a - b).unit();
                let side = v(-si, c, 0.0);
                m.push(leaf(cfg, a.lerp(b, 0.42), side.cross(d) * -1.0, d, (a - b).len() * 1.15, w));
            }
        }
        m.push(lathe(cfg, &[[0.0, 1.0], [2.9, 1.0], [1.7, 9.6], [0.0, 9.6]], 0.0, 0.0, 0.0, 32));
        m.push(torus(1.85, r, 10, 28).scale(1.0, 0.85, 1.0).translate(0.0, 0.0, 10.0));
        m.push(ball(cfg, 0.9, -1.4, 10.0, 0.8, [1.0, 0.7, 0.9], 14));
    } else {
        // the seams, and a tape that hangs round the neck
        let seam: Vec<V3> = [[-2.12, 6.6], [-2.2, 7.6], [-1.5, 10.2], [-1.92, 12.4], [-1.95, 13.4]].map(|[y, z]| v(0.0, y, z)).to_vec();
        m.push(chain(&seam, &[r], 10));
        m.push(torus(1.2, 1.2 * r, 10, 28).translate(0.0, 0.0, 14.6));
        for q in [-1.0, 1.0] {
            m.push(chain(&[v(q * 0.9, -0.8, 14.6), v(q * 1.1, -1.75, 13.0), v(q * 0.9, -1.6, 11.0 - q)], &[1.2 * r], 10));
        }
    }
    union(&m).scale(s, s, s).translate(x, y, z)
}

/// Spool of thread on z, r at its flanges and h high, upright or lying along Y.
pub fn spool(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64, lying: bool) -> Manifold {
    let e = cfg.pick(0.7, 1.1).min(0.25 * h);
    let mut p = vec![[0.0, 0.0], [r, 0.0], [r, e], [0.66 * r, e + 0.3 * r]];
    // the turns of the thread
    let turns = ((h - 2.0 * e - 0.6 * r) / cfg.pick(0.9, 1.4)).floor().max(1.0) as usize;
    let (a, b) = (e + 0.3 * r, h - e - 0.3 * r);
    for k in 0..turns {
        let q = |t: f64| a + (b - a) * (k as f64 + t) / turns as f64;
        p.extend([[0.8 * r, q(0.3)], [0.8 * r, q(0.7)], [0.7 * r, q(1.0)]]);
    }
    p.extend([[r, h - e], [r, h], [0.0, h]]);
    let m = lathe(cfg, &p, 0.0, 0.0, 0.0, 32);
    if lying {
        m.rotate(90.0, 0.0, 0.0).translate(x, y + h / 2.0, z + 0.96 * r)
    } else {
        m.translate(x, y, z - 0.05)
    }
}

/// Standing mirror, 18 high, that looks toward -Y: an oval glass in a wound frame on two feet, a crescent on top.
pub fn mirror(cfg: &Cfg) -> Manifold {
    let (a, b, zc) = (3.9, 6.6, 8.4);
    let disc = |g: f64, y0: f64, y1: f64| cyl_y(0.0, 0.0, 1.0, y0, y1, cfg.seg(64)).scale(a + g, 1.0, b + g).translate(0.0, 0.0, zc);
    let bead: Vec<V3> = linspace(0.0, 2.0 * PI, 41).map(|t| v((a + 0.5) * t.cos(), -0.9, zc + (b + 0.5) * t.sin())).collect();
    union(&[
        diff(&disc(1.1, -0.9, 0.9), &[disc(0.0, -2.0, -0.3)]),
        chain(&bead, &[cfg.pick(0.45, 0.6)], 10),
        // feet that brace it behind
        hull(&[bx(-3.4, 3.4, -1.6, 2.6, -0.2, 0.9), bx(-2.4, 2.4, -0.9, 0.9, 2.6, 2.7)]),
        crescent(cfg, 1.9, -0.8, 0.8, 90.0).translate(0.0, 0.0, zc + b + 2.2),
        // the light that lies in the glass
        hull(&[bx(-1.6, -1.2, -0.65, 0.0, zc + 1.0, zc + 1.1), bx(0.6, 1.0, -0.65, 0.0, zc + 4.0, zc + 4.1)]),
    ])
}

/// Creeper that hangs from a to b, `drop` below their line, with leaves and with lanterns at the shares `lamps` of its length.
pub fn garland(cfg: &Cfg, a: V3, b: V3, drop: f64, lamps: &[f64], rng: &mut Rng) -> Manifold {
    let n = ((b - a).len() / 1.3).ceil().max(3.0);
    let pts = sag(a, b, drop, n as i64);
    let out = (b - a).cross(UP).unit();
    let line: Vec<(V3, V3)> = pts.iter().map(|&p| (p, out)).collect();
    let mut m = vec![creeper(cfg, &line, rng, 3, 2.6)];
    for &t in lamps {
        let p = pts[(t * n).round() as usize];
        m.push(lantern(cfg, p[0], p[1], p[2], 1.6, 3.0, 1.2));
    }
    union(&m)
}

/// Wheel of radius r in the plane y = const, its hub at (x, z), from y - t/2 to y + t/2.
pub fn wheel(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, t: f64) -> Manifold {
    let h = t / 2.0;
    let hole = |a: f64| {
        let (s, c) = a.sin_cos();
        cyl_y(0.6 * r * c, 0.6 * r * s, 0.19 * r, -2.0, 2.0, 16)
    };
    let holes: Vec<Manifold> = (0..6).map(|k| hole(PI * f64::from(k) / 3.0)).collect();
    let disc = diff(&cyl_y(0.0, 0.0, r, -h, h, cfg.seg(48)), &holes);
    union(&[disc, cyl_y(0.0, 0.0, 0.26 * r, -h - 0.5, h + 0.5, cfg.seg(24))]).translate(x, y, z)
}

/// `m`, built upright on z = 0, turned over so that it hangs from the height z.
pub fn overhead(m: &Manifold, x: f64, y: f64, z: f64) -> Manifold {
    m.rotate(180.0, 0.0, 0.0).translate(x, y, z)
}

/// Frame on a surface at p: X to the side, Y along `up`, Z out along the normal n; scaled by s.
pub fn on_surface(p: V3, n: V3, up: V3, s: f64) -> Local {
    let y = (up - n * up.dot(n)).unit();
    Local(p, M3([y.cross(n), y, n]), s)
}

/// Upside-down picture for a sign in the plane y = 0, in relief from y0 to 0: a tankard that keeps its beer, foam and all.
pub fn tankard(cfg: &Cfg, y0: f64) -> Manifold {
    let foam = [-1.5, -0.5, 0.6, 1.5].map(|x: f64| cyl_y(x, 2.3 + 0.25 * (3.0 * x).cos(), 0.85, y0, 0.3, cfg.seg(16)));
    let body = hull(&[bx(-2.0, 2.0, y0, 0.3, 1.7, 1.8), bx(-1.7, 1.7, y0, 0.3, -2.8, -2.7)]);
    let handle = &(&cyl_y(2.0, -0.3, 1.8, y0, 0.3, cfg.seg(28)) - &cyl_y(2.0, -0.3, 1.8 - cfg.pick(0.7, 1.05), y0 - 1.0, 1.0, cfg.seg(28))) ^ &bx(1.7, 5.0, -9.0, 9.0, -9.0, 9.0);
    let m = union(&[vec![body, handle], foam.to_vec()].concat());
    let bands = [-1.8, 0.8].map(|z| bx(-2.4, 2.1, y0 - 1.0, y0 + 0.25, z - 0.2, z + 0.2));
    if cfg.fdm { m } else { diff(&m, &bands) }.rotate(0.0, 180.0, 0.0)
}

/// Pin cushion with needles on z.
pub fn cushion(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    let q = cfg.pick(0.32, 0.5);
    let mut m = vec![sphere(1.0, cfg.seg(28)).scale(r, r, 0.62 * r).translate(0.0, 0.0, 0.5 * r)];
    for (a, l) in [(0.3f64, 2.6), (2.4, 2.2), (4.4, 3.0)] {
        let d = v(0.3 * a.cos(), 0.3 * a.sin(), 1.0).unit();
        let p = v(0.4 * r * a.cos(), 0.4 * r * a.sin(), 0.8 * r);
        m.push(chain(&[p, p + d * l], &[q], 10));
        let e = p + d * l;
        m.push(ball(cfg, e[0], e[1], e[2], 1.6 * q, [1.0; 3], 12));
    }
    union(&m).translate(x, y, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::underdark::rock;
    use crate::kits::village::bounds;

    /// Each part is one closed body within the expected box, at both print targets.
    #[test]
    fn parts_are_one_body() {
        for fdm in [false, true] {
            let cfg = &Cfg { draft: true, fdm, ..Cfg::default() };
            let rng = &mut Rng::new(1592);
            let o = v(0.0, 0.0, 0.0);
            let l = Local(o, M3::ID, 1.0);
            let square = [[-10.0, 0.0], [10.0, 0.0], [10.0, 12.0], [-10.0, 12.0]];
            let parts = [
                ("awning", peaked(&square, 20.0, 1.2), [-10.0, 0.0, 8.0], [10.0, 12.0, 20.0]),
                ("hare", mask(cfg, 0, 1.0), [-2.4, -2.2, -2.6], [2.4, 0.4, 6.2]),
                ("green face", mask(cfg, 1, 1.0), [-4.8, -2.7, -4.0], [4.8, 0.4, 5.0]),
                ("moon", mask(cfg, 2, 1.0), [-3.8, -2.3, -3.0], [2.4, 0.4, 3.0]),
                ("cage", cage(cfg, 0.0, 0.0, 0.0, 3.6, 10.0), [-4.4, -4.4, -0.3], [4.4, 4.4, 13.0]),
                ("small cage", cage(cfg, 0.0, 0.0, 0.0, 2.6, 7.6), [-3.4, -3.4, -0.3], [3.4, 3.4, 10.6]),
                ("voice 0", voice(cfg, 0.0, 0.0, 0.0, 1.8, 5.0, 0), [-1.9, -2.3, -0.3], [1.9, 1.9, 6.0]),
                ("voice 1", voice(cfg, 0.0, 0.0, 0.0, 1.5, 6.0, 1), [-1.6, -2.0, -0.3], [1.6, 1.6, 7.0]),
                ("voice 2", voice(cfg, 0.0, 0.0, 0.0, 1.5, 5.0, 2), [-1.6, -2.0, -0.3], [1.6, 1.6, 6.0]),
                ("fruit", heap(cfg, 0.0, 0.0, 0.0, 3, 1.2), [-3.6, -3.6, -0.3], [3.6, 3.6, 7.0]),
                ("trader", rock(cfg, &trader(cfg, &l, Mood::Grin), 0.15), [-4.6, -5.2, -2.8], [4.6, 3.4, 14.4]),
                ("spider", rock(cfg, &silk_spider(cfg, &l), 0.13), [-4.2, -4.2, -0.7], [4.2, 4.6, 3.2]),
                ("form", dress_form(cfg, 0.0, 0.0, 0.0, 17.0, false), [-2.8, -2.8, -0.3], [2.8, 2.4, 17.1]),
                ("gown", dress_form(cfg, 0.0, 0.0, 0.0, 17.0, true), [-5.0, -5.0, -0.8], [5.0, 5.0, 17.1]),
                ("spool", spool(cfg, 0.0, 0.0, 0.0, 2.0, 5.0, false), [-2.1, -2.1, -0.1], [2.1, 2.1, 5.0]),
                ("mirror", mirror(cfg), [-5.4, -1.7, -0.3], [5.4, 2.7, 19.2]),
                ("garland", garland(cfg, v(-12.0, 0.0, 20.0), v(12.0, 0.0, 22.0), 3.0, &[0.3, 0.7], rng), [-13.0, -2.4, 8.0], [13.0, 2.4, 23.4]),
                ("wheel", wheel(cfg, 0.0, 0.0, 0.0, 3.6, 1.4), [-3.6, -1.3, -3.6], [3.6, 1.3, 3.6]),
                ("tankard", tankard(cfg, -0.6), [-4.0, -0.7, -3.6], [2.6, 0.4, 3.0]),
                ("cushion", cushion(cfg, 0.0, 0.0, 0.0, 1.8), [-2.4, -2.4, -0.3], [2.4, 2.4, 6.0]),
            ];
            for (name, m, low, high) in parts {
                m.status().unwrap();
                let bodies = m.decompose().iter().filter(|b| b.volume() > 0.01).count();
                let b = bounds(&m);
                assert_eq!(bodies, 1, "{name}, fdm {fdm}: loose parts");
                assert!((0..3).all(|i| b[i] > low[i] - 0.05 && b[i + 3] < high[i] + 0.05), "{name}, fdm {fdm}: {b:?}");
            }
        }
    }
}
