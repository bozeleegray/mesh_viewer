//! Hoop snake (#2582, #174), Medium, 25 mm base: the snake of American, Canadian and Australian folklore that takes its tail in its jaws and
//! rolls after its prey like a wheel. This one has stopped, with a stone before and behind, and a mouse gets its breath back inside: it had
//! run along as in a treadmill.
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::folk::{at, boulder, mouse, Local};
use crate::kits::legends::{blades, eye, floor, soil};
use crate::kits::sculpt;
use crate::sdf::{add, sub, Cone, Displace, Op, Tube};
use crate::{figure, Built, Cfg, Result};

const DIAM: f64 = 25.0;
/// Middle and radius of the hoop, which stands in the plane of x and z.
const C: V3 = at(0.0, 0.6, 9.4);
const R: f64 = 8.0;
/// Angle of the head from the top, clockwise as seen from the front, in degrees; the snake goes on from there counterclockwise.
const HEAD: f64 = -20.0;
/// Angle at which the tail ends, in the jaws.
const TIP: f64 = -376.0;

fn on_hoop(deg: f64) -> (V3, V3) {
    let (s, c) = deg.to_radians().sin_cos();
    let out = v(s, 0.0, c);
    (C + out * R, out)
}

fn body(cfg: &Cfg) -> Vec<Op> {
    let n = 60;
    let p: Vec<V3> = linspace(HEAD - 6.0, TIP, n).map(|a| on_hoop(a).0).collect();
    let r: Vec<f64> = linspace(0.0, 1.0, n)
        .map(|t| crate::kits::folk::interp(t, &[(0.0, 1.15), (0.12, 1.35), (0.4, 1.8), (0.65, 1.65), (0.85, 1.1), (1.0, cfg.pick(0.5, 0.6))]))
        .collect();
    let deep = cfg.pick(0.11, 0.06);
    // rows of scales round the body, and saddles across the back
    let scales = move |q: V3| {
        let d = q - C;
        let rad = d[0].hypot(d[2]);
        let (u, b) = (d[0].atan2(d[2]) * R, d[1].atan2(rad - R));
        deep * (3.1 * u).sin() * (5.0 * b).cos() + 0.12 * ((1.05 * u).sin() * 3.0).clamp(-1.0, 1.0) * b.cos().max(0.0)
    };
    vec![add(Displace(Tube::new(&p, &r, true), scales, 0.25), 0.1)]
}

fn head(cfg: &Cfg) -> Vec<Op> {
    let (c, out) = on_hoop(HEAD);
    let y = -v(out[2], 0.0, -out[0]); // away from the way it rolls
    let l = Local(c, M3([y.cross(out), y, out]), 1.0);
    let mut o = vec![
        add(l.ell([0.0, 0.2, 0.55], [1.75, 2.2, 1.05]), 0.35),
        add(l.ell([0.0, -1.7, 0.75], [1.25, 1.35, 0.7]), 0.3),
        add(l.ell([0.0, -0.8, -0.95], [1.3, 2.1, 0.55]), 0.25),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(l.ell([s * 1.35, 0.9, -0.1], [0.8, 1.1, 0.9]), 0.3)); // jaw muscles
        o.extend(eye(cfg, &l, [s * 1.05, -0.8, 1.35], 0.55, [0.5 * s, -0.5, 1.0], [0.3, 0.6]));
        o.push(add(l.tube(&[[s * 0.5, -1.5, 1.5], [s * 1.1, -1.0, 1.9], [s * 1.6, 0.0, 1.55]], &[cfg.pick(0.3, 0.42)]), 0.12)); // stern brow
        o.push(sub(l.sphere([s * 0.45, -2.85, 1.0], cfg.pick(0.16, 0.2)), 0.04));
        // fangs on either side of the tail
        o.push(add(l.cone([s * 0.8, -2.1, 0.4], [s * 0.85, -2.0, -0.75], cfg.pick(0.3, 0.45), cfg.tip(0.18)), 0.05));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut ops = vec![floor(DIAM, soil(cfg, 2582)), sub(Cone(at(-10.6, 0.6, 1.1), at(-5.0, 0.6, 1.1), 1.0, 1.0), 0.15)]; // its track
    ops.extend(body(cfg));
    ops.extend(head(cfg));
    let inside = Local(at(0.0, 0.6, 9.4 - R + 1.55), rot(0.0, 0.0, 14.0), 1.5);
    ops.extend(mouse(cfg, &inside, &[[0.0, 0.7, 0.3], [1.0, 0.8, 0.25], [2.0, 0.3, 0.6]]));
    for (x, k) in [(-3.9, 1.0), (4.0, 1.15)] {
        ops.push(add(boulder(at(x, 0.4, 0.5), v(1.5, 2.3, 1.3) * k, rot(0.0, 0.0, 30.0 * x), 2590 + k as u64), 0.15));
    }
    ops.push(add(boulder(at(6.6, -6.4, 0.3), v(1.4, 1.1, 0.8), M3::ID, 2593), 0.15));
    ops.extend(blades(cfg, at(-6.4, 6.6, 0.3), 4.2, cfg.choose(8, 5), 2594));
    ops.extend(blades(cfg, at(7.6, 4.6, 0.3), 3.2, cfg.choose(7, 5), 2595));
    let top = C[2] + R + 1.7 - at(0.0, 0.0, 0.0).dot(UP);
    figure(sculpt::finish(cfg, DIAM, 0.1, 0.02, &ops)?, &[("top", top)])
}
