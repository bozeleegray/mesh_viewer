//! Ice Shaman (#1783), human, Medium NPC, 25 mm base: she sings to the drum, and the breath freezes on its way down, sets four
//! paws on the snow and turns its head to see who called.
use crate::bases::base_dims;
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{boot_leg, circle, coat, fur, sleeve, woman, Eyes};
use crate::kits::deer::tine;
use crate::kits::folk::*;
use crate::kits::steppe_folk::frame_drum;
use crate::kits::temple_folk::smoke;
use crate::kits::wolf::long_bone;
use crate::noise::Noise2;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Sphere, Tube};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.75;
const SIDES: [f64; 2] = [-1.0, 1.0];

// ---------------------------------------------------------------- frames

/// Trunk from the pelvis up, thrown back a little.
fn trunk() -> Local {
    Local(at(1.0, 1.7, 9.9), rot(-4.0, 3.0, 0.0), 1.0)
}
/// Turned to the bear, chin down.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.45, 11.3), rot(0.0, 0.0, -24.0) * rot(9.0, -3.0, 0.0), 1.0)
}
/// The drum: middle of its skin, and the way the skin faces.
fn drum_face() -> (V3, V3) {
    (at(7.0, -3.9, 20.4), v(-0.42, -0.87, 0.18).unit())
}
/// The beater, drawn back: her hand on it, and the way it points.
fn beater() -> (V3, V3) {
    (at(-6.1, 0.0, 20.0), v(-0.32, 0.16, 0.93).unit())
}
/// The bear on the snow, looking along -y of this frame.
fn bear_frame() -> Local {
    Local(at(-4.3, -6.4, SNOW - 0.1), rot(0.0, 0.0, 58.0), 1.0)
}

// ---------------------------------------------------------------- base

/// Wind-packed snow, trodden down in a ring where she dances.
fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1783), Noise2::new(0.8, 1784));
    let fine = cfg.pick(0.07, 0.03);
    ground(base_dims(DIAM).2, 1.6, move |x, y| {
        let d = ((x - 1.0).hypot(y - 1.0) - 3.6) / 1.5;
        SNOW + 0.24 * big.at(x, y) + fine * small.at(x, y) - 0.3 * (-d * d).exp()
    })
}

