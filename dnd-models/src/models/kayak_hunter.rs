//! Kayak Hunter (#1784), Medium NPC, 25 mm base: he stands at the edge of the ice, harpoon drawn back, and searches the
//! horizon for a seal through the slits of his wooden visor. The seal is at his feet. It has fallen for his sealskin float.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{circle, fur};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, rod, smax, sub, Cone, Cuboid, Ellipsoid, Func, Op, Prim, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// Height of the ice and of the water over the base top.
const ICE: f64 = 1.6;
const SEA: f64 = 0.4;
/// Direction of the throw, in degrees from the front toward his left.
const TURN: f64 = 40.0;

// ---------------------------------------------------------------- frames

/// The scene seen along the throw: -Y the open water, x > 0 his left.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, TURN), 1.0)
}
/// Trunk from the pelvis up: turned away from the throw and leaning back.
fn trunk() -> Local {
    Local(scene().p(-0.1, 2.5, 10.7), rot(-3.0, -10.0, TURN - 52.0), 1.0)
}
/// Head, looking far out over the water.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.5, 11.35), rot(2.0, -4.0, TURN - 8.0), 1.04)
}
/// The harpoon: a point s mm ahead of the throwing hand, and its direction.
fn harpoon(s: f64) -> V3 {
    let g = scene();
    g.p(-6.0, 6.6, 22.9) + g.dir(0.0, -0.978, -0.2) * s
}
/// The left hand with the coiled line, held out for balance.
fn coil_hand() -> V3 {
    scene().p(3.4, -5.8, 17.0)
}
/// Where the line is tied to the float.
const NECK: V3 = v(-0.55, -8.3, 3.05 + H);

/// Edge of the ice in the scene: y at a place x.
fn edge(x: f64) -> f64 {
    -4.2 + 0.75 * (-4.0 - x).max(0.0) + 0.3 * (1.9 * x).sin() + 0.18 * (4.3 * x + 1.0).sin()
}

// ---------------------------------------------------------------- ice and water

fn ice(cfg: &Cfg) -> Vec<Op> {
    let (big, small) = (Noise2::new(2.8, 1784), Noise2::new(0.8, 1785));
    let fine = cfg.pick(0.06, 0.02);
    let g = scene();
    // rings spread from the seal, the float and the bow
    let from = [(-5.0, -8.0), (1.6, -8.0)];
    let mut o = vec![ground(base_dims(DIAM).2, 2.4, move |x, y| {
        let q = g.1.inv(v(x, y, 0.0));
        let r = from.iter().map(|c| (x - c.0).hypot(y - c.1)).fold(1e3, f64::min);
        let water = SEA + 0.12 * (r * 2.0 * PI / 1.5).cos() + 0.08 * big.at(x, y);
        let mut top = ICE + 0.16 * big.at(x, y) + fine * small.at(x, y);
        // cracks that run in from the edge
        for (x0, lean, len) in [(-3.4, -0.35, 7.0), (4.2, 0.3, 9.0)] {
            let t = q[1] - edge(x0);
            let d = (q[0] - x0 - lean * t - 0.3 * (1.7 * t).sin()).abs();
            if t < len {
                top -= 0.55 * (1.0 - d / 0.38).clamp(0.0, 1.0) * ((len - t) / 3.0).clamp(0.0, 1.0);
            }
        }
        // a worn step, then the open water
        let w = ((q[1] - edge(q[0])) / 0.45 + 0.5).clamp(0.0, 1.0);
        water * (1.0 - w) + top * w
    })];
    // slabs pushed up behind him, and floes
    for (x, y, z, e, m) in [
        (3.4, 9.0, 2.2, v(2.3, 0.62, 2.0), rot(-24.0, 9.0, -14.0)),
        (0.0, 9.9, 1.7, v(1.7, 0.6, 1.5), rot(-30.0, -14.0, 10.0)),
        (6.4, 7.0, 1.7, v(1.6, 0.6, 1.6), rot(-28.0, 12.0, -46.0)),
        (1.9, 7.5, 1.5, v(1.4, 0.55, 1.0), rot(-38.0, -8.0, 16.0)),
    ] {
        o.push(add(Cuboid(g.p(x, y, z), e, 0.16, g.1 * m), 0.08));
    }
    for (x, y, r, turn) in [(-6.6, -8.4, 0.95, 20.0), (8.7, -3.2, 0.8, 50.0)] {
        o.push(add(Cuboid(g.p(x, y, SEA), v(r, r * 0.8, 0.5), 0.15, g.1 * rot(4.0, -5.0, turn)), 0.08));
    }
    o
}

