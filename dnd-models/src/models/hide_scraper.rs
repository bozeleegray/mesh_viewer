//! Hide Scraper (#1790), Medium NPC, 25 mm base: she kneels at a stretched hide and pushes the half-moon knife over it with
//! both hands. In the hood on her back the baby sleeps against her head, one mitten closed round her braid.
use crate::bases::base_dims;
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::arctic::{circle, coat, fur, sleeve, woman, Eyes};
use crate::kits::folk::*;
use crate::noise::Noise2;
use crate::sdf::{add, smax, sub, Cone, Ellipsoid, Func, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const SNOW: f64 = 0.6;

// ---------------------------------------------------------------- frames

/// The scene, turned a little toward her left.
fn scene() -> Local {
    Local(at(0.0, 0.0, 0.0), rot(0.0, 0.0, 12.0), 1.0)
}
/// Trunk from the pelvis up, bent over the work.
fn trunk() -> Local {
    let g = scene();
    Local(g.p(0.0, 4.9, 4.1), g.r * rot(34.0, 0.0, 0.0), 1.0)
}
/// Her head, bent to the right, away from the baby.
fn head_frame() -> Local {
    Local(trunk().p(-0.25, -0.4, 11.1), scene().r * rot(13.0, -7.0, -5.0), 1.0)
}
/// The frame with the hide: x across, y toward her, z out of the hide; it slopes down to the front.
fn easel() -> Local {
    let g = scene();
    Local(g.p(0.0, -5.5, 2.6), g.r * rot(17.0, 0.0, 0.0), 1.0)
}
/// Half distance of the poles, and half size of the hide.
const POLES: (f64, f64) = (5.3, 3.5);
const HIDE: (f64, f64) = (4.65, 2.85);
/// Where the edge of the knife stands on the hide.
const CUT: f64 = 0.7;
/// The knife: x along the handle, z up from the edge, leaning toward her.
fn knife() -> Local {
    let f = easel();
    Local(f.p(0.0, CUT, -0.05), f.r * rot(-14.0, 0.0, 0.0), 1.0)
}
const HANDLE: f64 = 2.35;
/// The baby's head, resting against hers.
fn baby_frame() -> Local {
    let g = scene();
    Local(g.p(3.35, 1.2, 14.5), g.r * rot(6.0, -20.0, 14.0), 0.78)
}

// ---------------------------------------------------------------- base

fn snow(cfg: &Cfg) -> Op {
    let (big, small) = (Noise2::new(3.0, 1790), Noise2::new(0.8, 1791));
    let fine = cfg.pick(0.07, 0.03);
    ground(base_dims(DIAM).2, 1.3, move |x, y| SNOW + 0.2 * big.at(x, y) + fine * small.at(x, y))
}

/// Distance of a place on the hide from its middle, 1 at the edge (without the scallops).
fn rim(x: f64, y: f64) -> f64 {
    ((x / HIDE.0).abs().powi(3) + (y / HIDE.1).abs().powi(3)).cbrt()
}

/// The hide laced into its frame of poles, pegged to the ground at the corners. Scraped clean behind the knife.
fn hide(cfg: &Cfg) -> Vec<Op> {
    let f = easel();
    let n = cfg.choose(16, 12);
    let th = cfg.pick(0.42, 0.55);
    let rough = Noise2::new(0.7, 1794);
    let (deep, bump) = (cfg.pick(0.07, 0.04), cfg.pick(0.13, 0.08));
    let sag = |t: f64| -0.4 * (1.0 - t * t).max(0.0);
    let sheet = move |p: V3| {
        let q = f.r.inv(p - f.c);
        let (x, y) = (q[0], q[1]);
        let t = rim(x, y);
        // pulled out to a point at each lace
        let edge = (t - 1.0 - 0.06 * (n as f64 * y.atan2(x)).cos()) * 2.0;
        let clean = ((y - CUT) / 0.25 + 0.5).clamp(0.0, 1.0) * ((2.5 - x.abs()) / 0.3 + 0.5).clamp(0.0, 1.0);
        let relief = clean * (deep * (x * TAU / 0.75).cos() - 0.14) + (1.0 - clean) * bump * rough.at(x, y);
        smax(edge, (q[2] - sag(t) - 0.5 * relief).abs() - th - 0.5 * relief, 0.2) * 0.75
    };
    let e = f.r.extent(v(5.1, 3.3, 1.4));
    let mut o = vec![add(Func(sheet, f.c - e, f.c + e), 0.03)];
    let r = cfg.pick(0.55, 0.62);
    let (px, py) = POLES;
    for s in [-1.0, 1.0] {
        o.push(add(f.cone([-px - 0.75, s * py, 0.0], [px + 0.75, s * py, 0.0], r, r * 0.94), 0.06));
        o.push(add(f.cone([s * px, -py - 0.75, 0.1], [s * px, py + 0.75, 0.1], r, r * 0.94), 0.06));
        for t in [-1.0, 1.0] {
            // corner: a peg in the ground and the lashing
            let c = f.p(s * px, t * py, 0.0) + scene().dir(s * 0.45, t * 0.45, 0.0) * 0.6;
            let foot = v(c[0], c[1], H - 0.2);
            o.push(add(Cone(foot, c + UP * 1.05, 0.62, cfg.pick(0.5, 0.56)), 0.08));
            o.push(add(Ellipsoid(c + UP * 1.1, v(0.72, 0.72, cfg.fdm_min(0.36, 0.5)), M3::ID), 0.05));
            for d in [f.dir(1.0, 1.0, 0.0), f.dir(1.0, -1.0, 0.0)] {
                o.push(add(hoop(f.p(s * px, t * py, 0.05), d, 0.82, cfg.pick(0.26, 0.38)), 0.05));
            }
        }
    }
    // sinew lacing
    for a in round(n, 0.0) {
        let (s, c) = a.sin_cos();
        let k = 0.95 / rim(c, s);
        let out = (px / c.abs().max(1e-6)).min(py / s.abs().max(1e-6));
        o.push(add(f.tube(&[[c * k, s * k, sag(0.95) + 0.1], [c * out, s * out, 0.12]], &[cfg.pick(0.29, 0.42)]), 0.06));
    }
    // shavings pushed up in front of the edge
    for (i, x) in linspace(-1.7, 1.7, cfg.choose(6, 4)).enumerate() {
        let z = 0.35 + 0.18 * (i % 2) as f64;
        o.push(add(f.tube(&[[x, CUT - 0.35, 0.0], [x + 0.1, CUT - 0.85, z], [x - 0.15, CUT - 1.3, z * 0.7], [x - 0.1, CUT - 1.1, 0.0]], &[cfg.pick(0.3, 0.45)]), 0.08));
    }
    o
}

/// Half-moon knife: slate blade, stem, handle of bone.
fn blade(cfg: &Cfg) -> Vec<Op> {
    let k = knife();
    let th = cfg.pick(0.3, 0.5);
    let moon = move |p: V3| {
        let q = k.r.inv(p - k.c);
        // a disc of radius 2.9, its lower part
        let disc = q[0].hypot(q[2] - 2.7) - 2.9;
        smax(smax(disc, q[2] - 1.25, 0.12), q[1].abs() - th, 0.12) * 0.9
    };
    let e = k.r.extent(v(3.0, 0.7, 1.7));
    let c = k.p(0.0, 0.0, 0.6);
    vec![
        add(Func(moon, c - e, c + e), 0.02),
        add(k.cuboid([0.0, 0.0, 1.5], [0.75, cfg.pick(0.34, 0.5), 0.7], 0.15), 0.08),
        add(k.cone([-2.75, 0.0, HANDLE], [2.75, 0.0, HANDLE], 0.52, 0.52), 0.05),
        add(k.sphere([-2.8, 0.0, HANDLE], 0.64), 0.06),
        add(k.sphere([2.8, 0.0, HANDLE], 0.64), 0.06),
    ]
}

/// Bone needle case with a needle beside it, and a hank of sinew thread.
fn tools(cfg: &Cfg) -> Vec<Op> {
    let g = scene();
    let l = Local(g.p(-7.9, 0.2, SNOW + 0.5), g.r * rot(0.0, 0.0, 24.0), 1.0);
    let mut o = vec![add(Disc(l.p(0.0, -1.7, 0.0), l.p(0.0, 1.5, 0.0), 0.68, 0.12), 0.06), add(Disc(l.p(0.0, 1.4, 0.0), l.p(0.0, 2.3, 0.0), 0.82, 0.15), 0.04)];
    for y in [-1.4, -0.6, 0.9] {
        o.push(add(hoop(l.p(0.0, y, 0.0), l.dir(0.0, 1.0, 0.0), 0.68, cfg.pick(0.2, 0.3)), 0.03));
    }
    let r = cfg.pick(0.32, 0.46);
    o.push(add(l.tube(&[[1.55, -1.7, 0.0], [1.6, 1.3, 0.0]], &[r * 0.9, r]), 0.05));
    o.push(add(l.ell([1.6, 1.55, 0.0], [0.45, 0.6, r]), 0.05));
    let c = g.p(7.9, 1.0, SNOW + 0.35);
    for (i, k) in cfg.choose(vec![0.0, 0.4, 0.8], vec![0.0, 0.7]).into_iter().enumerate() {
        o.push(add(hoop(c + UP * k + v(0.12 * i as f64, 0.0, 0.0), v(0.1, 0.12 * i as f64, 1.0), 1.15, cfg.pick(0.36, 0.48)), 0.06));
    }
    o.push(add(curve(&[c + g.dir(0.8, -0.8, 0.0), c + g.dir(0.7, -2.0, 0.0) + g.dir(0.0, -1.0, 0.0) * 0.6, c + g.dir(-0.2, -1.0, 0.0) * 3.0 - UP * 0.1], &[cfg.pick(0.34, 0.46)]), 0.06));
    o
}

// ---------------------------------------------------------------- the woman

fn body(cfg: &Cfg) -> Vec<Op> {
    let (g, t) = (scene(), trunk());
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        // knees on the snow, sitting on her heels
        let (hip, knee, heel) = (g.p(1.4 * s, 4.7, 4.3), g.p(2.35 * s, -0.1, 1.95), g.p(1.85 * s, 5.4, 1.65));
        o.push(add(union![0.5; Cone(hip, knee, 1.95, 1.5), Cone(knee, heel, 1.45, 1.15)], 0.3));
        o.push(add(union![0.4; Cone(heel, g.p(1.7 * s, 7.6, 1.45), 1.15, 0.95), Ellipsoid(g.p(1.65 * s, 8.1, 1.25), v(0.95, 0.8, 1.0), g.r)], 0.12));
        let (p, x) = circle(g.p(1.95 * s, 4.3, 1.75), g.r * M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]), 1.25, 1.25);
        o.extend(fur(cfg, &p, &x, 0.5, 0.7, g.dir(0.0, 0.7, 0.0), 81 + u64::from(s > 0.0)));
    }
    let c = coat(t, -1.5, 0.75, 0.1);
    let l = head_frame();
    let mut trim = Vec::new();
    // the short front flap over her lap and the long tail over her heels, both edged with fur
    o.push(add(Ellipsoid(g.p(0.0, 1.9, 3.5), v(2.5, 2.6, 0.95), g.r * rot(22.0, 0.0, 0.0)), 0.5));
    let tail = g.r * rot(-26.0, 0.0, 0.0);
    let tc = g.p(0.0, 7.0, 3.35);
    trim.push(add(Ellipsoid(tc, v(2.75, 2.5, 0.85), tail), 0.45));
    let (p, x): (Vec<V3>, Vec<V3>) = linspace(-85.0, 85.0, 15).map(|a: f64| {
        let (s, k) = a.to_radians().sin_cos();
        (tc + tail * v(2.6 * s, 2.35 * k, 0.0), tail * v(s, k, 0.0))
    }).unzip();
    trim.extend(fur(cfg, &p, &x, 0.5, 0.9, UP * -0.5, 83));
    // belt, and the yoke with its band of stitches
    trim.push(add(c.band(0.0, 360.0, 1.1, 0.1, cfg.pick(0.42, 0.52)), 0.12));
    let yoke: Vec<(f64, f64)> = vec![(-76.0, 5.6), (-45.0, 4.9), (0.0, 4.4), (45.0, 4.9), (76.0, 5.6)];
    trim.push(add(curve(&c.line(&yoke, 0.08), &[cfg.pick(0.28, 0.42)]), 0.08));
    if !cfg.fdm {
        let pts: Vec<(f64, f64)> = linspace(-66.0, 66.0, 25).enumerate().map(|(i, a)| (a, interp(a, &yoke) - if i % 2 == 0 { 0.45 } else { 1.0 })).collect();
        trim.push(sub(curve(&c.line(&pts, 0.02), &[0.11]), 0.04));
    }
    o.push(add(Cone(t.p(0.0, 0.3, 8.0), l.p(0.0, 0.5, -1.3), 1.45, 1.2), 0.4));
    o.push(add(t.cone([-2.5, 0.1, 7.0], [2.5, 0.1, 7.0], 1.45, 1.45), 0.5));
    o.push(add(c, 0.25));
    o.extend(trim);
    let k = knife();
    for s in [-1.0, 1.0] {
        o.extend(sleeve(cfg, s, t.p(3.0 * s, 0.1, 6.9), k.p(1.42 * s, 0.0, HANDLE), k.dir(-1.0, 0.0, 0.0), 0.52, g.dir(1.0 * s, 0.4, 0.1), false, 84 + u64::from(s > 0.0)));
    }
    o
}