/// Pole with three carved faces: raven, bear, walrus.
fn pole(cfg: &Cfg) -> Vec<Op> {
    let l = Local(at(6.9, 5.9, SNOW - 0.3), rot(0.0, 0.0, -14.0) * rot(-2.0, 2.0, 0.0), 1.0);
    let mut o = vec![add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 14.6], 1.5, 1.3, 0.2), 0.05)];
    o.push(add(l.ell([0.0, 0.0, 0.4], [2.3, 2.2, 0.7]), 0.4)); // snow blown against it
    let groove = cfg.pick(0.2, 0.26);
    for z in [4.9, 9.6] {
        o.push(sub(hoop(l.p(0.0, 0.0, z), l.dir(0.0, 0.0, 1.0), 1.45, groove), 0.06));
    }
    for (i, z) in [2.7, 7.3, 12.0].into_iter().enumerate() {
        for s in SIDES {
            // round eyes under a heavy brow
            o.push(add(hoop(l.p(0.62 * s, -1.28, z + 0.75), l.dir(0.35 * s, -1.0, 0.0), 0.42, cfg.pick(0.22, 0.32)), 0.04));
            o.push(add(l.sphere([0.62 * s, -1.25, z + 0.75], cfg.pick(0.24, 0.3)), 0.03));
            o.push(add(l.tube(&[[0.1 * s, -1.5, z + 1.15], [0.75 * s, -1.4, z + 1.5], [1.35 * s, -0.75, z + 1.2]], &[cfg.pick(0.28, 0.4)]), 0.08));
            match i {
                0 => {
                    // tusks
                    o.push(add(l.tube(&[[0.42 * s, -1.6, z - 0.3], [0.5 * s, -1.85, z - 1.1], [0.45 * s, -1.65, z - 2.0]], &[0.36, 0.34, cfg.pick(0.25, 0.42)]), 0.05));
                }
                1 => o.push(add(l.ell([1.15 * s, 0.0, z + 1.9], [0.6, 0.45, 0.6]), 0.1)), // round ears
                _ => {
                    // wings folded forward along the pole
                    o.push(add(l.ell_r([1.35 * s, -0.2, z - 0.7], [0.4, 0.95, 1.7], rot(8.0, 0.0, 0.0)), 0.06));
                    if !cfg.fdm {
                        for k in 0..3 {
                            let y = -0.65 + 0.45 * k as f64;
                            o.push(sub(l.cone([1.75 * s, y, z - 0.2], [1.68 * s, y + 0.1, z - 1.9], 0.1, 0.1), 0.04));
                        }
                    }
                }
            }
        }
        match i {
            0 => o.push(add(union![0.2; l.ell([-0.4, -1.45, z - 0.1], [0.55, 0.5, 0.45]), l.ell([0.4, -1.45, z - 0.1], [0.55, 0.5, 0.45])], 0.08)),
            1 => {
                o.push(add(l.ell([0.0, -1.55, z - 0.15], [0.75, 0.75, 0.62]), 0.12));
                o.push(add(l.ell([0.0, -2.2, z + 0.05], [0.36, 0.28, 0.28]), 0.04));
                o.push(sub(l.tube(&[[-0.7, -1.75, z - 0.75], [0.0, -2.1, z - 0.5], [0.7, -1.75, z - 0.75]], &[cfg.pick(0.12, 0.17)]), 0.04));
            }
            _ => {
                o.push(add(l.cone([0.0, -1.1, z + 0.2], [0.0, -3.0, z - 0.25], 0.62, cfg.pick(0.32, 0.46)), 0.1));
                o.push(add(l.ell([0.0, -2.95, z - 0.55], [0.32, 0.35, 0.36]), 0.08)); // hooked tip
            }
        }
    }
    // cap of snow, and a cord with bones round the neck of the raven
    o.push(add(l.ell([0.1, 0.1, 14.6], [1.5, 1.45, 0.65]), 0.2));
    o
}

/// What the last ceremony left: long bones, and ribs that stand in the snow.
fn bones(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    long_bone(cfg, &mut o, at(4.7, -8.6, SNOW + 0.3), at(8.6, -6.2, SNOW + 0.35), cfg.pick(0.45, 0.55));
    long_bone(cfg, &mut o, at(6.0, -6.0, SNOW + 0.3), at(7.4, -9.0, SNOW + 0.75), cfg.pick(0.42, 0.52));
    for (i, x) in cfg.choose(vec![-6.8, -5.2, -3.6], vec![-6.6, -4.2]).into_iter().enumerate() {
        let (a, h) = (at(x, 7.6 - 0.35 * i as f64, SNOW - 0.4), 4.2 - 0.6 * i as f64);
        o.push(add(curve(&[a, a + v(0.1, 0.75, 0.55 * h), a + v(0.2, 0.2, 0.9 * h), a + v(0.2, -0.9, 1.1 * h)], &[0.5, 0.46, 0.4, cfg.pick(0.26, 0.46)]), 0.12));
    }
    o
}

// ---------------------------------------------------------------- breath

/// From her mouth out, down and round into the back of the bear.
fn breath(cfg: &Cfg) -> Vec<Op> {
    let (l, b) = (head_frame(), bear_frame());
    let line = [
        l.p(0.0, -1.9, -1.45),
        l.p(0.0, -3.6, -1.9),
        at(-3.9, -6.6, 16.6),
        at(-7.3, -6.7, 13.2),
        at(-8.7, -4.4, 9.4),
        at(-8.3, -3.9, 6.2),
        b.p(0.0, 1.9, 3.5),
    ];
    let mut o = smoke(cfg, &line, &[0.42, 0.62, 0.85, 1.05, 1.2, 1.35, 1.6]);
    // wisps that leave the stream; they curl back so that nothing ends in a needle
    for (i, k) in cfg.choose(vec![2, 3, 4, 5], vec![3, 5]).into_iter().enumerate() {
        let (p, d) = (line[k], (line[k + 1] - line[k - 1]).unit());
        let out = v(p[0] + 4.5, p[1] + 4.0, 0.0).perp(d).unit() * if i % 2 == 0 { 0.8 } else { -0.7 };
        o.push(add(curve(&[p, p + out * 1.3 + d * 0.9, p + out * 2.0 + d * 0.1, p + out * 1.5 - d * 0.6], &[0.6, 0.5, 0.42, cfg.pick(0.3, 0.5)]), 0.2));
    }
    o
}

