//! Sky Shaman (#1844), Medium NPC, 25 mm base: she whirls on one foot, the drum above her head, until the ribbons of her robe
//! stand straight out. A marmot had its teeth in one of them when it began; it has not let go.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{woman, Eyes};
use crate::kits::folk::{self, *};
use crate::kits::steppe_folk::{boot_leg, closing, sash, sleeve, turf, TURF};
use crate::kits::temple_folk::feather;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.5, 4.2);

// ---------------------------------------------------------------- frames

/// The axis she turns about.
const AXIS: (f64, f64) = (0.3, 0.5);
/// Trunk from the pelvis up.
fn trunk() -> Local {
    Local(at(AXIS.0, AXIS.1, 10.0), rot(3.0, -4.0, 0.0), 1.0)
}
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.1, 11.3), rot(0.0, 0.0, -10.0) * rot(-5.0, 5.0, 0.0), 1.0)
}
/// The drum: middle of its skin, and the way the skin faces.
fn drum_face() -> (V3, V3) {
    (at(5.2, -0.4, 25.0), v(-0.12, -0.9, 0.42).unit())
}
/// The beater: her hand on it, and where it strikes the skin.
fn beater() -> (V3, V3) {
    let (c, n) = drum_face();
    (at(-3.4, -2.3, 23.6), c + n * 0.9 - UP.cross(n).unit() * 1.9)
}
/// Point round the axis: angle in degrees (0 ahead, 90 to her left), distance, height.
fn polar(a: f64, r: f64, z: f64) -> V3 {
    let (s, c) = a.to_radians().sin_cos();
    at(AXIS.0 + r * s, AXIS.1 - r * c, z)
}

// ---------------------------------------------------------------- the robe

/// Folds of the skirt, wound back by the turn.
fn folds(a: f64, z: f64) -> f64 {
    let low = ((0.8 - z) / 4.0).clamp(0.0, 1.0);
    0.34 * low * (9.0 * a - 0.55 * z).cos() + 0.1 * (5.0 * a + 1.1 * z).cos() * ((z - 2.0) / 1.5).clamp(0.0, 1.0) * ((7.0 - z) / 2.0).clamp(0.0, 1.0)
}

fn robe() -> Gown<fn(f64, f64) -> f64> {
    Gown {
        rows: vec![
            [-4.6, 6.5, 6.2, 0.0, 0.1],
            [-3.4, 5.7, 5.4, 0.0, 0.1],
            [-1.4, 4.2, 3.85, 0.0, 0.1],
            [0.2, 3.25, 2.8, 0.0, 0.0],
            [1.2, 3.0, 2.55, 0.0, 0.0],
            [3.4, 3.1, 2.5, 0.0, 0.0],
            [5.7, 3.2, 2.4, 0.0, 0.05],
            [7.4, 2.75, 2.0, 0.0, 0.15],
            [8.7, 1.65, 1.5, 0.0, 0.1],
        ],
        folds,
        frame: trunk(),
    }
}

