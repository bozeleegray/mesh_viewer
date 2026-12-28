//! Taffy Ooze, Large, 50 mm base: a vat of saltwater taffy that kept on pulling itself. It heaves up a twisted trunk
//! that folds over at the top into a slack, stringing maw, and throws out ropes of itself to stick to anything that
//! moves. It has caught a confectioner's halfling apprentice, who hangs level off a strand by the ankle with his arms
//! round the hook post, and a skein of its own taffy looped over the hook. A helmet is sunk in its body.
//!
//! Built from the confectionery kit (`candy.py`, #481): pulled strands wound round a leaning trunk, sagging folds at the
//! foot, strings across the mouth.
//!
//! Base: piped frosting under a spreading skirt of taffy, sprinkles. Original design. Stand-in stat block: Ochre Jelly.
//!
//! Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
use crate::bases::base_dims;
use crate::geom::{basis, interp, linspace, rot, v, M3, UP, V3};
use crate::kits::candy::{self, TwistTube};
use crate::kits::common::{arclen, tube_chunks};
use crate::kits::undead::{even, spline};
use crate::noise::Noise3;
use crate::sdf::{add, sub, Cone, Displace, Ellipsoid, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 4819;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let zz = |x: f64, y: f64, z: f64| v(x, y, hh + z);
    let p = spline(
        &[
            zz(0.6, 5.6, 1.0),
            zz(0.2, 5.4, 6.0),
            zz(-0.8, 5.0, 12.0),
            zz(-0.6, 3.6, 18.0),
            zz(0.2, 0.0, 22.8),
            zz(0.6, -4.6, 23.6),
        ],
        12,
    );
    let s = arclen(&p);
    let r = s
        .iter()
        .map(|&q| interp(q, &[0.0, 5.0, 11.0, 18.0, 24.0, s[s.len() - 1]], &[9.4, 7.6, 5.9, 5.3, 5.6, 5.4]))
        .collect::<Vec<_>>();
    let ops = tube_chunks(&p, &r, 20, true).into_iter().map(|tb| add(tb, 0.1)).collect::<Vec<_>>();
    let mut f = candy::open_field(cfg, &ops, hh, 0.145, 16.0);
    candy::twist_pass(&mut f, &p, &s, &r, 9, 1.5, 46.0, 2.2, 1.35);
    let n = Noise3::new(3.4, SEED);
    let mut more = Vec::new();
    // folds slumping round the foot
    for (z, r0, rr, a0) in [(1.6, 12.6, 2.3, 0f64), (3.9, 10.2, 2.1, 1.7), (6.2, 8.0, 1.8, 3.0)] {
        let q = linspace(0.0, 2.0 * PI, 49)
            .map(|a| {
                zz(
                    0.4 + (r0 + 1.5 * (3.0 * a + a0).sin()) * a.cos(),
                    3.4 + (0.93 * r0 + 1.3 * (2.0 * a + a0).cos()) * a.sin(),
                    z + 0.7 * (2.0 * a + a0).sin(),
                )
            })
            .collect::<Vec<_>>();
        more.extend(
            tube_chunks(
                &q,
                &linspace(0.0, 2.0 * PI, 49).map(|t| rr * (1.0 + 0.22 * (5.0 * t + a0).sin())).collect::<Vec<_>>(),
                12,
                true,
            )
            .into_iter()
            .map(|tb| add(tb, 0.45))
            .collect::<Vec<_>>(),
        );
    }
    // the maw: the end of the trunk folded open, strings of taffy across it
    let m0 = p[p.len() - 1];
    let md = v(0.05, -1.0, -0.28).unit();
    let bb = basis(md, UP);
    more.extend([
        add(Ellipsoid(m0 + md * 0.6, v(6.6, 6.2, 3.8), bb), 1.5),
        sub(Ellipsoid(m0 + md * 4.0, v(4.6, 4.1, 5.8), bb), 0.8),
    ]);
    let lip = linspace(0.0, 2.0 * PI, 41)
        .map(|a| m0 + md * (2.4 + 0.6 * (3.0 * a).sin()) + bb.0[0] * 5.5 * a.cos() + bb.0[1] * 5.0 * a.sin())
        .collect::<Vec<_>>();
    more.extend(
        tube_chunks(&lip, &linspace(0.0, 2.0 * PI, 41).map(|a| 1.25 + 0.3 * (4.0 * a).sin()).collect::<Vec<_>>(), 10, true)
            .into_iter()
            .map(|tb| add(tb, 0.4))
            .collect::<Vec<_>>(),
    );
    for (x, sag) in [(-3.6f64, 0.4), (-1.9, -0.7), (-0.2, 0.5), (1.6, -0.5), (3.4, 0.6)] {
        let h = 5.0 * (1.0 - (x / 5.5).powi(2)).max(0.1).sqrt();
        let (a, b) = (m0 + md * 2.6 + bb.0[0] * x + bb.0[1] * h, m0 + md * 2.4 + bb.0[0] * (x + sag) - bb.0[1] * h);
        let mid = (a + b) / 2.0 + md * 0.5;
        more.push(add(
            Tube::new(
                &spline(&[a, mid, b], 6),
                &linspace(0.0, 1.0, 13).map(|q| interp(q, &[0.0, 0.5, 1.0], &[1.05, 0.46, 1.15])).collect::<Vec<_>>(),
                false,
            ),
            0.4,
        ));
    }
    // drips from the lower lip
    for (x, l) in [(-4.2f64, 3.4), (-1.0, 6.4), (2.6, 4.4), (4.8, 2.4)] {
        let a = m0 + md * 2.4 + bb.0[0] * x - bb.0[1] * 5.2 * (1.0 - (x / 6.2).powi(2)).sqrt();
        more.extend([add(Cone(a, a - UP * l, 1.25, 0.5), 0.7), add(Sphere(a - UP * l, 0.85), 0.4)]);
    }
    // ropes: reaching to the figure's right and left, sticking to the ground
    let ropes = vec![
        (
            vec![zz(-4.4, 2.4, 13.4), zz(-11.0, -2.4, 17.6), zz(-15.6, -8.6, 13.4), zz(-16.2, -11.6, 6.6), zz(-15.4, -13.2, 1.0)],
            vec![2.6, 1.7, 1.35, 1.3, 2.3],
        ),
        (
            vec![zz(4.4, 3.0, 12.2), zz(11.4, 0.0, 14.6), zz(16.4, -4.6, 11.6), zz(18.0, -7.0, 14.4), zz(17.2, -9.0, 17.2)],
            vec![2.6, 1.8, 1.5, 1.35, 1.7],
        ),
        (vec![zz(5.6, 9.6, 9.0), zz(12.4, 12.4, 10.0), zz(16.4, 11.6, 5.0), zz(17.4, 11.0, 0.8)], vec![2.4, 1.6, 1.3, 2.2]),
        (vec![zz(-5.6, 8.4, 9.4), zz(-12.6, 11.0, 12.0), zz(-16.8, 10.4, 7.6), zz(-17.0, 10.0, 0.8)], vec![2.4, 1.5, 1.2, 2.2]),
    ];
    for (q, rr) in ropes {
        more.push(add(TwistTube::tapered(&q, &rr, 4, 0.3, 11.0), 0.9));
    }
    // the free end splays into fingers
    for a in (0..5).map(|i| 2.0 * PI * f64::from(i) / 5.0) {
        let e = zz(17.2, -9.0, 17.2);
        let d = v(a.cos() * 0.8, -0.5, 0.45 + a.sin() * 0.8).unit();
        more.push(add(Tube::new(&[e, e + d * 2.4, e + d * 4.0 - UP * 0.7], &[1.0, 0.62, 0.5], false), 0.4));
    }
    f.apply_ops(&more);
    // what it has caught: a helmet sunk half into the body, the leavings of earlier meals
    let (hc, mh) = (zz(-5.0, -4.6, 6.0), rot(-28.0, 26.0, 20.0));
    let hp = |x: f64, y: f64, z: f64| hc + mh * v(x, y, z);
    let mut junk = vec![
        add(Ellipsoid(hc, v(3.1, 3.4, 3.6), mh), 0.35),
        add(Ring(hp(0.0, 0.0, 0.1), mh.0[2], 3.25, 0.5), 0.08),
        add(even(&[hp(0.0, -3.4, 0.4), hp(0.0, -2.5, 2.6), hp(0.0, 0.0, 3.8), hp(0.0, 2.5, 2.6)], 0.42), 0.1),
        add(Cone(hp(0.0, -3.4, 0.2), hp(0.0, -3.5, -2.4), 0.5, 0.5), 0.1),
    ];
    // the confectioner's halfling apprentice, hung level off the strand, its arms round the hook post
    let c = zz(11.0, -9.6, 10.0);
    let ax = v(1.0, 0.0, 0.0);
    let bt = basis(ax, UP);
    let head = c + v(4.8, 0.0, 0.4);
    junk.extend([
        add(Ellipsoid(c, v(2.4, 2.2, 3.6), bt), 0.5),
        add(Sphere(head, 2.2), 0.4),
        add(Cone(head + UP * 1.6, head + UP * 3.6, 1.5, 0.4), 0.2),
        add(Tube::new(&[c - ax * 2.8, c - ax * 4.6, c - ax * 5.6], &[1.1, 0.9, 0.9], false), 0.4),
    ]);
    for s in [1.0f64, -1.0] {
        let (sh, el, hand) = (c + v(2.0 * s, -0.8, 1.4), zz(11.0 + 2.6 * s, -14.4, 14.4), zz(11.0 - 1.0 * s, -14.2, 16.2));
        junk.push(add(Tube::new(&[sh, el, hand], &[0.9, 0.75, 0.7], false), 0.4));
    }
    // the hook post and its hook, a skein of taffy looped over the hook, thin where it is stretched
    junk.push(add(Tube::new(&[zz(11.0, -13.0, 0.0), zz(11.0, -13.0, 19.2)], &[0.8, 0.8], false), 0.2));
    junk.push(add(
        Tube::new(
            &[zz(11.0, -13.0, 19.2), zz(11.0, -13.0, 21.2), zz(9.4, -13.0, 22.2), zz(7.8, -13.0, 21.2)],
            &[0.75, 0.75, 0.75, 0.75],
            false,
        ),
        0.1,
    ));
    let loop_pts = linspace(0.0, 2.0 * PI, 25).map(|t| zz(9.4 + 1.6 * t.cos(), -13.0, 20.6 + 1.6 * t.sin())).collect::<Vec<_>>();
    let loop_r = linspace(0.0, 2.0 * PI, 25).map(|t| 0.55 + 0.12 * (3.0 * t).sin()).collect::<Vec<_>>();
    junk.push(add(Tube::new(&loop_pts, &loop_r, false), 0.4));
    // the strand that holds the apprentice by the ankle, pulled taut from the body
    let pull = spline(&[zz(4.2, -3.2, 13.0), zz(5.4, -6.2, 12.4), c - ax * 5.6], 6);
    let pull_r = linspace(1.5, 0.9, pull.len()).collect::<Vec<_>>();
    junk.push(add(Tube::new(&pull, &pull_r, false), 0.4));
    f.apply_ops(&junk);
    let skirt = Displace(
        Ellipsoid(zz(0.0, 0.6, 0.4), v(17.6, 16.6, 2.3), M3::ID),
        move |p: V3| 1.5 * n.at(v(p[0], p[1], 0.0 * p[2])),
        1.6,
    );
    let mut ground = vec![candy::frosting(hh, r_top, SEED, 0.7, 1.0), add(skirt, 0.4)];
    ground.extend(candy::wrapped(cfg, zz(-0.4, -14.6, 2.6), v(0.9, -0.3, 0.25), 1.9));
    ground.extend(candy::sprinkles(cfg, hh, r_top, 50, SEED, &[(0.0, 0.6, 16.4)], 0.7));
    Ok(candy::assemble(cfg, dd, SEED, vec![f], &ground, 0.125)?.into())
}
