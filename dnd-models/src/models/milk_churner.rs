//! Milk Churner (#1849), Medium NPC, 25 mm base: she works the paddle of the milk skin to a song, head back and mouth wide
//! open. The foal that is tied to the frame, because the milk is its mother's, has put back its head and sings along.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{coat, woman, Eyes};
use crate::kits::folk::*;
use crate::kits::steppe_folk::{boot_leg, closing, drip, sash, sleeve, turf, TURF};
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SIDES: [f64; 2] = [-1.0, 1.0];
const ARM: (f64, f64) = (4.5, 4.2);

// ---------------------------------------------------------------- frames

/// The scene as she stands in it, turned to her left so that the skin does not hide her: -Y ahead of her, x > 0 her left.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 38.0), 1.0)
}
/// Trunk from the pelvis up.
fn trunk() -> Local {
    let g = scene();
    Local(g.p(0.0, 2.7, 10.0), g.r * rot(7.0, 0.0, 0.0), 1.0)
}
/// Head, thrown back and turned to the foal.
fn head_frame() -> Local {
    Local(trunk().p(0.0, -0.1, 11.3), scene().r * rot(0.0, 0.0, -34.0) * rot(-13.0, -6.0, 0.0), 1.02)
}
/// The lying foal: it faces -Y, she is on its left.
fn foal_frame() -> Local {
    Local(at(-5.3, -4.9, TURF), rot(0.0, 0.0, 44.0), 1.0)
}
/// Middle of the milk skin and the line of the bar it hangs from, in the scene.
const SKIN: (f64, f64) = (0.0, -5.9);
const BAR: (f64, f64) = (-7.5, 11.6);
/// The paddle: a point in the neck of the skin and its upper end.
const PADDLE: ([f64; 3], [f64; 3]) = ([0.0, -5.9, 8.0], [0.35, -5.0, 18.6]);

fn on(q: [f64; 3]) -> V3 {
    scene().p(q[0], q[1], q[2])
}

// ---------------------------------------------------------------- frame and skin

fn frame(cfg: &Cfg) -> Vec<Op> {
    let r = cfg.pick(0.56, 0.62);
    let (y, z) = BAR;
    let mut o = vec![add(Cone(on([-5.3, y, z]), on([5.3, y, z]), r, r), 0.06)];
    for s in SIDES {
        // forked post with a foot on either side
        o.push(add(Cone(on([s * 4.3, y, 0.2]), on([s * 4.3, y, z - 0.2]), r * 1.15, r), 0.06));
        for t in SIDES {
            o.push(add(Cone(on([s * 4.3, y + t * 0.3, z - 0.7]), on([s * 4.3, y + t * 0.95, z + 0.8]), 0.5, cfg.pick(0.42, 0.52)), 0.08));
            o.push(add(Cone(on([s * 4.3, y + t * 1.9, 0.4]), on([s * 4.3, y, 3.6]), r * 0.85, r * 0.85), 0.08));
        }
        for h in cfg.choose(vec![-0.3, 0.25], vec![0.0]) {
            o.push(add(hoop(on([s * 4.3, y, z + h]), scene().dir(s * 0.5, 0.0, 1.0), 0.72, cfg.pick(0.28, 0.42)), 0.05));
        }
    }
    // ladle hanging from the end of the bar
    let (a, b) = (on([3.2, y + 0.6, z + 0.1]), on([3.2, y + 0.75, z - 4.6]));
    let q = cfg.pick(0.32, 0.46);
    o.push(add(curve(&[on([3.2, y - 0.5, z + 0.3]), on([3.2, y, z + 0.75]), a, mix(a, b, 0.5), b], &[q]), 0.05));
    let c = b + scene().dir(0.0, 1.0, 0.0) * 0.55;
    o.push(add(Ellipsoid(c, v(1.0, 1.0, 0.85), M3::ID), 0.1));
    o.push(sub(Sphere(c + UP * 0.75, 0.75), 0.05));
    o
}