/// Bow of the kayak in the water at the edge: skin over a frame, its ribs showing, deck lines with bone toggles.
fn kayak(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    // x from the tip of the bow toward the cockpit, z over the water
    let k = Local(g.p(1.5, -6.7, SEA), g.1, 1.0);
    let r_max = base_dims(DIAM).2 - 0.2;
    let half = |x: f64| 1.85 * (x.max(0.0) / 9.0).powf(0.62) + 0.3;
    let gun = |x: f64| 1.45 + 1.5 * (-x / 1.7).exp();
    let ridge = |x: f64| 0.75 * (x / 3.0).clamp(0.0, 1.0);
    let skin = cfg.pick(0.1, 0.0);
    let hull = move |p: V3| {
        let q = k.1.inv(p - k.0);
        let (x, y, z) = (q[0], q[1].abs(), q[2]);
        let (w, h) = (half(x), gun(x));
        // the skin is stretched over the ribs
        let rib = skin * (x * 2.0 * PI / 1.5).cos();
        let side = (y - w * (0.66 + 0.34 * (z / h).clamp(0.0, 1.0)) - rib) * 0.88;
        let deck = (z - h - ridge(x) * (1.0 - y / w).clamp(0.0, 1.0)) * 0.85;
        let stem = (0.9 * (1.0 - z / 3.0) - x) * 0.72;
        smax(smax(smax(side, deck, 0.22), stem, 0.25), p[0].hypot(p[1]) - r_max, 0.05).max(-z - 1.0)
    };
    let (lo, hi) = Cuboid(k.p(5.0, 0.0, 1.2), v(5.6, 2.6, 2.4), 0.0, k.1).bbox();
    let mut o = vec![add(Func(hull, lo, hi), 0.06)];
    // the horn of the bow
    o.push(add(curve(&[k.p(1.3, 0.0, 2.2), k.p(0.45, 0.0, 2.95), k.p(-0.35, 0.0, 3.7)], &[0.62, 0.55, cfg.pick(0.42, 0.52)]), 0.2));
    let r = cfg.pick(0.26, 0.42);
    for s in [-1.0, 1.0] {
        // gunwales
        let line: Vec<V3> = linspace(0.7, 7.7, 14).map(|x| k.p(x, s * (half(x) - 0.08), gun(x) - 0.05)).collect();
        o.push(add(Tube::new(&line, &vec![r; line.len()], true), 0.06));
    }
    let deck = |x: f64, t: f64| k.p(x, t * half(x), gun(x) + ridge(x) * (1.0 - t.abs()) + 0.1);
    // seam along the ridge
    if !cfg.fdm {
        for x in linspace(2.0, 7.6, 14) {
            o.push(sub(rod(deck(x, -0.12), deck(x + 0.14, 0.12), 0.09), 0.03));
        }
    }
    for x in [3.6, 6.7] {
        let line: Vec<V3> = linspace(-1.0, 1.0, 9).map(|t| deck(x, t)).collect();
        o.push(add(Tube::new(&line, &[cfg.pick(0.3, 0.42); 9], true), 0.05));
        let c = deck(x, -0.45);
        o.push(add(Ellipsoid(c, v(0.62, 0.42, 0.42), k.1), 0.05));
    }
    o
}

/// The paddle on the ice, ready for the way home.
fn paddle(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let (a, b) = (g.p(8.6, -1.8, ICE + 0.35), g.p(5.6, 5.6, ICE + 0.4));
    let d = (b - a).unit();
    let mut o = vec![add(rod(a, b, cfg.r_haft(0.45)), 0.1)];
    for c in [a + d * 0.9, b - d * 0.9] {
        o.push(add(Ellipsoid(c, v(0.9, cfg.pick(0.42, 0.5), 2.0), basis(d, UP)), 0.1));
    }
    o
}

