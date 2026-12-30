//! Larvae of the Lower Planes (#1063; no Python original): a fat, ringed maggot with the face of the person it was.
use crate::geom::{interp, linspace, rot, v, V3};
use crate::kits::common::{arclen, frames};
use crate::kits::limbs::limb;
use crate::kits::undead::spline;
use crate::sdf::{add, sub, Cone, Local, Op, Sphere, Tube};
use crate::Cfg;

/// Body along the line from the tail to the neck, r thick at its fattest; belly: the way the stubs of its legs point.
pub fn body(cfg: &Cfg, line: &[V3], r: f64, belly: V3) -> Vec<Op> {
    let p = spline(line, 24);
    let s = arclen(&p);
    let n = p.len();
    let total = s[n - 1];
    let rings = (total / (0.95 * r)).round();
    // every ring bulges between two grooves
    let radius = |q: f64| {
        let t = q / total;
        let bulge = (std::f64::consts::PI * (t * rings).fract()).sin().powf(0.6);
        r * interp(t, &[0.0, 0.06, 0.3, 0.55, 0.82, 1.0], &[0.3, 0.5, 0.92, 1.0, 0.82, 0.66]) * (0.86 + 0.14 * bulge)
    };
    let mut o = vec![add(Tube::new(&p, &s.iter().map(|&q| radius(q)).collect::<Vec<_>>(), true), 0.15 * r)];
    let (t, _, _) = frames(&p);
    for i in 2..rings as usize {
        let q = total * (i as f64 + 0.5) / rings;
        let k = s.partition_point(|&x| x < q).min(n - 1);
        let (c, w) = (p[k], radius(q));
        let down = belly.perp(t[k]);
        let side = t[k].cross(down);
        for e in [-1.0, 1.0] {
            // breathing holes along the flanks, stubs with a hook under the front half
            o.push(sub(Sphere(c + (side * e - down * 0.25).unit() * (1.04 * w), cfg.pick(0.085, 0.1) * r), 0.03));
            if 2 * i > rings as usize {
                let d = (down + side * (0.55 * e)).unit();
                let a = c + d * (0.85 * w);
                o.push(add(Cone(a, a + d * (0.36 * r), 0.22 * r, cfg.r_feature(0.14 * r)), 0.08 * r));
            }
        }
    }
    o
}

/// The head in the frame h, about 1.5 units in radius, looking along -y: bald, hollow-eyed, the mouth open in a wail. neck: the
/// end of the body. sorrow: how far the brows are drawn up in the middle, 0 to 1.
pub fn head(cfg: &Cfg, h: &Local, neck: V3, sorrow: f64) -> Vec<Op> {
    let mut o = vec![
        add(limb(&[neck, h.p(v(0.0, 0.6, -0.2))], &[1.35 * h.s, 1.2 * h.s], 3), 0.4 * h.s),
        add(h.ball(v(0.0, 0.15, 0.35), v(1.42, 1.6, 1.5)), 0.4 * h.s),
        add(h.ball(v(0.0, -0.6, -1.05), v(0.98, 0.95, 1.15)), 0.35 * h.s), // long jaw
        sub(h.ball(v(0.0, -1.5, -1.3), v(0.46, 0.55, 0.68)), 0.12 * h.s),
    ];
    let r = cfg.r_feature(0.2 * h.s) / h.s;
    for (x, z, l) in [(-0.22, -0.62, -0.3), (0.2, -0.64, -0.26), (0.05, -1.95, 0.3)] {
        o.push(add(h.cone(v(x, -1.2, z), v(x, -1.28, z + l), r, 0.85 * r), 0.04 * h.s)); // the teeth it has left
    }
    for s in [-1.0, 1.0] {
        let e = v(s * 0.58, -1.38, 0.3);
        o.push(sub(h.ball(e + v(0.0, -0.12, 0.0), v(0.44, 0.42, 0.4)), 0.12 * h.s));
        o.push(add(h.sphere(e + v(0.0, 0.18, 0.0), cfg.pick(0.25, 0.32)), 0.04 * h.s));
        o.push(add(h.ell(e + v(s * 0.06, -0.02, 0.5), v(0.6, 0.32, 0.2), rot(0.0, s * (6.0 + 16.0 * sorrow), 0.0)), 0.14 * h.s)); // brow
        o.push(add(h.ball(e + v(s * 0.32, 0.12, -0.62), v(0.42, 0.42, 0.3)), 0.2 * h.s)); // cheekbone
        o.push(add(h.ball(v(s * 1.42, 0.2, 0.1), v(0.2, 0.36, 0.52)), 0.1 * h.s)); // ear
    }
    o.push(add(h.ell(v(0.0, -1.58, -0.12), v(0.24, 0.36, 0.5), rot(-14.0, 0.0, 0.0)), 0.12 * h.s)); // nose
    // a few long hairs that have stayed
    if !cfg.fdm {
        for (i, a) in linspace(-0.9, 0.9, 5).enumerate() {
            let q = v(1.35 * a.sin(), 0.5, 0.35 + 1.4 * a.cos());
            let e = v(1.6 * a.sin(), 1.75, 0.25 + 1.1 * a.cos() - 0.1 * (i % 2) as f64);
            o.push(add(limb(&[h.p(q), h.p((q + e) * 0.5 + v(0.0, 0.0, 0.22)), h.p(e)], &[cfg.r_feature(0.2), cfg.r_feature(0.18)], 4), 0.06));
        }
    }
    o
}

/// Frame of a head of size s at c that looks along `to`.
pub fn facing(c: V3, to: V3, s: f64) -> Local {
    let d = to.unit();
    let turn = d[0].atan2(-d[1]).to_degrees();
    Local { c, r: rot(0.0, 0.0, turn) * rot(-d[2].asin().to_degrees(), 0.0, 0.0), s }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_where_it_should() {
        for d in [v(0.3, -0.8, -0.4), v(-1.0, 0.2, 0.5), v(0.1, 1.0, 0.0)] {
            assert!((facing(V3::splat(0.0), d, 2.0).r * v(0.0, -1.0, 0.0) - d.unit()).len() < 1e-9);
        }
    }
}