/// The milk skin: a stitched leather bag with a tied neck, slung from the bar, its foot on the grass.
fn skin(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(on([SKIN.0, SKIN.1, 0.0]), g.r, 1.0);
    let bag = union![1.1; l.ell([0.0, 0.0, 2.7], [2.9, 2.0, 2.5]), l.ell([0.0, -0.1, 5.2], [2.35, 1.65, 2.3]), l.cone([0.0, -0.1, 6.0], [0.0, 0.0, 8.4], 1.5, 1.05)];
    // place on the leather that is met from q in the direction d, both in the frame l
    let onto = |q: [f64; 3], d: V3| (0..40).fold(V3(q), |q, _| q + d * (0.8 * bag.at(l.at(q)).max(0.0)));
    let edge = |s: f64, z: f64| onto([s * 5.0, -0.05, z], v(-s, 0.0, 0.0))[0].abs();
    let sides: Vec<(f64, f64)> = linspace(0.8, 6.8, 16).map(|z| (z, edge(1.0, z))).collect();
    let x_at = |z: f64| interp(z, &sides);
    let front = |x: f64, z: f64| l.at(onto([x, -5.0, z], v(0.0, 1.0, 0.0)));
    let scrolls: Vec<Vec<V3>> = SIDES
        .iter()
        .map(|s| linspace(0.0, 1.0, 12).map(|t| { let (a, r) = (4.6 * t, 0.95 * (1.0 - 0.62 * t)); front(s * (0.98 - r * a.cos()), 3.4 + r * a.sin()) }).collect())
        .collect();
    let mut o = vec![
        add(bag, 0.1),
        add(l.cone([0.0, 0.0, 8.3], [0.0, 0.05, 9.5], 1.0, 1.35), 0.1),
        add(hoop(l.p(0.0, 0.05, 9.55), UP, 1.18, cfg.pick(0.36, 0.48)), 0.08),
        sub(l.ell([0.0, 0.05, 9.95], [1.05, 1.05, 0.7]), 0.05),
        // thong round the neck
        add(hoop(l.p(0.0, 0.0, 8.35), UP, 1.02, cfg.pick(0.33, 0.45)), 0.05),
    ];
    for s in SIDES {
        // seam down the side, thick, with its stitches
        let seam: Vec<[f64; 3]> = linspace(1.0, 6.6, 9).map(|z| [s * x_at(z), -0.05, z]).collect();
        o.push(add(l.tube(&seam, &[cfg.pick(0.36, 0.5)]), 0.15));
        if !cfg.fdm {
            for z in linspace(1.5, 6.3, 9) {
                o.push(sub(l.tube(&[[s * (x_at(z) - 0.15), -0.75, z], [s * (x_at(z) + 0.33), -0.05, z], [s * (x_at(z) - 0.15), 0.65, z]], &[0.11]), 0.04));
            }
        }
        // slings to the bar
        let ear = [s * 1.9, -0.6, 6.5];
        o.push(add(l.sphere(ear, 0.62), 0.15));
        let bar = [s * 2.15, BAR.0 - SKIN.1, BAR.1];
        o.push(add(l.tube(&[ear, [s * 2.05, -1.2, 9.0], [bar[0], bar[1] + 0.4, bar[2] - 0.2]], &[cfg.pick(0.36, 0.48)]), 0.06));
        o.push(add(hoop(l.p(bar[0], bar[1], bar[2]), g.dir(1.0, 0.0, 0.0), 0.62, cfg.pick(0.3, 0.42)), 0.05));
    }
    // scroll of appliqué on the side toward the viewer: a pair of ram's horns
    for scroll in scrolls {
        o.push(add(curve(&scroll, &[cfg.pick(0.24, 0.38)]), 0.06));
    }
    // milk over the edge
    o.extend(drip(cfg, l.p(0.95, -0.75, 9.5), 1.7));
    o.extend(drip(cfg, l.p(-0.7, 1.05, 9.5), 1.2));

    // the paddle, a horse's head carved on its end
    let (a, b) = (on(PADDLE.0), on(PADDLE.1));
    let r = cfg.r_haft(0.5);
    o.push(add(Cone(a, b, r, r), 0.08));
    let k = Local(b + UP * 0.35, g.r * rot(0.0, 0.0, -50.0), 1.0);
    o.push(add(union![0.3; k.cone([0.0, 0.25, -0.9], [0.0, 0.0, 0.5], 0.62, 0.62), k.cone([0.0, 0.0, 0.5], [0.0, -1.25, -0.05], 0.62, 0.42)], 0.1));
    for s in SIDES {
        o.push(add(k.cone([s * 0.3, 0.25, 0.8], [s * 0.36, 0.3, 1.45], cfg.pick(0.28, 0.42), cfg.pick(0.2, 0.42)), 0.05));
    }
    o
}

