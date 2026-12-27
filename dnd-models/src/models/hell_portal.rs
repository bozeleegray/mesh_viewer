//!
use crate::geom::{linspace, v};
use crate::kits::infernal::{
    basalt_joints, basalt_plate, claw_buttress, glyph, horn, horned_mask, jag, mark, rect, soul_face, tip, PH,
};
use crate::kits::underdark::{ball, turn};
use crate::kits::village::{bx, diff, hull, hull_points, sign, union};
use crate::kits::village_walls::pointed_shape;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// clear width and height of the arch, top of the sill
const PZ: f64 = 3.4;
/// clear width and height of the arch, top of the sill
const PW: f64 = 36.0;
/// clear width and height of the arch, top of the sill
const PHT: f64 = 42.0;
/// width of the frame and half its depth
const FD: f64 = 4.0;
/// width of the frame and half its depth
const FR: f64 = 5.0;
/// rebate round the insert
const REB: f64 = 1.6;
/// springing line
const ZS: f64 = 14.22308546376;
/// eye of the vortex
const VC: [f64; 2] = [0.0, 22.9];

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(247);
    let sill = hull_points(&{
        let mut list = Vec::new();
        for i in [-1.0, 1.0] {
            for j in [-1.0, 1.0] {
                for [a, b, q] in [[24.4, 7.0, PH - 0.8], [24.4, 7.0, PZ - 0.5], [23.9, 6.5, PZ]] {
                    list.push(v(i * a, j * b, q));
                }
            }
        }
        list
    });
    let sill = diff(
        &sill,
        &[
            vec![
                basalt_joints(cfg, 48.8, PH, PZ + 1.0, &mut rng, 0.45).translate(0.0, -7.0, 0.0),
                turn(&basalt_joints(cfg, 48.8, PH, PZ + 1.0, &mut rng, 0.45).translate(0.0, -7.0, 0.0), 0.0, 0.0, 180.0),
            ],
            [-12.0, -4.0, 4.0, 12.0]
                .into_iter()
                .map(|x| bx(x - 0.2, x + 0.2, -6.4, 6.4, PZ - 0.35, PZ + 1.0))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let frame = pointed_shape(cfg, 0.0, PZ - 0.5, PW, PHT + 0.5, -FD, FD, FR, None);
    let open = pointed_shape(cfg, 0.0, PZ, PW, PHT, -20.0, 20.0, 0.0, None);
    let rebate = pointed_shape(cfg, 0.0, PZ, PW, PHT, -0.1, 20.0, REB, None);
    // the groove takes the foot of the insert, which is tipped in from the back
    let groove = bx(-PW / 2.0 - REB, PW / 2.0 + REB, -0.1, 3.2, PZ - 1.6, PZ + 1.0);
    let arch = diff(&frame, &[open, rebate.clone()]);
    // soffit and extrados joints in line with the blocks
    let mut m = vec![
        arch,
        rune_blocks(cfg, &mut rng).translate(0.0, -FD, 0.0),
        diff(&turn(&rune_blocks(cfg, &mut rng).translate(0.0, -FD, 0.0), 0.0, 0.0, 180.0), &[rebate.clone()]),
    ];
    let t = tip(cfg);
    for s in [-1.0, 1.0] {
        // crest of horns on the outside of the arch
        for [a, l] in [[14.0_f64, 4.6], [25.0, 6.0], [36.0, 7.4], [47.0, 9.0]] {
            let [x, z] = arc(FR - 0.6, a);
            let q = a.to_radians();
            let (c, d_) = (q.cos(), q.sin());
            let p = [[0.0, 0.0], [0.42, 0.1], [0.72, 0.42], [0.78, 0.92]]
                .into_iter()
                .map(|[u_, v_]| [x + l * (c * u_ - d_ * v_), z + l * (d_ * u_ + c * v_)])
                .collect::<Vec<_>>();
            m.push(horn(
                cfg,
                &p.iter().copied().map(|[u_, v_]| v(s * u_, 0.0, v_)).collect::<Vec<_>>(),
                1.2 + 0.09 * l,
                t,
                2,
                16,
                1.0,
            ));
        }
        // the back claws leave the way of the insert free
        for ang in [0.0, 180.0] {
            let c = turn(&claw_buttress(17.0, 5.6, 4.6).translate(0.0, -FD - 0.3, PH - 0.3), s * 20.6, 0.0, ang);
            m.push(if ang != 0.0 { diff(&c, &[rebate.clone()]) } else { c });
        }
        // claw on the jamb's end
        m.push(horn(
            cfg,
            &[v(s * 22.4, 0.0, PZ - 0.4), v(s * 23.6, 0.0, PZ + 5.0), v(s * 23.5, 0.0, PZ + 10.0), v(s * 22.3, 0.0, PZ + 14.0)],
            1.6,
            0.8,
            0,
            16,
            1.0,
        ));
    }
    let (_, za) = (0.0, ZS + ((PW + FR).powi(2) - (PW / 2.0).powi(2)).sqrt());
    let key = hull_points(&{
        let mut list = Vec::new();
        for i in [-1.0, 1.0] {
            for y in [-FD - 1.2, FD + 1.2] {
                for [a, z] in [[2.4, PZ + PHT + 1.7], [4.6, za - 0.5], [3.2, za + 1.6]] {
                    list.push(v(i * a, y, z));
                }
            }
        }
        list
    });
    let key = diff(&key, &[rebate]);
    m.extend([
        key,
        horned_mask(cfg, 1.25).translate(0.0, -FD - 1.0, za - 2.0),
        turn(&mark(cfg, 0, 2.9, -FD - 1.9, -FD - 0.9, true, None), 0.0, 0.0, 180.0).translate(0.0, 0.0, za - 1.6),
    ]);
    for i in [-1.0, 1.0] {
        m.push(horn(
            cfg,
            &[v(i * 1.6, 0.0, za + 0.8), v(i * 3.4, 0.0, za + 3.6), v(i * 3.6, 0.0, za + 6.6), v(i * 2.0, 0.0, za + 9.4)],
            1.35,
            t,
            2,
            16,
            1.0,
        ));
    }
    m.push(horn(
        cfg,
        &[v(0.0, 0.0, za + 1.0), v(0.0, 0.3, za + 5.0), v(0.0, 0.0, za + 8.0), v(0.0, 0.0, za + 12.5)],
        1.3,
        t,
        0,
        16,
        1.0,
    ));
    // fallen stones of a broken gate, clear of the way through
    let mut st = vec![
        rune_stone(cfg, -13.6, -9.7, 1, [6.2, 5.2, 4.0], 24.0, [4.0, -5.0]),
        rune_stone(cfg, 13.8, -9.9, 6, [6.6, 4.6, 3.4], -152.0, [-4.0, 3.0]),
        rune_stone(cfg, 13.4, 9.8, 3, [6.0, 4.8, 4.2], 160.0, [3.0, 6.0]),
        rune_stone(cfg, -13.9, 9.9, 12, [6.8, 4.6, 3.2], -20.0, [-5.0, 0.0]),
    ];
    for [x, y, r] in
        [[-9.0, -10.8, 1.2], [9.2, -11.0, 1.0], [-17.4, -11.2, 0.9], [17.8, -11.2, 1.1], [8.6, 10.6, 1.3], [-9.0, 11.0, 1.0]]
    {
        st.push(ball(cfg, x, y, PH + 0.3, r, [1.2, 0.9, 0.9], 6));
    }
    let cr = {
        let mut list = Vec::new();
        for s in [-1.0, 1.0] {
            for j in [-1.0, 1.0] {
                list.push(jag([s * 1.5, j * 7.2], [s * 5.5, j * 12.0], &mut rng, 5, 0.8));
            }
        }
        list
    };
    let plate = basalt_plate(
        cfg,
        2.0,
        1.0,
        &mut rng,
        &(if cfg.fdm { Vec::new() } else { cr }),
        Some(&rect(-24.2, 24.2, -6.8, 6.8)),
        5.5,
        0.2,
        PH,
    );
    let gate = &diff(&union(&[vec![plate, sill], m, st].concat()), &[groove]) ^ &bx(-25.2, 25.2, -12.5, 12.5, 0.0, 99.0);
    Ok(Built { pieces: vec![("gate", gate), ("portal", portal_surface(cfg).translate(0.0, 0.1, 0.0))], info: Vec::new() })
}

/// Point (x, z) of the right half of the arch outline grown by g, t degrees above the springing line.
fn arc(g: f64, t: f64) -> [f64; 2] {
    [-PW / 2.0 + (PW + g) * t.to_radians().cos(), ZS + (PW + g) * t.to_radians().sin()]
}

/// Marked blocks on the front of the frame (face-local, frame face at y = 0), both jambs and both arcs.
fn rune_blocks(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (mut out, g) = (Vec::new(), cfg.pick(0.22, 0.3));
    let mut k = 0;
    for s in [-1.0, 1.0] {
        let n = 2;
        let dz = (ZS - PZ) / n as f64;
        let mut spec = (0..n)
            .map(|i| {
                (
                    {
                        let mut list = Vec::new();
                        for a in [0.5, FR + 0.3] {
                            for b in [g, dz - g] {
                                list.push([PW / 2.0 + a, PZ + dz * i as f64 + b]);
                            }
                        }
                        list
                    },
                    [PW / 2.0 + 2.9, PZ + dz * (i as f64 + 0.5)],
                    90.0,
                )
            })
            .collect::<Vec<_>>();
        let ts = linspace(0.0, 56.0, 7).collect::<Vec<_>>();
        for (a, b) in ts.windows(2).map(|w| (w[0], w[1])) {
            let e = (g / PW).to_degrees();
            spec.push((
                {
                    let mut list = Vec::new();
                    for q in [0.5, FR + 0.3] {
                        for t in [a + e, (a + b) / 2.0, b - e] {
                            list.push(arc(q, t));
                        }
                    }
                    list
                },
                arc(2.95, (a + b) / 2.0),
                (a + b) / 2.0,
            ));
        }
        for &(ref pts, c, t) in &spec {
            let p = rng.uniform(0.6, 1.0);
            let (cx, cz) = (
                pts.iter().copied().map(|q| q[0]).sum::<f64>() / pts.len() as f64,
                pts.iter().copied().map(|q| q[1]).sum::<f64>() / pts.len() as f64,
            );
            out.push(hull_points(
                &[
                    pts.iter().copied().map(|[x, z]| v(s * x, 0.4, z)).collect::<Vec<_>>(),
                    pts.iter().copied().map(|[x, z]| v(s * x, -p + 0.35, z)).collect::<Vec<_>>(),
                    pts.iter()
                        .copied()
                        .map(|[x, z]| v(s * (x + 0.35 * sign(cx - x)), -p, z + 0.35 * sign(cz - z)))
                        .collect::<Vec<_>>(),
                ]
                .concat(),
            ));
            let h = 3.3;
            let gl = glyph(cfg, k, 3.5, h, -p - 0.6, -p + 0.3, Some(cfg.pick(0.7, 1.05))).translate(0.0, 0.0, -h / 2.0).rotate(
                0.0,
                s * (90.0 - t),
                0.0,
            );
            out.push(gl.translate(s * c[0], 0.0, c[1]));
            k += 5;
        }
    }
    union(&out)
}

/// Fallen rune block with a corner broken off, its mark facing up.
fn rune_stone(cfg: &Cfg, x: f64, y: f64, k: usize, size: [f64; 3], ang: f64, tilt: [f64; 2]) -> Manifold {
    let (a, b, c) = (size[0] / 2.0, size[1] / 2.0, size[2] / 2.0);
    let mut p = {
        let mut list = Vec::new();
        for i in [-1.0, 1.0] {
            for j in [-1.0, 1.0] {
                for [f, h] in [[1.0, -c - 1.0], [1.0, c - 0.4], [0.9, c]] {
                    if [i, j] != [1.0, 1.0] {
                        list.push(v(i * a * f, j * b * f, h));
                    }
                }
            }
        }
        list
    };
    p.extend([
        v(a, b * 0.1, -c - 1.0),
        v(a * 0.95, b * 0.0, c - 0.3),
        v(a * 0.2, b, -c - 1.0),
        v(a * 0.05, b * 0.95, c - 0.6),
        v(a * 0.7, b * 0.6, -c - 1.0),
        v(a * 0.5, b * 0.35, c * 0.3),
    ]);
    let g = glyph(cfg, k, 3.1, 3.4, -0.6, 0.4, Some(cfg.pick(0.7, 1.0))).rotate(-90.0, 0.0, 0.0).translate(-0.8, -2.1, c);
    union(&[hull_points(&p), g]).rotate(tilt[0], tilt[1], ang).translate(x, y, PH + c - 0.3)
}

/// Insert: a vortex of eight arms round a slit eye, with two souls drawn in. Relief in front, grooves in the flat back.
fn portal_surface(cfg: &Cfg) -> Manifold {
    let (y0, y1, cl) = (0.0, 2.6, 0.3);
    let body = &pointed_shape(cfg, 0.0, PZ + 0.0, PW, PHT, y0, y1, REB - cl, None)
        + &bx(-PW / 2.0 - REB + cl, PW / 2.0 + REB - cl, y0, y1, PZ - 1.3, PZ + 0.5);
    let (mut front, mut back) = (Vec::new(), Vec::new());
    let n = (if cfg.draft { 9 } else { 22 }) as usize;
    for k in 0..8 {
        let (mut f, mut b) = (Vec::new(), Vec::new());
        for u_ in linspace(0.0, 1.0, n) {
            let r = 3.4 + 29.0 * u_.powf(1.25);
            let a = (45.0 * k as f64 + 215.0 * u_.powf(0.75)).to_radians();
            let (x, z) = (VC[0] + r * a.cos(), VC[1] + r * a.sin() * 1.12);
            let w = (0.75 + 1.35 * u_) * (if k % 2 != 0 { 1.0 } else { 0.72 });
            // an arm ends short of the edge: cut by it at a flat angle, it would leave a sliver
            let half = if z < ZS { PW / 2.0 } else { (PW.powi(2) - (z - ZS).powi(2)).max(0.0).sqrt() - PW / 2.0 };
            let inside = x.abs() < half - w - 0.8 && z > PZ + w + 0.5;
            f.push(if inside {
                ball(cfg, x, 0.2, z, w, [1.0, (1.5 - 0.5 * u_) / w.max(0.9), 1.0], 12)
            } else {
                Manifold::empty()
            });
            if k % 2 != 0 {
                b.push(if inside {
                    ball(cfg, x, y1 + 0.35, z, 0.75 + 0.35 * u_, [1.0, 1.0, 1.0], 10)
                } else {
                    Manifold::empty()
                });
            }
        }
        for (p, q) in f.windows(2).map(|w| (&w[0], &w[1])) {
            if !(p.is_empty() || q.is_empty()) {
                front.push(hull(&[p.clone(), q.clone()]));
            }
        }
        for (p, q) in b.windows(2).map(|w| (&w[0], &w[1])) {
            if !(p.is_empty() || q.is_empty()) {
                back.push(hull(&[p.clone(), q.clone()]));
            }
        }
    }
    front.push(ball(cfg, VC[0], 0.0, VC[1], 3.9, [1.0, 0.5, 1.1], 36));
    let slit = vec![ball(cfg, VC[0], -2.0, VC[1], 2.7, [0.32, 0.4, 1.0], 20)];
    front.extend([soul_face(cfg, -9.0, VC[1] - 11.5, 1, 1.0, 0.0), soul_face(cfg, 8.6, VC[1] + 9.0, 0, 1.0, -20.0)]);
    let relief = &diff(&union(&front), &slit) ^ &pointed_shape(cfg, 0.0, PZ, PW, PHT, -3.6, 0.9, -0.5, None);
    &diff(&body, &back) + &relief
}
