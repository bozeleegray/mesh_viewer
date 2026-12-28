//! ruin_collapsed_bridge
use crate::geom::{M3, V3, linspace, v};
use crate::kits::rampart::{
    EDGE, JOINT_Y, PT, WALK_Z, WALL_B, broken, chip, face, ivy, mass, no_crumbs, rob, spill, stones, tri, voussoir, wall_sockets,
    wn,
};
use crate::kits::ruin::{PH, STOREY, block, crack, flags, gap, tuft};
use crate::kits::ruin_props::{fracture, inscription};
use crate::kits::underdark::filled;
use crate::kits::village::{G, arange, at, bx, diff, field, hull, prism, relief_slab, rod, solid, sphere, union};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, add, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// arch radius
const BR: f64 = 19.0;
/// springing
const BZS: f64 = WALK_Z - 3.2 - 2.6 - BR - 0.2;
/// water level
const BW: f64 = 3.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 220;
    let mut rng = Rng::new(seed);
    let n = wn(cfg);
    let c = STOREY / n as f64;
    let (e, y) = (1.5 * G, G / 2.0);
    let zw = WALK_Z;
    let m = mass(cfg, 2.0 * e, WALL_B, PH, STOREY, n as f64, &mut rng, &[v(0.0, BR, BZS)], 2.6, &[], 0.0, 1.1);
    let m = rob(
        cfg,
        &m,
        &[
            [-31.0, 4.0, 6.0, -1.0],
            [-27.0, 3.0, 5.0, -1.0],
            [30.0, 6.0, 6.4, -1.0],
            [32.6, 2.0, 5.4, -1.0],
            [-30.0, 6.0, 6.0, 1.0],
            [29.0, 3.0, 6.0, 1.0],
            [33.0, 4.0, 5.0, 1.0],
        ],
        WALL_B,
        PH,
        c,
        &mut rng,
    );
    let m = diff(
        &m,
        &[
            face(
                &union(&[
                    crack(cfg, &[[-34.0, 36.0], [-32.4, 31.0], [-34.6, 26.0], [-33.0, 21.0]], 0.0, 0.7),
                    crack(cfg, &[[24.0, 24.0], [26.4, 18.0], [24.6, 12.0], [26.0, 7.0]], 0.0, 0.7),
                ]),
                -1.0,
                WALL_B,
                0.0,
            ),
            face(&crack(cfg, &[[23.0, 26.0], [25.4, 20.0], [23.6, 13.0]], 0.0, 0.7), 1.0, WALL_B, 0.0),
        ],
    );
    let prof = vec![
        [-WALL_B + 0.5, zw - 3.2],
        [-WALL_B, zw - 3.2],
        [-EDGE, zw - 2.1],
        [-EDGE, zw - 1.0],
        [EDGE, zw - 1.0],
        [EDGE, zw - 2.1],
        [WALL_B, zw - 3.2],
        [WALL_B - 0.5, zw - 3.2],
    ];
    let mut m =
        union(&[m.clone(), prism(&prof, -e, e), flags(cfg, -e, e, -EDGE, EDGE, zw - 1.2, zw, &mut rng, 6.0, 0.0, 0.25, None)]);
    // broken ends: the ring breaks on a joint, about 42 degrees up on the left and 47 on the right
    let mut adds = Vec::new();
    for V3([s, a, xt]) in [v(-1.0, 45.0, 12.9), v(1.0, 48.0, 12.5)] {
        let t = a.to_radians();
        let ro = BR + 2.6;
        let zq = BZS + ro * t.sin();
        let w = 60.0;
        let p = vec![[0.0, 0.0], [s * w * t.cos(), w * t.sin()], [0.0, 60.0]];
        let wedge = Manifold::extrude(&tri(&p), 80.0).rotate(90.0, 0.0, 0.0).translate(0.0, 40.0, BZS);
        let zs = [
            vec![zq],
            {
                let mut list = Vec::new();
                for z in arange(PH, zw - 3.3, c) {
                    if z > zq + 1.0 {
                        list.push(z);
                    }
                }
                list
            },
            vec![zw - 1.4, zw + 9.0],
        ]
        .concat();
        let (cut, core) = broken(
            cfg,
            &[[zq, s * (ro * t.cos() - 0.2)], [(zq + zw) / 2.0, s * (xt + 1.0)], [zw - 1.4, s * (xt + 0.4)], [zw + 5.0, s * xt]],
            0.0,
            -s,
            &zs,
            WALL_B,
            &mut rng,
            0.8,
        );
        m = diff(&m, &[&wedge ^ &bx(-60.0, 60.0, -40.0, 40.0, 0.0, zq), cut]);
        adds.push(core);
    }
    let m = no_crumbs(&m);
    // deck: parapet remains and the lion at the back; an empty pedestal in front of the left end
    let ped = 4.6;
    adds.extend([
        pedestal(cfg, 14.6, 25.6, 6.0, EDGE + 0.2, zw, ped, &mut rng, true),
        lion(cfg, &mut rng).translate(20.6, 9.2, zw + ped - 0.05),
        low_wall(cfg, 25.6, e, EDGE - PT + 0.2, EDGE + 0.2, zw, &[v(25.6, 30.4, 5.4), v(30.4, 34.0, 2.7), v(34.0, e, 5.4)]),
        diff(
            &pedestal(cfg, -25.4, -15.0, -EDGE - 0.2, -6.4, zw, 3.4, &mut rng, false),
            &fracture(v(-16.0, -9.0, zw + 3.0), v(0.6, 0.2, 1.0), &mut rng, 3, 0.35, 0.8),
        ),
        low_wall(
            cfg,
            -e,
            -25.4,
            -EDGE - 0.2,
            -EDGE + PT - 0.2,
            zw,
            &[v(-e, -33.0, 5.4), v(-33.0, -29.4, 2.7), v(-29.4, -25.4, 2.7)],
        ),
    ]);
    // two broken paws are left on the empty pedestal
    for k in [-1.0, 1.0] {
        let q = sphere(1.0, 24);
        let paw = union(&[
            q.scale(1.7, 1.0, 0.95).translate(0.0, 0.0, 0.3),
            diff(
                &q.scale(1.0, 0.95, 2.2).translate(-0.8, 0.0, 0.8),
                &fracture(v(-0.8, 0.0, 1.9 + 0.3 * k), v(0.3, 0.2, 1.0), &mut rng, 2, 0.45, 0.8),
            ),
        ]);
        adds.push(paw.translate(-22.8, -9.5 + k * 1.35, zw + 3.4));
    }
    // stream: fallen voussoirs, blocks with level tops, the head of the other lion
    let fallen = vec![
        voussoir(&mut rng, 1.25).rotate(86.0, 4.0, 20.0).translate(-5.6, -5.4, BW + 0.9),
        voussoir(&mut rng, 1.25).rotate(82.0, -6.0, -65.0).translate(6.0, 3.6, BW + 0.7),
        voussoir(&mut rng, 1.2).rotate(15.0, 28.0, 40.0).translate(1.4, 9.0, BW - 1.6),
        voussoir(&mut rng, 1.2).rotate(-20.0, -35.0, 10.0).translate(10.4, -7.2, BW - 1.2),
        voussoir(&mut rng, 1.1).rotate(70.0, 20.0, 100.0).translate(-10.6, 4.4, BW + 0.6),
    ];
    let head = &lion(cfg, &mut rng) ^ &bx(-9.0, 0.6, -9.0, 9.0, 7.6, 40.0);
    let head = head.translate(1.6, 0.0, -10.0).scale(1.15, 1.15, 1.15).rotate(0.0, -24.0, 62.0).translate(0.8, -8.4, BW + 1.9);
    adds.extend(fallen);
    adds.extend([
        head,
        block(cfg, -1.2, 1.6, BW + 0.3, 4.6, &mut rng, 12.0),
        block(cfg, -7.4, 9.6, BW + 0.2, 3.8, &mut rng, 25.0),
        block(cfg, 4.4, -2.4, BW + 0.1, 3.2, &mut rng, 25.0),
        block(cfg, 12.4, 10.0, BW + 0.8, 3.6, &mut rng, 25.0),
        spill(cfg, -17.2, 0.0, 4.6, 12.0, 3.6, &mut rng, 12, &[], [-99.0, 99.0], BW + 0.4, [1.8, 3.4]),
        spill(cfg, 17.4, 1.0, 4.4, 12.0, 3.2, &mut rng, 12, &[], [-99.0, 99.0], BW + 0.4, [1.8, 3.4]),
    ]);
    let reeds_ = vec![reeds(cfg, -12.6, -9.8, &mut rng), reeds(cfg, 12.8, -1.0, &mut rng), reeds(cfg, -12.0, 10.4, &mut rng)];
    adds.extend(reeds_);
    adds.extend(stones(cfg, &[[-35.0, -8.0], [36.2, 6.4]], &mut rng, zw, [1.6, 2.2], 15.0));
    adds.extend([
        tuft(cfg, -28.0, -8.4, zw, &mut rng, 2.2, None),
        tuft(cfg, 28.4, 8.6, zw, &mut rng, 2.4, None),
        tuft(cfg, -29.0, -11.6, BW + 1.4, &mut rng, 2.6, None),
        tuft(cfg, 30.0, -11.6, BW + 1.4, &mut rng, 2.6, None),
        tuft(cfg, -26.0, 11.6, BW + 1.4, &mut rng, 2.6, None),
        tuft(cfg, 33.0, 11.6, BW + 1.4, &mut rng, 2.6, None),
        ivy(cfg, &[[-36.0, 5.0], [-34.6, 11.0], [-36.4, 17.0], [-34.4, 23.0]], -1.0, WALL_B, &mut rng),
        ivy(cfg, &[[24.0, 37.0], [22.6, 32.0], [24.6, 27.0]], -1.0, WALL_B + 0.3, &mut rng),
        ivy(cfg, &[[36.0, 5.0], [34.6, 12.0], [36.4, 19.0], [34.8, 27.0]], -1.0, WALL_B, &mut rng),
        ivy(cfg, &[[-36.0, 5.0], [-34.4, 12.0], [-36.0, 20.0], [-34.8, 27.0]], 1.0, WALL_B, &mut rng),
        ivy(cfg, &[[22.6, 36.0], [24.0, 31.0], [22.4, 27.0]], 1.0, WALL_B + 0.3, &mut rng),
    ]);
    let m = union(&[vec![m.clone(), stream(cfg)], adds, vec![rungs(cfg, -BR, -5.0)]].concat());
    let m = diff(&(&m ^ &bx(-e, e, -y, y, 0.0, 99.0)), &[wall_sockets(cfg, &[v(e, JOINT_Y, 0.0), v(-e, JOINT_Y, 180.0)])]);
    // loose planks across the gap; stones and pedestals stay clear of them
    filled(vec![("bridge", m), ("planks", planks(cfg, -0.6, -0.3, zw + 0.05, &mut rng, 17.6))])
}