/// Tray with curds, and a bowl of milk.
fn dairy(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(on([7.3, 3.2, TURF]), g.r * rot(0.0, 0.0, 8.0), 1.0);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.35], [1.75, 2.7, 0.45], 0.12), 0.05), sub(l.cuboid([0.0, 0.0, 0.95], [1.3, 2.25, 0.35], 0.1), 0.04)];
    for (x, y) in cfg.choose(vec![(-0.62, -1.55), (0.62, -1.55), (-0.62, -0.35), (0.62, -0.35), (-0.62, 0.85), (0.62, 0.85), (0.0, 1.8)], vec![(-0.6, -1.3), (0.6, -1.3), (-0.6, 0.0), (0.6, 0.0), (0.0, 1.3)]) {
        o.push(add(l.ell([x, y, 0.8], [0.56, 0.5, 0.48]), 0.04));
    }
    let c = on([5.6, -2.2, TURF]);
    o.push(add(Ellipsoid(c + UP * 0.75, v(1.35, 1.35, 0.95), M3::ID), 0.05));
    o.push(sub(Sphere(c + UP * 2.2, 1.25), 0.05));
    o.push(add(hoop(c + UP * 1.35, UP, 1.05, cfg.pick(0.3, 0.42)), 0.06));
    o
}

// ---------------------------------------------------------------- the foal

fn foal(cfg: &Cfg) -> Vec<Op> {
    let f = foal_frame();
    let neck = [[0.0, -2.1, 2.6], [0.35, -3.1, 4.7], [0.75, -3.0, 6.9]];
    let mut o = vec![
        add(union![0.9; f.ell([0.0, 0.5, 1.9], [1.95, 3.1, 1.85]), f.ell([0.0, 3.0, 2.0], [1.95, 1.6, 1.8]), f.ell([0.0, -2.0, 2.1], [1.55, 1.55, 1.75])], 0.12),
        add(f.tube(&neck, &[1.4, 1.05, 0.85]), 0.5),
    ];
    for s in SIDES {
        // forelegs folded under the chest, hind legs drawn up along the belly
        o.push(add(union![0.25; f.cone([s * 1.05, -2.3, 1.3], [s * 1.35, -4.3, 0.85], 0.8, 0.62), f.cone([s * 1.35, -4.3, 0.75], [s * 1.0, -2.6, 0.4], 0.55, 0.5)], 0.15));
        o.push(add(f.ell([s * 1.35, 2.7, 1.5], [1.05, 1.75, 1.45]), 0.3));
        o.push(add(union![0.25; f.cone([s * 1.95, 1.2, 0.95], [s * 2.2, 3.7, 0.6], 0.72, 0.58), f.cone([s * 2.2, 3.7, 0.5], [s * 2.3, 1.2, 0.35], 0.5, 0.48)], 0.12));
        o.push(add(f.ell([s * 2.3, 0.6, 0.35], [0.55, 0.75, 0.52]), 0.05));
    }
    // bushy tail
    for (i, x) in cfg.choose(vec![-0.3, 0.0, 0.3], vec![0.0]).into_iter().enumerate() {
        o.push(add(f.tube(&[[0.0, 4.3, 2.7], [x + 0.5, 5.3, 2.0], [x + 1.4, 5.6, 0.9 + 0.12 * i as f64], [x + 2.3, 5.2, 0.45]], &[0.5, 0.6, 0.55, cfg.pick(0.34, 0.52)]), 0.1));
    }
    // short mane that stands up
    let m = spline(&neck.map(|q| f.p(q[0], q[1], q[2])), 5);
    let back = f.dir(-0.25, 1.0, 0.25);
    for (i, p) in m.iter().enumerate().skip(2).step_by(cfg.choose(1, 2)) {
        let r = interp(i as f64 / (m.len() - 1) as f64, &[(0.0, 1.3), (0.5, 1.0), (1.0, 0.8)]);
        o.push(add(Cone(*p + back * (r - 0.2), *p + back * (r + 0.45) + UP * 0.35, 0.42, cfg.pick(0.27, 0.48)), 0.08));
    }

    // head thrown back toward her, the mouth open
    let q = Local(f.p(0.95, -3.1, 7.7), f.r * rot(0.0, 0.0, 48.0) * rot(-30.0, 0.0, 0.0), 1.0);
    o.push(add(union![0.35; q.ell([0.0, 0.1, 0.0], [0.98, 1.2, 1.05]), q.cone([0.0, -0.7, 0.1], [0.0, -2.7, 0.0], 0.78, 0.55), q.ell([0.0, -2.85, 0.0], [0.6, 0.55, 0.52])], 0.3));
    o.push(add(union![0.25; q.cone([0.0, -0.5, -0.55], [0.0, -2.1, -1.35], 0.55, 0.36), q.ell([0.0, -2.25, -1.42], [0.44, 0.45, 0.34])], 0.15));
    o.push(add(q.cone([0.0, 0.0, -0.3], [0.0, 0.5, -0.9], 0.85, 0.85), 0.3));
    for s in SIDES {
        o.push(add(q.sphere([s * 0.78, -0.72, 0.38], cfg.pick(0.3, 0.38)), 0.04));
        o.push(sub(q.sphere([s * 0.42, -3.3, 0.15], cfg.pick(0.16, 0.22)), 0.05));
        // one ear up, one out to the side
        let tip = if s > 0.0 { [0.7, 0.6, 2.4] } else { [-1.9, 0.9, 1.55] };
        o.push(add(q.tube(&[[s * 0.5, 0.45, 0.75], [0.55 * (tip[0] + s * 0.5), 0.5, 0.6 * (tip[2] + 0.2)], tip], &[0.42, 0.5, cfg.pick(0.25, 0.48)]), 0.08));
    }
    o.push(add(q.tube(&[[0.0, 0.6, 1.0], [0.05, -0.1, 1.2], [0.1, -0.8, 0.85]], &[0.45, 0.42, cfg.pick(0.27, 0.48)]), 0.08));
    // halter, and the rope to the post of the frame
    let r = cfg.pick(0.24, 0.38);
    o.push(add(hoop(q.p(0.0, -1.75, 0.05), q.dir(0.0, 1.0, 0.05), 0.68, r), 0.04));
    o.push(add(hoop(f.p(0.6, -3.05, 6.2), f.dir(0.15, 0.1, 1.0), 0.95, cfg.pick(0.3, 0.42)), 0.05));
    let (a, b) = (f.p(0.75, -3.95, 6.0), on([-4.3, BAR.0, 7.2]));
    o.push(add(curve(&[a, mix(a, b, 0.5) - UP * 0.9, b], &[cfg.pick(0.31, 0.46)]), 0.05));
    for h in cfg.choose(vec![-0.3, 0.3], vec![0.0]) {
        o.push(add(hoop(b + UP * h, UP, 0.68, cfg.pick(0.29, 0.42)), 0.05));
    }
    o
}

