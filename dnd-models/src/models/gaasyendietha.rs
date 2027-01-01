//! Gaasyendietha (#2583), Large, 50 mm base: the giant serpent of Haudenosaunee stories that lives in the deep water of rivers and lakes,
//! above all of Lake Ontario, flies on a trail of fire and spews flames. It bursts out of the lake, coil over coil; the fire it rides on
//! makes the water boil, and two fish have no wish to stay.
use crate::geom::{basis, rot, v, V3, UP};
use crate::kits::folk::{curve, spline, tongue, Local};
use crate::kits::legends::{eye, fins, floor, on, water, WIDE};
use crate::kits::sculpt;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Displace, Ellipsoid, Op, Ring, Tube};
use crate::{figure, union, Built, Cfg, Result};

/// Top of its crest over the base top.
const HEIGHT: f64 = 44.2;

/// Spine from the tail, which is still in the water, to the back of the head: points and radii.
const SPINE: [(V3, f64); 12] = [
    (on(-18.0, -6.4, 7.6), 0.7),
    (on(-17.6, 1.0, 4.4), 1.4),
    (on(-13.4, 9.6, 2.6), 2.2),
    (on(-4.0, 14.2, 5.2), 2.8),
    (on(7.4, 12.4, 9.0), 3.2),
    (on(14.2, 4.2, 12.6), 3.4),
    (on(11.6, -6.4, 16.2), 3.4),
    (on(2.4, -10.0, 19.8), 3.3),
    (on(-6.4, -4.4, 23.8), 3.1),
    (on(-7.0, 4.6, 29.0), 2.8),
    (on(-1.6, 7.6, 35.6), 2.5),
    (on(1.0, 2.0, 40.6), 2.3),
];

/// The spine as a dense line, and the radius at each of its points.
fn line() -> (Vec<V3>, Vec<f64>) {
    let p = spline(&SPINE.map(|q| q.0), 12);
    let r = sculpt::ramp(&SPINE.map(|q| q.1), p.len());
    (p, r)
}

fn skull() -> Local {
    Local(on(1.4, -3.4, 41.0), rot(10.0, 0.0, 12.0), 1.25)
}

/// Body with rows of scales, broad plates on the belly, a crest of fins.
fn body(o: &mut Vec<Op>, cfg: &Cfg) {
    let (p, r) = line();
    let fold = Noise3::new(2.8, 2660);
    let a = cfg.pick(0.2, 0.14);
    // arc length and a frame along the line give every scale its place
    let mut s = vec![0.0];
    for w in p.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let (q, t) = (p.clone(), crate::geom::tangents(&p));
    let scales = move |x: V3| {
        let i = (0..q.len()).min_by(|&a, &b| (x - q[a]).len().total_cmp(&(x - q[b]).len())).unwrap_or(0);
        let e = (x - q[i]).perp(t[i]);
        let side = UP.cross(t[i]).unit();
        let w = e.dot(side).atan2(e.dot(t[i].cross(side)));
        let u = s[i] + (x - q[i]).dot(t[i]);
        let row = if w.abs() > 2.4 { (2.9 * u).sin() * 0.9 } else { (1.9 * u).sin() * (8.0 * w).cos() };
        a * row + 0.12 * fold.at(x)
    };
    o.push(add(Displace(Tube::new(&p, &r, true), scales, a + 0.12), 0.0));
    let up = |_: V3| UP;
    o.extend(fins(cfg, &p, &r, 2.1, [1.3, 2.3], up));
    // fluke at the end of the tail
    let (e, d) = (p[0], (p[0] - p[3]).unit());
    for s in [-1.0, 1.0] {
        let g = (d + UP * (0.75 * s)).unit();
        o.push(add(Ellipsoid(e + g * 1.9, v(1.0, cfg.pick(0.36, 0.52), 2.7), basis(g, d.cross(UP))), 0.3));
    }
}