/// Her head: hair parted in the middle under a headband, two braids that hang forward, eyes on the knife.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = head_frame();
    let mouth = [[-0.52, -1.95, -1.3], [-0.2, -2.1, -1.36], [0.2, -2.1, -1.36], [0.52, -1.95, -1.28]];
    let mut o = woman(cfg, &l, Eyes::Open(0.0, -0.13), [(0.5, 0.12), (0.5, 0.12)], &mouth);
    o.push(add(l.ell([0.0, 0.55, 0.45], [2.0, 2.0, 2.1]), 0.12));
    for s in [-1.0, 1.0] {
        // hair drawn back from the parting, over the ears
        for (i, z) in cfg.choose(vec![0.0, 0.33, 0.66, 1.0], vec![0.0, 0.8]).into_iter().enumerate() {
            let r = cfg.pick(0.38, 0.5);
            let y = -1.5 + 1.1 * z;
            o.push(add(l.tube(&[[s * 0.12, y, 2.05 + 0.4 * z], [s * 1.1, y - 0.05, 1.75 + 0.35 * z], [s * 1.8, y + 0.45, 0.75], [s * 1.9, 0.0 + 0.35 * i as f64, -0.7]], &[r]), 0.1));
        }
        o.push(add(l.sphere([s * 1.75, -0.15, -0.95], 0.72), 0.2));
        o.extend(plait(cfg, &braid(s), scene().dir(0.3 * s, -1.0, 0.1), 0.74));
    }
    o.push(sub(l.tube(&[[0.0, -1.55, 2.05], [0.0, -0.6, 2.65], [0.0, 0.6, 2.7]], &[cfg.pick(0.12, 0.17)]), 0.08));
    // headband with a row of beads
    let band = |a: f64| {
        let (s, c) = a.to_radians().sin_cos();
        [2.12 * s, 0.3 - 2.32 * c, 1.0 + 0.12 * c]
    };
    o.push(add(l.tube(&linspace(-115.0, 115.0, 17).map(band).collect::<Vec<_>>(), &[cfg.pick(0.34, 0.46)]), 0.05));
    if !cfg.fdm {
        for a in linspace(-60.0, 60.0, 9) {
            let q = band(a);
            o.push(add(l.sphere([q[0] * 1.13, (q[1] - 0.3) * 1.13 + 0.3, q[2]], 0.2), 0.03));
        }
    }
    o
}