/// Small white bear: sharp in front, still smoke behind.
fn bear(cfg: &Cfg) -> Vec<Op> {
    let l = bear_frame();
    let mut o = vec![
        add(union![0.9; l.ell([0.0, 0.7, 3.1], [1.55, 2.0, 1.5]), l.ell([0.0, -1.1, 3.3], [1.5, 1.4, 1.55]), l.cone([0.0, -1.7, 3.6], [0.0, -2.9, 4.4], 1.2, 0.95)], 0.2),
    ];
    for s in SIDES {
        let dy = if s > 0.0 { -0.7 } else { 0.3 };
        o.push(add(union![0.3; l.cone([s * 0.95, -1.3, 2.9], [s * 1.0, -1.3 + dy, 0.75], 0.95, 0.72), l.ell([s * 1.0, -1.75 + dy, 0.5], [0.78, 1.0, 0.5])], 0.2));
        // hind legs run out into drifting curls
        o.push(add(l.cone([s * 0.95, 1.5, 2.6], [s * 1.05, 1.7, 0.6], 1.05, 0.85), 0.3));
        o.push(add(l.tube(&[[s * 1.05, 1.6, 0.6], [s * 1.5, 2.9, 0.6], [s * 1.2, 3.8, 1.2], [s * 0.7, 3.4, 1.8]], &[0.8, 0.65, 0.55, cfg.pick(0.38, 0.5)]), 0.25));
        if !cfg.fdm {
            for x in [-0.25, 0.25] {
                o.push(sub(l.cone([s + x, -2.85 + dy, 0.45], [s + x, -2.2 + dy, 0.9], 0.1, 0.1), 0.04));
            }
        }
    }
    // the head turns back and up to her
    let h = Local(l.p(0.1, -3.2, 4.75), l.r * rot(0.0, 0.0, 42.0) * rot(-22.0, 0.0, 0.0), 1.0);
    o.push(add(h.ell([0.0, 0.0, 0.0], [1.05, 1.15, 0.95]), 0.3));
    o.push(add(h.cone([0.0, -0.7, -0.15], [0.0, -1.85, -0.3], 0.62, 0.46), 0.15));
    o.push(add(h.ell([0.0, -2.25, -0.12], [0.34, 0.27, 0.26]), 0.05));
    o.push(sub(h.tube(&[[-0.5, -1.2, -0.5], [-0.28, -2.15, -0.55], [0.28, -2.15, -0.55], [0.5, -1.2, -0.5]], &[cfg.pick(0.1, 0.15)]), 0.03));
    for s in SIDES {
        o.push(add(h.ell([s * 0.8, 0.45, 0.75], [0.42, cfg.pick(0.32, 0.42), 0.42]), 0.08));
        o.push(add(h.sphere([s * 0.45, -0.92, 0.32], cfg.pick(0.22, 0.3)), 0.03));
    }
    o
}

// ---------------------------------------------------------------- the shaman

/// Strands of a fringe that hang from the points `p`, leaning out along `out`.
fn fringe(cfg: &Cfg, p: &[(V3, V3)], len: f64) -> Vec<Op> {
    let r = cfg.pick(0.3, 0.46);
    p.iter()
        .enumerate()
        .map(|(i, &(a, n))| {
            let l = len * (1.0 + 0.16 * (2.3 * i as f64).sin());
            add(curve(&[a - n * 0.1, a - UP * (0.5 * l) + n * 0.12, a - UP * l + n * (0.25 + 0.12 * (1.7 * i as f64).sin())], &[r, r, 0.9 * r]), 0.05)
        })
        .collect()
}

