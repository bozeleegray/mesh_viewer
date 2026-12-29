//! Whowie (#174), Gargantuan, 50 mm base: the terror of the Riverina in the stories of the Ngarrindjeri told by David Unaipon: a goanna seven
//! meters long with the head of a huge frog and six powerful legs, which lived in a cave on the Murray. The people lit fires at the mouth of the cave
//! and smoked it for seven days. Here it comes out at last, coughing, with streaming eyes, in no condition to eat anyone.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{boulder, curve, spline, tongue, Local};
use crate::kits::legends::{blades, eye, floor, on, soil, toes, WIDE};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Op, Prim, Sphere};
use crate::{figure, union, Built, Cfg, Result};

const HEAD: V3 = on(-3.4, -10.4, 12.0);
const FIRE: V3 = on(8.6, -15.6, 0.4);

/// Beaded hide of a goanna: rows of small round scales, broken by folds.
fn beads(cfg: &Cfg, p: impl Prim + 'static) -> impl Prim {
    let fold = Noise3::new(3.0, 1831);
    let a = cfg.pick(0.13, 0.08);
    Displace(p, move |q: V3| a * ((4.6 * q[0]).sin() * (4.6 * q[1]).sin() + (4.6 * q[2]).cos()) * 0.6 + 0.25 * fold.at(q), 0.4)
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let back = [on(-2.6, -6.4, 10.6), on(0.6, -1.0, 9.4), on(2.6, 5.4, 8.6), on(1.0, 11.6, 7.0), on(-5.0, 15.8, 4.6), on(-12.2, 14.6, 3.0), on(-17.6, 8.6, 2.0), on(-19.8, 1.0, 1.5), on(-18.6, -6.2, 1.2)];
    let r = [4.4, 5.4, 5.3, 4.3, 3.0, 2.2, 1.6, 1.1, 0.6];
    let mut o = vec![add(beads(cfg, curve(&back, &r)), 0.5)];
    // low crest along the back
    let line = spline(&back, 6);
    let n = line.len();
    for i in (2..n - 8).step_by(2) {
        let u = i as f64 / (n - 1) as f64 * 8.0;
        let k = u as usize;
        let rr = r[k] + (r[(k + 1).min(8)] - r[k]) * (u - k as f64);
        let t = (line[i + 1] - line[i - 1]).unit();
        let up = UP.perp(t).unit();
        o.push(add(Cone(line[i] + up * (rr - 0.3), line[i] + up * (rr + 0.55) + t * 0.6, 0.6, cfg.pick(0.28, 0.42)), 0.2));
    }
    // six legs, bent out like a lizard's; the front pair is braced
    for (y, x0, reach, step) in [(-3.6, -0.8, 0.0, -2.6), (2.6, 1.8, 0.6, 0.6), (9.0, 1.8, 0.0, -1.0)] {
        for s in [-1.0, 1.0] {
            let step = step + if y > 0.0 && y < 5.0 { 1.4 * s } else { -0.7 * s };
            let hip = on(x0 + 3.2 * s, y, 8.4);
            let knee = on(x0 + (9.8 + reach) * s, y + 1.4, 10.6);
            let foot = on(x0 + (11.4 + reach) * s, y + step, 1.3);
            o.push(add(beads(cfg, union![0.8; Cone(hip, knee, 2.9, 1.9), Ellipsoid(hip.lerp(knee, 0.45), v(3.6, 2.2, 2.4), rot(0.0, -20.0 * s, 0.0))]), 0.9));
            o.push(add(beads(cfg, curve(&[knee, knee.lerp(foot, 0.5) + v(0.7 * s, 0.4, 0.0), foot], &[1.95, 1.6, 1.3])), 0.4));
            toes(cfg, &mut o, foot - UP * 0.4, v(0.45 * s, -1.0, 0.0), &[-52.0, -26.0, 0.0, 26.0, 60.0], 3.0, 0.6, 1.5);
        }
    }
    o
}