/// Ground strip: paving-high banks under the abutments and a stream bed between them, with water and its ripples round the stones.
fn stream(cfg: &Cfg) -> Manifold {
    let (e, y) = (1.5 * G, G / 2.0 - 0.1);
    let st = if cfg.draft { 1.2 } else { 0.5 };
    let (xs, ys) = (
        linspace(-e, e, ((2.0 * e / st) as i64 + 1) as usize).collect::<Vec<_>>(),
        linspace(-y, y, ((2.0 * y / st) as i64 + 1) as usize).collect::<Vec<_>>(),
    );
    let f = cfg.pick(0.2, 0.28);
    relief_slab(&xs, &ys, 0.0, |x, y| {
        let edge = 13.6 + 1.2 * (y * 0.42 + 0.6).sin() + 0.5 * (y * 1.3).sin();
        let bank = ((x.abs() - edge) / 2.6).clamp(0.0, 1.0);
        let bank = bank * bank * (3.0 - 2.0 * bank);
        let mut wav = f * (x * 1.5 + 0.9 * (y * 0.55).sin()).sin() * (y * 0.9 + 0.5 * (x * 0.6).sin()).cos();
        for [sx, sy] in [[-5.6, -5.4], [6.0, 3.6]] {
            let r = (x - sx).hypot(y - sy);
            wav += 0.25 * (r * 1.8).cos() * (-r / 5.0).exp();
        }
        BW + wav * (1.0 - bank) + bank * (1.7 + 0.25 * (x * 1.7).sin() * (y * 1.4).sin())
    })
}

