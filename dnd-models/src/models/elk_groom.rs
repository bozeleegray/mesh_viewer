//! Elk Groom (#1761), elf, Medium NPC, 25 mm base: he hangs over the back of an elk calf with the brush in one hand and an apple
//! in the other. The calf has dug in all four hooves and chews its own halter: it takes neither.
use crate::geom::{basis, rot, v, UP, V3};
use crate::kits::city::{brows, combed, front_opening, sole};
use crate::kits::common::leaf;
use crate::kits::deer;
use crate::kits::faces::pointed_ears;
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::{turf, TURF};
use crate::kits::temple_folk::bare_leg;
use crate::rng::Rng;
use crate::sdf::{add, rod, sub, Cone, Ellipsoid, Op, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Scale of the calf.
const CALF: f64 = 1.1;

fn body() -> Body {
    Body::new(at(1.0, 0.9, TURF - 0.05), rot(0.0, 0.0, 0.0), rot(29.0, 0.0, 0.0), rot(20.0, 0.0, -40.0), 0.93)
}
/// The calf stands across before him: it looks along -x, its left side is to the front.
fn calf_frame() -> Local {
    Local(at(0.9, -4.5, TURF - 0.05), rot(0.0, 0.0, -90.0), CALF)
}
/// Its head, turned to the viewer.
fn calf_head() -> Local {
    let l = calf_frame();
    Local(l.p(0.0, -4.35, 11.5), l.r * rot(18.0, 0.0, 48.0), 0.56 * CALF)
}
/// Point on its neck under the brush, and the way out of the neck there.
fn brushed() -> (V3, V3) {
    let l = calf_frame();
    let n = l.dir(-0.75, 0.55, 0.45).unit();
    (l.p(0.0, -3.1, 9.4) + n * (1.32 * CALF), n)
}

fn calf(cfg: &Cfg) -> Vec<Op> {
    let l = calf_frame();
    let mut o = vec![
        add(union![0.9;
            l.tube(&[[0.0, 3.1, 7.1], [0.0, 1.0, 6.95], [0.0, -1.5, 7.0]], &[1.65, 1.75, 1.75]),
            l.ell([0.0, -1.5, 7.2], [1.7, 1.7, 2.05]),
            l.ell([0.0, 2.9, 7.2], [1.65, 1.6, 1.85])], 0.1),
        add(l.tube(&[[0.0, -1.7, 7.8], [0.0, -3.0, 9.3], [0.0, -4.0, 11.0]], &[1.55, 1.25, 1.02]), 0.6),
        add(l.ell_r([0.0, 4.5, 7.6], [0.5, 0.55, 0.85], rot(25.0, 0.0, 0.0)), 0.2), // scut
    ];
    let thin = cfg.pick(0.42, 0.55);
    for s in [-1.0, 1.0] {
        // forelegs braced ahead, hind legs under the belly: it will not be led
        let f = [[s * 0.95, -1.7, 6.6], [s * 1.0, -2.35, 3.7], [s * 1.1, -3.15, 1.2]];
        let h = [[s * 1.0, 2.9, 6.7], [s * 1.05, 2.0, 4.6], [s * 1.05, 3.2, 3.0], [s * 1.1, 2.35, 1.15]];
        o.push(add(l.ell_r([s * 0.95, -1.8, 6.2], [0.78, 1.0, 1.6], rot(-12.0, 0.0, 0.0)), 0.35));
        o.push(add(l.cone(f[0], f[1], 0.85, 0.52), 0.3));
        o.push(add(l.sphere(f[1], 0.6), 0.12)); // knee
        o.push(add(l.cone(f[1], f[2], 0.5, thin), 0.1));
        o.push(add(l.ell_r([s * 1.0, 2.75, 5.9], [0.85, 1.35, 1.75], rot(20.0, 0.0, 0.0)), 0.4));
        o.push(add(l.cone(h[0], h[1], 1.1, 0.68), 0.3));
        o.push(add(l.cone(h[1], h[2], 0.66, 0.5), 0.15));
        o.push(add(l.sphere(h[2], 0.56), 0.12)); // hock
        o.push(add(l.cone(h[2], h[3], 0.5, thin), 0.1));
        for a in [f[2], h[3]] {
            let fet = l.p(a[0], a[1], a[2]);
            o.push(add(Sphere(fet, 0.56 * CALF), 0.1));
            o.extend(deer::hoof(cfg, l.p(a[0], a[1] - 0.45, 0.05), l.dir(0.0, -1.0, 0.0), UP, fet, 0.62 * CALF));
        }
    }
    if !cfg.fdm {
        // the spots of its first coat, on the side to the front and over the back
        for (y, z) in [(-1.2, 8.3), (-0.2, 7.6), (0.7, 8.4), (1.6, 7.5), (2.5, 8.3), (3.2, 7.4), (-0.8, 6.6), (0.6, 6.5)] {
            let q = l.p(0.0, y, z - 0.2);
            let out = l.dir(1.0, 0.0, 0.7 * (z - 7.0));
            o.push(sub(Ellipsoid(q + out.unit() * (1.83 * CALF), v(0.36, 0.36, 0.22), basis(out, UP)), 0.06));
        }
    }
    // mane between the ears and down the neck
    for (y, z, k) in cfg.choose(vec![(-3.5, 11.6, 1.0), (-2.9, 10.7, 1.1), (-2.2, 9.7, 1.1), (-1.5, 9.1, 1.0)], vec![(-3.2, 11.2, 1.2), (-1.9, 9.5, 1.2)]) {
        for x in [-0.35, 0.35] {
            o.push(add(l.cone([x, y - 0.3, z - 0.5], [1.9 * x, y + 0.85, z - 0.2], 0.5 * k, cfg.pick(0.28, 0.44)), 0.12));
        }
    }
    // head: long face, lids half down, ears laid back
    let h = calf_head();
    o.push(add(Cone(l.p(0.0, -3.9, 10.8), h.p(0.0, 0.5, -0.2), 1.0 * CALF, 1.55 * h.s), 0.3));
    o.extend(deer::head(&h, [[0.0, -0.6, -1.2], [0.0, -4.9, -2.2], [0.0, -5.6, -1.9]]));
    o.push(sub(h.tube(&[[-0.95, -5.2, -1.0], [0.0, -7.2, -1.15], [0.95, -5.2, -1.0]], &[cfg.pick(0.2, 0.3)]), 0.06)); // mouth
    for s in [-1.0, 1.0] {
        o.push(sub(h.ell([s * 1.45, -1.8, 0.35], [0.5, 0.85, 0.62]), 0.1));
        o.push(add(h.sphere([s * 1.15, -1.8, 0.3], 0.68), 0.03));
        o.push(add(h.ell_r([s * 1.35, -1.8, 0.78], [0.55, 0.95, 0.42], rot(0.0, s * -14.0, 0.0)), 0.08)); // heavy lid
        o.push(sub(h.ell_r([s * 0.72, -6.75, 0.35], [0.24, 0.48, 0.3], rot(0.0, 0.0, s * 35.0)), 0.06));
        let (a, b) = (h.p(s * 1.2, 0.7, 0.6), h.p(s * 4.4, 2.6, 0.7));
        let m = basis(b - a, h.dir(0.0, -0.5, 1.0));
        o.push(add(Ellipsoid(mix(a, b, 0.52), v(1.15 * h.s, cfg.pick(0.36, 0.48), 2.05 * h.s), m), 0.15));
        o.push(sub(Ellipsoid(mix(a, b, 0.55) + m.0[1] * 0.42, v(0.62 * h.s, 0.25, 1.4 * h.s), m), 0.08));
    }
    // halter: noseband, cheek straps, headband; the lead goes into its mouth and hangs out on the other side
    let t = cfg.pick(0.28, 0.42);
    let band = |y: f64, rx: f64, rz: f64, z: f64| -> Vec<[f64; 3]> { round(17, 0.0).map(|a| { let a = a * 17.0 / 16.0; [rx * a.cos(), y, z + rz * a.sin()] }).collect() };
    o.push(add(h.tube(&band(-3.7, 1.5, 1.75, -0.55), &[t]), 0.06));
    o.push(add(h.tube(&band(-0.4, 1.78, 1.95, -0.25), &[t]), 0.06));
    for s in [-1.0, 1.0] {
        o.push(add(h.tube(&[[s * 1.5, -3.7, -0.6], [s * 1.75, -2.2, -0.85], [s * 1.75, -0.4, -0.6]], &[t]), 0.08));
        o.push(add(h.sphere([s * 1.5, -3.7, -0.6], cfg.pick(0.62, 0.8)), 0.06));
    }
    let r = cfg.pick(0.36, 0.48);
    let lead = [h.p(1.5, -3.7, -0.7), h.p(2.4, -4.6, -2.2), h.p(1.7, -5.8, -1.5), h.p(0.0, -6.4, -1.1), h.p(-1.5, -5.7, -1.3), h.p(-2.2, -5.3, -3.6), h.p(-2.4, -5.4, -6.6)];
    o.push(add(curve(&lead, &[r]), 0.06));
    o.push(add(curve(&[lead[6], lead[6] - UP * 0.8, lead[6] - UP * 1.6 + v(0.2, 0.0, 0.0)], &[r, 0.55, cfg.pick(0.34, 0.5)]), 0.05)); // frayed end
    o
}

/// Hay, tied in a bundle, and what the ground carries.
fn yard(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1761, &[(9.4, 1.6), (-9.4, -4.2), (3.4, -9.8)]);
    let c = at(-6.3, 5.0, TURF);
    let d = v(0.9, -0.35, 0.12).unit();
    let mut rng = Rng::new(1761);
    o.push(add(union![0.5; Cone(c - d * 2.6 + UP * 1.7, c + UP * 1.6, 1.85, 1.45), Cone(c + UP * 1.6, c + d * 2.8 + UP * 1.7, 1.45, 1.9)], 0.05));
    let m = basis(d, UP);
    for i in 0..cfg.choose(30, 13) {
        // stalks along the bundle, sticking out at both ends
        let a = 6.283 * (i as f64 + rng.uniform(-0.3, 0.3)) / cfg.pick(15.0, 6.5);
        let e = m.0[0] * a.cos() + m.0[1] * a.sin();
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let q = c + UP * 1.6 + e * 1.38;
        let end = c + UP * 1.7 + d * (s * rng.uniform(3.2, 4.0)) + e * rng.uniform(1.6, 2.1);
        o.push(add(curve(&[q, mix(q, end, 0.55), end], &[cfg.pick(0.36, 0.5), cfg.pick(0.3, 0.46)]), 0.08));
    }
    for s in [-0.4, 0.4] {
        o.push(add(hoop(c + UP * 1.6 + d * s, d, 1.5, cfg.pick(0.32, 0.45)), 0.06));
    }
    o.extend(litter(
        cfg,
        &[(-1.6, -8.6, 40.0), (1.4, -7.8, 170.0), (6.6, -7.4, 80.0), (7.8, -1.6, 230.0), (-4.6, -1.4, 320.0), (6.4, 4.0, 15.0), (3.0, 7.0, 110.0), (-0.6, 6.0, 260.0), (-7.6, -6.6, 140.0), (-9.4, 0.6, 60.0)],
        0.95,
    ));
    o
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let mut o = Vec::new();
    for s in [-1.0, 1.0] {
        // leggings rolled to the knee, bare shins, soft shoes
        let fwd = b.stand.dir(0.4 * s, -1.0, 0.0);
        let (k, a) = two_bone(b.hip(s), b.stand.p(1.75 * s, 0.4 + 0.5 * s, sole(0.95)), 4.4, 4.3, fwd);
        o.extend(bare_leg([b.hip(s), k, a], b.stand.dir(0.0, 1.0, 0.0), 0.92));
        let d = (a - k).unit();
        let end = mix(k, a, 0.16);
        o.push(add(union![0.4; Cone(b.hip(s), k, 1.65, 1.42), Cone(k, end, 1.42, 1.36)], 0.3));
        for t in [0.0, 0.5] {
            o.push(add(hoop(end + d * t, d, 1.22, cfg.pick(0.36, 0.46)), 0.06));
        }
        o.extend(shoe(a, fwd, 0.95));
        o.push(add(hoop(a + UP * 0.35, UP, 0.75, cfg.pick(0.29, 0.42)), 0.06));
    }
    o.push(add(union![0.8; Ellipsoid(b.stand.p(0.0, 0.15, 9.2), v(2.35, 1.95, 1.5), b.stand.r), Ellipsoid(b.trunk.p(0.0, 0.1, 10.4), v(2.15, 1.75, 1.6), b.trunk.r)], 0.3));
    let shirt = b.jerkin(0.93, -0.1);
    let mut vest = b.jerkin(1.02, 0.2);
    vest.rows[0] = [7.8, 2.85, 2.3, 0.0, 0.15];
    let half = |z: f64| interp(z, &[(7.8, 22.0), (10.6, 9.0), (14.0, 20.0), (16.2, 34.0), (17.0, 40.0)]);
    let mut late = vec![add(vest.band(24.0, 336.0, 8.2, 0.0, cfg.pick(0.32, 0.46)), 0.05)];
    for s in [-1.0, 1.0] {
        let edge: Vec<(f64, f64)> = [8.2, 10.0, 12.0, 14.0, 15.8].iter().map(|&z| (s * (half(z) + 3.0), z)).collect();
        late.push(add(curve(&vest.line(&edge, 0.0), &[cfg.pick(0.32, 0.46)]), 0.08));
    }
    // the buckle, two leaves that hook together
    for (s, d) in [(-1.0, -1.0), (1.0, 1.0)] {
        let (p, n) = vest.on(s * 5.0, 10.6, 0.3);
        late.extend(leaf(cfg, p, n, b.trunk.dir(d, 0.0, 0.25), 0.85));
    }
    // seams and folds on his back
    if !cfg.fdm {
        for a in [152.0, 208.0] {
            late.push(sub(curve(&vest.line(&[(a, 8.6), (a, 11.4), (180.0 + 0.8 * (a - 180.0), 14.6)], 0.0), &[0.11]), 0.05));
        }
    }
    o.push(add(vest, 0.12));
    o.push(front_opening(b.trunk, 7.6, 17.2, half));
    o.push(add(shirt, 0.05));
    o.push(b.neck(0.92));
    o.extend(late);
    // pouch at the back of his belt, an apple in it
    let j = b.jerkin(1.02, 0.2);
    let (p, n) = j.on(196.0, 9.2, 0.6);
    o.push(add(Ellipsoid(p - UP * 0.4, v(1.15, 0.85, 1.15), basis(UP, n)), 0.1));
    o.push(add(Sphere(p + UP * 0.85, 0.78), 0.05));
    o.push(add(rod(p + UP * 1.4, p + UP * 2.0 + n * 0.15, cfg.pick(0.28, 0.42)), 0.05));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = body().head;
    let mut o = face(cfg, &l, Mouth::Grit, (-0.05, -0.12), (0.45, 0.28), 0.0);
    o.extend(brows(cfg, &l, [(0.85, 0.75), (0.85, 0.75)], 0.18)); // inner ends up: he begs
    o.extend(combed(cfg, &l, [0.0, 2.5, -0.9], 98.0));
    o.extend(pointed_ears(cfg, &l, [1.7, 0.9, 1.1]));
    // tail of hair that has slid over his shoulder, a leaf in it
    o.push(add(hoop(l.p(0.0, 2.5, -0.9), l.dir(0.0, 1.0, -0.6), 0.45, cfg.pick(0.3, 0.44)), 0.06));
    for x in [-0.3, 0.3] {
        o.extend(lock(cfg, &l, &[[x, 2.4, -0.9], [x + 0.5, 3.1, -1.9], [x + 1.2, 2.7, -3.3]], [1.0, 0.0, 0.0], 0.3, 2, (0.42, 0.3), 0.1));
    }
    o.extend(leaf(cfg, l.p(-1.2, 0.7, 2.1), l.dir(-0.5, 0.2, 1.0), l.dir(-0.4, 1.0, 0.2), 0.75));
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let rolled: Sleeve = |c, [sh, e, w]| sleeved(c, sh, e, w, 0.93);
    // the brush: a block with bristles, a strap over his hand
    let (q, n) = brushed();
    let l = calf_frame();
    let along = l.dir(0.0, -0.7, 0.85).perp(n).unit();
    let m = crate::geom::M3([along.cross(n), along, n]);
    let k = Local(q + n * 0.3, m, 1.0);
    let mut o = vec![add(k.cuboid([0.0, 0.0, 0.75], [0.95, 1.7, 0.4], 0.25), 0.05)];
    for y in cfg.choose(vec![-1.3, -0.8, -0.27, 0.27, 0.8, 1.3], vec![-1.15, 0.0, 1.15]) {
        for x in cfg.choose(vec![-0.6, 0.0, 0.6], vec![-0.45, 0.45]) {
            o.push(add(k.cone([x, y, 0.7], [1.05 * x, y, -0.55], cfg.pick(0.27, 0.42), cfg.pick(0.27, 0.42)), 0.05));
        }
    }
    let c = k.p(0.0, 0.0, 1.0);
    let sh = b.shoulder(-1.0);
    o.extend(holding(cfg, sh, Hold { c, axis: along, rh: 0.5, out: n + UP * 0.2, thumb: 1.0 }, v(-1.0, 0.7, 0.3), rolled).0);
    // his left arm lies over the calf's back, the apple hangs before its flank
    let apple = at(2.3, -7.3, 10.4);
    let sh = b.shoulder(1.0);
    o.push(add(Sphere(apple, 1.05), 0.0));
    o.push(sub(Sphere(apple + v(0.0, -0.35, 1.2), 0.42), 0.15));
    o.push(add(curve(&[apple + v(0.0, -0.3, 0.6), apple + v(0.05, -0.4, 1.2), apple + v(0.3, -0.55, 1.6)], &[cfg.pick(0.28, 0.42)]), 0.05));
    o.extend(leaf(cfg, apple + v(0.1, -0.45, 1.25), v(0.0, -0.4, 1.0), v(-0.8, -0.5, 0.2), 0.6));
    let hold = Hold { c: apple, axis: v(1.0, -0.15, 0.0), rh: 0.95, out: v(0.05, 0.75, 0.65), thumb: -1.0 };
    o.extend(holding(cfg, sh, hold, v(0.55, 0.1, -1.0), rolled).0);
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = yard(cfg);
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(calf(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.5)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
