//! Salamander Fire Snake (#1076), Medium, 25 mm base: somebody's sword has been stuck in the lava for years, and it is the warmest place in
//! the hall. The young salamander has wound itself up the blade. It strikes at whoever comes to pull the sword out.
use crate::geom::{linspace, rot, v, UP, V3};
use crate::kits::bones::sword;
use crate::kits::fire_kin::{head, lava, lick, mane, spines};
use crate::kits::folk::{at, boulder, spline, Local, H};
use crate::kits::legends::floor;
use crate::kits::sculpt;
use crate::kits::serpent::Serpent;
use crate::sdf::{add, Op};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::TAU;

const DIAM: f64 = 25.0;
const HEAD: V3 = at(0.6, -6.6, 20.4);

/// The snake from the tip of its tail to the back of its head: once round the rock, twice round the blade, then forward. Also the number of
/// points before it leaves the ground.
fn line() -> (Vec<V3>, Vec<f64>, usize) {
    let mut p = Vec::new();
    let mut r = Vec::new();
    let flat = 44;
    for t in linspace(0.0, 1.0, flat) {
        let (s, c) = (0.35 * TAU + 1.15 * TAU * t).sin_cos();
        let q = 9.6 - 4.6 * t * t;
        r.push(0.45 + 1.15 * t.powf(0.7));
        p.push(at(q * c, q * s, 0.45 + r[r.len() - 1] * 0.85 + 1.6 * t * t));
    }
    let up = 56;
    for t in linspace(0.0, 1.0, up).skip(1) {
        let (s, c) = (1.5 * TAU + 1.75 * TAU * t).sin_cos();
        let q = 5.0 - 2.75 * (t / 0.3).min(1.0).powi(2) * (3.0 - 2.0 * (t / 0.3).min(1.0));
        p.push(at(q * c, q * s, 3.4 + 11.4 * t));
        r.push(1.6 - 0.1 * t);
    }
    let e = p[p.len() - 1];
    let d = (e - p[p.len() - 2]).unit();
    let neck = spline(&[e, e + d * 2.2 + UP * 1.3, at(0.9, 0.6, 20.3), at(0.7, -2.4, 21.6), HEAD + v(0.0, 1.3, 0.2)], 6);
    for (i, q) in neck.iter().enumerate().skip(1) {
        p.push(*q);
        r.push(1.5 - 0.35 * i as f64 / (neck.len() - 1) as f64);
    }
    (p, r, flat)
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![
        floor(DIAM, lava(2.6, 10761)),
        add(boulder(at(0.0, 0.0, 1.0), v(4.4, 4.0, 1.9), rot(0.0, 0.0, 25.0), 10762), 0.15),
        add(boulder(at(8.6, 5.4, 0.6), v(1.7, 1.4, 1.2), rot(0.0, 0.0, 60.0), 10763), 0.1),
    ];
    // the sword, a little out of plumb
    o.extend(sword(cfg, at(0.0, 0.0, 1.2), v(0.03, 0.05, 1.0), 19.0, 20.0));
    let (p, r, flat) = line();
    // its back: outward on the ground and round the blade, up over the neck
    let bends = |i: usize| {
        let out = v(p[i][0], p[i][1], 0.0).unit();
        if i < flat { UP + out * 0.4 } else if i > p.len() - 26 { UP * 0.8 + v(0.0, 0.9, 0.0) } else { out + UP * 0.3 }
    };
    let n = p.len();
    let back: Vec<V3> = (0..n).map(bends).collect();
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let whole = s[n - 1];
    let up = move |t: f64| back[s.partition_point(|x| *x < t * whole).min(n - 1)];
    o.push(add(Serpent::new(cfg, p.clone(), r.clone(), cfg.pick(0.16, 0.22), up), 0.15));
    o.extend(spines(cfg, &p, &r, cfg.choose(3, 5), bends));
    // fire along the back
    for i in (12..n - 10).step_by(9) {
        let b = bends(i).unit();
        o.push(lick(cfg, p[i] + b * (0.7 * r[i]), b + UP * 0.5, 2.9, 0.62));
    }
    o.push(lick(cfg, p[0], v(p[0][0], p[0][1], 9.0), 2.4, 0.5)); // the tip of the tail burns too
    let l = Local(HEAD, rot(4.0, 0.0, 6.0), 0.92);
    o.extend(head(cfg, &l, 1.15));
    o.extend(mane(cfg, &l, cfg.choose(9, 6), 3.6));
    // fire in the seams of the floor
    for (x, y, h) in [(-8.4, -5.4, 3.0), (-7.0, -7.2, 2.1), (9.6, -3.6, 2.6)] {
        o.push(lick(cfg, at(x, y, 0.3), v(0.1, 0.1, 1.0), h, 0.7));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let top = HEAD[2] + 0.92 * 1.8 - H;
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.0, &parts(cfg))?, &[("top", top)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_piece() {
        crate::kits::gith::assert_whole(DIAM, parts);
    }

    /// No jump and no sharp bend in the body.
    #[test]
    fn body_runs_smoothly() {
        let (p, r, _) = line();
        assert_eq!(p.len(), r.len());
        for w in p.windows(3) {
            let (a, b) = (w[1] - w[0], w[2] - w[1]);
            assert!(a.len() < 3.0 && a.unit().dot(b.unit()) > 0.75, "{w:?}");
        }
    }
}
