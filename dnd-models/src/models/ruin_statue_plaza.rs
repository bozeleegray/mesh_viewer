//! ruin_statue_plaza
use crate::geom::{M3, V3, v};
use crate::kits::ruin::{PH, block, crack, creeper, gap, halfspace_cut, mound, rubble, sector, tuft};
use crate::kits::ruin_props::{eye, fracture, inscription, pebbles};
use crate::kits::village::{G, arange, at, bevel_plate, bx, cone, cyl, diff, field, hull, solid, sphere, union};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Sphere, add, smax, smin, sub};
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// plate half size
const H: f64 = G;
/// plinth centre and centre of the paving
const PC: [f64; 2] = [-6.0, 7.4];
/// plinth top
const ZL: f64 = 13.8;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 217;
    let mut rng = Rng::new(seed);
    let mut parts = vec![radial_paving(cfg, &mut rng), great_plinth(cfg, &mut rng).translate(PC[0], PC[1], 0.0)];
    parts.extend([
        colossus_foot(cfg, 1.0, 8.6, &mut rng).rotate(0.0, 0.0, -5.0).translate(PC[0] - 4.8, PC[1] + 0.6, ZL - 0.1),
        colossus_foot(cfg, -1.0, 13.0, &mut rng).rotate(0.0, 0.0, 6.0).translate(PC[0] + 4.8, PC[1] + 2.6, ZL - 0.1),
    ]);
    // the head on its side, crown to the left, looking up to the front, sunk in the paving
    let hd = colossus_head(cfg, &mut rng).rotate(0.0, 0.0, 38.0).rotate(0.0, -68.0, 0.0).rotate(0.0, 0.0, 8.0);
    let hd = hd.translate(11.2, -13.6, PH + 4.2);
    parts.push(&hd ^ &bx(-H, H, -H, H, PH - 0.6, 60.0));
    parts.push(colossus_hand(cfg, &mut rng).rotate(0.0, 0.0, 28.0).translate(15.2, 2.0, PH - 0.4));
    parts.push(colossus_shin(cfg, &mut rng).rotate(0.0, 0.0, 64.0).translate(15.4, 17.6, PH - 0.5));
    parts.push(basin(cfg, -15.8, -15.8, &mut rng));
    // rubble under the broken corner and round the fragments
    parts.push(rubble(
        cfg,
        &mound(8.6, -5.4, 4.4, 4.2, 2.2),
        [4.2, 13.0, -9.6, -1.2],
        &mut rng,
        cfg.choose(9, 6) as usize,
        [1.7, 2.8],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &mound(23.6, 11.0, 3.0, 7.0, 1.8),
        [21.0, 25.2, 4.0, 18.0],
        &mut rng,
        cfg.choose(8, 5) as usize,
        [1.6, 2.4],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.extend(pebbles(
        cfg,
        &[
            [-22.0, 0.0],
            [-23.0, 20.0],
            [-4.0, 23.2],
            [9.6, 23.4],
            [-3.4, -9.0],
            [3.0, -22.8],
            [22.6, -3.0],
            [8.8, 10.0],
            [-4.4, -22.0],
            [23.0, 22.6],
        ],
        &mut rng,
        [1.4, 2.6],
        PH,
    ));
    parts.extend([
        block(cfg, PC[0] - 8.6, PC[1] - 7.4, ZL + 0.5, 2.2, &mut rng, 25.0),
        block(cfg, PC[0] + 0.4, PC[1] + 8.8, ZL + 0.6, 2.6, &mut rng, 25.0),
        block(cfg, PC[0] - 3.0, PC[1] + 9.0, ZL + 0.4, 1.8, &mut rng, 25.0),
    ]);
    // growth: the plinth's back and left side, joints of the paving
    let a = 10.4;
    parts.extend([
        creeper(cfg, &[[6.6, PH + 1.4], [7.4, PH + 5.0], [5.8, PH + 9.0], [7.4, PH + 11.6]], &mut rng, None, None, 1.7)
            .rotate(0.0, 0.0, 180.0)
            .translate(PC[0], PC[1] + a, 0.0),
        creeper(cfg, &[[-7.4, PH + 2.0], [-8.2, PH + 6.0], [-6.8, PH + 9.0]], &mut rng, None, None, 1.7)
            .rotate(0.0, 0.0, -90.0)
            .translate(PC[0] - a, PC[1], 0.0),
    ]);
    parts.extend(
        [
            v(-23.4, 9.0, 2.8),
            v(-12.0, 23.4, 2.8),
            v(9.4, 15.4, 3.0),
            v(23.2, -22.8, 3.2),
            v(-23.0, -4.4, 2.6),
            v(3.6, -17.0, 2.4),
            v(2.0, 23.4, 2.4),
        ]
        .into_iter()
        .map(|V3([x, y, h])| tuft(cfg, x, y, PH, &mut rng, h, None)),
    );
    parts.push(tuft(cfg, PC[0] + 9.6, PC[1] + 9.4, ZL, &mut rng, 2.4, None));
    Ok(Built { pieces: vec![("plaza", &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 90.0))], info: Vec::new() })
}

