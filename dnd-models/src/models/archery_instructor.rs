//! Archery Instructor (#1762), elf, Medium NPC, 25 mm base: with the tip of an arrow she shows the pupil which foot is wrong. In
//! the target behind her one arrow has split another: hers. The pupil's has nailed down a glove. It is her glove.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::arctic;
use crate::kits::bow::bow_ops;
use crate::kits::faces::{pointed_ears, woman, Woman};
use crate::kits::folk::*;
use crate::kits::forest_folk::*;
use crate::kits::garb::{arrow_ops, quiver_ops};
use crate::kits::rustic::Hold;
use crate::kits::steppe_folk::{sleeve_on, turf, TURF};
use crate::sdf::{add, rod, sub, Cone, Op, Sphere};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// The target: its middle, and the way it looks.
const BUTT: V3 = v(-6.6, 4.7, H + 4.1);
const LOOKS: V3 = v(-0.12, -1.0, 0.16);
const BUTT_R: f64 = 3.3;

fn body() -> Body {
    Body::new(at(0.2, 0.9, TURF - 0.05), rot(0.0, 0.0, -4.0), rot(1.0, 0.0, -12.0), rot(7.0, 4.0, -34.0), 0.93)
}
/// Where her right hand has the arrow, and where that points.
fn pointer() -> (V3, V3) {
    (at(-4.3, -3.5, 15.3), v(-0.35, -0.86, -0.34).unit())
}
/// Grip of the bow, and the way its upper limb goes.
fn bow() -> (V3, V3) {
    (at(4.7, -0.3, 9.0), v(0.12, -0.52, 1.0).unit())
}

fn range(cfg: &Cfg) -> Vec<Op> {
    let mut o = turf(cfg, DIAM, 1762, &[(8.6, -4.6), (-9.6, -2.4), (0.4, 9.4), (8.8, 5.6), (-2.6, -9.6)]);
    let n = LOOKS.unit();
    let c = BUTT;
    // coiled straw, stitched, on a frame of three legs
    o.push(add(Disc(c + n * 0.75, c - n * 0.75, BUTT_R, 0.35), 0.0));
    for r in cfg.choose(vec![0.55, 1.1, 1.65, 2.2, 2.75, 3.2], vec![1.0, 2.0, 3.1]) {
        o.push(add(hoop(c + n * 0.62, n, r, cfg.pick(0.3, 0.45)), 0.04));
    }
    let l = Local(c, crate::geom::basis(n, UP), 1.0); // z: off the target
    if !cfg.fdm {
        for a in round(10, 0.3) {
            for r in [0.85, 1.4, 1.95, 2.5] {
                let a = a + 0.4 * r;
                o.push(sub(l.tube(&[[r * a.cos(), r * a.sin(), 0.98], [(r + 0.3) * (a + 0.12).cos(), (r + 0.3) * (a + 0.12).sin(), 0.98]], &[0.1]), 0.04));
            }
        }
    }
    let top = c - n * 0.9 + UP * 2.9;
    for (x, y) in [(-9.0, 5.0), (-4.3, 6.2), (-6.9, 8.6)] {
        o.push(add(rod(at(x, y, 0.2), top + (top - at(x, y, 0.2)).unit() * 0.7, cfg.pick(0.48, 0.55)), 0.08));
    }
    o.push(add(hoop(top, v(0.0, 0.3, 1.0), 0.62, cfg.pick(0.32, 0.45)), 0.08));
    // her two arrows: the second has split the shaft of the first down to the straw
    let s = c + n * 0.6;
    let r = cfg.r_haft(0.45);
    let e = s + n * 5.4;
    o.extend(arrow_ops(cfg, e, -n, 5.4, 0.9, false, 1762, false, true));
    for (k, side) in [(0.0, l.dir(1.0, 0.15, 0.0)), (1.0, l.dir(-1.0, 0.1, 0.0))] {
        let q = |t: f64, out: f64| s + n * t + side * out;
        o.push(add(curve(&[q(-0.1, 0.1), q(1.4, 0.3), q(2.6, 0.95), q(3.4 - 0.4 * k, 1.75)], &[r, 0.85 * r, cfg.pick(0.36, 0.45), cfg.pick(0.3, 0.45)]), 0.06));
    }
    // a third in the rim
    let m = l.p(1.9, 1.2, 0.6);
    o.extend(arrow_ops(cfg, m + (n + UP * 0.12) * 4.2, (n + UP * 0.12) * -1.0, 4.3, 0.85, false, 1763, false, true));
    o
}