fn head(o: &mut Vec<Op>, cfg: &Cfg) {
    let l = skull();
    let (p, _) = line();
    o.extend([
        add(curve(&[p[p.len() - 6], p[p.len() - 1], l.p(0.0, 0.6, 0.0)], &[2.3, 2.35, 2.3]), 0.8),
        add(l.ell([0.0, -0.2, 0.3], [2.1, 2.6, 1.6]), 0.8),
        add(union![0.8; l.cone([0.0, -1.4, 0.3], [0.0, -5.2, 0.1], 1.6, 1.05), l.ell([0.0, -5.5, 0.25], [1.15, 0.9, 0.8])], 0.6),
        add(union![0.6; l.cone([0.0, -0.4, -1.1], [0.0, -4.6, -3.0], 1.35, 0.8), l.ell([0.0, -4.7, -3.0], [0.9, 0.8, 0.5])], 0.6),
        sub(l.cone([0.0, -2.0, -0.9], [0.0, -6.6, -1.6], 0.5, 1.15), 0.2),
    ]);
    for s in [-1.0, 1.0] {
        o.push(sub(l.ell([s * 0.5, -6.1, 0.6], [0.24, 0.4, 0.22]), 0.08));
        o.extend(eye(cfg, &l, [s * 1.35, -1.9, 1.05], 0.66, [s * 0.55, -1.0, -0.2], [0.2, 0.75]));
        o.push(add(l.tube(&[[s * 0.8, -3.3, 1.2], [s * 1.5, -2.2, 1.85], [s * 1.9, -0.6, 1.7], [s * 2.3, 0.9, 2.2]], &[0.5, 0.62, 0.6, cfg.pick(0.36, 0.5)]), 0.2)); // brow
        // teeth of both jaws
        for (k, y) in cfg.choose(vec![-5.6, -4.6, -3.6, -2.7], vec![-5.4, -3.7]).into_iter().enumerate() {
            let len = if k == 0 { 1.25 } else { 0.8 };
            let r = [cfg.pick(0.24, 0.36), cfg.tip(0.1) / l.s];
            o.push(add(l.cone([s * 0.85, y, -0.3], [s * 0.82, y - 0.1, -0.5 - len], r[0], r[1]), 0.05));
            o.push(add(l.cone([s * 0.68, y * 0.84, -1.1 + 0.42 * y * 0.84 + 0.5], [s * 0.66, y * 0.84 - 0.1, -0.4 + 0.42 * y * 0.84 + 0.5], r[0], r[1]), 0.05));
        }
        // fins behind the jaw
        for (k, a) in [(0.0, 0.5), (1.0, -0.1), (2.0, -0.7)] {
            let d = l.dir(s * 0.9, 1.0, a);
            let c = l.p(s * 1.6, 0.6, -0.1 - 0.35 * k) + d * 1.9;
            o.push(add(Ellipsoid(c, v(1.05, cfg.pick(0.34, 0.5), 2.4 - 0.3 * k), basis(d, l.dir(s, -0.6, 0.0))), 0.15));
        }
    }
    // tongue of fire out of the throat
    let c = [l.p(0.0, -2.0, -1.3), l.p(0.1, -5.6, -1.5), l.p(0.5, -8.4, -2.6), l.p(0.2, -10.6, -2.2)];
    o.push(add(curve(&c, &[0.7, 0.85, 0.9, cfg.pick(0.3, 0.5)]), 0.15));
    o.push(add(curve(&[c[1], l.p(-0.9, -7.6, -1.0), l.p(-1.0, -9.2, 0.0)], &[0.75, 0.6, cfg.pick(0.28, 0.5)]), 0.2));
    o.push(add(curve(&[c[1], l.p(1.3, -7.2, -2.6), l.p(1.7, -8.6, -4.0)], &[0.75, 0.6, cfg.pick(0.28, 0.5)]), 0.2));
}