/// Raised bands on a sculpted field: the surface offset by p inside each band fn(X, Y, Z) <= 0.
fn straps(f: &mut Field, bands: &[&(dyn Fn(V3) -> f64 + Sync)], p: f64) {
    f.map(|q, d0| bands.iter().fold(d0, |d, band| smin(d, smax(d0 - p, band(q), 0.3), 0.12)));
}

/// Bevelled plate paved in rings around PC: staggered radial joints, sunken and cracked flags, and long cracks
/// running out from the place where the head struck.
fn radial_paving(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (g, dep) = (gap(cfg), cfg.pick(0.4, 0.45));
    let [cx, cy] = PC;
    let mut cuts = Vec::new();
    let rs = (0..11).map(|k| 13.0 + cfg.pick(4.7, 7.0) * k as f64).collect::<Vec<_>>();
    for (r0, r1) in rs[..rs.len() - 1].iter().copied().zip(rs[1..].iter().copied()) {
        cuts.push(
            &cyl(0.0, 0.0, PH - dep, r0 + g / 2.0, 2.0, cfg.seg(128)) - &cyl(0.0, 0.0, PH - 1.0, r0 - g / 2.0, 4.0, cfg.seg(128)),
        );
        let n = (2.0 * PI * (r0 + r1) / 2.0 / cfg.pick(6.4, 11.0)).round_ties_even() as i64;
        let off = rng.uniform(0.0, 360.0 / n as f64);
        for j in 0..n {
            let a = off + 360.0 * j as f64 / n as f64;
            cuts.push(bx(r0, r1, -g / 2.0, g / 2.0, PH - dep, PH + 1.0).rotate(0.0, 0.0, a));
            let q = rng.unit();
            if q < 0.12 {
                cuts.push(sector(cfg, r0, r1, a, a + 360.0 / n as f64, PH - dep, PH + 1.0));
            } else if q < 0.34 && !cfg.fdm {
                let (pa, pb) = (a + rng.uniform(0.2, 0.5) * 360.0 / n as f64, a + rng.uniform(0.5, 0.8) * 360.0 / n as f64);
                let [p, q_] = [[r0, pa], [r1, pb]].map(|[r, t]| [r * t.to_radians().cos(), r * t.to_radians().sin()]);
                let l = (q_[0] - p[0]).hypot(q_[1] - p[1]);
                cuts.push(
                    bx(0.0, l, -g / 2.0, g / 2.0, PH - dep, PH + 1.0)
                        .rotate(0.0, 0.0, (q_[1] - p[1]).atan2(q_[0] - p[0]).to_degrees())
                        .translate(p[0], p[1], 0.0),
                );
            }
        }
    }
    let mut cuts = vec![union(&cuts).translate(cx, cy, 0.0)];
    let w = cfg.pick(0.6, 0.8);
    for [a, l] in vec![[-150.0, 16.0], [-108.0, 12.0], [62.0, 15.0], [10.0, 14.0], [120.0, 13.0]][..cfg.choose(5, 2) as usize]
        .iter()
        .copied()
    {
        let mut p_ = [13.0, -12.0];
        for _ in 0..(l / 3.0) as i64 {
            let t = (a + rng.uniform(-32.0, 32.0)).to_radians();
            let q = [p_[0] + 3.4 * t.cos(), p_[1] + 3.4 * t.sin()];
            cuts.push(
                bx(-w / 2.0, 3.4 + w / 2.0, -w / 2.0, w / 2.0, PH - 0.7, PH + 1.0)
                    .rotate(0.0, 0.0, t.to_degrees())
                    .translate(p_[0], p_[1], 0.0),
            );
            p_ = q;
        }
    }
    let m = 0.9;
    diff(&bevel_plate(-H, H, -H, H, PH, 0.6), &[&union(&cuts) ^ &bx(-H + m, H - m, -H + m, H - m, 0.0, 9.0)])
}