/// Bronze mirror sewn to the robe, with a rim and a boss.
fn mirror(cfg: &Cfg, p: V3, n: V3, r: f64) -> Vec<Op> {
    vec![
        add(folk::Disc(p - n * 0.5, p + n * 0.22, r, 0.1), 0.05),
        add(hoop(p + n * 0.2, n, r - 0.1, cfg.pick(0.27, 0.36)), 0.04),
        add(Sphere(p + n * 0.15, cfg.pick(0.36, 0.44)), 0.05),
    ]
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let g = robe();
    let mut o = vec![add(robe(), 0.25)];
    // the skirt is a bell
    o.push(sub(t.ell([0.0, 0.1, -5.0], [cfg.pick(5.65, 5.45), cfg.pick(5.35, 5.15), 3.1]), 0.2));
    // she turns on the right foot; the left one is kicked up behind her
    o.extend(boot_leg(cfg, t.p(-1.2, 0.0, -0.4), at(0.1, 0.6, TURF + 1.28), v(-0.35, -1.0, 0.0), v(-0.2, -1.0, 0.0), (4.35, 4.2)));
    let (k, a) = two_bone(t.p(1.3, 0.0, -0.4), at(2.6, 4.4, 4.6), 4.35, 4.2, v(0.7, -1.0, 0.0));
    let d = (a - k).unit();
    let f = v(0.15, 0.6, -0.8).perp(d).unit() * 0.75 + d * 0.65; // toes stretched
    let f = f.unit();
    let toe = a + f * 2.3;
    let m = basis(f, d);
    o.push(add(union![0.4; Cone(t.p(1.3, 0.0, -0.4), k, 1.7, 1.4), Cone(k, a, 1.4, 1.1)], 0.3));
    o.push(add(union![0.35; Sphere(a, 1.12), Cone(a + f * 0.6, toe, 1.0, 0.82), Cone(toe, toe + f * 1.1 - m.0[1] * 0.75, 0.6, cfg.pick(0.38, 0.5))], 0.12));
    o.push(add(Cuboid(a + f * 0.85 + m.0[1] * 0.95, v(0.98, 0.26, 2.0), 0.2, m), 0.06));
    o.push(add(hoop(mix(k, a, 0.45), d, 1.24, cfg.pick(0.29, 0.42)), 0.05));

    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.5, -1.2), 1.4, 1.2), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 6.9], [2.5, 0.1, 6.9], 1.45, 1.45), 0.5));
    for s in SIDES {
        o.push(add(t.ell([s * 1.25, -1.7, 4.7], [1.35, 1.05, 1.2]), 0.5));
    }
    o.extend(closing(cfg, &g, -4.0));
    o.extend(sash(cfg, &g, 150.0));
    let hem = cfg.pick(0.42, 0.52);
    o.push(add(g.band(-180.0, 180.0, -4.35, -0.05, hem), 0.08));
    if !cfg.fdm {
        o.push(add(g.band(-180.0, 180.0, -3.5, 0.0, 0.24), 0.06));
    }
    for (a, z, r) in cfg.choose(
        vec![(8.0, 4.0, 1.15), (-58.0, 3.6, 0.8), (62.0, 3.9, 0.8), (180.0, 4.9, 1.3), (-138.0, 3.4, 0.8), (138.0, 3.4, 0.8), (0.0, -1.6, 0.75), (-72.0, -1.6, 0.75), (72.0, -1.6, 0.75), (180.0, -1.6, 0.75)],
        vec![(8.0, 4.0, 1.2), (180.0, 4.9, 1.3), (-65.0, 3.6, 1.0), (65.0, 3.8, 1.0)],
    ) {
        let (p, n) = g.on(a, z, 0.05);
        o.extend(mirror(cfg, p, n, r));
    }
    o
}

/// Ribbon that stands out from the robe at the angle `end`, `lag` degrees behind its root: line of its middle.
fn ribbon_line(end: f64, lag: f64, z: (f64, f64), r: (f64, f64)) -> Vec<V3> {
    linspace(0.0, 1.0, 9).map(|u: f64| polar(end + lag * (1.0 - u).powf(1.4), r.0 + (r.1 - r.0) * u, z.0 + (z.1 - z.0) * u + 0.3 * (6.5 * u).sin() * u)).collect()
}

/// The band: strands one above the other that run into each other.
fn band(cfg: &Cfg, line: &[V3]) -> Vec<Op> {
    let r = cfg.pick(0.33, 0.5);
    let n = line.len();
    cfg.choose(vec![-1.0, 0.0, 1.0], vec![-0.6, 0.6])
        .into_iter()
        .map(|w| {
            let p: Vec<V3> = line.iter().enumerate().map(|(i, p)| *p + UP * (w * (0.4 + 0.14 * (i as f64 / (n - 1) as f64)))).collect();
            add(curve(&p, &[r]), 0.12)
        })
        .collect()
}

/// The ribbon with the marmot.
fn bite() -> Vec<V3> {
    ribbon_line(72.0, 48.0, (11.4, 10.2), (2.7, 6.6))
}
/// Where the marmot has its teeth, and the way its body streams from there: outward and against her turn.
fn marmot_line() -> (V3, V3) {
    let line = bite();
    (line[line.len() - 1], v(0.26, -0.96, 0.0).unit())
}

fn ribbons(cfg: &Cfg) -> Vec<Op> {
    let mut o = band(cfg, &bite());
    let low = cfg.choose(vec![20.0, 122.0, 165.0, 205.0, 288.0, 332.0], vec![15.0, 125.0, 170.0, 290.0]);
    for (i, a) in low.into_iter().enumerate() {
        let x = (i % 2) as f64;
        o.extend(band(cfg, &ribbon_line(a, 46.0, (11.1, 11.0 + 1.2 * x), (2.6, 8.6 - 0.7 * x))));
    }
    // from the shoulder blades
    for (a, z) in [(150.0, 16.4), (196.0, 15.6)] {
        o.extend(band(cfg, &ribbon_line(a, 34.0, (15.2, z), (1.9, 7.6))));
    }
    o
}

