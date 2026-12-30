//! Fur-bearing trout (#2582), Small, 25 mm base: the trout of American and Icelandic folklore with a thick coat of fur, grown against the cold
//! water or, in another tale, from bottles of hair tonic that were spilled into the Arkansas River. It stands on its tail in the shallows and
//! combs itself, with a bottle in the other fin.
use crate::geom::{basis, linspace, rot, v, V3, UP};
use crate::kits::folk::{at, boulder, curve, spline, Local};
use crate::kits::legends::{blades, eye, floor, fur, water};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Ellipsoid, Op, Tube};
use crate::{figure, union, Built, Cfg, Result};

const DIAM: f64 = 25.0;
const BACK: [V3; 5] = [at(0.4, 1.6, 0.9), at(1.0, 2.2, 3.6), at(0.4, 1.6, 7.4), at(-0.2, 0.2, 11.4), at(-0.2, -0.9, 14.0)];
const HEAD: V3 = at(-0.2, -1.4, 14.6);

/// Bottle of tonic in the frame l: standing on the origin, 4.6 units high, its label toward -y.
fn bottle(cfg: &Cfg, l: &Local) -> Vec<Op> {
    let t = cfg.pick(0.12, 0.18);
    vec![
        add(l.disc([0.0, 0.0, 0.0], [0.0, 0.0, 2.9], 1.15, 1.1, 0.2), 0.05),
        add(l.cone([0.0, 0.0, 2.6], [0.0, 0.0, 3.6], 0.95, 0.5), 0.1),
        add(l.disc([0.0, 0.0, 3.3], [0.0, 0.0, 4.6], 0.52, 0.52, 0.08), 0.03),
        sub(l.cone([-0.6, -1.12, 1.9], [0.6, -1.12, 1.9], t, t), 0.03),
        sub(l.cone([-0.6, -1.12, 1.2], [0.6, -1.12, 1.2], t, t), 0.03),
    ]
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let p = spline(&BACK, 6);
    let r: Vec<f64> = linspace(0.0, 1.0, p.len()).map(|t| crate::kits::folk::interp(t, &[(0.0, 1.0), (0.2, 1.5), (0.55, 2.6), (0.85, 2.35), (1.0, 1.9)])).collect();
    let mut o = vec![add(Tube::new(&p, &r, true), 0.0)];
    let limbs = [(BACK[4], BACK[2]), (BACK[2], BACK[0])];
    let coat = fur(cfg, &o, &limbs, 1.1, (0.36, 1.9), 2660, |q| q[2] > at(0.0, 0.0, 1.6)[2]);
    o.extend(coat);
    // a ruff where the head begins
    for a in linspace(0.0, 5.89, cfg.choose(16, 10)) {
        let d = v(a.sin(), -a.cos(), 0.0);
        let c = BACK[4] - UP * 0.6 + d * 1.7;
        o.push(add(curve(&[c, c + d * 0.9 - UP * 1.0, c + d * 1.3 - UP * 2.5], &[0.5, 0.5, cfg.pick(0.26, 0.45)]), 0.12));
    }
    // tail fin, spread on the bed of the river; back fin
    let t = cfg.pick(0.38, 0.55);
    for s in [-1.0, 1.0] {
        o.push(add(Ellipsoid(at(0.4 + 2.3 * s, 1.2, 1.0), v(2.7, 0.7, 1.1), rot(0.0, 12.0 * s, 18.0 * s)), 0.35));
        if !cfg.fdm {
            for k in [-0.35, 0.0, 0.35] {
                let c = at(0.4 + 2.6 * s, 0.55, 1.05 + k);
                o.push(sub(Cone(c, c + v(2.0 * s, 0.5, 1.2 * k), 0.13, 0.13), 0.05));
            }
        }
    }
    o.push(add(Ellipsoid(at(0.3, 4.0, 8.4), v(t, 1.5, 2.0), rot(-18.0, 0.0, 0.0)), 0.3));
    o
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(-14.0, 0.0, 12.0), 1.0);
    let mut o = vec![
        add(union![0.6; l.ell([0.0, 0.0, 0.0], [1.85, 2.4, 2.1]), l.cone([0.0, -1.2, 0.0], [0.0, -3.2, 0.1], 1.5, 0.95)], 0.4),
        sub(l.ell([0.0, -4.0, -0.45], [1.3, 1.5, 0.36]), 0.08), // content
    ];
    for s in [-1.0, 1.0] {
        o.extend(eye(cfg, &l, [s * 1.25, -1.5, 0.75], 0.68, [0.6 * s, -1.0, 0.0], [0.42, 0.42]));
        o.push(add(l.tube(&[[s * 0.8, -2.3, 1.3], [s * 1.55, -1.9, 1.55], [s * 1.95, -1.0, 1.15]], &[cfg.pick(0.3, 0.42)]), 0.1));
        o.push(sub(l.tube(&[[s * 1.5, 0.7, 1.5], [s * 2.0, 0.35, 0.0], [s * 1.5, 0.7, -1.5]], &[cfg.pick(0.16, 0.22)]), 0.05)); // gill
        // mustache: the tonic works everywhere
        for (z, w) in cfg.choose(vec![(0.1, 1.5), (-0.2, 1.0)], vec![(0.0, 1.3)]) {
            o.push(add(l.tube(&[[s * 0.3, -4.0, z], [s * 0.9, -3.9, z - 0.3], [s * (0.6 + w), -3.4, z - 0.9]], &[0.36, 0.36, cfg.pick(0.24, 0.42)]), 0.08));
        }
    }
    // parted hair, freshly combed
    for (i, x) in linspace(-1.3, 1.3, cfg.choose(7, 5)).enumerate() {
        let s = if x < -0.3 { -1.0 } else { 1.0 };
        let y = -0.9 + 0.25 * (i % 2) as f64;
        o.push(add(l.tube(&[[x, y, 1.7], [x + 0.8 * s, y + 0.5, 2.5], [x + 1.7 * s, y + 1.3, 1.7]], &[0.45, 0.45, cfg.pick(0.26, 0.45)]), 0.12));
    }
    o
}