/// Sitting stone lion on z = 0 looking along -X, 13 mm high, one forepaw on a boss; the crown of the mane is chipped.
fn lion(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let e = |c: V3, r: V3| add(Ellipsoid(c, r, M3::ID), 0.7);
    let mut ops = vec![
        e(v(2.6, 0.0, 2.6), v(3.2, 2.5, 2.6)),
        add(Cone(v(2.4, 0.0, 3.2), v(-0.8, 0.0, 7.4), 2.4, 2.1), 0.9),
        e(v(-1.0, 0.0, 6.6), v(1.9, 2.1, 2.5)),
        e(v(-1.6, 0.0, 9.6), v(2.3, 2.6, 2.7)),
        add(Ellipsoid(v(-2.9, 0.0, 10.3), v(1.9, 1.6, 1.6), M3::ID), 0.4),
        add(Ellipsoid(v(-4.5, 0.0, 9.7), v(1.2, 1.05, 0.95), M3::ID), 0.35),
        add(Ellipsoid(v(-4.3, 0.0, 8.8), v(0.95, 0.85, 0.6), M3::ID), 0.2),
    ];
    for s in [-1.0, 1.0] {
        ops.extend([
            add(Ellipsoid(v(2.3, s * 1.7, 2.2), v(2.6, 1.3, 2.2), M3::ID), 0.4),
            add(Ellipsoid(v(-0.6, s * 2.0, 0.6), v(1.7, 0.95, 0.75), M3::ID), 0.3),
            add(Ellipsoid(v(-1.9, s * 1.6, 12.0), v(0.75, 0.8, 0.95), M3::ID), 0.25),
        ]);
    }
    ops.extend([
        add(Cone(v(-1.4, -1.2, 6.2), v(-2.6, -1.3, 0.9), 1.05, 0.9), 0.4),
        add(Ellipsoid(v(-3.3, -1.3, 0.55), v(1.35, 1.0, 0.7), M3::ID), 0.3),
        add(Cone(v(-1.4, 1.2, 6.2), v(-3.0, 1.2, 3.6), 1.05, 0.9), 0.4),
        add(Ellipsoid(v(-3.6, 1.2, 3.3), v(1.2, 0.95, 0.7), M3::ID), 0.3),
        add(Ellipsoid(v(-3.5, 1.2, 1.4), v(1.6, 1.4, 1.5), M3::ID), 0.2),
    ]);
    let w = cfg.pick(0.5, 0.75);
    // locks of the mane, falling back from the face
    for k in 0..9 {
        let a = (-120.0 + (30 * k) as f64).to_radians();
        let (cy, cz) = (2.2 * a.sin(), 10.0 + 2.2 * a.cos());
        ops.push(add(
            Cone(v(-2.6, cy * 0.85, 10.0 + (cz - 10.0) * 0.85), v(0.4, cy * 1.12, 9.6 + (cz - 10.0) * 1.05 - 1.0), w, w * 1.2),
            0.2,
        ));
    }
    ops.extend([
        add(Cone(v(5.2, 0.4, 0.9), v(4.6, 2.3, 0.8), 0.75, 0.75), 0.3),
        add(Cone(v(4.6, 2.3, 0.8), v(2.4, 2.9, 0.9), 0.75, 0.9), 0.3),
    ]);
    for s in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(v(-4.35, s * 0.85, 10.75), v(0.5, 0.4, 0.38), M3::ID), 0.1));
    }
    let m = largest(solid(field(cfg, &ops, 0.2, 0.8)));
    &diff(&m, &fracture(v(-0.6, 1.9, 12.0), v(0.3, 1.0, 0.9), rng, 2, 0.3, 0.8)) ^ &bx(-9.0, 9.0, -9.0, 9.0, 0.0, 40.0)
}