/// The dropped glove, palm down, with the pupil's arrow through it.
fn glove(cfg: &Cfg) -> Vec<Op> {
    let c = at(3.6, -7.0, TURF + 0.35);
    let f = v(-0.75, -0.45, 0.02).unit();
    let mut o = arctic::hand(cfg, c, f, UP * -1.0, 1.15, true, [(4.0, 1.0), (7.0, 1.05), (3.0, 1.0), (9.0, 0.95)], 0.0);
    o.push(add(Cone(c - f * 0.7, c - f * 2.2 + UP * 0.12, 0.62, 0.85), 0.15));
    o.push(add(hoop(c - f * 2.25 + UP * 0.12, f, 0.75, cfg.pick(0.27, 0.42)), 0.05));
    o.push(sub(Cone(c - f * 2.7 + UP * 0.12, c - f * 1.6 + UP * 0.1, 0.55, 0.3), 0.05));
    let d = v(0.22, 0.3, 1.0).unit();
    o.extend(arrow_ops(cfg, c + d * 6.2, d * -1.0, 6.6, 0.95, false, 1764, false, true));
    o
}

fn mantle() -> Cloth {
    fn folds(a: f64, z: f64) -> f64 {
        0.17 * ((15.0 - z) / 4.0).clamp(0.0, 1.0) * (8.0 * a).cos()
    }
    let rows = vec![[9.8, 3.15, 2.75, 0.0, 0.75], [12.6, 2.95, 2.35, 0.0, 0.5], [15.2, 2.75, 1.8, 0.0, 0.3], [16.4, 1.85, 1.45, 0.0, 0.3], [17.3, 1.45, 1.4, 0.0, 0.25]];
    Gown { rows, folds, frame: body().trunk }
}

fn clothes(cfg: &Cfg) -> Vec<Op> {
    fn folds(a: f64, z: f64) -> f64 {
        0.12 * ((9.0 - z) / 3.0).clamp(0.0, 1.0) * (7.0 * a).cos()
    }
    let b = body();
    let mut o = b.boot(cfg, -1.0, (-1.8, -0.9), 0.5);
    o.extend(b.boot(cfg, 1.0, (1.8, 0.5), 0.75));
    // tunic, slit at the sides
    let k: Cloth = Gown { rows: vec![[5.2, 2.95, 2.7, 0.0, 0.0], [8.0, 2.6, 2.3, 0.0, 0.05], [10.2, 2.15, 1.75, 0.0, 0.05]], folds, frame: b.stand };
    let mut late = vec![add(k.band(-180.0, 180.0, 5.6, 0.0, cfg.pick(0.32, 0.46)), 0.05)];
    for a in [-82.0, 82.0] {
        late.push(sub(curve(&k.line(&[(a, 5.0), (a, 6.6), (a, 7.8)], 0.0), &[cfg.pick(0.24, 0.3), 0.18, 0.1]), 0.06));
    }
    let g = b.jerkin(0.87, 0.05);
    late.push(add(g.band(-180.0, 180.0, 9.6, 0.1, cfg.pick(0.44, 0.54)), 0.06));
    let (p, n) = g.on(0.0, 9.6, 0.5);
    late.push(add(hoop(p, n, 0.6, cfg.pick(0.28, 0.42)), 0.05));
    late.push(add(curve(&[p, p - UP * 1.0 + n * 0.15, p - UP * 2.4 + n * 0.45], &[cfg.pick(0.34, 0.46)]), 0.08));
    // breast guard of leather on the side of the string
    late.push(add(crate::sdf::Ellipsoid(g.on(28.0, 13.2, 0.0).0, v(1.35, cfg.pick(0.42, 0.55), 1.45), crate::geom::M3([UP.cross(g.on(28.0, 13.2, 0.0).1), g.on(28.0, 13.2, 0.0).1, UP])), 0.08));
    for (a, z) in [(-46.0, 15.6), (-70.0, 11.6)] {
        late.push(add(curve(&[g.on(10.0, 13.6 + 0.35 * (z - 13.6), 0.2).0, g.on(0.5 * a, 0.5 * (13.4 + z), 0.12).0, g.on(a, z, 0.1).0], &[cfg.pick(0.28, 0.44)]), 0.06));
    }
    // the quiver's strap
    late.push(add(curve(&g.line(&[(64.0, 10.4), (30.0, 11.4), (-8.0, 13.2), (-40.0, 15.4)], 0.22), &[cfg.pick(0.34, 0.46)]), 0.06));
    o.push(add(k, 0.12));
    o.push(add(g, 0.12));
    o.push(b.neck(0.85));
    o.extend(cloak(cfg, mantle, &[(9.8, 96.0), (13.0, 82.0), (15.4, 56.0), (17.3, 30.0)]));
    let m = mantle();
    late.push(add(m.band(98.0, 262.0, 10.15, 0.0, cfg.pick(0.32, 0.46)), 0.05));
    let c = b.trunk.p(0.0, -1.95, 15.9);
    late.push(add(Sphere(c, 0.52), 0.06));
    late.push(add(curve(&[m.on(-52.0, 15.9, 0.0).0, c, m.on(52.0, 15.9, 0.0).0], &[cfg.pick(0.29, 0.44)]), 0.08));
    o.extend(late);
    let t = b.trunk;
    o.extend(quiver_ops(cfg, t.p(1.7, 3.6, 7.6), t.p(-1.3, 3.35, 14.4), 1.15, cfg.choose(5, 3), 0.85, 1762));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    let l = b.head;
    let who = Woman { look: (-0.08, -0.05), brows: [0.3, 0.05], nose: (0.56, 0.26), broad: 0.94, mouth: [[-0.55, -1.98, -1.22], [-0.2, -2.12, -1.35], [0.2, -2.12, -1.37], [0.5, -1.98, -1.45]] };
    let mut o = woman(cfg, &l, &who);
    o.extend(wrinkles(cfg, &l));
    o.extend(pointed_ears(cfg, &l, [1.7, 0.9, 1.1]));
    // patch over her left eye, its cord round the head
    o.push(add(l.ell_r([0.72, -1.86, 0.02], [0.66, 0.36, 0.6], rot(0.0, 0.0, 14.0)), 0.04));
    let cord: Vec<[f64; 3]> = linspace(0.0, 360.0, 25)
        .map(|a| {
            let (s, c) = a.to_radians().sin_cos();
            // lower at her left eye, over the right brow
            [2.02 * s, 0.3 - 2.32 * c, 0.75 + 0.35 * c - 0.32 * s - if (10.0..60.0).contains(&a) { 0.25 } else { 0.0 }]
        })
        .collect();
    o.push(add(l.tube(&cord, &[cfg.pick(0.25, 0.4)]), 0.05));
    // the scar runs out from under it
    o.push(sub(l.tube(&[[0.85, -1.98, -0.55], [1.02, -1.88, -0.95], [0.95, -1.75, -1.4]], &[cfg.pick(0.1, 0.16)]), 0.03));
    // gray plait over her left shoulder
    let g = mantle();
    let p = [l.p(0.3, 2.2, 0.4), l.p(1.3, 2.0, -1.5), g.on(100.0, 16.2, 0.55).0, g.on(52.0, 14.9, 0.6).0, g.on(40.0, 12.6, 0.7).0, g.on(38.0, 10.6, 0.5).0];
    o.extend(plait(cfg, &p, b.trunk.dir(0.6, -1.0, 0.2), 0.88));
    o
}