// ---------------------------------------------------------------- the woman

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t) = (scene(), trunk());
    let mut o = Vec::new();
    for s in SIDES {
        let fwd = g.dir(0.25 * s, -1.0, 0.0);
        o.extend(boot_leg(cfg, on([1.35 * s, 2.7, 9.6]), on([1.75 * s, 1.0 + 0.5 * s, TURF + 1.28]), fwd, fwd, (4.35, 4.2)));
    }
    let c = coat(t, -8.3, 1.45, 0.0);
    let l = head_frame();
    let mut trim = closing(cfg, &c, -7.6);
    // two bands along the hem
    for (z, r) in cfg.choose(vec![(-8.0, 0.36), (-7.2, 0.24)], vec![(-7.9, 0.48)]) {
        trim.push(add(c.band(-180.0, 180.0, z, 0.02, r), 0.06));
    }
    trim.extend(sash(cfg, &c, 62.0));
    for s in SIDES {
        trim.push(add(t.ell([s * 1.25, -1.7, 4.7], [1.35, 1.05, 1.2]), 0.5));
    }
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.5, -1.2), 1.4, 1.2), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 6.9], [2.5, 0.1, 6.9], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    let (a, b) = (on(PADDLE.0), on(PADDLE.1));
    let r = cfg.r_haft(0.5);
    o.extend(sleeve(cfg, -1.0, t.p(-3.0, 0.1, 6.8), mix(a, b, 0.76), a - b, r, g.dir(-1.0, 0.1, -0.5), ARM));
    o.extend(sleeve(cfg, 1.0, t.p(3.0, 0.1, 6.8), mix(a, b, 0.5), b - a, r, g.dir(1.0, 0.2, -0.7), ARM));
    o
}

