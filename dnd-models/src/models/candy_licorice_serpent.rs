//! Licorice Serpent, Large, 50 mm base: a constrictor of twisted black licorice, six strands wound as tight as cable.
//! It rises out of its own coils to strike, jaws wide, a forked red-lace tongue between its fangs. The tail has come
//! unraveled into loose strands, and layered licorice sweets lie in the loops of its body.
use crate::bases::base_dims;
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{assemble, frosting, gumdrop, sprinkles, twist_pass_from, wrapped};
use crate::kits::common::{arange, arclen, tube_chunks};
use crate::kits::monster::num::interp3;
use crate::kits::undead::{spline, taper};
use crate::sdf::{add, ops_bounds, rod, sub, Cuboid, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};

/// Layered licorice sweet: a cube of sugar paste with dark seams.
fn sweet_ops(c: V3, e: f64, rz: f64, layers: usize) -> Vec<Op> {
    let m = rot(0.0, 0.0, rz);
    let mut ops = vec![add(Cuboid(c, v(e, e, 0.95 * e), 0.35, m), 0.05)];
    for z in linspace(-0.95 * e, 0.95 * e, layers + 1).take(layers).skip(1) {
        for ax in [0, 1] {
            for sg in [-1.0, 1.0] {
                let (p, q) = (m.0[ax] * sg * e, m.0[1 - ax] * e);
                ops.push(sub(rod(c + p - q + UP * z, c + p + q + UP * z, 0.22), 0.04));
            }
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4816;
    let (_, h, r_top) = base_dims(DIAM);
    let ctrl = [
        (0.0, -10.6, 23.6),
        (0.0, -7.6, 24.2),
        (0.2, -4.0, 22.4),
        (0.4, -2.0, 18.4),
        (0.2, -2.4, 13.6),
        (-1.2, -5.0, 9.6),
        (-5.6, -9.4, 6.9),
        (-12.0, -8.6, 4.3),
        (-15.6, -1.0, 3.6),
        (-12.8, 8.6, 3.5),
        (-3.4, 14.2, 3.4),
        (7.6, 12.6, 3.3),
        (14.8, 4.8, 3.2),
        (15.4, -5.4, 3.0),
        (9.0, -14.0, 2.7),
        (-1.6, -17.0, 2.4),
        (-11.6, -16.0, 1.9),
        (-18.4, -10.0, 1.5),
    ];
    let p = spline(&ctrl.iter().copied().map(|(x, y, z)| v(x, y, h + z)).collect::<Vec<_>>(), 14);
    let s = arclen(&p);
    let u: Vec<f64> = arange(0.0, s[s.len() - 1], 0.35).collect();
    let p: Vec<V3> = u.iter().map(|&u| interp3(u, &s, &p)).collect();
    let l = u[u.len() - 1];
    let r: Vec<f64> = u
        .iter()
        .map(|&u| interp(u, &[0.0, 5.0, 12.0, 22.0, 40.0, 80.0, 110.0, l], &[2.0, 2.15, 2.5, 2.9, 3.2, 2.9, 2.2, 1.3]))
        .collect();
    let ops = tube_chunks(&p, &r, 24, true).into_iter().map(|tb| add(tb, 0.1)).collect::<Vec<_>>();
    let (lo, hi) = ops_bounds(&ops);
    let pad = V3::splat(8.0);
    let mut f = Field::new(v(lo[0] - 8.0, lo[1] - 8.0, (lo[2] - 8.0).max(h - 0.8)), hi + pad, cfg.vox(0.136));
    f.apply_ops(&ops);
    twist_pass_from(&mut f, &p, &u, &r, 6, 0.75, 17.0, 1.2, 1.35, |s| ((s - 1.0) / 4.0).clamp(0.0, 1.0));
    // head: a smooth wedge, jaws open
    let hc = p[0] + v(0.0, -0.4, 0.2);
    let rs = rot(6.0, 0.0, 0.0);
    let qs = |q: V3| hc + rs * q;
    let es = |q: V3, e: V3, m: M3| Ellipsoid(qs(q), e, rs * m);
    let rj = rot(38.0, 0.0, 0.0);
    let j = |x: f64, y: f64, z: f64| qs(v(0.0, 0.6, -0.8) + rj * v(x, y, z));
    let mut head = vec![
        add(es(v(0.0, -0.4, 0.5), v(3.1, 3.2, 1.9), M3::ID), 0.8),
        add(es(v(0.0, -3.9, 0.45), v(2.3, 3.2, 1.25), rot(6.0, 0.0, 0.0)), 0.9),
        sub(es(v(0.0, -4.6, -1.5), v(2.2, 4.4, 1.0), rot(14.0, 0.0, 0.0)), 0.25),
        add(Ellipsoid(j(0.0, -3.3, -0.6), v(2.1, 3.7, 0.75), rs * rj), 0.45),
        sub(Ellipsoid(j(0.0, -3.6, 0.35), v(1.45, 2.9, 0.6), rs * rj), 0.2),
    ];
    for sx in [-1.0, 1.0] {
        // venom glands
        head.extend([
            add(es(v(sx * 1.95, -0.3, -0.1), v(1.35, 2.2, 1.35), M3::ID), 0.6),
            add(
                Tube::new(
                    &[qs(v(sx * 0.8, -4.0, 1.75)), qs(v(sx * 1.75, -2.4, 2.2)), qs(v(sx * 2.4, -0.6, 1.9))],
                    &[0.35, 0.5, 0.35],
                    false,
                ),
                0.25,
            ),
            add(es(v(sx * 1.95, -2.3, 1.25), v(0.62, 0.95, 0.68), M3::ID), 0.05),
            sub(es(v(sx * 2.55, -2.45, 1.3), v(0.24, 0.16, 0.55), M3::ID), 0.04),
            sub(Sphere(qs(v(sx * 0.65, -6.95, 0.75)), 0.26), 0.06),
            add(
                Tube::new(
                    &[qs(v(sx * 1.05, -5.7, -0.1)), qs(v(sx * 1.1, -6.0, -1.5)), qs(v(sx * 1.05, -5.6, -3.0))],
                    &[0.58, 0.44, cfg.tip(0.13)],
                    false,
                ),
                0.1,
            ),
            add(Tube::new(&[j(sx * 0.95, -6.1, -0.3), j(sx * 0.95, -6.2, 0.9)], &[0.46, cfg.tip(0.13)], false), 0.08),
        ]);
        let a = j(0.0, -4.0, 0.4);
        head.push(add(
            Tube::new(
                &[j(0.0, -1.0, 0.0), a, a + v(sx * 0.25, -2.6, 0.5), a + v(sx * 1.5, -4.6, 1.4)],
                &[0.6, 0.52, 0.44, 0.34],
                false,
            ),
            0.08,
        ));
    }
    // the tail comes apart into strands
    let (e, t) = (p[p.len() - 4], (p[p.len() - 1] - p[p.len() - 6]).unit());
    let sd = t.cross(UP).unit();
    for (k, (a, b, w)) in
        [(-1.0, 0.0, 0.0), (0.9, 0.3, 0.2), (0.1, 1.5, 1.4), (-0.4, 0.6, 3.0), (0.4, -0.1, 0.4)].into_iter().enumerate()
    {
        let q = [
            e,
            e + t * 1.6 + sd * a * 0.6 + UP * 0.2 * b,
            e + t * (3.0 - 0.3 * k as f64) + sd * a * 1.9 + UP * b,
            e + t * (3.7 - 0.5 * k as f64) + sd * a * 3.4 + UP * (w + 0.1),
        ];
        let mut q = spline(&q, 6);
        // kept above the frosting and inside the base
        for q in &mut q {
            let far = q[0].hypot(q[1]);
            let k = (23.2 / far).min(1.0);
            *q = v(q[0] * k, q[1] * k, q[2].max(h + 0.9));
        }

        head.push(add(taper(&q, 0.75, 0.46), 0.12));
    }
    f.apply_ops(&head);
    let mut ground =
        vec![frosting(h, r_top, SEED, 0.7, 1.0), gumdrop(v(5.4, 5.6, h), 2.4, 4), gumdrop(v(-18.2, 11.0, h), 2.0, 5)];
    ground.extend(sweet_ops(v(-4.6, 3.8, h + 2.5), 2.3, 25.0, 3));
    ground.extend(sweet_ops(v(-1.6, 6.6, h + 2.1), 1.9, 60.0, 3));
    ground.extend(sweet_ops(v(-4.0, 3.6, h + 6.2), 1.9, 48.0, 3));
    ground.extend(sweet_ops(v(18.6, -12.2, h + 2.0), 1.8, 15.0, 3));
    ground.extend(wrapped(cfg, v(7.4, -4.4, h + 1.9), v(0.8, 0.5, 0.05), 1.7));
    ground.extend(sprinkles(
        cfg,
        h,
        r_top,
        60,
        SEED,
        &[(-3.0, 5.0, 5.5), (5.4, 5.6, 3.0), (18.6, -12.2, 3.4), (7.4, -4.4, 4.0)],
        0.7,
    ));
    figure(assemble(cfg, DIAM, SEED, vec![f], &ground, 0.126)?, &[])
}