// ---------------------------------------------------------------- the seal and the float

/// The float: a whole sealskin blown up and tied off, stubs of the flippers included.
fn float(cfg: &Cfg) -> Vec<Op> {
    let w = |x: f64, y: f64, z: f64| at(x, y, z);
    let body = [w(-1.35, -8.4, 3.75), NECK, w(1.1, -8.05, 1.85), w(3.0, -7.65, 1.65), w(4.7, -7.15, 2.0), w(5.5, -6.9, 2.35)];
    let mut o = vec![
        add(curve(&body, &[0.62, 0.55, 1.5, 1.6, 0.95, 0.5]), 0.08),
        // the knot of its neck, and the wooden plug
        add(Sphere(body[0], 0.72), 0.12),
        add(hoop(NECK, body[0] - body[2], 0.62, cfg.pick(0.32, 0.45)), 0.05),
        add(hoop(body[4], body[5] - body[4], 0.9, cfg.pick(0.28, 0.42)), 0.05),
    ];
    for s in [-1.0, 1.0] {
        // stubs of the fore flippers, tied with cord; the hind ones as two flaps
        let q = w(1.55, -8.0 + s * 1.2, 2.1);
        let e = q + v(0.35, s * 0.85, 0.35);
        o.push(add(Cone(q, e, 0.62, cfg.pick(0.42, 0.52)), 0.15));
        o.push(add(hoop(mix(q, e, 0.62), e - q, 0.5, cfg.pick(0.22, 0.32)), 0.04));
        o.push(add(Ellipsoid(body[5] + v(0.55, 0.2 + s * 0.45, 0.35), v(0.95, 0.5, cfg.pick(0.36, 0.5)), rot(0.0, -32.0, 18.0 + s * 24.0)), 0.12));
    }
    if !cfg.fdm {
        // seam over its back
        let back = [w(0.3, -8.2, 3.12), w(1.1, -8.05, 3.38), w(2.05, -7.85, 3.33), w(3.0, -7.65, 3.27), w(3.9, -7.4, 3.17)];
        for p in spline(&back, 4).iter().step_by(2) {
            o.push(sub(rod(*p + v(-0.12, -0.24, 0.0), *p + v(0.12, 0.24, 0.0), 0.1), 0.03));
        }
    }
    o
}

/// The seal, eyes shut, nose to nose with the float and a flipper round it.
fn seal(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(-4.0, -8.35, 3.5), rot(-10.0, 0.0, 86.0), 0.98);
    let mut o = vec![
        add(l.ell([0.0, 0.1, 0.1], [1.4, 1.5, 1.28]), 0.1),
        add(Cone(l.p(0.0, 0.6, -0.35), at(-5.8, -7.7, -0.4), 1.2, 1.85), 0.5),
        // its back, awash
        add(Ellipsoid(at(-7.2, -6.2, 0.1), v(2.3, 1.45, 1.25), rot(0.0, 0.0, 131.0)), 0.4),
        add(l.sphere([0.0, -1.1, -0.68], 0.48), 0.25),
        add(l.ell([0.0, -1.35, 0.05], [0.42, 0.62, 0.36]), 0.25),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 0.4, -1.4, -0.28], [0.55, 0.55, 0.45]), 0.1));
    }
    o.push(add(l.ell([0.0, -1.86, 0.06], [0.34, 0.24, 0.24]), 0.05));
    let skin = |x: f64, z: f64| [x, 0.1 - 1.5 * (1.0 - (x / 1.4).powi(2) - ((z - 0.1) / 1.28).powi(2)).max(0.0).sqrt(), z];
    for s in [-1.0, 1.0] {
        // eyes shut in bliss
        let lid: Vec<[f64; 3]> = [(0.42, 0.32), (0.55, 0.55), (0.76, 0.62), (0.95, 0.5), (1.06, 0.26)].iter().map(|&(x, z)| skin(s * x, z)).collect();
        o.push(sub(l.tube(&lid, &[cfg.pick(0.13, 0.19)]), 0.04));
        if !cfg.fdm {
            // roots of the whiskers
            for (x, z) in [(0.45, -0.15), (0.7, -0.2), (0.55, -0.42), (0.8, -0.42)] {
                o.push(sub(l.sphere([s * x, -1.4 - 0.55 * (1.0 - ((x - 0.4) / 0.56f64).powi(2)).max(0.0).sqrt(), z], 0.1), 0.02));
            }
        }
    }
    // the flipper on the float's shoulder, nearer to the viewer
    let arm = [at(-4.6, -9.3, 0.9), at(-2.9, -10.0, 1.6), at(-1.2, -9.95, 2.5), at(0.5, -9.1, 2.7)];
    for (dz, r) in [(-0.32, 0.5), (0.0, 0.58), (0.32, 0.5)] {
        let p: Vec<V3> = arm.iter().enumerate().map(|(i, &q)| q + UP * (dz * [0.6, 1.0, 1.2, 1.5][i])).collect();
        o.push(add(curve(&p, &[r * 1.2, r, r, cfg.pick(0.36, 0.5)]), 0.16));
    }
    o
}