/// Sandaled foot of the colossus, 16 mm long, toes toward -Y, sole on z = 0, broken off h above it. side: +1 = big toe
/// at +X.
fn colossus_foot(cfg: &Cfg, side: f64, h: f64, rng: &mut Rng) -> Manifold {
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 4.2, 2.9), v(2.9, 3.2, 3.0), M3::ID), 0.0),
        add(Cone(v(0.0, 3.0, 4.2), v(0.2 * side, -5.0, 2.2), 2.9, 2.3), 1.0),
        add(Ellipsoid(v(0.2 * side, -4.6, 1.9), v(3.5, 3.4, 2.1), M3::ID), 1.0),
        add(Cone(v(0.0, 3.2, 4.5), v(0.0, 3.6, h + 4.0), 2.75, 3.1), 1.4),
    ];
    ops.extend([-1.0, 1.0].into_iter().map(|q| add(Sphere(v(q * 2.5, 2.8, 6.0), 1.15), 0.6)));
    for [x, y, r, l] in [
        [2.45, -8.6, 1.3, 2.2],
        [0.75, -8.7, 0.95, 2.0],
        [-0.75, -8.2, 0.9, 1.9],
        [-2.1, -7.4, 0.85, 1.8],
        [-3.2, -6.3, 0.8, 1.6],
    ] {
        ops.push(add(Ellipsoid(v(x * side, y, r + 0.75), v(r, l, r), M3::ID), 0.25));
        if !cfg.fdm {
            // nail
            ops.push(add(Ellipsoid(v(x * side, y - l * 0.55, 2.0 * r + 0.45), v(r * 0.6, 0.65, 0.35), M3::ID), 0.05));
        }
    }
    let f = field(cfg, &ops, 0.2, 0.8);
    let b = cfg.pick(0.75, 0.9);
    let mut f = f;
    straps(
        &mut f,
        &[
            &|q| (q[1] + 0.35 * q[2] + 4.2).abs() - b,
            &|q| (q[2] - 7.9 + 0.12 * q[1]).abs() - b,
            &|q| ((q[0] - 0.9 * side).abs() - b).max((q[1] - 1.2).max(-q[1] - 7.6 - 0.1 * q[2])),
            &|q| (0.8 * q[1] + 0.6 * q[2] - 3.5).abs() - b,
        ],
        cfg.pick(0.45, 0.6),
    );
    let m = solid(f);
    let sole = hull(&[
        cyl(0.0, 4.4, 0.0, 3.3, 1.1, 32),
        cyl(0.3 * side, -4.4, 0.0, 4.0, 1.1, 32),
        cyl(1.7 * side, -8.6, 0.0, 2.2, 1.1, 24),
    ]);
    let m = union(&[&m ^ &bx(-9.0, 9.0, -20.0, 20.0, 0.4, 60.0), sole]);
    let dowel = cyl(0.0, 3.6, h - 3.0, cfg.pick(0.8, 0.9), 9.0, 20);
    diff(
        &m,
        &[
            fracture(v(0.0, 3.5, h + 0.6), v(rng.uniform(-0.2, 0.2), 0.3, 1.0), rng, 4, 0.28, 1.2),
            if cfg.fdm { Vec::new() } else { vec![dowel] },
        ]
        .concat(),
    )
}