/// Charm of bone on a cord: a tooth (0), a small ring (1) or a carved fish (2), its cord from a down.
fn charm(cfg: &Cfg, a: V3, n: V3, len: f64, kind: usize) -> Vec<Op> {
    let t = cfg.pick(0.27, 0.42);
    let b = a - UP * len + n * 0.1;
    let mut o = vec![add(Cone(a, b, t, t), 0.05)];
    match kind {
        0 => o.push(add(curve(&[b, b - UP * 0.8, b - UP * 1.5 + n * 0.35], &[0.42, 0.4, cfg.pick(0.24, 0.42)]), 0.05)),
        1 => o.push(add(hoop(b - UP * 0.5, n, 0.55, cfg.pick(0.28, 0.4)), 0.05)),
        _ => {
            o.push(add(Ellipsoid(b - UP * 0.75, v(0.5, cfg.pick(0.3, 0.42), 0.85), basis(UP, n)), 0.05));
            o.push(add(Ellipsoid(b - UP * 1.65, v(0.5, cfg.pick(0.28, 0.42), 0.35), basis(UP, n)), 0.06));
        }
    }
    o
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let (t, l) = (trunk(), head_frame());
    let mut o = Vec::new();
    // she stamps: the left foot carries her, the right one comes down on the beat
    o.extend(boot_leg(cfg, t.p(1.4, 0.2, -0.4), at(2.4, 2.1, SNOW + 1.22), v(0.35, -1.0, 0.0), v(0.3, -1.0, 0.0), 11));
    o.extend(boot_leg(cfg, t.p(-1.4, 0.2, -0.4), at(-0.7, -1.7, SNOW + 2.7), v(-0.2, -1.0, 0.0), v(-0.35, -1.0, 0.3), 12));
    let g = coat(t, -4.6, 1.25, 0.05);
    let mut trim = Vec::new();
    // hem: a painted band between two cords, then the fringe
    for z in [-4.2, -2.9] {
        trim.push(add(g.band(0.0, 360.0, z, 0.02, cfg.pick(0.33, 0.46)), 0.07));
    }
    if !cfg.fdm {
        let zig: Vec<(f64, f64)> = (0..=48).map(|i| (7.5 * i as f64, if i % 2 == 0 { -3.9 } else { -3.2 })).collect();
        trim.push(add(Tube::new(&g.line(&zig, 0.0), &[0.2; 49], true), 0.04));
    }
    let n = cfg.choose(34, 18);
    let hem: Vec<(V3, V3)> = (0..n).map(|i| g.on(360.0 * i as f64 / n as f64, -4.35, -0.02)).collect();
    trim.extend(fringe(cfg, &hem, 1.6));
    // yoke with its own fringe over the breast and the back
    let yoke: Vec<(V3, V3)> = linspace(-178.0, 178.0, cfg.choose(26, 14)).map(|a| g.on(a, 5.0 - 0.5 * (a.to_radians()).cos(), 0.12)).collect();
    trim.push(add(curve(&yoke.iter().map(|p| p.0).collect::<Vec<_>>(), &[cfg.pick(0.34, 0.46)]), 0.07));
    trim.extend(fringe(cfg, &yoke, 1.3));
    // belt with charms
    trim.push(add(g.band(0.0, 360.0, 1.2, 0.12, cfg.pick(0.46, 0.55)), 0.1));
    for (i, a) in cfg.choose(vec![-78.0, -44.0, -14.0, 16.0, 46.0, 80.0], vec![-60.0, 0.0, 60.0]).into_iter().enumerate() {
        let (p, n) = g.on(a, 1.0, 0.5);
        trim.extend(charm(cfg, p, n, 0.9 + 0.5 * (i % 2) as f64, i % 3));
    }
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.45, -1.2), 1.45, 1.25), 0.4));
    o.push(add(t.cone([-2.6, 0.1, 6.9], [2.6, 0.1, 6.9], 1.5, 1.5), 0.5));
    for s in SIDES {
        o.push(add(t.ell([s * 1.25, -1.75, 4.5], [1.35, 1.05, 1.2]), 0.5));
    }
    o.push(add(g, 0.2));
    o.extend(trim);
    let (p, x) = circle(t.p(0.0, 0.15, 8.45), t.r, 1.95, 1.85);
    o.extend(fur(cfg, &p, &x, 0.6, 0.85, UP * -0.5, 13));
    // necklace of claws over the fur
    for a in cfg.choose(vec![-40.0, -20.0, 0.0, 20.0, 40.0], vec![-30.0, 0.0, 30.0]) {
        let (s, c) = f64::to_radians(a).sin_cos();
        let r = cfg.pick(0.32, 0.44);
        o.push(add(t.tube(&[[2.3 * s, -2.1 * c, 7.75], [2.5 * s, -2.75 * c, 7.0], [2.4 * s, -2.75 * c, 6.2]], &[r, r, cfg.pick(0.24, 0.42)]), 0.06));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let t = trunk();
    let (c, n) = drum_face();
    let bar = c - n * 0.95;
    let q = cfg.r_haft(0.45);
    let mut o = sleeve(cfg, 1.0, t.p(3.0, 0.1, 6.8), bar, UP.perp(n), q, v(1.0, 0.7, -0.5), false, 14);
    let (h, d) = beater();
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.8), h, -d, q, v(-1.0, 0.5, -0.8), false, 15));
    // beater: a shin bone with a head of fur
    let tip = h + d * 4.4;
    o.push(add(Cone(h - d * 1.7, tip, q, q), 0.05));
    o.push(add(Sphere(h - d * 1.8, q + 0.22), 0.06));
    o.push(add(Ellipsoid(tip, v(0.95, 0.95, 1.4), basis(d, UP)), 0.08));
    for z in cfg.choose(vec![-0.8, -0.2, 0.4], vec![-0.3]) {
        o.push(add(hoop(tip + d * z, d, 0.88, cfg.pick(0.24, 0.34)), 0.08));
    }
    o
}

