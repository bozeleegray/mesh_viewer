//! Larva (#1063), Medium, 25 mm base: it was somebody once. A crown has slid down over one ear; in the cracked mirror it still sees the
//! face that the crown fitted.
use crate::geom::{basis, linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, boulder, curve, H};
use crate::kits::great_dragon::crown;
use crate::kits::larva::{body, facing, head};
use crate::kits::legends::floor;
use crate::kits::{folklore, place, sculpt};
use crate::sdf::{add, sub, Cone, Local, Op, Ring};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Tail to neck.
const LINE: [V3; 8] = [
    at(8.0, -3.6, 1.5), at(8.2, 2.0, 2.4), at(4.6, 6.4, 3.0), at(-1.0, 6.6, 3.3), at(-3.4, 3.2, 5.0), at(-1.6, 1.4, 9.4), at(0.6, 1.8, 13.6), at(0.2, 0.0, 17.2),
];
const HEAD: V3 = at(-0.6, -1.9, 19.2);
/// Middle of the mirror.
const MIRROR: V3 = at(-5.9, -5.6, 4.1);

/// Hand mirror, propped against a stone, and in it a face with a crown.
fn mirror(cfg: &Cfg) -> Vec<Op> {
    let n = v(0.5, -0.55, 0.67).unit(); // half to the larva, half to the viewer
    let l = Local { c: MIRROR, r: basis(n, UP), s: 1.0 };
    let p = |x: f64, y: f64, z: f64| l.p(v(x, y, z));
    let foot = p(0.0, -5.6, 0.0);
    let mut o = vec![
        add(boulder(at(MIRROR[0] - 1.0, MIRROR[1] + 1.1, 1.6), v(2.3, 2.2, 2.6), rot(0.0, 0.0, 25.0), 1101), 0.1),
        add(boulder(at(MIRROR[0] - 2.4, MIRROR[1] + 2.6, 0.9), v(1.7, 1.6, 1.7), rot(0.0, 0.0, 70.0), 1102), 0.1),
        add(sculpt::disc(p(0.0, 0.0, -0.55), p(0.0, 0.0, 0.3), 2.7, 2.7, 0.1), 0.05),
        add(Ring(p(0.0, 0.0, 0.25), n, 2.75, 0.5), 0.08),
        add(Cone(p(0.0, -2.7, 0.0), foot, 0.7, 0.55), 0.1),
    ];
    for i in 0..10 {
        // beads round the frame
        let (s, c) = (std::f64::consts::TAU * f64::from(i) / 10.0).sin_cos();
        o.push(add(l.sphere(v(2.95 * s, 2.95 * c, 0.4), 0.42), 0.05));
    }
    // the face
    o.push(add(l.ball(v(0.0, -0.25, 0.3), v(0.95, 1.2, 0.5)), 0.05));
    o.push(add(l.ball(v(0.0, -0.3, 0.75), v(0.2, 0.42, 0.24)), 0.08));
    for s in [-1.0, 1.0] {
        o.push(sub(l.ball(v(s * 0.4, 0.05, 0.85), v(0.24, 0.13, 0.2)), 0.04));
        o.push(add(l.cone(v(s * 0.95, 0.35, 0.3), v(s * 1.1, -1.1, 0.3), 0.28, 0.24), 0.06)); // hair
    }
    let smile: Vec<V3> = linspace(-0.4, 0.4, 5).map(|x| p(x, -0.95 + 0.8 * x * x, 0.72)).collect();
    o.push(sub(curve(&smile, &[0.12]), 0.03));
    let r = cfg.r_feature(0.24);
    o.push(add(l.cone(v(-0.85, 0.75, 0.45), v(0.85, 0.75, 0.45), r, r), 0.05));
    for x in [-0.8, 0.0, 0.8] {
        o.push(add(l.cone(v(x, 0.8, 0.45), v(1.1 * x, 1.6, 0.4), r, r), 0.05));
    }
    // a crack from the rim across the glass
    let crack = [p(2.4, 1.2, 0.38), p(1.5, 0.75, 0.38), p(1.35, 0.1, 0.38), p(1.9, -0.7, 0.38), p(1.6, -1.6, 0.38)];
    for w in crack.windows(2) {
        o.push(sub(Cone(w[0], w[1], cfg.pick(0.13, 0.2), cfg.pick(0.13, 0.2)), 0.02));
    }
    o
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(DIAM, folklore::earth(cfg, 1103))];
    o.extend(body(cfg, &LINE, 3.2, v(0.0, -1.0, -0.4)));
    let h = facing(HEAD, MIRROR - HEAD + v(0.0, 0.0, 6.5), 1.7);
    o.extend(head(cfg, &h, LINE[7], 1.0));
    // too big by now for what is under it: the crown hangs over one ear
    let k = place::Local::new(h.p(v(0.12, 0.25, 0.95)), h.r * rot(8.0, 16.0, 0.0), h.s);
    o.extend(crown(cfg, &k, 1.42));
    o.extend(mirror(cfg));
    // the trail behind the tail, cinders
    o.push(add(curve(&[LINE[0], at(7.4, -5.6, 0.8), at(5.0, -7.8, 0.6), at(1.4, -8.6, 0.5)], &[0.9, 0.7, 0.6, 0.4]), 0.3));
    for (x, y, r, i) in [(4.4, -3.4, 1.1, 0), (1.6, -5.6, 0.7, 1), (-9.6, 1.0, 1.0, 2), (-7.4, 6.8, 1.2, 3), (8.4, -6.8, 0.7, 4), (-1.4, -10.2, 0.8, 5)] {
        o.push(add(boulder(at(x, y, 0.45), v(r, 0.8 * r, 0.8 * r), M3::ID * rot(0.0, 0.0, 37.0 * i as f64), 1104 + i), 0.1));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", HEAD[2] + 3.1 - H)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }
}