/// Pectoral fins used as arms: the right one with the comb, the left one with the bottle.
fn fins(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    let comb = HEAD + v(-3.3, -1.0, 1.4);
    let flask = at(3.9, -2.9, 8.2);
    for (s, h, e) in [(-1.0, comb - v(0.5, 0.0, 1.6), at(-4.4, -0.8, 10.6)), (1.0, flask + v(-0.9, 0.7, 1.6), at(3.4, 0.0, 9.0))] {
        o.push(add(curve(&[at(1.7 * s, 0.2, 11.0), e, h], &[0.8, 0.85, 0.8]), 0.25));
        // the end of the fin closes round what it holds
        for k in cfg.choose(vec![-0.7, 0.0, 0.7], vec![-0.5, 0.5]) {
            o.push(add(Cone(h + UP * k, h + UP * k + v(0.9, -0.9, 0.0) * if s < 0.0 { 0.9 } else { 1.0 }, 0.5, cfg.pick(0.36, 0.5)), 0.12));
        }
    }
    // comb: its back upright, the teeth in the hair
    let l = Local(comb, basis(UP, v(0.0, 1.0, 0.0)), 1.0);
    let t = cfg.pick(0.36, 0.5);
    o.push(add(l.cuboid([-0.5, 0.0, 0.0], [0.45, t, 2.1], 0.12), 0.05));
    for z in cfg.choose(vec![-1.7, -0.85, 0.0, 0.85, 1.7], vec![-1.6, 0.0, 1.6]) {
        o.push(add(l.cone([-0.4, 0.0, z], [1.5, 0.0, z], t, cfg.pick(0.3, 0.5)), 0.04));
    }
    o.extend(bottle(cfg, &Local(flask, rot(0.0, 10.0, 24.0), 0.95)));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, water(2661, vec![[0.4, 1.4, 7.0], [-6.4, -5.4, 4.5]]))];
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    ops.extend(fins(cfg));
    // an empty bottle in the river
    ops.extend(bottle(cfg, &Local(at(-7.6, -3.6, 0.8), basis(v(0.55, -0.8, 0.12), UP * -1.0), 0.95)));
    for (i, (x, y, r)) in [(6.8, 5.2, 2.2), (8.6, 1.6, 1.4), (-6.8, 5.6, 1.9), (5.6, -7.4, 1.3)].into_iter().enumerate() {
        ops.push(add(boulder(at(x, y, 0.4), v(1.15 * r, r, 0.75 * r), rot(0.0, 0.0, 50.0 * i as f64), 2662 + i as u64), 0.15));
    }
    ops.extend(blades(cfg, at(-4.8, 7.8, 0.3), 5.2, cfg.choose(7, 5), 2668));
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", (HEAD + UP * 2.3 - at(0.0, 0.0, 0.0))[2])])
}