// ---------------------------------------------------------------- the marmot

/// Stretched out behind its teeth, all four feet off the ground; the smoke of the bowl holds it up.
fn marmot(cfg: &Cfg) -> Vec<Op> {
    let (e, d) = marmot_line();
    let k = Local(e - d * 0.15, basis(UP, d), 1.0); // y from the teeth to the tail, z up
    let thin = |r: f64, f: f64| cfg.pick(r, f);
    let mut o = vec![
        add(union![0.5; k.ell([0.0, 1.05, 0.12], [0.78, 0.9, 0.72]), k.ell([0.0, 2.7, -0.05], [0.98, 1.55, 0.92])], 0.06),
        add(k.ell([0.0, 0.25, -0.02], [0.5, 0.5, 0.44]), 0.1),
        // tail
        add(k.tube(&[[0.0, 4.0, 0.05], [0.1, 4.9, 0.3], [0.0, 5.6, 0.15]], &[0.5, 0.52, thin(0.34, 0.5)]), 0.12),
    ];
    for s in SIDES {
        o.push(add(k.sphere([s * 0.55, 1.45, 0.72], thin(0.3, 0.42)), 0.05));
        o.push(add(k.sphere([s * 0.58, 0.72, 0.42], thin(0.2, 0.3)), 0.03));
        for (y, dy) in [(1.8, 0.5), (3.6, 1.15)] {
            let p = [s * 1.45, y + dy, -0.35];
            o.push(add(k.cone([s * 0.6, y, -0.3], p, 0.42, thin(0.3, 0.45)), 0.1));
            o.push(add(k.sphere(p, thin(0.36, 0.5)), 0.05));
        }
    }
    o
}

// ---------------------------------------------------------------- base

/// Bowl with smoldering juniper; the smoke curls up under the marmot.
fn bowl(cfg: &Cfg) -> Vec<Op> {
    let b = at(7.0, -6.0, TURF);
    let mut o = vec![
        add(Ellipsoid(b + UP * 0.95, v(1.75, 1.75, 1.1), M3::ID), 0.06),
        sub(Sphere(b + UP * 2.75, 1.65), 0.05),
        add(hoop(b + UP * 1.55, UP, 1.42, cfg.pick(0.32, 0.44)), 0.06),
        add(folk::Disc(b - UP * 0.3, b + UP * 0.35, 1.0, 0.1), 0.08),
        add(Ellipsoid(b + UP * 1.2, v(1.05, 1.05, 0.5), M3::ID), 0.1),
    ];
    let (e, d) = marmot_line();
    let belly = e + d * 2.6 - UP * 0.7;
    for (i, a) in round(cfg.choose(3, 2), 0.7).enumerate() {
        // strands of smoke round each other
        let p: Vec<V3> = linspace(0.0, 1.0, 9)
            .map(|u| {
                let (s, c) = (a + 3.6 * u).sin_cos();
                let w = 0.35 + 0.55 * (std::f64::consts::PI * u).sin();
                mix(b + UP * 1.3, belly, u) + v(c, s, 0.0) * w
            })
            .collect();
        o.push(add(curve(&p, &[0.72, 0.62, 0.55 + 0.04 * i as f64, 0.52, 0.55]), 0.2));
    }
    o
}