// ---------------------------------------------------------------- the hunter

fn legs(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let mut o = Vec::new();
    for (s, foot, turn) in [(-1.0, [-2.0, 5.6], -50.0), (1.0, [1.3, -0.6], 4.0)] {
        let fwd = g.1 * rot(0.0, 0.0, turn) * v(0.0, -1.0, 0.0);
        let hip = g.p(1.35 * s, 2.5 - 0.35 * s, 10.3);
        let (k, a) = two_bone(hip, g.p(foot[0], foot[1], ICE + 1.05), 4.35, 4.2, fwd + g.dir(0.3 * s, 0.0, 0.0));
        o.push(add(union![0.4; Cone(hip, k, 1.75, 1.35), Cone(k, a, 1.3, 1.05)], 0.3));
        let d = (a - k).unit();
        o.extend(shoe(a, fwd, 1.08));
        // sealskin boots with a drawstring at the ankle and a band of pale skin
        let top = k + d * 1.3;
        o.push(add(union![0.4; Cone(top, a, 1.42, 1.2), Ellipsoid(a - UP * 0.1, v(1.25, 1.3, 1.1), M3::ID)], 0.12));
        let (p, x) = circle(top, basis(d * -1.0, fwd), 1.32, 1.32);
        o.extend(fur(cfg, &p, &x, 0.5, 0.8, d * 0.8, 40 + u64::from(s > 0.0)));
        o.push(add(hoop(mix(top, a, 0.88), d, 1.26, cfg.pick(0.26, 0.38)), 0.05));
        if !cfg.fdm {
            let shin = top + d * 1.3;
            for t in [0.0, 0.7] {
                o.push(sub(hoop(shin + d * t, d, 1.42 - 0.07 * t, 0.12), 0.04));
            }
        }
    }
    o
}

