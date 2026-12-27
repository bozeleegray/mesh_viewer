//! Giant Scorpion (new monster), Large, 50 mm base: a desert scorpion braced on eight legs, pincers
//! raised and open, the tail arched high over its back with the sting poised to strike forward.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::arthro::{Shell, jointed_plated, jointed_shells, plated, standing_leg};
use crate::kits::bones;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Op;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn frame_part(ax: V3, up: V3) -> M3 {
    let ax = ax.unit();
    let mut u = up;
    if ax.dot(u.unit()).abs() > 0.95 {
        u = v(0.0, 1.0, 0.0);
    }
    let x = u.cross(ax).unit();
    M3([x, ax.cross(x), ax])
}

/// Granular cuticle: fine low noise over a plate (resin only).
fn gran(cfg: &Cfg, prim: impl Prim + 'static, seed: u64, amp: f64) -> Box<dyn Prim> {
    if cfg.fdm || amp <= 0.0 {
        return Box::new(prim);
    }
    let n = Noise3::new(0.32, seed);
    Box::new(Displace(prim, move |p: V3| amp * n.at(p), amp))
}

fn tail_points(p0: V3, angles: &[f64], lens: &[f64]) -> Vec<V3> {
    let mut pts = vec![p0];
    for (a, ll) in angles.iter().copied().zip(lens.iter().copied()) {
        let r = a.to_radians();
        pts.push(pts[pts.len() - 1] + v(0.0, r.cos(), r.sin()) * ll);
    }
    pts
}