/// Line of a braid, from behind the ear straight down past the shoulder.
fn braid(s: f64) -> [V3; 4] {
    let g = scene();
    let a = head_frame().p(1.85 * s, -0.35, -1.1);
    [a, a + g.dir(0.0, 0.0, -1.0) * 1.7 + g.dir(s, -1.6, 0.0) * 0.75, a + UP * -3.4 + g.dir(s, -2.6, 0.0) * 1.0, a + UP * -5.0 + g.dir(0.6 * s, -2.6, 0.0) * 1.0]
}

/// The hood as a cradle: the pouch on her back, the baby's face in its fur, one mitten round the braid.
fn baby(cfg: &Cfg) -> Vec<Op> {
    let (g, l) = (scene(), baby_frame());
    let mut o = vec![
        add(union![0.9; Ellipsoid(g.p(1.5, 3.5, 11.2), v(3.0, 2.5, 3.1), g.r * rot(20.0, 0.0, 0.0)), Ellipsoid(g.p(0.4, 4.6, 8.4), v(2.7, 1.9, 2.6), g.r * rot(28.0, 0.0, 0.0))], 0.5),
        // cap of the hood round its head
        add(l.ell([0.0, 0.75, 0.25], [2.55, 2.2, 2.55]), 0.35),
    ];
    if !cfg.fdm {
        // seam of the pouch
        for s in [-1.0, 1.0] {
            o.push(sub(curve(&[g.p(1.5 + 2.2 * s, 4.9, 12.6), g.p(1.3 + 2.3 * s, 5.6, 10.6), g.p(0.5 + 1.7 * s, 6.3, 8.2)], &[0.12]), 0.05));
        }
    }
    o.push(add(l.ell([0.0, -0.35, 0.05], [1.95, 1.75, 2.0]), 0.05));
    for s in [-1.0, 1.0] {
        o.push(add(l.sphere([s * 0.95, -1.3, -0.62], 0.78), 0.25));
        // asleep
        o.push(sub(l.tube(&[[s * 0.4, -2.02, 0.12], [s * 0.78, -2.0, -0.1], [s * 1.2, -1.72, 0.1]], &[cfg.pick(0.15, 0.22)]), 0.04));
    }
    o.push(add(l.sphere([0.0, -2.05, -0.38], cfg.pick(0.34, 0.45)), 0.08));
    // lips parted in its sleep
    o.push(add(l.ell([0.0, -1.85, -1.12], [0.42, 0.32, 0.32]), 0.1));
    o.push(sub(l.sphere([0.0, -2.2, -1.12], cfg.pick(0.17, 0.22)), 0.04));
    let m = l.r * M3([v(1.0, 0.0, 0.0), UP, v(0.0, -1.0, 0.0)]);
    let (p, x) = circle(l.p(0.0, -0.75, 0.05), m, 2.15 * l.s, 2.25 * l.s);
    o.extend(fur(cfg, &p, &x, 0.46, 0.7, l.dir(0.0, -1.0, 0.0) * 0.3, 88));
    // arm and mitten
    let b = braid(1.0);
    let hold = mix(b[1], b[2], 0.3);
    o.push(add(curve(&[g.p(3.6, 1.6, 11.9), mix(g.p(3.9, 0.2, 11.4), hold, 0.35), hold], &[0.85, 0.75, 0.62]), 0.15));
    o.push(add(Sphere(hold, 0.92), 0.08));
    o.push(add(Cone(hold + g.dir(0.1, -0.6, 0.6) * 0.5, hold + g.dir(-0.9, -0.6, 0.35) * 0.95, 0.45, cfg.pick(0.4, 0.5)), 0.08));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![snow(cfg)];
    ops.extend(hide(cfg));
    ops.extend(blade(cfg));
    ops.extend(tools(cfg));
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(baby(cfg));
    let crown = head_frame().p(0.0, 0.5, 2.55)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