/// Head of the colossus, 18 mm from chin to crown, upright and facing -Y about the origin: blind eyes, broken
/// nose, a diadem with the god's eye, hair in long locks, broken neck.
fn colossus_head(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut ops = vec![
        add(Ellipsoid(v(0.0, 1.0, 3.2), v(5.5, 6.5, 5.9), M3::ID), 0.0),
        add(Ellipsoid(v(0.0, -1.5, -1.6), v(4.5, 4.7, 6.6), M3::ID), 1.6),
        add(Cone(v(-2.1, -2.7, -5.9), v(2.1, -2.7, -5.9), 1.9, 1.9), 1.2),
        add(Sphere(v(0.0, -4.7, -7.0), 1.45), 1.0),
        add(Cone(v(0.0, 1.0, -4.0), v(0.0, 1.6, -13.0), 3.3, 3.5), 1.2),
    ];
    for q in [-1.0, 1.0] {
        ops.extend([
            sub(Ellipsoid(v(q * 2.15, -6.6, 0.0), v(1.75, 1.7, 1.15), M3::ID), 0.5),
            add(Ellipsoid(v(q * 2.05, -4.75, -0.05), v(1.45, 1.1, 0.85), M3::ID), 0.1),
            add(Cone(v(q * 3.9, -4.1, 1.2), v(q * 2.2, -5.75, 1.75), cfg.pick(0.55, 0.75), cfg.pick(0.6, 0.8)), 0.4),
            add(Cone(v(q * 2.2, -5.75, 1.75), v(q * 0.7, -6.05, 1.2), cfg.pick(0.6, 0.8), cfg.pick(0.6, 0.8)), 0.4),
            add(Ellipsoid(v(q * 2.9, -4.4, -2.6), v(1.5, 1.2, 1.3), M3::ID), 1.0),
            add(Sphere(v(q * 0.75, -6.35, -2.45), 0.62), 0.3),
            add(Ellipsoid(v(q * 5.0, 0.2, -0.6), v(0.8, 1.4, 2.0), M3::ID), 0.3),
            sub(Ellipsoid(v(q * 5.9, -0.1, -0.4), v(0.5, 0.7, 1.1), M3::ID), 0.2),
        ]);
    }
    ops.extend([
        add(Cone(v(0.0, -5.8, 1.3), v(0.0, -7.4, -1.9), 0.65, 0.95), 0.4),
        add(Cone(v(-1.6, -5.35, -4.15), v(0.0, -6.15, -3.85), 0.4, 0.55), 0.25),
        add(Cone(v(1.6, -5.35, -4.15), v(0.0, -6.15, -3.85), 0.4, 0.55), 0.25),
        add(Cone(v(-1.1, -5.6, -5.0), v(1.1, -5.6, -5.0), 0.6, 0.6), 0.25),
    ]);
    // hair: a mass over the nape and the temples, combed into locks
    ops.extend([
        add(Ellipsoid(v(0.0, 2.3, 0.0), v(5.5, 5.3, 5.6), M3::ID), 0.4),
        add(Cone(v(0.0, 3.4, -2.0), v(0.0, 3.2, -6.4), 4.0, 3.3), 0.8),
    ]);
    let r = cfg.pick(0.7, 0.95);
    for a in arange(-14.0, 195.0, cfg.pick(14.9, 20.8)) {
        let t = a.to_radians();
        let (ct, st) = (t.cos(), t.sin().max(-0.3));
        let p = [
            v(5.2 * ct, 1.6 + 5.9 * st, 3.4),
            v(5.3 * ct, 2.2 + 5.2 * st, 0.2),
            v(4.6 * ct, 2.8 + 4.2 * st, -3.4),
            v(3.6 * ct, 3.0 + 3.4 * st, -6.0 - 0.5 * a.sin()),
        ];
        ops.extend(p.windows(2).map(|q| add(Cone(q[0], q[1], r, r), 0.2)));
    }
    let f = field(cfg, &ops, 0.2, 0.8);
    let b = cfg.pick(0.9, 1.0);
    let mut f = f;
    straps(&mut f, &[&|q| (q[2] - 4.0 - 0.1 * q[1]).abs() - b], 0.75);
    // combed crown
    if !cfg.fdm {
        f.map(|V3([x, y, z]), d| {
            let th = (y - 1.0).atan2(x);
            let up = ((z - 5.4) / 0.6).clamp(0.0, 1.0) * ((x.hypot(y - 1.0) - 1.2) / 1.5).clamp(0.0, 1.0);
            d + 0.2 * (17.0 * th + 0.35 * z).cos() * up
        });
    }
    let pts = [[3.2, 2.9], [3.8, 1.0], [3.0, -1.4], [3.6, -3.2], [2.6, -5.0]]
        .map(|[x, z]| f.surface_point(v(x, 0.0, z), v(0.0, -1.0, 0.0), 40.0).expect("the crack lies on the face"));
    // crack over brow and cheek
    for (p, q) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        f.sub(Cone(p, q, 0.4, 0.4), 0.1);
    }
    let m = largest(solid(f));
    let m = union(&[m.clone(), eye(cfg, 1.9, 1.0, false).rotate(6.0, 0.0, 0.0).translate(0.0, -5.75, 3.8)]);
    let mut cuts = [
        fracture(v(0.0, 1.5, -10.6), v(0.1, 0.1, -1.0), rng, 4, 0.45, 0.8),
        vec![&halfspace_cut(v(0.0, -7.3, -1.9), v(0.35, -1.0, -0.35), 6.0) ^ &bx(-2.0, 2.0, -12.0, -5.0, -3.4, 0.4)],
    ]
    .concat();
    cuts.push(cyl(0.0, 1.5, -20.0, 0.9, 11.8, 20));
    diff(&m, &cuts)
}