/// Cairn with a pole; the scarves on it blow the way she turns.
fn cairn(cfg: &Cfg) -> Vec<Op> {
    let c = |x: f64, y: f64, z: f64| at(-7.0 + x, 4.4 + y, TURF + z);
    let mut o = Vec::new();
    for (i, (p, r)) in [
        ((-1.3, -0.9, 0.7), 1.6), ((1.3, -0.9, 0.6), 1.45), ((1.2, 1.3, 0.7), 1.5), ((-0.9, 1.6, 0.6), 1.45),
        ((-0.5, -0.5, 2.0), 1.35), ((0.8, 0.5, 2.05), 1.25), ((-0.3, 0.8, 2.2), 1.15), ((0.1, -0.1, 3.3), 1.05),
    ].into_iter().enumerate() {
        o.push(add(boulder(c(p.0, p.1, p.2), v(r, 0.85 * r, 0.68 * r), rot(8.0 * (i % 3) as f64 - 8.0, 6.0, 47.0 * i as f64), 1844 + i as u64), 0.05));
    }
    let (foot, top) = (c(0.0, 0.0, 0.5), c(-0.5, 0.3, 17.0));
    let r = cfg.r_haft(0.5);
    o.push(add(Cone(foot, top, r + 0.05, r), 0.06));
    o.push(add(Sphere(top, 0.75), 0.05));
    for (t, turn, len, drop) in cfg.choose(vec![(0.94, 0.0, 5.2, 1.6), (0.84, -22.0, 4.6, 2.2), (0.72, 14.0, 4.2, 2.6)], vec![(0.93, 0.0, 4.6, 1.8), (0.76, -10.0, 4.2, 2.4)]) {
        let p = mix(foot, top, t);
        o.push(add(hoop(p, top - foot, r + 0.15, cfg.pick(0.36, 0.48)), 0.06));
        // along the circle, against her turn
        let d = rot(0.0, 0.0, turn) * v(0.55, 0.84, 0.0);
        let q = |u: f64| p + d * (len * u) - UP * (drop * u * u) + d.cross(UP) * (0.45 * (5.0 * u).sin());
        o.push(add(Sphere(p + d * 0.5, cfg.pick(0.5, 0.6)), 0.08));
        let r = cfg.pick(0.34, 0.5);
        for w in cfg.choose(vec![-1.0, 0.0, 1.0], vec![-0.6, 0.6]) {
            let line: Vec<V3> = linspace(0.0, 1.0, 8).map(|u| q(u) + UP * (w * (0.12 + 0.42 * u.sqrt()))).collect();
            o.push(add(curve(&line, &[r]), 0.12));
        }
    }
    o
}

// ---------------------------------------------------------------- arms and head

/// Frame drum, open at the back, with the bar she holds it by.
fn drum(cfg: &Cfg) -> Vec<Op> {
    let (c, n) = drum_face();
    let up = UP.perp(n).unit();
    let side = up.cross(n);
    let r = 3.7;
    let mut o = vec![
        add(folk::Disc(c - n * 1.6, c + n * 0.3, r, 0.2), 0.05),
        sub(folk::Disc(c - n * 2.4, c - n * 0.35, r - cfg.pick(0.62, 0.75), 0.15), 0.05),
        add(hoop(c + n * 0.05, n, r - 0.05, cfg.pick(0.33, 0.45)), 0.05),
        add(hoop(c - n * 1.45, n, r - 0.1, cfg.pick(0.3, 0.42)), 0.05),
    ];
    let b = c - n * 0.95;
    let q = cfg.r_haft(0.45);
    o.push(add(Cone(b - up * 3.4, b + up * 3.4, q, q), 0.06));
    // sun, moon and a rider's track painted in relief on the skin
    let on = |x: f64, y: f64| c + n * 0.3 + side * x + up * y;
    let w = cfg.pick(0.24, 0.34);
    let sun = on(1.3, 1.3);
    o.push(add(hoop(sun, n, 0.6, w), 0.05));
    for a in round(cfg.choose(8, 0), 0.0) {
        let e = side * a.cos() + up * a.sin();
        o.push(add(Cone(sun + e * 0.95, sun + e * 1.3, 0.18, 0.17), 0.04));
    }
    let moon: Vec<V3> = linspace(-70.0, 70.0, 7).map(|a: f64| { let (s, k) = a.to_radians().sin_cos(); on(1.2 + 0.8 * k, -1.6 + 0.85 * s) }).collect();
    o.push(add(curve(&moon, &[0.17, w + 0.06, 0.17]), 0.05));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (c, n) = drum_face();
    let mut o = sleeve(cfg, 1.0, t.p(3.0, 0.1, 6.8), c - n * 0.95, UP.perp(n), cfg.r_haft(0.45), v(1.0, 0.6, 0.0), ARM);
    let (h, hit) = beater();
    let d = (hit - h).unit();
    let r = cfg.r_haft(0.45);
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.8), h, h - hit, r, v(-1.0, -0.3, 0.0), ARM));
    // beater with a head of fur
    o.push(add(Cone(h - d * 1.5, hit, r, r), 0.05));
    o.push(add(Ellipsoid(hit - d * 0.4, v(0.8, 0.8, 1.35), basis(d, n)), 0.08));
    for z in cfg.choose(vec![-1.2, -0.6, 0.0], vec![-0.9]) {
        o.push(add(hoop(hit + d * z, d, 0.72, cfg.pick(0.24, 0.34)), 0.08));
    }
    o.push(add(Sphere(h - d * 1.6, r + 0.2), 0.05));
    o
}