/// Frog's head in mid cough: jaws apart, tongue out, eyes screwed up, tears.
fn head(cfg: &Cfg) -> Vec<Op> {
    let l = Local(HEAD, rot(-4.0, 6.0, 16.0), 1.0);
    let mut o = vec![
        add(beads(cfg, union![1.5; l.ell([0.0, 0.6, 1.0], [6.6, 5.6, 3.4]), l.ell([0.0, -2.0, 1.4], [6.0, 4.4, 2.2])]), 1.2),
        add(beads(cfg, l.ell_r([0.0, -0.6, -2.6], [6.2, 5.6, 2.1], rot(16.0, 0.0, 0.0))), 0.8),
        // the pouch of the throat, blown up
        add(l.ell([0.0, 0.8, -4.0], [4.4, 4.0, 2.6]), 1.2),
        sub(l.ell_r([0.0, -4.4, -1.0], [5.0, 4.4, 1.35], rot(7.0, 0.0, 0.0)), 0.3),
        add(l.ell([0.0, -2.2, -1.0], [3.6, 2.6, 0.9]), 0.4), // root of the tongue
        add(l.tube(&[[0.0, -2.0, -1.1], [0.2, -5.4, -1.3], [0.7, -7.6, -2.9], [0.8, -7.7, -5.2]], &[1.3, 1.25, 1.1, 0.95]), 0.2),
    ];
    let lip = |z: f64, y: f64| -> Vec<[f64; 3]> { linspace(-5.6, 5.6, 15).map(|x| [x, y + 0.11 * x * x, z - 0.03 * x * x]).collect() };
    o.push(add(l.tube(&lip(0.75, -6.1), &[0.6]), 0.3));
    o.push(add(l.tube(&lip(-2.0, -5.7), &[0.65]), 0.3));
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 3.6, -0.8, 4.0], [2.2, 2.2, 2.0]), 0.5));
        o.push(sub(l.sphere([s * 1.0, -6.0, 2.0], 0.4), 0.12));
        if s < 0.0 {
            // one eye squeezed shut
            for (z, r) in [(4.9, 0.6), (4.1, 0.34), (3.3, 0.55)] {
                o.push(add(l.tube(&[[s * 2.0, -2.5, 4.1 + 0.6 * (z - 4.1)], [s * 3.6, -3.0, z], [s * 5.3, -2.0, 4.1 + 0.4 * (z - 4.1)]], &[r]), 0.15));
            }
        } else {
            o.extend(eye(cfg, &l, [s * 3.6, -1.5, 4.0], 1.65, [0.1, -1.0, -0.05], [0.7, 0.2]));
            o.push(add(l.tube(&[[s * 1.9, -2.4, 4.9], [s * 3.6, -3.0, 5.2], [s * 5.4, -1.9, 4.6]], &[0.6]), 0.2));
        }
        // tears, over the lip
        let t = [[s * 4.4, -2.7, 3.0], [s * 4.6, -4.0, 1.6], [s * 4.5, -4.5, -0.4], [s * 4.4, -4.6, -2.2]];
        o.push(add(l.tube(&t, &[0.42, 0.5, 0.45, 0.6]), 0.2));
        o.push(add(l.sphere([s * 4.4, -4.8, -2.6], 0.75), 0.2));
    }
    // cough: three puffs of smoke
    o.push(add(union![0.6; l.sphere([-2.0, -7.2, -0.6], 1.0), l.sphere([-3.2, -8.8, 0.2], 1.35), l.sphere([-5.2, -9.8, 1.2], 1.1), l.sphere([-1.9, -5.4, -0.9], 0.8)], 0.3));
    o
}

/// One of the seven fires, its smoke drawn toward the cave; a bundle of brushwood in reserve; rocks from the mouth of the cave.
fn camp(cfg: &Cfg) -> Vec<Op> {
    let mut o = vec![floor(WIDE, soil(cfg, 1832))];
    let mut rng = Rng::new(1833);
    for i in 0..7 {
        let a = 6.283 * i as f64 / 7.0;
        let d = v(a.cos(), a.sin(), 0.0);
        let r = rng.uniform(0.6, 0.8);
        o.push(add(curve(&[FIRE + d * 4.4 + UP * 0.2, FIRE + d * 2.0 + UP * 1.6, FIRE - d * 0.4 + UP * rng.uniform(3.0, 4.0)], &[r, r, 0.8 * r]), 0.12));
        o.push(tongue(cfg, FIRE + d * 1.2 + UP * 0.6, d * 0.5 + v(-0.5, 0.3, 0.0), rng.uniform(4.6, 7.4), 1.05));
    }
    for i in 0..9 {
        let a = 6.283 * i as f64 / 9.0 + 0.2;
        o.push(add(boulder(FIRE + v(4.9 * a.cos(), 4.6 * a.sin(), 0.4), v(1.0, 0.85, 0.8), rot(0.0, 0.0, 40.0 * i as f64), 1840 + i as u64), 0.12));
    }
    // column of smoke, bent toward the head
    let s = [FIRE + UP * 5.0, FIRE + v(0.8, 0.4, 9.0), FIRE + v(-0.8, 1.2, 13.4), FIRE + v(-3.6, 2.6, 16.4), FIRE + v(-7.6, 4.0, 17.4)];
    o.push(add(Displace(curve(&s, &[0.9, 1.35, 1.6, 1.4, 0.9]), |p: V3| 0.3 * (1.9 * p[2] + p[0]).sin() * (1.7 * p[0]).cos(), 0.3), 0.5));
    o.push(add(union![0.7; Sphere(s[2], 2.0), Sphere(s[3] + v(0.6, 0.0, 0.8), 1.8), Sphere(s[1] + v(-0.5, 0.0, 1.4), 1.5)], 0.6));
    // brushwood, tied
    let (c, d) = (on(18.2, -5.6, 1.7), v(0.35, 1.0, 0.0).unit());
    let side = d.cross(UP);
    for i in 0..cfg.choose(13, 8) {
        let (a, q) = (2.4 * i as f64, 0.36 * (i as f64).sqrt());
        let k = c + side * (1.1 * q * a.cos()) + UP * (0.95 * q * a.sin());
        o.push(add(Cone(k - d * rng.uniform(2.8, 3.8), k + d * rng.uniform(2.8, 3.8) + UP * 0.2, 0.52, 0.42), 0.06));
    }
    o.push(add(sculpt::disc(c - d * 0.3, c + d * 0.3, 1.75, 1.75, 0.1), 0.05));
    o.push(add(Ellipsoid(c - UP * 1.2, v(1.5, 3.0, 0.9), M3::ID), 0.1));
    for (i, (x, y, r)) in [(15.4, 15.6, 2.9), (19.6, 9.6, 2.0), (10.0, 19.4, 2.2), (-13.4, -16.6, 1.5), (-20.4, -10.4, 1.4)].into_iter().enumerate() {
        o.push(add(boulder(on(x, y, 0.6), v(1.1 * r, r, 1.05 * r), rot(0.0, 10.0, 77.0 * i as f64), 1850 + i as u64), 0.2));
    }
    for (i, (x, y)) in [(-10.6, 6.6), (-7.4, 20.0), (-14.6, -8.0), (0.0, -20.4)].into_iter().enumerate() {
        o.extend(blades(cfg, on(x, y, 0.3), 4.4, cfg.choose(9, 6), 1860 + i as u64));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = camp(cfg);
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &ops)?, &[("top", 18.0)])
}