/// The gutskin parka: strips sewn round the body, each seam a raised welt.
fn parka(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let g = Gown {
        rows: vec![
            [-3.0, 3.9, 3.4, 0.0, 0.1],
            [-1.2, 3.55, 3.05, 0.0, 0.1],
            [1.2, 3.0, 2.5, 0.0, 0.0],
            [3.4, 3.1, 2.5, 0.0, 0.0],
            [5.7, 3.2, 2.4, 0.0, 0.05],
            [7.4, 2.75, 2.0, 0.0, 0.15],
            [8.7, 1.65, 1.5, 0.0, 0.1],
        ],
        folds: |a: f64, z: f64| {
            0.2 * (6.0 * a + 0.7 * (2.0 * a).sin()).cos() * ((0.6 - z) / 3.0).clamp(0.0, 1.0)
                + 0.12 * (4.0 * a + 1.3 * z).cos() * ((z - 1.6) / 1.5).clamp(0.0, 1.0) * ((7.0 - z) / 2.0).clamp(0.0, 1.0)
        },
        frame: t,
    };
    let mut trim = Vec::new();
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(0.0, 360.0, 41).map(|a| g.on(a, -2.75, -0.1)).unzip();
    trim.extend(fur(cfg, &p, &x, 0.52, 0.95, UP * -0.8, 5));
    let welt = cfg.pick(0.2, 0.32);
    for (i, z) in cfg.choose(vec![-1.35, -0.2, 2.35, 3.5, 4.65, 5.8], vec![-0.7, 2.7, 4.4, 6.0]).into_iter().enumerate() {
        trim.push(add(g.band(0.0, 360.0, z, -0.02, welt), 0.12));
        if !cfg.fdm {
            // stitches across the welt
            for k in 0..30 {
                let a = 12.0 * k as f64 + 5.0 * (i % 2) as f64;
                trim.push(sub(rod(g.on(a, z - 0.2, 0.18).0, g.on(a + 2.5, z + 0.2, 0.18).0, 0.08), 0.02));
            }
        }
    }
    // belt with a bone buckle, and the knife in its sheath on his left hip
    for z in [0.85, 1.35] {
        trim.push(add(g.band(0.0, 360.0, z, 0.1, cfg.pick(0.38, 0.48)), 0.12));
    }
    trim.push(add(Sphere(g.on(-4.0, 1.1, 0.4).0, 0.68), 0.08));
    let (c, n) = g.on(52.0, 0.9, 0.55);
    let e = g.on(60.0, -2.6, 0.75).0;
    let m = basis(e - c, n);
    trim.push(add(union![0.3; Cuboid(mix(c, e, 0.4), v(0.72, 0.48, 1.6), 0.28, m), Cone(mix(c, e, 0.7), e, 0.6, 0.5)], 0.08));
    trim.push(add(Cone(c, c - m.0[2] * 1.7, 0.42, 0.5), 0.06));
    trim.push(add(Cuboid(c, v(0.85, 0.6, 0.2), 0.12, m), 0.05));
    // shoulders, neck
    let l = head_frame();
    let mut o = vec![
        add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.4, -1.3), 1.55, 1.75), 0.4),
        add(t.cone([-2.5, 0.1, 7.0], [2.5, 0.1, 7.0], 1.45, 1.45), 0.5),
        add(g, 0.25),
    ];
    o.extend(trim);
    o
}

/// Sleeve, cuff and bare hand round `axis` at c, the shaft or bundle rh thick. Fingers over the far side.
fn arm(cfg: &Cfg, s: f64, c: V3, axis: V3, rh: f64, pole: V3) -> Vec<Op> {
    let sh = trunk().p(s * 3.0, 0.1, 6.9);
    let mut f = (c - sh).unit();
    let (mut e, mut w, mut out) = (c, c, c);
    for _ in 0..4 {
        f = f.perp(axis);
        out = axis.cross(f);
        (e, w) = two_bone(sh, c - f * 1.2 + out * (rh + 0.3), 4.5, 4.2, pole);
        f = (w - e).unit();
    }
    let (u, d) = ((e - sh).unit(), (w - e).unit());
    let cuff = w - d * 0.7;
    let mut o = vec![add(union![0.4; Sphere(sh, 1.7), Cone(sh, e, 1.6, 1.42), Cone(e, cuff, 1.42, 1.15)], 0.4)];
    // strips of gut round the sleeve as on the body
    for (a, b, t, r) in cfg.choose(
        vec![(sh, e, 0.35, 1.55), (sh, e, 0.65, 1.5), (e, cuff, 0.3, 1.36), (e, cuff, 0.6, 1.27)],
        vec![(sh, e, 0.5, 1.5), (e, cuff, 0.45, 1.28)],
    ) {
        o.push(add(hoop(mix(a, b, t), b - a, r, cfg.pick(0.2, 0.32)), 0.12));
    }
    // creases on the inner side of the elbow
    for (p, a, r) in [(mix(sh, e, 0.82), (u + d * 0.5).unit(), 1.68), (mix(e, w, 0.15), (d + u * 0.5).unit(), 1.62)] {
        o.push(sub(hoop(p + (mix(sh, w, 0.5) - e).unit() * 0.13, a, r, 0.18), 0.25));
    }
    let (p, x) = circle(cuff, basis(d, UP + v(0.1, 0.2, 0.0)), 1.12, 1.12);
    o.extend(fur(cfg, &p, &x, 0.48, 0.7, d * -0.35, if s > 0.0 { 23 } else { 21 }));
    o.push(add(Cone(cuff, w, 0.72, 0.6), 0.1));
    o.push(add(Cone(w, c + out * (rh + 0.4) - f.perp(axis) * 0.2, 0.6, 0.55), 0.2));
    o.extend(grip(cfg, c, axis, out, rh, 1.08, s));
    o
}