/// Parapet pier with a base step and a cap; a line of worn marks on the side toward -Y.
fn pedestal(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, h: f64, rng: &mut Rng, text: bool) -> Manifold {
    let q = 0.6;
    let mut m = union(&[
        bx(x0, x1, y0, y1, z - 0.4, z + 1.1),
        bx(x0 + q, x1 - q, y0 + q, y1 - q, z, z + h),
        hull(&[bx(x0 + q, x1 - q, y0 + q, y1 - q, z + h - 1.5, z + h - 1.4), bx(x0, x1, y0, y1, z + h - 0.8, z + h)]),
    ]);
    if text && !cfg.fdm {
        m = diff(&m, &[inscription(cfg, x0 + 1.4, x1 - 1.4, z + 1.7, 1, rng, 2.2, y0 + q)]);
    }
    m
}

/// Remains of a parapet: blocks (a, b, height) between x0 and x1.
fn low_wall(cfg: &Cfg, x0: f64, x1: f64, y0: f64, y1: f64, z: f64, tops: &[V3]) -> Manifold {
    let g = gap(cfg) / 2.0;
    let mut out = vec![bx(x0, x1, y0 + 0.2, y1 - 0.2, z - 0.4, z + 0.8)];
    for V3([a, b, h]) in tops.iter().copied() {
        let c = cfg.pick(2.7, 3.2);
        for k in 0..((h / c).round_ties_even() as i64).max(1) {
            out.push(bx(a + g, b - g, y0, y1, z + k as f64 * c - 0.02, z + (k + 1) as f64 * c - g));
        }
        out.push(bx(a, b, y0 + 0.25, y1 - 0.25, z - 0.1, z + h - 0.5));
    }
    union(&out)
}