/// Bracer on the forearm: a stiff cuff with three straps.
fn bracer(cfg: &Cfg, e: V3, w: V3) -> Vec<Op> {
    let d = (w - e).unit();
    let mut o = vec![add(Cone(mix(e, w, 0.24), mix(e, w, 0.82), 1.32, 1.06), 0.05)];
    for t in cfg.choose(vec![0.26, 0.53, 0.8], vec![0.3, 0.76]) {
        o.push(add(hoop(mix(e, w, t), d, 1.34 - 0.45 * (t - 0.24), cfg.pick(0.27, 0.42)), 0.04));
    }
    o
}

fn arms(cfg: &Cfg) -> Vec<Op> {
    let b = body();
    // the arrow that points
    let (c, d) = pointer();
    let mut o = arrow_ops(cfg, c - d * 2.6, d, 6.7, 0.9, false, 1765, true, true);
    let sh = b.shoulder(-1.0);
    let (p, e, w) = holding(cfg, sh, Hold { c, axis: d, rh: cfg.r_haft(0.42), out: sh - c, thumb: 1.0 }, v(-0.6, 0.3, -1.0), sleeve_on);
    o.extend(p);
    o.extend(bracer(cfg, e, w));
    // the bow at her side, its lower end on the turf
    let (g, u) = bow();
    let back = v(0.0, 1.0, 0.0).perp(u).unit();
    o.extend(bow_ops(cfg, g, u, back, 19.4, 1.0, g + back * 1.0));
    let sh = b.shoulder(1.0);
    let (p, e, w) = holding(cfg, sh, Hold { c: g, axis: u, rh: 0.6, out: sh - g, thumb: 1.0 }, v(0.8, 0.8, -0.2), sleeve_on);
    o.extend(p);
    o.extend(bracer(cfg, e, w));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = range(cfg);
    ops.extend(glove(cfg));
    ops.extend(clothes(cfg));
    ops.extend(head(cfg));
    ops.extend(arms(cfg));
    let crown = body().head.p(0.0, 0.05, 2.3)[2] - H;
    figure(finish(cfg, field(cfg, &ops, 0.115), DIAM)?, &[("crown", crown)])
}