/// Harpoon with a loose head, the line that runs from it to the coil in his left hand, and on to the float.
fn weapon(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let d = (harpoon(1.0) - harpoon(0.0)).unit();
    let up = UP.perp(d);
    let r = cfg.r_haft(0.47);
    let mut o = vec![
        add(rod(harpoon(-3.4), harpoon(12.0), r), 0.05),
        add(Cone(harpoon(-3.4), harpoon(-2.5), 0.62, r), 0.05),
        // bone foreshaft in a lashed socket
        add(Cone(harpoon(11.4), harpoon(14.2), 0.66, 0.48), 0.05),
        add(Ellipsoid(harpoon(15.1), v(cfg.pick(0.42, 0.52), 0.86, 1.95), basis(d, up)), 0.08),
        // barb
        add(Cone(harpoon(14.9) - up * 0.4, harpoon(13.6) - up * 1.05, 0.48, cfg.pick(0.32, 0.48)), 0.08),
        // finger rest
        add(Cone(harpoon(1.9), harpoon(2.1) - up * 0.95, 0.42, cfg.pick(0.38, 0.5)), 0.08),
    ];
    for s in cfg.choose(vec![10.6, 11.1, 11.6], vec![11.1]) {
        o.push(add(hoop(harpoon(s), d, 0.58, cfg.pick(0.24, 0.36)), 0.04));
    }
    let t = cfg.pick(0.45, 0.55);
    // along the shaft, then in a slack bow to the hand
    let side = d.cross(up) * -0.35 - up * 0.45;
    let c = coil_hand();
    let lead = [harpoon(14.4) - up * 0.4, harpoon(13.0) + side * 1.1, harpoon(11.0) + side * 1.2, harpoon(9.4) + side, g.p(-3.6, -4.2, 18.6), g.p(-0.6, -5.7, 16.8), g.p(1.9, -6.0, 16.6), c];
    o.push(add(curve(&lead, &[t]), 0.08));
    // coils hanging from the fist
    let (across, away) = (g.dir(1.0, 0.0, 0.0), g.dir(0.0, -1.0, 0.0));
    for (w, h, dy, tilt) in cfg.choose(vec![(1.5, 1.95, -0.42, 0.1), (1.75, 2.25, 0.0, -0.12), (1.45, 2.05, 0.42, 0.2)], vec![(1.6, 2.1, -0.4, 0.1), (1.7, 2.25, 0.4, -0.1)]) {
        let p: Vec<V3> = linspace(0.0, 2.0 * PI, 25)
            .map(|a| {
                let (s, k) = a.sin_cos();
                c + across * (w * s) - UP * (h * (1.0 - k)) + away * ((dy + tilt * s) * (1.0 + 0.5 * (1.0 - k)) * 0.8)
            })
            .collect();
        o.push(add(Tube::new(&p, &[t; 25], true), 0.06));
    }
    // down to the float
    let low = c - UP * 4.3;
    o.push(add(curve(&[low, low + v(-1.0, -1.7, -2.6), mix(low, NECK, 0.55) - UP * 1.6, NECK + v(0.5, 0.3, 1.0), NECK + UP * 0.45], &[t]), 0.12));
    o
}