/// Frame drum; painted on the skin the track of a bear.
fn drum(cfg: &Cfg) -> Vec<Op> {
    let (c, n) = drum_face();
    let mut o = frame_drum(cfg, c, n, 3.7);
    let up = UP.perp(n).unit();
    let side = up.cross(n);
    let on = |x: f64, y: f64| c + n * 0.3 + side * x + up * y;
    let m = basis(n, up);
    o.push(add(Ellipsoid(on(0.0, -0.7), v(1.35, 0.95, cfg.pick(0.25, 0.34)), m), 0.05));
    for (i, a) in linspace(-60.0, 60.0, 5).enumerate() {
        let (s, k) = a.to_radians().sin_cos();
        o.push(add(Ellipsoid(on(1.75 * s, -0.4 + 1.65 * k), v(0.38, 0.48, cfg.pick(0.24, 0.34)), m), 0.04));
        if !cfg.fdm {
            o.push(add(Cone(on(2.2 * s, -0.4 + 2.2 * k), on(2.45 * s, -0.4 + 2.55 * k), 0.18, 0.16), 0.03));
        }
        // charms along the lower rim
        if i % 2 == 0 {
            let (s, k) = (0.6 * a).to_radians().sin_cos();
            o.extend(charm(cfg, c - n * 0.6 + side * (3.6 * s) - up * (3.6 * k), n, 0.7, i / 2));
        }
    }
    o
}