/// Headband with owl feathers; the fringe before her face is blown aside and shows one eye and a wide grin.
fn head(cfg: &Cfg) -> Vec<Op> {
    let (l, t) = (head_frame(), trunk());
    let mouth = [[-0.72, -1.82, -1.05], [-0.3, -2.1, -1.36], [0.3, -2.1, -1.36], [0.72, -1.82, -1.05]];
    let mut o = woman(cfg, &l, Eyes::Open(0.0, 0.05), [(0.56, 0.2), (0.56, 0.2)], &mouth);
    o.push(sub(l.ell([0.0, -2.12, -1.27], [0.5, 0.32, cfg.pick(0.17, 0.22)]), 0.05));
    o.push(add(l.ell([0.0, 0.6, 0.0], [1.95, 1.8, 2.05]), 0.15));
    let edge = |a: f64, z: f64, r: f64| { let (s, c) = a.to_radians().sin_cos(); [r * s, 0.2 - 1.08 * r * c, z] };
    for (z, r) in [(1.0, 0.44), (1.55, 0.42)] {
        o.push(add(l.tube(&linspace(0.0, 360.0, 33).map(|a| edge(a, z, 2.02)).collect::<Vec<_>>(), &[cfg.pick(r, 0.52)]), 0.08));
    }
    // small mirror on the band
    o.extend(mirror(cfg, l.p(0.0, -2.35, 1.35), l.dir(0.0, -1.0, 0.0), 0.72));
    // cords of the mask, dragged to her right by the turn
    for a in cfg.choose(vec![-92.0, -76.0, -60.0, -44.0, -28.0, -12.0, 60.0, 78.0, 96.0], vec![-88.0, -58.0, -28.0, 75.0]) {
        let len = if a > 0.0 { 3.0 } else { 2.5 };
        let line = [edge(a, 1.0, 2.15), edge(a - 5.0, 0.3, 2.2), edge(a - 13.0, 0.9 - 0.62 * len, 2.25), edge(a - 24.0, 1.0 - 0.95 * len, 2.4)];
        o.push(add(l.tube(&line, &[cfg.pick(0.27, 0.44)]), 0.05));
        o.push(add(l.sphere(line[3], cfg.pick(0.34, 0.5)), 0.04));
    }
    // owl feathers at the back, bent by the wind
    for (a, len) in cfg.choose(vec![(-128.0, 3.6), (-152.0, 4.1), (-178.0, 4.4), (156.0, 4.0)], vec![(-140.0, 3.8), (-178.0, 4.2)]) {
        let q = edge(a, 1.4, 2.0);
        let d = l.dir(q[0] * 0.55, (q[1] - 0.2) * 0.62, 1.55);
        o.extend(feather(cfg, l.p(q[0], q[1], q[2]), d, l.dir(-q[0], 0.2 - q[1], 0.4), len, 0.78, v(-0.6, 0.5, -0.5)));
    }
    // plait that flies out behind her
    let p = [l.p(0.2, 2.0, -0.7), l.p(0.4, 3.4, -1.2), t.p(-0.6, 5.0, 9.6), t.p(-2.2, 6.2, 9.7)];
    o.extend(plait(cfg, &p, UP, 0.85));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = turf(cfg, DIAM, 1844, &[(-8.6, -4.4), (3.6, 9.4), (9.8, 3.0), (-2.6, -9.6)]);
    // ring that her heel has worn into the grass
    ops.push(sub(folk::hoop(at(0.1, -0.1, TURF + 0.25), UP, 2.9, cfg.pick(0.4, 0.45)), 0.2));
    ops.extend(cairn(cfg));
    ops.extend(body(cfg));
    ops.extend(ribbons(cfg));
    ops.extend(bowl(cfg));
    ops.extend(marmot(cfg));
    ops.extend(head(cfg));
    ops.extend(drum(cfg));
    ops.extend(arms(cfg));
    let crown = head_frame().p(0.0, 0.2, 2.35)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