/// Mouth wide open in song, brows up; two braids and the tall pointed hat with a turned-up brim.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.45, -1.95, -1.3], [0.0, -2.1, -1.25], [0.45, -1.95, -1.3]];
    let mut o = woman(cfg, &l, Eyes::Open(-0.05, 0.08), [(0.62, 0.2), (0.62, 0.2)], &mouth);
    // jaw dropped, lips round the opening
    o.push(add(l.ell([0.0, -1.45, -2.2], [0.72, 0.55, 0.5]), 0.35));
    o.push(add(l.ell([0.0, -1.72, -1.55], [0.72, 0.5, 0.72]), 0.15));
    o.push(sub(l.ell([0.0, -2.2, -1.55], [cfg.pick(0.4, 0.44), 0.55, 0.48]), 0.06));
    if !cfg.fdm {
        o.push(add(l.ell([0.0, -1.78, -1.86], [0.3, 0.26, 0.14]), 0.04)); // tongue
    }
    // hair parted under the hat, braids over the breast
    let t = trunk();
    for s in SIDES {
        o.push(add(l.tube(&[[s * 0.15, -1.6, 1.6], [s * 1.1, -1.5, 1.25], [s * 1.7, -0.9, 0.3], [s * 1.78, -0.3, -0.9]], &[cfg.pick(0.42, 0.5)]), 0.12));
        let side = [l.p(s * 1.75, -0.2, -1.0), t.p(s * 2.15, -1.3, 8.7), t.p(s * 2.0, -2.75, 6.6), t.p(s * 1.75, -3.0, 3.6)];
        o.extend(plait(cfg, &side, scene().dir(0.25 * s, -1.0, 0.1), 0.78));
    }
    o.push(add(l.ell([0.0, 0.65, -0.1], [1.88, 1.75, 1.95]), 0.2));
    // the hat
    let cone = [[0.0, 0.3, 1.0], [0.0, 0.4, 2.5], [0.0, 0.6, 4.3], [0.0, 0.85, 6.2], [0.0, 0.95, 6.9]];
    o.push(add(l.tube(&cone, &[2.0, 1.85, 1.25, 0.72, 0.6]), 0.06));
    let brim = |a: f64, z: f64, r: f64| [r * a.sin(), 0.3 - r * 1.06 * a.cos(), z];
    for (z, r, w) in [(1.15, 2.05, 0.52), (1.75, 2.28, 0.5)] {
        o.push(add(l.tube(&linspace(0.0, TAU, 33).map(|a| brim(a, z, r)).collect::<Vec<_>>(), &[w]), 0.2));
    }
    if !cfg.fdm {
        for a in round(8, 0.39) {
            // quilted seams up to the point
            let (s, c) = a.sin_cos();
            o.push(sub(l.tube(&[[1.92 * s, 0.38 - 1.92 * c, 2.3], [1.27 * s, 0.6 - 1.27 * c, 4.3], [0.74 * s, 0.85 - 0.74 * c, 6.1]], &[0.11]), 0.05));
        }
    }
    let top = l.p(0.0, 0.98, 7.2);
    o.push(add(Sphere(top, 0.72), 0.06));
    // fringe of red cord from the knob, ribbons down the back
    for a in round(cfg.choose(7, 4), 0.2) {
        let (s, c) = a.sin_cos();
        o.push(add(l.tube(&[[0.35 * s, 0.95 - 0.35 * c, 7.0], [0.95 * s, 0.9 - 0.95 * c, 6.5], [1.12 * s, 0.75 - 1.12 * c, 5.2]], &[cfg.pick(0.27, 0.46)]), 0.08));
    }
    for s in SIDES {
        let back = [l.p(s * 0.5, 2.5, 1.3), l.p(s * 0.75, 2.75, -0.8), t.p(s * 0.95, 2.35, 6.6), t.p(s * 1.1, 2.95, 3.6)];
        let line = spline(&back, 5);
        let n = line.len();
        for (i, p) in line.iter().enumerate().take(n - 1) {
            let d = line[i + 1] - *p;
            let m = basis(d, scene().dir(0.0, 1.0, 0.0));
            o.push(add(Ellipsoid(mix(*p, line[i + 1], 0.5), v(0.62, cfg.pick(0.34, 0.5), 0.75 * d.len() + 0.2), m), 0.12));
        }
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = turf(cfg, DIAM, 1849, &[(-9.8, 1.6), (9.4, -3.6), (-4.4, 8.6), (0.8, -10.4)]);
    ops.extend(dairy(cfg));
    ops.extend(foal(cfg));
    ops.extend(frame(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(skin(cfg));
    let crown = head_frame().p(0.0, 0.3, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