/// A twig of length ll from a along d, forking `depth` times.
#[allow(clippy::too_many_arguments)]
fn twig(cfg: &Cfg, ops: &mut Vec<Op>, rng: &mut Rng, a: V3, d: V3, ll: f64, r: f64, depth: usize) {
    let b = a + d * ll;
    ops.push(add(Cone(a, b, cfg.r_haft(r), cfg.r_haft(r * 0.75)), 0.08));
    if depth > 0 {
        for sgn in [-1.0, 1.0] {
            let bend = v(rng.uniform(-0.6, 0.6), rng.uniform(-0.6, 0.6), 0.1);
            let nd = (d + bend + d.cross(v(0.3, 0.2, 1.0)).unit() * sgn * 0.7).unit();
            twig(cfg, ops, rng, b, nd, ll * 0.7, r * 0.78, depth - 1);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 52;
    let diam = 50.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.12));
    let z0 = hh + 4.5; // body height: a scorpion is flat and carried low
    let gamp = 0.05;
    let mut ops = Vec::new();
    // prosoma: a flat, subquadrate carapace, narrower in front, its front edge notched
    ops.push(add(gran(cfg, Ellipsoid(v(0.0, -3.7, z0 + 0.1), v(5.1, 3.4, 1.75), M3::ID), seed, gamp), 0.0));
    ops.push(add(gran(cfg, Ellipsoid(v(0.0, -7.6, z0 + 0.05), v(4.1, 3.3, 1.6), M3::ID), seed + 1, gamp), 1.6));
    ops.push(add(Ellipsoid(v(0.0, -5.4, z0 - 0.9), v(4.0, 4.6, 1.1), M3::ID), 0.8)); // sternal mass under the plate
    ops.push(add(Ellipsoid(v(0.0, -7.3, z0 + 1.55), v(0.95, 1.15, 0.65), M3::ID), 0.35)); // ocular tubercle
    for sx in [-1.0, 1.0] {
        // chelicerae: small pincers tucked under the front edge
        let cc = v(sx * 1.05, -10.7, z0 - 0.35);
        ops.push(add(Ellipsoid(cc, v(0.85, 1.15, 0.7), M3::ID), 0.3));
        ops.push(add(Cone(cc + v(0.0, -0.8, 0.1), cc + v(-sx * 0.35, -1.7, 0.0), cfg.r_haft(0.35), cfg.r_feature(0.2)), 0.08));
    }
    // mesosoma: seven tergite plates, broadest at the fourth, the seventh tapering into the tail;
    // a softer belly beneath shows as the pleural membrane along the sides
    let mut ter = Vec::new();
    for i in 0..7 {
        let y = -0.8 + i as f64 * 2.0;
        let w = [5.0, 5.3, 5.5, 5.6, 5.5, 5.0, 3.7][i];
        let hz = 1.55 - 0.03 * i as f64;
        ter.push([y, w]);
        ops.push(add(
            gran(cfg, Ellipsoid(v(0.0, y, z0 + 0.2 - 0.05 * i as f64), v(w, 1.32, hz), M3::ID), seed + 2 + i as u64, gamp),
            0.35,
        ));
    }
    ops.push(add(Ellipsoid(v(0.0, 5.6, z0 - 0.55), v(4.6, 8.0, 1.25), M3::ID), 1.0)); // belly / pleural membrane
    for sx in [-1.0, 1.0] {
        // the pleural fold: a soft, sagging roll of membrane between tergites and sternites
        ops.push(add(Cone(v(sx * 4.7, -0.9, z0 - 0.45), v(sx * 5.3, 6.0, z0 - 0.6), 0.55, 0.6), 0.4));
        ops.push(add(Cone(v(sx * 5.3, 6.0, z0 - 0.6), v(sx * 3.4, 11.6, z0 - 0.35), 0.6, 0.45), 0.4));
    }
    // metasoma: five keeled segments, each longer than the last, arching up and forward; the
    // dorsal side (outside of the arch) carries the paired keels
    let tail = tail_points(v(0.0, 12.4, z0 + 0.2), &[28.0, 68.0, 102.0, 138.0, 172.0], &[2.9, 3.3, 3.7, 4.1, 4.9]);
    let radii = vec![v(1.95, 2.05, 1.8), v(1.8, 1.95, 1.75), v(1.75, 1.9, 1.7), v(1.7, 1.85, 1.65), v(1.65, 1.8, 1.6)];
    let curl_c = v(0.0, 14.6, z0 + 5.2);
    let dorsal = |i: usize| {
        let (a, b) = (tail[i], tail[i + 1]);
        let d = (b - a).unit();
        let o = (a + b) * 0.5 - curl_c;
        (o - d * o.dot(d)).unit()
    };
    let prof = radii.iter().copied().map(|V3([ra, rm, rb])| [ra, rm, rb, 0.55]).collect::<Vec<_>>();
    // detail pass 2: the segments are rounded squares in section, as a real scorpion's, with the
    // four keels running along the corners
    jointed_plated(
        cfg,
        &mut ops,
        &tail,
        &prof,
        dorsal,
        Shell { flat: 0.88, square: 3.4, keels: cfg.choose(4, 0), amp: 0.16, phase: PI },
        0.8,
        (0.6, 0.05),
    );
    // telson: a bulbous vesicle and a long curved aculeus with a small tubercle under its base
    let d5 = (tail[5] - tail[4]).unit();
    let up5 = dorsal(4);
    let tc = tail[5] + d5 * 2.1;
    ops.push(add(gran(cfg, Ellipsoid(tc, v(1.95, 1.85, 2.5), M3([up5.cross(d5), up5, d5])), seed + 30, 0.06), 0.45)); // vesicle
    let a0 = tc + d5 * 2.0 - up5 * 0.45;
    let a1 = a0 + d5 * 1.9 - up5 * 0.4;
    let a2 = a1 + d5 * 0.4 - up5 * 2.1;
    ops.extend(bones::bezier_tube(a0, a1, a2, 0.9, cfg.r_haft(0.28), 12, 0.08)); // aculeus curving down
    // subaculear tubercle
    ops.push(add(Cone(tc + d5 * 1.6 - up5 * 1.4, tc + d5 * 2.2 - up5 * 1.85, 0.4, cfg.r_feature(0.18)), 0.15));
    // pedipalps: trochanter, femur, patella (keeled, flattened), then the chela: a swollen keeled
    // hand with two curved fingers, open
    let mut claws = Vec::new();
    for sx in [-1.0, 1.0] {
        let pp = vec![
            v(sx * 3.3, -9.6, z0 - 0.2),
            v(sx * 5.0, -10.8, z0 + 0.7),
            v(sx * 9.3, -10.4, z0 + 2.1),
            v(sx * 9.9, -14.7, z0 + 2.7),
        ];
        let plates = Shell { flat: 0.78, keels: cfg.choose(4, 0), amp: 0.12, ..Shell::default() };
        let prof = [[1.0, 1.1, 0.95, 0.5], [0.95, 1.1, 0.9, 0.45], [0.95, 1.15, 0.95, 0.5]];
        jointed_plated(cfg, &mut ops, &pp, &prof, |_| UP, plates, 0.8, (0.4, 0.04));
        let hax = v(-sx * 0.28, -1.0, 0.04).unit();
        let m0 = pp[pp.len() - 1] + hax * 0.2;
        let m1 = m0 + hax * 4.0;
        let man = plated(
            cfg,
            m0,
            m1,
            [1.05, 2.5, 1.5, 0.5],
            UP,
            0.8,
            1.0,
            Shell { flat: 0.72, keels: cfg.choose(5, 0), amp: 0.14, ..Shell::default() },
        );
        ops.push(add(gran(cfg, man, (seed as f64 + 20.0 + sx) as u64, 0.07), 0.25));
        ops.push(add(Sphere(pp[pp.len() - 1], 0.75), 0.15));
        let side_in = v(-sx * 1.0, 0.0, 0.0);
        let side_in = (side_in - hax * side_in.dot(hax)).unit();
        let fb = m1 - hax * 0.4 + side_in * 0.55;
        let mb = m1 - hax * 0.6 - side_in * 0.6;
        let f1 = fb + hax * 2.1 + side_in * 0.15;
        let f2 = fb + hax * 3.9 - side_in * 0.55; // fixed finger, its tip curving in to meet the other
        let g1 = mb + hax * 1.7 - side_in * 1.2;
        let g2 = mb + hax * 3.5 - side_in * 0.4; // movable finger, swung open
        ops.extend(bones::bezier_tube(fb, f1, f2, 0.78, cfg.r_haft(0.3), 9, 0.12));
        ops.extend(bones::bezier_tube(mb, g1, g2, 0.74, cfg.r_haft(0.3), 9, 0.12));
        claws.push(([fb, f1, f2], [mb, g1, g2], sx, side_in));
    }
    // legs: four per side radiating from the prosoma, the front pair reaching forward and the
    // back pair back; trochanter, femur up to a high knee, patella, tibia, basitarsus and tarsus
    let mut legs: Vec<Vec<V3>> = Vec::new();
    for sx in [1.0, -1.0] {
        for (j, [yh, yaw, ys, fe, pe]) in [
            [-7.2, -56.0, -10.0, 44.0, 2.0],
            [-5.6, -22.0, -5.0, 40.0, -2.0],
            [-4.0, 18.0, 6.0, 36.0, -6.0],
            [-2.4, 50.0, 9.0, 32.0, -10.0],
        ]
        .into_iter()
        .enumerate()
        {
            let s = 1.0 + 0.1 * j as f64;
            let pts = if sx > 0.0 {
                standing_leg(
                    v(sx * 3.1, yh, z0 - 0.7),
                    sx,
                    yaw,
                    ys,
                    &[1.1, 3.2 * s, 2.5 * s, 3.1 * s, 2.2 * s, 1.4 * s],
                    &[12.0, fe, pe, -52.0],
                    hh + 0.5,
                    30.0,
                )
            } else {
                // mirror of the left leg (x -> -x)
                legs[j].iter().copied().map(|p| v(-p[0], p[1], p[2])).collect::<Vec<_>>()
            };
            let prof = vec![
                [0.95, 1.0, 0.9, 0.5],
                [0.9, 1.08, 0.86, 0.45],
                [0.84, 0.94, 0.78, 0.5],
                [0.74, 0.8, 0.64, 0.5],
                [0.55, 0.58, 0.5, 0.5],
                [0.47, 0.5, 0.45, 0.5],
            ];
            let shell = |i: usize| Shell {
                flat: [1.0, 0.75, 0.82, 0.82, 0.9, 1.0][i],
                keels: cfg.choose([0, 2, 2, 2, 0, 0][i], 0),
                amp: 0.09,
                ..Shell::default()
            };
            jointed_shells(cfg, &mut ops, &pts, &prof, |_| UP, shell, 0.8, (0.35, 0.04));
            let ft = pts[pts.len() - 1];
            let dt = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
            for cs in [-1.0, 1.0] {
                // paired tarsal claws
                let cl = (dt + v(0.0, 0.0, -0.6) + dt.cross(v(0.0, 0.0, 1.0)).unit() * cs * 0.6).unit();
                ops.push(add(Cone(ft, ft + cl * 0.75, cfg.r_haft(0.3), cfg.r_feature(0.12)), 0.04));
            }
            legs.push(pts);
        }
    }
    let mut f = Field::from_ops(&ops, h, 1.4);
    // details: eyes and superciliary ridges, carapace furrows, tergite keels and lips, pedal spurs,
    // macrosetae, chela denticles
    for sx in [-1.0, 1.0] {
        f.add(Sphere(v(sx * 0.42, -7.55, z0 + 2.15), 0.36), 0.05); // median eyes
        // superciliary ridge
        f.add(Cone(v(sx * 0.95, -8.2, z0 + 1.9), v(sx * 0.95, -6.6, z0 + 2.0), cfg.r_feature(0.22), cfg.r_feature(0.22)), 0.12);
        for k in 0..3 {
            f.add(Sphere(v(sx * (3.0 + 0.42 * k as f64), -10.0 + 0.4 * k as f64, z0 + 0.75), 0.25), 0.04); // lateral eyes
        }
    }
    f.sub(Sphere(v(0.0, -11.3, z0 + 0.9), 0.9), 0.3); // notch in the front edge
    if !cfg.fdm {
        f.sub(Cone(v(0.0, -6.4, z0 + 1.75), v(0.0, -1.0, z0 + 1.8), 0.16, 0.16), 0.1); // median furrow
        for sx in [-1.0, 1.0] {
            f.sub(Cone(v(sx * 1.4, -5.6, z0 + 1.6), v(sx * 3.6, -2.0, z0 + 1.2), 0.15, 0.15), 0.1); // posterolateral furrows
        }
    }
    for (i, [y, w]) in ter.iter().copied().enumerate() {
        if i < 6 {
            if let Some(p) = f.surface_point(v(0.0, y + 1.05, z0), v(0.0, 0.0, 1.0), 6.0) {
                // rear lip
                f.add(
                    Cone(p + v(-w * 0.8, 0.1, -0.45), p + v(w * 0.8, 0.1, -0.45), cfg.pick(0.26, 0.4), cfg.pick(0.26, 0.4)),
                    0.15,
                );
            }
        }
        if !cfg.fdm {
            for xk in [-1.6, 0.0, 1.6] {
                // median and submedian keels, granular
                let a = f.surface_point(v(xk, y - 0.8, z0), v(0.0, 0.0, 1.0), 6.0);
                let b = f.surface_point(v(xk, y + 0.85, z0), v(0.0, 0.0, 1.0), 6.0);
                if let (Some(a), Some(b)) = (a, b) {
                    f.add(Cone(a, b, if xk != 0.0 { 0.17 } else { 0.2 }, if xk != 0.0 { 0.17 } else { 0.2 }), 0.08);
                }
            }
        }
    }
    // detail pass 2: the underside. Five sternite plates under mesosoma segments III-VII, separated
    // by grooves, each of the first four with a pair of spiracle slits; the genital operculum behind the
    // last coxae; and the pectines, a pair of comb organs spreading out and back from behind it, each a
    // jointed spine with a row of teeth along its rear edge.
    let bot = |f: &Field, x: f64, y: f64| f.surface_point(v(x, y, z0), v(0.0, 0.0, -1.0), 4.0); // the belly's underside
    let st_y = vec![3.2, 5.2, 7.2, 9.2, 11.0];
    for (j, y) in st_y.iter().copied().enumerate() {
        let w = [3.6, 3.9, 3.9, 3.6, 2.6][j];
        let Some(p) = bot(&f, 0.0, y) else { continue };
        f.add(Ellipsoid(p + v(0.0, 0.0, 0.12), v(w, 0.95, 0.28), M3::ID), 0.25); // plate
        if j < 4 {
            if !cfg.fdm {
                for sx in [-1.0, 1.0] {
                    // spiracles: short oblique slits
                    if let Some(q) = bot(&f, sx * w * 0.6, y) {
                        f.sub(Ellipsoid(q, v(0.42, 0.14, 0.2), rot(0.0, 0.0, sx * 25.0)), 0.03);
                    }
                }
            }
            let g = linspace(-w * 0.9, w * 0.9, 7).map(|x| bot(&f, x, y + 1.0)).collect::<Vec<_>>();
            let g = g.into_iter().flatten().collect::<Vec<_>>();
            for (aa, bb) in g.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(aa, bb, cfg.pick(0.16, 0.3), cfg.pick(0.16, 0.3)), 0.05); // groove between plates
            }
        }
    }
    if let Some(po) = bot(&f, 0.0, 0.2) {
        f.add(Ellipsoid(po + v(0.0, 0.0, 0.05), v(1.0, 0.6, 0.25), M3::ID), 0.15); // genital operculum
        for sx in [-1.0, 1.0] {
            let r0 = po + v(sx * 0.5, 0.9, -0.05);
            let r1 = r0 + v(sx * 2.6, 1.0, 0.1);
            let sp = cfg.pick(0.26, 0.5);
            f.add(Cone(r0, r1, sp, sp * 0.85), 0.1); // the pecten's spine
            if cfg.fdm {
                continue; // FDM: the spine alone, the teeth are under 1 mm
            }
            let dd = (r1 - r0).unit();
            let mut back = dd.cross(v(0.0, 0.0, sx * 1.0)).unit();
            if back[1] < 0.0 {
                back = -back;
            }
            for t in linspace(0.12, 0.95, 8) {
                let c = r0 + (r1 - r0) * t;
                f.add(Cone(c, c + back * 0.75 + v(0.0, 0.0, -0.05), cfg.r_feature(0.17), cfg.r_feature(0.12)), 0.02); // teeth
            }
        }
    }
    for pts in &legs {
        // pedal spurs at the basitarsus / tarsus joint, a few macrosetae on the tibia
        let q = pts[pts.len() - 2];
        let dt = (pts[pts.len() - 1] - pts[pts.len() - 2]).unit();
        for cs in [-1.0, 1.0] {
            let sp = (dt + v(0.0, 0.0, -0.5) + dt.cross(v(0.0, 0.0, 1.0)).unit() * cs * 0.9).unit();
            f.add(Cone(q, q + sp * 0.55, cfg.r_feature(0.18), cfg.r_feature(0.1)), 0.03);
        }
        if !cfg.fdm {
            let (a, b) = (pts[3], pts[4]);
            let d = (b - a).unit();
            for t in [0.3, 0.55, 0.8] {
                let base = a + (b - a) * t;
                let ln = (v(0.0, 0.0, -1.0) - d * d[2] + d * 0.6).unit();
                f.add(Cone(base, base + ln * 0.75, cfg.r_feature(0.12), cfg.r_feature(0.08)), 0.02);
            }
        }
    }
    for (_, mv, _, side_in) in claws.iter().copied() {
        // the hinge knuckle of the movable finger: a raised condyle
        f.add(Sphere(mv[0] - side_in * 0.35 + v(0.0, 0.0, 0.35), 0.72), 0.25);
    }
    for i in 1..5 {
        // tail joints: a pale, wrinkled articular membrane ring between segments
        let d = (tail[i + 1] - tail[i - 1]).unit();
        f.add(Ring(tail[i], d.unit(), radii[i][0] * 0.78, cfg.pick(0.32, 0.5)), 0.12);
    }
    if !cfg.fdm {
        // granules along the tail's dorsal keels
        for i in 0..5 {
            let (a, b) = (tail[i], tail[i + 1]);
            let d = (b - a).unit();
            let up = dorsal(i);
            let sd = d.cross(up).unit();
            for cs in [-0.45, 0.45] {
                for t in linspace(0.22, 0.82, 4) {
                    let o = a + (b - a) * t;
                    if let Some(p) = f.surface_point(o, (up + sd * cs).unit(), 4.0) {
                        f.add(Sphere(p, 0.3), 0.06);
                    }
                }
            }
        }
    }
    for (fx, mv, _, side_in) in claws.iter().copied() {
        // denticle rows along the cutting edges
        for ([p0, p1, p2], sgn) in [(fx, -1.0), (mv, 1.0)] {
            for t in linspace(0.12, 0.85, 7) {
                let q = p0 * (1.0 - t).powi(2) + p1 * 2.0 * (1.0 - t) * t + p2 * t * t;
                f.add(Cone(q, q + side_in * sgn * 0.62 * (1.1 - 0.5 * t), cfg.r_feature(0.17), cfg.r_feature(0.1)), 0.03);
            }
        }
    }
    f.floor(hh - 0.6);
    let top = f.surface_point(tc, v(0.0, 0.0, 1.0), 6.0).ok_or("no skin where top belongs")?;
    let m_body = f.to_solid()?;
    // sand: half-sunk ribcage and long bone, pebbles, a curved dagger
    let tt = hh + 0.1;
    let mut gops = Vec::new();
    for i in 0..4 {
        gops.extend(bones::rib(
            cfg,
            v(-14.0 + 1.4 * i as f64, 13.0 + 0.2 * i as f64, tt),
            rot(0.0, 90.0, 70.0),
            3.2,
            0.1,
            2.4,
            0.4,
        ));
    }
    gops.push(add(Cone(v(-14.6, 12.0, tt + 0.2), v(-9.4, 14.2, tt + 0.2), 0.55, 0.55), 0.1)); // spine
    gops.extend(bones::bone(cfg, v(10.0, 14.0, tt + 0.4), v(16.0, 9.0, tt + 0.4), 0.55, 0.9));
    let dc = v(13.0, -15.5, tt + 0.5); // curved dagger (a scimitar-like khanjar), 1.5x
    let mut prev = None;
    for t in linspace(0.0, 1.0, 10) {
        let q = dc + v(-6.8 * t, 2.1 * t * t, 0.0);
        if let Some(prev) = prev {
            gops.push(add(
                Cuboid(
                    (prev + q) / 2.0,
                    v(0.65 * (1.2 - t) + 0.35, (q - prev).len() / 2.0 + 0.1, cfg.pick(0.35, 0.5)),
                    0.1,
                    M3([v(0.0, 0.0, 1.0).cross((q - prev).unit()), (q - prev).unit(), v(0.0, 0.0, 1.0)]),
                ),
                0.05,
            ));
        }
        prev = Some(q);
    }
    gops.push(add(Cone(dc + v(0.3, -2.0, 0.0), dc + v(-0.3, 2.0, 0.0), 0.55, 0.55), 0.05)); // guard
    for e in [v(0.3, -2.0, 0.0), v(-0.3, 2.0, 0.0)] {
        gops.push(add(Sphere(dc + e, 0.75), 0.05)); // guard finials
    }
    gops.push(add(Cone(dc + v(0.4, 0.0, 0.0), dc + v(3.8, -0.3, 0.0), 0.62, 0.58), 0.05)); // grip
    for t in [0.3, 0.55, 0.8] {
        gops.push(add(Ring(dc + v(0.4 + 3.4 * t, -0.3 * t, 0.0), v(1.0, -0.09, 0.0).unit(), 0.62, 0.3), 0.03)); // grip wire
    }
    gops.push(add(Sphere(dc + v(4.3, -0.35, 0.0), 0.85), 0.05)); // pommel
    // a round shield half sunk in the sand, tipped up on its rim: boss, rim and planks
    let sc = v(-16.5, -5.0, hh + 1.6);
    let sn = v(0.55, -0.15, 0.82).unit();
    gops.push(add(Ellipsoid(sc, v(4.6, 4.6, cfg.pick(0.6, 0.85)), frame_part(sn, v(0.0, 0.0, 1.0))), 0.1));
    gops.push(add(Ring(sc + sn * 0.3, sn.unit(), 4.25, 0.5), 0.1)); // iron rim
    gops.push(add(Sphere(sc + sn * 0.35, 1.25), 0.25)); // boss
    for k in 0..6 {
        // rivets round the boss
        let a = k as f64 * PI / 3.0;
        let fr = frame_part(sn, v(0.0, 0.0, 1.0));
        let q = sc + sn * 0.55 + fr.0[0] * 1.9 * a.cos() + fr.0[1] * 1.9 * a.sin();
        gops.push(add(Sphere(q, 0.32), 0.05));
    }
    if !cfg.fdm {
        let fr = frame_part(sn, v(0.0, 0.0, 1.0));
        for o in [-2.2, -0.9, 0.9, 2.2] {
            // plank seams
            gops.push(sub(
                Cone(sc + sn * 0.6 + fr.0[0] * o + fr.0[1] * 3.8, sc + sn * 0.6 + fr.0[0] * o - fr.0[1] * 3.8, 0.12, 0.12),
                0.04,
            ));
        }
    }
    // a desiccated shrub: a gnarled stump with forking, leafless twigs
    let mut rng = Rng::new(seed);
    let st = v(17.0, -4.5, hh);
    gops.push(add(Ellipsoid(st + v(0.0, 0.0, 0.3), v(1.4, 1.2, 0.9), M3::ID), 0.2)); // root crown
    for k in 0..4 {
        let a = k as f64 * PI / 2.0 + 0.4;
        twig(cfg, &mut gops, &mut rng, st + v(0.0, 0.0, 0.6), v(a.cos() * 0.6, a.sin() * 0.6, 1.0).unit(), 2.6, 0.62, 2);
    }
    // wind ripples in the sand: low parallel crests in two drifts
    for [cx, cy, rr, ang] in [[-5.0_f64, -12.5_f64, 7.5_f64, 20.0_f64], [8.0, 6.5, 7.0, 35.0], [-14.5, 8.5, 5.0, 25.0]] {
        let (ca, sa) = (ang.to_radians().cos(), ang.to_radians().sin());
        let rip = move |p: V3| {
            let r2 = ((p[0] - cx).powi(2) + (p[1] - cy).powi(2)) / (rr * rr);
            let w = (1.0 - r2).clamp(0.0, 1.0);
            let u = (p[0] - cx) * ca + (p[1] - cy) * sa;
            let crest = 0.5 + 0.5 * (u * 2.0 * PI / 1.6).sin();
            (p[2] - (hh - 0.3 + w * (0.3 + 0.38 * crest.powi(2)))).max((r2.sqrt() - 1.0) * rr)
        };
        gops.push(add(Func(rip, v(cx - rr, cy - rr, hh - 0.5), v(cx + rr, cy + rr, hh + 0.5)), 0.2));
    }
    for (x, y, r) in [(-12.0, -11.0, 0.9), (4.0, 20.0, 0.7), (19.0, 2.0, 0.8), (-6.0, -20.0, 0.6), (-19.0, 4.0, 0.7)] {
        gops.push(add(Ellipsoid(v(x, y, hh), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    gf.floor(hh - 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("top", top[2] - hh)])
}