/// Left hand of the colossus lying palm up on z = 0, fingers half closed, broken at the wrist (+Y) and with one
/// finger lost.
fn colossus_hand(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let mut ops = vec![
        add(Cuboid(v(0.0, 0.0, 1.7), v(2.9, 3.3, 1.4), 1.2, M3::ID), 0.0),
        add(Cone(v(0.0, 3.0, 1.9), v(0.1, 8.0, 2.2), 1.9, 2.1), 1.0),
        add(Ellipsoid(v(-2.2, 0.8, 2.5), v(1.4, 2.4, 1.3), M3::ID), 0.6),
    ];
    for (i, [x, l]) in [[-2.25, 3.6], [-0.75, 4.1], [0.75, 3.8], [2.2, 3.0]].into_iter().enumerate() {
        let r = 0.95 - 0.06 * i as f64;
        let (a, b) = (v(x, -3.0, 1.7), v(x * 1.1, -3.0 - l * 0.75, 2.3));
        ops.push(add(Cone(a, b, r, r * 0.95), 0.2));
        if i != 2 {
            let q = b + v(0.0, -l * 0.18, l * 0.55);
            ops.extend([
                add(Cone(b, q, r * 0.95, r * 0.88), 0.1),
                add(Cone(q, q + v(0.0, l * 0.38, l * 0.28), r * 0.88, r * 0.8), 0.1),
            ]);
        }
    }
    let (t0, t1) = (v(-2.7, 0.8, 2.6), v(-4.3, -2.2, 3.6));
    ops.extend([add(Cone(t0, t1, 1.2, 1.0), 0.3), add(Cone(t1, t1 + v(0.9, -1.8, 1.2), 1.0, 0.85), 0.1)]);
    let f = field(cfg, &ops, 0.2, 0.8);
    let m = solid(f);
    diff(&m, &fracture(v(0.0, 6.6, 2.0), v(0.1, 1.0, 0.1), rng, 3, 0.4, 0.8))
}

/// Piece of the shin, 13 mm long, lying along X on z = 0, with a greave: ridge, borders and knee disc.
fn colossus_shin(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let f = field(
        cfg,
        &[
            add(Cone(v(-9.0, 0.0, 3.0), v(9.0, 0.0, 3.7), 3.0, 3.9), 0.0),
            add(Cone(v(-9.0, -2.9, 4.3), v(9.0, -3.6, 5.4), 0.8, 1.0), 0.5),
        ],
        0.25,
        0.8,
    );
    let b = cfg.pick(0.6, 0.75);
    let mut f = f;
    straps(&mut f, &[&|q| (q[0] + 3.6).abs() - b, &|q| (q[0] - 1.2).abs() - b, &|q| (q[0] - 3.4).abs() - b], cfg.pick(0.45, 0.6));
    let m = solid(f);
    diff(
        &m,
        &[
            fracture(v(-6.6, 0.0, 3.0), v(-1.0, 0.1, 0.1), rng, 4, 0.35, 0.8),
            fracture(v(6.6, 0.0, 3.0), v(1.0, -0.1, 0.2), rng, 4, 0.35, 0.8),
            if cfg.fdm {
                Vec::new()
            } else {
                vec![cyl(0.0, 0.0, 0.0, 0.9, 30.0, 20).rotate(0.0, 90.0, 0.0).translate(3.8, 0.0, 3.4)]
            },
        ]
        .concat(),
    )
}