/// Headdress: a cap of hide with the antlers of a reindeer and a fringe of beads; her mouth is wide open.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.4, -1.95, -1.32], [0.0, -2.02, -1.32], [0.4, -1.95, -1.32]];
    let mut o = woman(cfg, &l, Eyes::Open(0.0, -0.1), [(0.5, 0.26), (0.5, 0.26)], &mouth);
    // the jaw drops
    o.push(add(l.ell([0.0, -1.55, -2.0], [0.72, 0.6, 0.62]), 0.3));
    o.push(add(l.ell([0.0, -1.72, -1.5], [0.72, 0.42, 0.72]), 0.12));
    o.push(sub(l.ell([0.0, -2.15, -1.52], [0.44, 0.5, 0.46]), 0.06));
    // hair, cap, rim
    o.push(add(l.ell([0.0, 0.8, -0.2], [1.95, 1.75, 2.15]), 0.15));
    o.push(add(l.ell([0.0, 0.25, 1.2], [2.15, 2.3, 1.75]), 0.08));
    let edge = |a: f64, z: f64, r: f64| {
        let (s, c) = a.sin_cos();
        [r * s, 0.25 - 1.07 * r * c, z + 0.25 * c]
    };
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(0.0, TAU, 33).map(|a| (l.at(V3(edge(a, 0.85, 2.05))), l.dir(a.sin(), -a.cos(), 0.0))).unzip();
    o.extend(fur(cfg, &p, &x, 0.52, 0.7, UP * 0.5, 16));
    for a in cfg.choose(vec![-1.25, -1.0, -0.75, 0.75, 1.0, 1.25], vec![-1.15, 1.15]) {
        // strings of beads at the temples; the face stays free
        let line = [edge(a, 0.6, 2.2), edge(a, -0.6, 2.25), edge(a, -2.0, 2.2)];
        o.push(add(l.tube(&line, &[cfg.pick(0.27, 0.44)]), 0.05));
        for q in cfg.choose(vec![0.0, -0.75, -1.5, -2.2], vec![-2.0]) {
            o.push(add(l.sphere(edge(a, q, 2.24), cfg.pick(0.36, 0.52)), 0.04));
        }
    }
    // antlers
    let w = |s: f64, x: f64, y: f64, z: f64| l.p(s * x, y, z);
    for s in SIDES {
        let beam = [w(s, 0.95, 0.4, 2.2), w(s, 2.2, 1.1, 3.4), w(s, 3.5, 1.7, 5.0), w(s, 3.9, 1.3, 6.8), w(s, 3.2, 0.5, 8.3)];
        o.push(add(curve(&beam, &[0.68, 0.6, 0.55, 0.5, cfg.pick(0.34, 0.5)]), 0.15));
        o.push(add(l.sphere([s * 0.95, 0.4, 2.35], 0.8), 0.1)); // burr
        for (i, (y, z)) in [(-0.9, 0.5), (-0.5, 0.95), (0.7, 0.8), (-0.6, 0.6)].into_iter().enumerate().skip(cfg.choose(0, 1)) {
            let a = beam[(i + 1).min(4)];
            let (p, r) = tine(mix(beam[i], a, 0.7), l.dir(0.25 * s, y, z), l.dir(0.0, 0.25 * y, 1.0), 2.4 - 0.25 * i as f64, 0.48, cfg.pick(0.27, 0.48));
            o.push(add(Tube::new(&p, &r, true), 0.12));
        }
        // plaits in front of the shoulders
        let t = trunk();
        let line = [l.p(s * 1.7, 0.1, -1.0), l.p(s * 1.95, -0.3, -2.3), t.p(s * 2.1, -2.3, 6.6), t.p(s * 2.15, -3.2, 4.6)];
        o.extend(plait(cfg, &line, v(0.2 * s, -1.0, 0.1), 0.8));
        o.push(add(curve(&line[..3], &[0.5]), 0.06));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(pole(cfg));
    ops.extend(bones(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    ops.extend(drum(cfg));
    ops.extend(breath(cfg));
    ops.extend(bear(cfg));
    ops.push(add(Ellipsoid(at(-0.7, -1.9, SNOW + 0.2), v(1.3, 1.9, 1.2), M3::ID), 0.3)); // snow that flies up under her foot
    let crown = head_frame().p(0.0, 0.2, 2.35)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