/// Iron staples up the left abutment, from the stream to the springing.
fn rungs(cfg: &Cfg, x: f64, yc: f64) -> Manifold {
    let r = cfg.pick(0.55, 0.7);
    let mut out = Vec::new();
    for z in arange(BW + 3.6, BZS + 3.0, 3.6) {
        out.extend([rod(v(x + 1.6, yc - 3.0, z), v(x + 1.6, yc + 3.0, z), r, 12)]);
        out.extend([-1.0, 1.0].into_iter().map(|s| rod(v(x + 1.6, yc + s * 3.0, z), v(x - 0.8, yc + s * 3.0, z - 0.6), r, 12)));
        out.extend([-1.0, 1.0].into_iter().map(|s| sphere(r * 1.02, 12).translate(x + 1.6, yc + s * 3.0, z)));
    }
    union(&out)
}

fn reeds(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let [r0, r1] = cfg.choose([0.55, 0.4], [0.9, 0.7]);
    let mut out = vec![sphere(1.0, 14).scale(1.9, 1.7, 0.8).translate(x, y, BW)];
    for k in 0..cfg.choose(6, 4) {
        let a = 2.0 * PI * k as f64 / cfg.choose(6, 4) as f64 + rng.uniform(-0.3, 0.3);
        let h = rng.uniform(5.0, 8.5);
        let p = v(x + 0.9 * a.cos(), y + 0.8 * a.sin(), BW);
        let mut q = p + v(1.1 * a.cos(), 0.9 * a.sin(), h);
        q[1] = q[1].clamp(-G / 2.0 + 1.2, G / 2.0 - 1.2);
        out.push(hull(&[at(&sphere(r0, 10), p), at(&sphere(r1, 10), q)]));
        if k % 2 != 0 {
            let t = (q - p) / (q - p).len();
            out.push(hull(&[at(&sphere(r1 + 0.35, 12), q - t * 2.2), at(&sphere(r1 + 0.3, 12), q)]));
        }
    }
    union(&out)
}

/// Three boards held by battens nailed on top; the underside is flat.
fn planks(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, ln: f64) -> Manifold {
    let (th, w, g) = (cfg.pick(1.5, 1.7), 3.5, gap(cfg));
    let mut out = Vec::new();
    for k in 0..3 {
        let u = (k - 1) as f64 * w;
        let (a, b) = (-ln + rng.uniform(-0.8, 0.8), ln + rng.uniform(-0.8, 0.8));
        let brd = bx(a, b, u - w / 2.0 + g / 2.0, u + w / 2.0 - g / 2.0, 0.0, th);
        let gr = if cfg.fdm {
            Vec::new()
        } else {
            [-0.8, 0.55]
                .into_iter()
                .map(|o| bx(a - 1.0, b + 1.0, u + o - 0.15, u + o + 0.15, th - 0.35, th + 1.0))
                .collect::<Vec<_>>()
        };
        let end = if k == 0 { vec![chip(v(b - 0.6, u + 0.6, th), v(1.0, 0.8, 0.4), 3.4)] } else { Vec::new() };
        out.push(diff(&brd, &[gr, end].concat()));
    }
    for q in [-13.6, 0.4, 13.2] {
        out.push(bx(q - 1.1, q + 1.1, -1.5 * w + 0.4, 1.5 * w - 0.4, 0.3, th + 0.9));
        out.extend((0..3).map(|k| sphere(0.5, 24).translate(q, (k - 1) as f64 * w, th + 0.85)));
    }
    union(&out).rotate(0.0, 0.0, 2.5).translate(x, y, z)
}