/// Plinth of the colossus about the z axis: two steps, base moulding, die with the inscription in front, the eye on
/// both sides and a panel at the back, cornice. A corner is knocked off.
fn great_plinth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let a = 10.4;
    let (z0, z1) = (PH + 2.2, ZL - 2.6);
    let m = vec![
        bx(-a - 2.4, a + 2.4, -a - 2.4, a + 2.4, PH - 0.5, PH + 1.2),
        bx(-a - 1.2, a + 1.2, -a - 1.2, a + 1.2, PH, z0),
        hull(&[bx(-a - 0.9, a + 0.9, -a - 0.9, a + 0.9, z0 - 0.1, z0 + 0.4), bx(-a, a, -a, a, z0 + 1.2, z0 + 1.3)]),
        bx(-a, a, -a, a, z0, z1 + 1.0),
        hull(&[bx(-a, a, -a, a, z1 - 0.1, z1), bx(-a - 1.2, a + 1.2, -a - 1.2, a + 1.2, z1 + 1.2, z1 + 1.8)]),
        bx(-a - 1.2, a + 1.2, -a - 1.2, a + 1.2, z1 + 1.7, ZL),
    ];
    let zc = (z0 + 1.3 + z1) / 2.0;
    let mut cuts = Vec::new();
    // sunk panels
    for r in [0.0, 180.0] {
        cuts.push(bx(-a + 1.4, a - 1.4, -a - 1.0, -a + 0.35, z0 + 1.6, z1 - 0.5).rotate(0.0, 0.0, r));
    }
    let m = diff(&union(&m), &cuts);
    let m = diff(
        &m,
        &[inscription(cfg, -a + 1.8, a - 1.8, z0 + cfg.pick(1.95, 2.2), cfg.choose(2, 1), rng, cfg.pick(1.75, 3.6), -a + 0.35)],
    );
    let sign = union(
        &[
            vec![eye(cfg, 2.5, 0.6, false).translate(0.0, 0.0, zc)],
            [-1.0, 1.0]
                .into_iter()
                .flat_map(|q| {
                    [-1.6, 1.6]
                        .into_iter()
                        .map(move |d| bx(q * 6.4 - 1.9, q * 6.4 + 1.9, -0.55, 0.3, zc - 0.55 + d, zc + 0.55 + d))
                })
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let m = union(
        &[
            vec![m.clone()],
            [90.0, 270.0].into_iter().map(|r| sign.translate(0.0, -a, 0.0).rotate(0.0, 0.0, r)).collect::<Vec<_>>(),
            vec![sign.translate(0.0, -a + 0.35, 0.0).rotate(0.0, 0.0, 180.0)],
        ]
        .concat(),
    );
    let mut ck = if cfg.fdm {
        Vec::new()
    } else {
        vec![crack(cfg, &[[5.0, ZL + 1.0], [4.0, ZL - 3.0], [5.6, z0 + 3.0], [4.4, PH + 1.0]], -a + 0.2, 2.0)]
    };
    // joints of the cornice and the steps
    let g = gap(cfg) / 2.0;
    ck.extend([0.0, 90.0, 180.0, 270.0].into_iter().flat_map(|r| {
        [-6.4, 2.6].into_iter().map(move |x| bx(x - g, x + g, -a - 9.0, -a - 0.4, PH - 1.0, PH + 2.2).rotate(0.0, 0.0, r))
    }));
    ck.extend([0.0, 90.0, 180.0, 270.0].into_iter().flat_map(|r| {
        [-4.0, 4.6].into_iter().map(move |x| bx(x - g, x + g, -a - 1.25, -a - 0.8, z1 + 1.8, ZL + 1.0).rotate(0.0, 0.0, r))
    }));
    diff(
        &m,
        &[
            ck,
            vec![
                &halfspace_cut(v(a + 1.2, -a - 1.2, ZL - 4.4), v(1.0, -0.9, 0.8), 30.0)
                    ^ &bx(0.0, 40.0, -40.0, 0.0, PH + 2.3, 60.0),
            ],
        ]
        .concat(),
    )
}

/// Dry round basin: moulded rim with a broken gap, cracked floor, a dead spout in the middle, weeds.
fn basin(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(96);
    let (r, z) = (8.4, PH + 3.4);
    let m = union(&[
        cyl(0.0, 0.0, PH - 0.5, r, 1.3, s),
        cyl(0.0, 0.0, PH, r - 0.7, 2.4, s),
        hull(&[
            cyl(0.0, 0.0, z - cfg.pick(1.4, 2.0), r - 0.7, 0.1, s),
            cyl(0.0, 0.0, z - cfg.pick(0.6, 1.2), r, cfg.pick(0.6, 1.2), s),
        ]),
    ]);
    let m = diff(&m, &[cyl(0.0, 0.0, PH + 0.6, r - 2.3, 9.0, s)]);
    let g = gap(cfg) / 2.0;
    let mut cuts = arange(12.0, 372.0, cfg.pick(45.0, 90.0))
        .into_iter()
        .map(|a| bx(r - 2.6, r + 1.0, -g, g, PH + 0.9, z + 1.0).rotate(0.0, 0.0, a))
        .collect::<Vec<_>>();
    cuts.extend([
        sector(cfg, r - 3.0, r + 2.0, 205.0, 246.0, PH + 1.3, z + 2.0),
        &halfspace_cut(v(0.0, r, z - 0.4), v(0.3, 1.0, 1.3), 6.0) ^ &bx(-2.0, 4.0, 5.0, 12.0, 0.0, 20.0),
    ]);
    let fl: [[f64; 2]; 5] = [[0.6, -5.8], [-0.8, -3.0], [1.4, -0.4], [0.2, 2.8], [1.6, 5.8]];
    for ([xa, ya], [xb, yb]) in fl[..fl.len() - 1].iter().copied().zip(fl[1..].iter().copied()) {
        cuts.push(
            bx(0.0, (xb - xa).hypot(yb - ya), -g, g, PH + 0.1, PH + 1.0)
                .rotate(0.0, 0.0, (yb - ya).atan2(xb - xa).to_degrees())
                .translate(xa, ya, 0.0),
        );
    }
    let spout = union(&[cone(0.0, 0.0, PH, 1.9, 1.4, 1.6, 32), cyl(0.0, 0.0, PH + 1.5, 1.2, 2.6, 24)]);
    let spout = diff(
        &spout,
        &[
            vec![halfspace_cut(v(0.0, 0.0, PH + 3.8), v(0.5, 0.2, 1.0), 20.0)],
            if cfg.fdm { Vec::new() } else { vec![cyl(0.0, 0.0, PH + 2.4, 0.5, 5.0, 16)] },
        ]
        .concat(),
    );
    let m = union(&[diff(&m, &cuts), spout]);
    let zf = PH + 0.6;
    let m = union(
        &[
            vec![m.clone(), dirt(cfg, -2.4, 2.6, zf, 3.0, 2.4, 0.9), dirt(cfg, 3.0, -2.2, zf, 2.4, 2.8, 0.8)],
            [
                v(-2.6, 2.6, 4.2),
                v(-4.0, 0.4, 3.0),
                v(3.2, -2.4, 4.4),
                v(3.6, 1.8, 3.2),
                v(-0.6, -4.4, 3.4),
                v(0.6, 4.4, 3.0),
                v(-3.4, -2.6, 2.6),
            ]
            .into_iter()
            .map(|V3([a, b, h])| weed(cfg, a, b, zf + 0.4, rng, h, 5))
            .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let out = [214.0_f64, 236.0]
        .into_iter()
        .map(|a| block(cfg, 6.4 * a.to_radians().cos() * 1.55, 6.4 * a.to_radians().sin() * 1.55, PH + 0.5, 2.0, rng, 25.0))
        .collect::<Vec<_>>();
    union(&[vec![m], out].concat()).translate(x, y, 0.0)
}

/// Dry weed: blades that bow outward from one root.
fn weed(cfg: &Cfg, x: f64, y: f64, z: f64, rng: &mut Rng, h: f64, n: i64) -> Manifold {
    let V3([r0, r1, r2]) = cfg.choose(v(0.55, 0.47, 0.36), v(0.95, 0.85, 0.7));
    let ball = |p: V3, r: f64| at(&sphere(r, 10), p);
    let mut out = vec![sphere(1.0, 12).scale(1.2, 1.2, 0.6).translate(x, y, z)];
    for k in 0..cfg.choose(n, n - 1) {
        let a = 2.0 * PI * k as f64 / cfg.choose(n, n - 1) as f64 + rng.uniform(-0.35, 0.35);
        let (d, q) = (v(a.cos(), a.sin(), 0.0), h * rng.uniform(0.75, 1.1));
        let p = [[0.02, 0.0], [0.16, 0.6], [0.48, 1.0]]
            .into_iter()
            .map(|[u, v_]| v(x, y, z) + d * u * q + v(0.0, 0.0, v_ * q))
            .collect::<Vec<_>>();
        out.extend([hull(&[ball(p[0], r0), ball(p[1], r1)]), hull(&[ball(p[1], r1), ball(p[2], r2)])]);
    }
    union(&out)
}

fn dirt(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64) -> Manifold {
    sphere(1.0, cfg.seg(32)).scale(rx, ry, h).translate(x, y, z)
}