/// Flames from the water up to the coils: they carry it.
fn fire(o: &mut Vec<Op>, cfg: &Cfg) {
    let (p, r) = line();
    let mut rng = Rng::new(2662);
    for i in (26..104).step_by(6) {
        let (q, low) = (p[i], 3.6);
        let h = q[2] - r[i] - low;
        // where a lower coil lies under it, that one carries
        if p[..i.saturating_sub(18)].iter().any(|e| (e.with_z(0.0) - q.with_z(0.0)).len() < 4.5) {
            continue;
        }
        let lean = v(rng.uniform(-0.8, 0.8), rng.uniform(-0.8, 0.8), 0.0);
        let root = q.with_z(low) - lean;
        let mid = root + UP * (0.5 * h) + lean * 1.6;
        o.push(add(curve(&[root, root + UP * (0.25 * h) - lean * 0.4, mid, q - UP * (0.5 * r[i])], &[1.9, 1.6, 1.25, 1.1]), 0.4));
        // side tongues that burn free
        for s in [-1.0, 1.0] {
            let d = v(rng.uniform(0.8, 1.6) * s, rng.uniform(-1.3, 0.3), 0.0);
            o.push(tongue(cfg, root + d * 0.6, d, (0.55 * h).clamp(2.6, 7.5) * rng.uniform(0.8, 1.15), 0.95));
        }
    }
}

/// Fish that leap away, each on a splash.
fn fish(o: &mut Vec<Op>, cfg: &Cfg) {
    for (x, y, yaw) in [(-7.6, -17.4, 30.0), (8.6, -18.0, -35.0)] {
        let l = Local(on(x, y, 4.4), rot(-24.0, 0.0, yaw), 0.95);
        o.push(add(curve(&[on(x, y, 0.0), on(x + 0.2, y + 0.3, 2.2), l.p(0.0, 0.4, 0.0)], &[1.7, 0.9, 0.8]), 0.3));
        o.push(add(l.ell([0.0, 0.0, 0.0], [0.95, 2.7, 1.3]), 0.1));
        for s in [-1.0, 1.0] {
            o.push(add(l.cone([0.0, 2.2, 0.0], [0.0, 4.1, 1.2 * s], 0.6, cfg.pick(0.34, 0.52)), 0.15));
            o.push(add(l.sphere([s * 0.62, -1.7, 0.35], cfg.pick(0.34, 0.45)), 0.03));
            o.push(add(l.ell_r([s * 1.1, -0.3, -0.5], [0.75, 0.7, cfg.pick(0.34, 0.5)], rot(0.0, s * 35.0, 0.0)), 0.1));
        }
        o.push(add(l.ell([0.0, 0.2, 1.3], [cfg.pick(0.34, 0.5), 1.2, 0.7]), 0.1));
        o.push(sub(l.ell([0.0, -2.75, -0.15], [0.5, 0.4, 0.22]), 0.05));
    }
}

fn parts(cfg: &Cfg) -> Vec<Op> {
    let rings = vec![[-13.4, 9.6, 7.0], [-7.6, -17.4, 4.6], [8.6, -18.0, 4.6], [14.0, 4.0, 6.0]];
    let mut o = vec![floor(WIDE, water(2661, rings))];
    for f in [body, head, fire, fish] {
        f(&mut o, cfg);
    }
    // foam where the body leaves the water
    o.push(add(Ring(on(-12.4, 10.6, 0.5), UP, 3.9, 0.7), 0.4));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    figure(sculpt::finish(cfg, WIDE, 0.14, 0.0, &parts(cfg))?, &[("top", HEIGHT)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::gith::{assert_seen, assert_top, assert_whole};

    #[test]
    fn parts_hang_together() {
        assert_whole(WIDE, parts);
        assert_top(parts, crate::kits::legends::TOP, HEIGHT);
    }

    #[test]
    fn coils_keep_clear_of_each_other() {
        let (p, r) = line();
        for i in 0..p.len() {
            for j in i + 30..p.len() {
                assert!((p[i] - p[j]).len() > r[i] + r[j] + 0.6, "{i} {j}: {:?} {:?}", p[i], p[j]);
            }
        }
    }

    #[test]
    fn face_is_in_view() {
        let l = skull();
        let points = [("left eye", l.p(1.9, -2.8, 1.05)), ("flame", l.p(0.2, -11.5, -2.2)), ("fish", on(-7.6, -20.8, 5.8))];
        assert_seen(parts, v(0.3, -0.9, 0.34), &points);
    }
}