/// Hood up, fur round the face, the wooden visor with its slits, and the tip of his tongue between his teeth.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mut o = face(cfg, &l, Mouth::Grit, (0.0, 0.0), (0.4, 0.5), 0.0);
    o.push(add(l.ell([0.33, -2.22, -1.36], [cfg.pick(0.27, 0.42), 0.42, cfg.pick(0.22, 0.38)]), 0.05));
    // thin moustache, a tuft on the chin
    for s in [-1.0, 1.0] {
        o.push(add(l.tube(&[[s * 0.2, -2.3, -0.88], [s * 0.75, -2.15, -0.98], [s * 1.15, -1.8, -1.5]], &[cfg.pick(0.24, 0.42), cfg.pick(0.26, 0.44), cfg.pick(0.18, 0.4)]), 0.06));
    }
    for x in cfg.choose(vec![-0.32, 0.0, 0.32], vec![0.0]) {
        o.push(add(l.tube(&[[x, -1.75, -1.85], [x, -2.05, -2.35], [x * 0.5, -2.0, -2.85]], &[cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5), cfg.pick(0.22, 0.46)]), 0.1));
    }
    // fringe
    for (i, x) in linspace(-1.25, 1.25, cfg.choose(8, 5)).enumerate() {
        let r = cfg.pick(0.32, 0.5);
        let y = -(1.0 - (x / 2.1).powi(2)).sqrt();
        o.push(add(l.tube(&[[x * 0.9, 0.9 * y, 2.2], [x, 1.8 * y, 1.75], [x * 1.04, 2.22 * y, 0.85 + 0.16 * (i % 2) as f64]], &[r, r, r * 0.85]), 0.06));
    }
    // the visor: one bent piece of wood, cut out over the nose
    let (rx, ry) = (2.02, 2.5);
    let wood = move |p: V3| {
        let q = l.1.inv(p - l.0) / l.2;
        let around = ((q[0] / rx).hypot(q[1] / ry) - 1.0) * rx;
        let low = -0.52 + 0.5 * (-(q[0] / 0.48).powi(2)).exp();
        smax(smax(around, (q[2] - 0.72).max(low - q[2]), 0.16), q[1] + 0.3, 0.1) * 0.85 * l.2
    };
    let e = l.1.extent(v(2.3, 1.5, 0.9) * l.2);
    let c = l.p(0.0, -1.4, 0.1);
    o.push(add(Func(wood, c - e, c + e), 0.03));
    let front = |x: f64, z: f64| [x, -ry * (1.0 - (x / rx).powi(2)).sqrt(), z];
    for s in [-1.0, 1.0] {
        let slit: Vec<[f64; 3]> = linspace(0.3, 1.32, 6).map(|x| front(s * x, 0.13)).collect();
        o.push(sub(l.tube(&slit, &[cfg.pick(0.15, 0.2)]), 0.03));
        if !cfg.fdm {
            // carved brow line
            let line: Vec<[f64; 3]> = linspace(0.2, 1.55, 7).map(|x| front(s * x, 0.47)).collect();
            o.push(sub(l.tube(&line, &[0.08]), 0.03));
        }
    }
    // hood, a little peaked behind, open in front of the ears
    let bag = union![0.8; l.ell([0.0, 0.55, 0.35], [2.6, 2.5, 2.65]), l.sphere([0.0, 1.5, 2.1], 1.1), l.ell([0.0, 0.9, -1.8], [2.2, 1.9, 1.5])];
    let (lo, hi) = bag.bbox();
    o.push(add(Func(move |p: V3| smax(bag.at(p), (l.0 + l.1 * v(0.0, -0.95 * l.2, 0.0) - p).dot(l.1.0[1]), 0.3), lo, hi), 0.12));
    let m = l.1 * M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    let (p, x) = circle(l.p(0.0, -0.95, 0.05), m, 2.4 * l.2, 2.62 * l.2);
    o.extend(fur(cfg, &p, &x, 0.52, 0.95, l.dir(0.0, -1.0, 0.0) * 0.4, 13));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = ice(cfg);
    ops.extend(kayak(cfg));
    ops.extend(paddle(cfg));
    ops.extend(float(cfg));
    ops.extend(seal(cfg));
    ops.extend(legs(cfg));
    ops.extend(parka(cfg));
    ops.extend(head(cfg));
    let g = scene();
    let d = (harpoon(1.0) - harpoon(0.0)).unit();
    ops.extend(weapon(cfg));
    ops.extend(arm(cfg, -1.0, harpoon(0.0), d, cfg.r_haft(0.47), g.dir(-0.8, 0.45, -0.5)));
    ops.extend(arm(cfg, 1.0, coil_hand(), g.dir(-1.0, 0.0, 0.0), cfg.pick(0.62, 0.7), g.dir(0.7, 0.2, -0.7)));
    let crown = head_frame().p(0.0, 1.0, 3.2)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
