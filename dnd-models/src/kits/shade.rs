//! Living shadow (#1077; no Python original): wisps that come off a body, and the shade that rises from what a shadow dragon breathed on.
use crate::geom::{rot, v, UP, V3};
use crate::kits::folk::{curve, Local};
use crate::rng::Rng;
use crate::sdf::{add, sub, Op};
use crate::Cfg;

/// Tongue of shadow from p along d, l long, r thick at its root, which lies inside the body. bow: how far it swings to its side.
pub fn wisp(cfg: &Cfg, p: V3, d: V3, l: f64, r: f64, bow: f64) -> Op {
    let d = d.unit();
    let side = if d.cross(UP).len() > 0.1 { d.cross(UP).unit() } else { v(1.0, 0.0, 0.0) } * (bow * l);
    let line = [p - d * (0.5 * r), p + d * (0.4 * l) + side * 0.8, p + d * (0.75 * l) - side * 0.5, p + d * l + side + UP * (0.12 * l)];
    add(curve(&line, &[r, 0.85 * r, 0.6 * r, cfg.r_feature(0.22)]), 0.35 * r)
}

/// Wisps along a body given as (point, radius): on both sides, streaming toward its end and up. size: their length at its start and end.
pub fn trail(cfg: &Cfg, body: &[(V3, f64)], size: [f64; 2], seed: u64) -> Vec<Op> {
    let mut rng = Rng::new(seed);
    let n = body.len();
    let mut o = Vec::new();
    for i in 1..n {
        let (p, r) = body[i];
        let t = (p - body[i - 1].0).unit();
        let u = i as f64 / (n - 1) as f64;
        let side = t.cross(UP).unit();
        for s in [-1.0, 1.0] {
            let out = (side * s + UP * rng.uniform(0.2, 0.7)).unit();
            let l = (size[0] + (size[1] - size[0]) * u) * rng.uniform(0.8, 1.2);
            let thick = (0.4 * r).clamp(cfg.r_haft(0.45), 0.9);
            o.push(wisp(cfg, p + out * (0.8 * r), out * 0.8 + t * 1.1, l, thick, 0.2 * s));
        }
    }
    o
}

/// A person made of shadow in the frame l, 10 units high, that pulls itself out of the ground: head, shoulders, two long arms with three
/// claws, below the ribs only smoke. hands: where they reach.
pub fn shade(cfg: &Cfg, l: &Local, hands: [[f64; 3]; 2]) -> Vec<Op> {
    let k = l.s;
    let thin = cfg.r_haft(0.42 * k);
    let mut o = vec![
        add(l.tube(&[[0.6, 0.8, -0.3], [-0.5, 0.6, 2.2], [0.3, 0.2, 4.4], [0.0, 0.0, 6.6]], &[1.5 * k, 0.95 * k, 0.9 * k, 1.35 * k]), 0.3 * k),
        add(l.ell([0.0, 0.0, 6.8], [1.9, 1.05, 1.3]), 0.4 * k),
        add(l.cone([0.0, 0.0, 7.4], [0.0, -0.4, 8.8], 0.75, 0.7), 0.3 * k),
        add(l.ell([0.0, -0.5, 9.1], [0.95, 1.05, 1.2]), 0.2 * k),
        sub(l.ell([0.0, -1.5, 8.55], [0.36, 0.4, 0.5]), 0.08 * k),
    ];
    for (s, h) in [-1.0, 1.0].into_iter().zip(hands) {
        o.push(sub(l.sphere([s * 0.4, -1.4, 9.3], 0.3), 0.08 * k));
        let e = [0.5 * (h[0] + s * 1.7) + s * 1.1, 0.5 * h[1] + 0.5, 0.5 * (h[2] + 7.2) - 0.6];
        o.push(add(l.tube(&[[s * 1.5, 0.0, 7.3], e, h], &[0.7 * k, thin, thin]), 0.25 * k));
        for a in [-0.6, 0.0, 0.6] {
            let t = [h[0] + a + 0.3 * s, h[1] - 1.5, h[2] - 0.2 - 0.3 * a * a];
            o.push(add(l.tube(&[h, [h[0] + 0.7 * a, h[1] - 0.7, h[2] + 0.3], t], &[thin, cfg.r_feature(0.3 * k), cfg.r_feature(0.2)]), 0.1 * k));
        }
        // smoke that has not made up its mind
        o.push(wisp(cfg, l.p(s * 0.4, 0.4, 1.2), l.dir(s, 0.5, 0.7), 3.4 * k, 0.6 * k, 0.2 * s));
        o.push(wisp(cfg, l.p(s * 0.3, 0.5, 3.4), l.dir(s * 0.8, 0.9, 0.5), 2.8 * k, 0.55 * k, -0.2 * s));
    }
    o.push(wisp(cfg, l.p(0.0, 0.0, 9.9), l.dir(0.1, 0.8, 0.9), 2.2 * k, 0.55 * k, 0.2));
    o
}

/// Candle that has just been put out: h high, its smoke still rising.
pub fn snuffed(cfg: &Cfg, c: V3, r: f64, h: f64, bow: f64) -> Vec<Op> {
    let l = Local(c, rot(0.0, 0.0, 40.0 * bow), 1.0);
    let mut o = vec![add(l.disc([0.0, 0.0, -0.6], [0.0, 0.0, h], r, 0.92 * r, 0.2), 0.12)];
    for (a, z) in [(0.4, 0.45), (2.6, 0.7), (4.4, 0.3)] {
        let (s, k) = f64::sin_cos(a);
        o.push(add(l.cone([r * s, r * k, h - 0.2], [r * s, r * k, z * h], 0.24 * r, 0.32 * r), 0.1));
    }
    o.push(wisp(cfg, l.p(0.0, 0.0, h), v(0.0, 0.1, 1.0), 1.6 * h + 1.5, 0.45 * r, bow));
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::M3;
    use crate::kits::gith::loose_parts;

    #[test]
    fn hangs_together() {
        for fdm in [false, true] {
            let cfg = Cfg { fdm, ..Cfg::default() };
            let s = shade(&cfg, &Local(V3::default(), M3::ID, 1.1), [[-3.0, -3.0, 7.5], [3.4, -2.6, 9.0]]);
            assert!(loose_parts(&s).is_empty(), "shade, fdm {fdm}: {:?}", loose_parts(&s));
            assert!(loose_parts(&snuffed(&cfg, V3::default(), 0.9, 3.0, 0.2)).is_empty());
        }
    }
}
