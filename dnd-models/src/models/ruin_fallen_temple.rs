//! ruin_fallen_temple
use crate::geom::{M3, V3, interp, linspace, v};
use crate::kits::infernal::bone;
use crate::kits::ruin::{
    Hole, PH, STOREY, block, column_stump, course, crack, creeper, drum, flags, gap, halfspace_cut, mound, paving_plate,
    pits_spalls, rubble, sector, tuft, wall,
};
use crate::kits::ruin_props::{campfire, eye, fracture, inscription, jar, pebbles, place, plan, skull};
use crate::kits::village::{G, arange, bx, cone, cyl, cyl_y, diff, field, hull, prism, section, solid, sphere, union};
use crate::kits::village_masonry::ashlar_texture;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Ellipsoid, Func, add};
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::JoinType;
use std::f64::consts::PI;

/// plate half size
const HT: f64 = 1.5 * G;
/// front steps
const RISE: f64 = 1.6;
/// front steps
const TREAD: f64 = 4.0;
/// podium top
const ZP: f64 = PH + 3.0 * RISE;
/// podium half width
const PXW: f64 = 33.0;
/// podium front edge and back
const PYF: f64 = -25.0;
/// podium front edge and back
const PYB: f64 = 33.0;
/// outer face of the cella front wall
const CY0: f64 = -6.0;
/// column radius
const CR: f64 = 2.7;
/// shaft height of a whole column
const CH: f64 = 32.0;
/// offering well: x, y, inner radius
const WELL: V3 = v(0.0, 3.4, 5.0);

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 216;
    let mut rng = Rng::new(seed);
    let c = course(cfg);
    let n = (STOREY / c).round_ties_even() as i64;
    let top = ZP + n as f64 * c;
    let mut parts = vec![paving_plate(cfg, HT, HT, &mut rng, 7.4), podium(cfg, &mut rng)];
    let (ls, ym) = (PYB - CY0, (PYB + CY0) / 2.0);
    let back = wall(
        cfg,
        2.0 * PXW,
        ZP,
        n,
        &mut rng,
        &[
            [-33.0, ZP + 7.0],
            [-24.0, ZP + 9.0],
            [-15.0, ZP + 16.0],
            [-9.0, ZP + 27.0],
            [-4.0, ZP + 33.0],
            [3.0, top],
            [33.0, top],
        ],
        &[Hole { u: 17.0, z0: ZP + 9.0, w: 7.0, h: 17.0, arch: true, ..Default::default() }],
        1,
        2.4,
        2.4,
        &[
            vec![[4.0, top], [5.6, top - 7.0], [3.4, top - 13.0], [5.2, top - 20.0], [4.0, top - 25.0]],
            vec![[-12.0, ZP + 18.0], [-10.4, ZP + 12.0], [-12.6, ZP + 6.0], [-11.0, ZP + 1.0]],
        ],
        true,
    );
    let left = wall(
        cfg,
        ls,
        ZP,
        n,
        &mut rng,
        &[[-19.5, top], [-4.0, top], [1.0, ZP + 31.0], [6.0, ZP + 22.0], [12.0, ZP + 13.0], [19.5, ZP + 9.0]],
        &[Hole { u: -7.0, z0: ZP + 9.0, w: 7.0, h: 17.0, arch: true, ..Default::default() }],
        2,
        2.4,
        2.4,
        &[vec![[-14.0, top], [-15.4, top - 8.0], [-13.4, top - 15.0], [-15.0, top - 22.0]]],
        true,
    );
    let right = wall(
        cfg,
        ls,
        ZP,
        4,
        &mut rng,
        &[[-19.5, ZP + 3.0], [-8.0, ZP + 6.0], [0.0, ZP + 3.0], [8.0, ZP + 8.0], [13.0, ZP + 5.0], [19.5, ZP + 8.0]],
        &[],
        0,
        2.4,
        2.4,
        &[],
        true,
    );
    let front = wall(
        cfg,
        2.0 * PXW,
        ZP,
        5,
        &mut rng,
        &[
            [-33.0, ZP + 10.0],
            [-27.0, ZP + 9.0],
            [-22.0, ZP + 6.0],
            [-15.6, ZP + 4.0],
            [-15.4, ZP],
            [15.4, ZP],
            [15.6, ZP + 4.0],
            [33.0, ZP + 4.0],
        ],
        &[],
        1,
        2.4,
        2.4,
        &[],
        true,
    );
    parts.extend([
        place(&back, "back", 0.0, PYB),
        place(&left, "left", -PXW, ym),
        place(&right, "right", PXW, ym),
        place(&front, "front", 0.0, CY0),
    ]);
    // columns: porch, then cella
    parts.extend([
        column(cfg, -28.4, -20.0, &mut rng),
        column(cfg, -16.2, -20.0, &mut rng),
        architrave(cfg, &mut rng),
        column_stump(cfg, 16.2, -20.0, ZP - 0.2, 20.0, CR, &mut rng),
        column_stump(cfg, 28.4, -20.0, ZP - 0.2, 6.0, CR, &mut rng),
        column_stump(cfg, -24.0, 3.0, ZP - 0.2, 25.0, CR, &mut rng),
        column(cfg, -24.0, 18.0, &mut rng),
        column_stump(cfg, 24.0, 3.0, ZP - 0.2, 4.2, CR, &mut rng),
        column_stump(cfg, 24.0, 18.0, ZP - 0.2, 14.0, CR, &mut rng),
    ]);
    // the fallen column of the right row, in drums toward the porch
    let (d0, yaw) = ([20.4, -1.2], 214.0_f64);
    let e = [yaw.to_radians().cos(), yaw.to_radians().sin()];
    for V3([off, l, dy]) in [v(0.0, 6.2, 0.0), v(7.4, 5.4, 5.0), v(13.9, 3.6, -7.0)] {
        let p = [d0[0] + e[0] * off, d0[1] + e[1] * off];
        parts.push(drum(cfg, p[0], p[1], ZP - 0.2, CR, l, yaw + dy));
    }
    let cap = union(&[
        cone(0.0, 0.0, 0.0, CR - 0.25, CR + 1.3, 1.8, cfg.seg(48)),
        cyl(0.0, 0.0, -1.6, CR - 0.3, 1.7, cfg.seg(48)),
        bx(-CR - 1.5, CR + 1.5, -CR - 1.5, CR + 1.5, 1.7, 3.1),
    ]);
    parts.push(
        &cap.rotate(112.0, 0.0, 0.0).rotate(0.0, 0.0, 24.0).translate(3.6, -14.6, ZP + 3.4)
            ^ &bx(-60.0, 60.0, -60.0, 60.0, ZP - 0.4, 90.0),
    );
    // statue, well and the groove between them
    parts.push(union(&[plinth(cfg, &mut rng), statue(cfg, &mut rng).translate(0.0, 0.8, 7.3)]).translate(0.0, 23.2, ZP));
    let (cut, kerb, gifts) = well(cfg, &mut rng);
    parts.extend(kerb);
    let groove = vec![bx(-0.8, 0.8, WELL[1] + WELL[2] - 1.0, 16.6, ZP - 0.6, ZP + 3.0)];
    // rubble: under the broken back wall inside, outside the right wall, in front of the front left corner
    parts.push(rubble(
        cfg,
        &mound(27.0, 28.0, 14.0, 11.0, 5.0),
        [11.5, 31.0, 19.6, 31.0],
        &mut rng,
        cfg.choose(26, 14) as usize,
        [2.0, 3.8],
        ZP,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &mound(35.0, 17.0, 5.0, 15.0, 4.0),
        [33.4, 37.9, 2.0, 32.0],
        &mut rng,
        cfg.choose(18, 10) as usize,
        [1.8, 2.6],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.push(rubble(
        cfg,
        &mound(12.0, 36.0, 16.0, 4.5, 3.4),
        [-3.0, 28.0, 33.4, 37.9],
        &mut rng,
        cfg.choose(18, 10) as usize,
        [1.8, 2.6],
        2.0,
        &[],
        0.35,
        &[],
    ));
    parts.extend(
        [
            [12.6, 15.0, ZP + 0.8, 3.2],
            [15.6, 11.4, ZP + 0.6, 2.6],
            [28.6, 9.0, ZP + 1.0, 3.6],
            [20.8, -14.0, ZP + 0.7, 3.0],
            [31.0, -14.0, ZP + 0.7, 2.8],
            [24.0, -12.0, ZP + 0.4, 2.0],
            [-29.0, 26.5, ZP + 0.8, 3.0],
            [-13.2, 26.8, ZP + 0.6, 2.4],
        ]
        .into_iter()
        .map(|[x, y, z, s]| block(cfg, x, y, z, s, &mut rng, 25.0)),
    );
    parts.extend(pebbles(
        cfg,
        &[
            [-36.0, -30.0],
            [-30.0, -36.0],
            [-14.6, -36.2],
            [36.0, -20.0],
            [-35.6, 4.0],
            [-35.8, 22.0],
            [-20.0, 35.8],
            [36.0, -8.0],
        ],
        &mut rng,
        [1.6, 2.6],
        PH,
    ));
    parts.extend(pediment_parts(cfg));
    // a camp in the shelter of the high corner
    parts.push(campfire(cfg, -14.4, 11.6, ZP, &mut rng));
    // growth
    parts.extend([
        place(
            &creeper(
                cfg,
                &[[22.6, ZP], [23.8, ZP + 6.0], [22.0, ZP + 13.0], [24.4, ZP + 20.0], [23.4, ZP + 27.0], [25.4, ZP + 32.0]],
                &mut rng,
                None,
                None,
                1.7,
            ),
            "back",
            0.0,
            PYB,
        ),
        place(&creeper(cfg, &[[-4.6, ZP], [-5.4, ZP + 7.0], [-3.6, ZP + 13.0]], &mut rng, None, None, 1.7), "back", 0.0, PYB),
        place(
            &creeper(cfg, &[[5.4, ZP], [6.6, ZP + 6.0], [4.8, ZP + 12.0], [5.8, ZP + 17.0]], &mut rng, None, None, 1.7),
            "left",
            -PXW,
            ym,
        ),
        place(
            &creeper(cfg, &[[-17.0, ZP], [-16.2, ZP + 8.0], [-17.6, ZP + 15.0], [-16.4, ZP + 23.0]], &mut rng, None, None, 1.7),
            "left",
            -PXW,
            ym,
        ),
    ]);
    parts.extend(
        [[-35.8, -14.0], [-35.6, 13.0], [-35.8, 30.0], [-10.0, 35.8], [-30.0, 35.8], [36.0, -30.0], [35.8, -3.0], [-22.0, -35.8]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, PH, &mut rng, 2.8, None)),
    );
    parts.extend(
        [[-28.8, 9.6], [28.6, 13.0], [-9.6, 28.0], [9.4, 21.0], [-29.0, -11.0], [11.0, -9.2]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, ZP, &mut rng, 2.3, None)),
    );
    let m = diff(&union(&parts), &[vec![cut], groove].concat());
    Ok(Built { pieces: vec![("temple", &union(&[m, gifts]) ^ &bx(-HT, HT, -HT, HT, 0.0, 120.0))], info: Vec::new() })
}

/// Whole column: moulded base, fluted shaft with three drum joints, ring, bell capital and abacus.
fn column(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let s = cfg.seg(48);
    let d = 0.35;
    let mut fl = if cfg.fdm {
        Vec::new()
    } else {
        linspace(0.0, 2.0 * PI, 10)
            .map(|a| cyl((CR + d * 0.5) * a.cos(), (CR + d * 0.5) * a.sin(), 2.0, d * 1.6, CH - 3.6, 12))
            .collect::<Vec<_>>()
    };
    let g = gap(cfg) / 2.0;
    fl.extend(
        [10.2, 18.6, 26.4]
            .into_iter()
            .map(|z| &cyl(0.0, 0.0, z - g, CR + 1.0, 2.0 * g, s) - &cyl(0.0, 0.0, z - 1.0, CR - 0.35, 3.0, s)),
    );
    let shaft = diff(&cone(0.0, 0.0, 0.0, CR, CR - 0.25, CH, s), &fl);
    let ab = CR + 1.5;
    let m = union(&[
        shaft,
        bx(-CR - 0.7, CR + 0.7, -CR - 0.7, CR + 0.7, -0.4, 0.9),
        cone(0.0, 0.0, 0.8, CR + 0.6, CR + 0.1, 0.8, s),
        cyl(0.0, 0.0, CH - 1.4, CR + 0.25, 0.8, s),
        cone(0.0, 0.0, CH - 0.1, CR - 0.25, CR + 1.3, 1.8, s),
        bx(-ab, ab, -ab, ab, CH + 1.6, CH + 3.0),
    ]);
    let pp = rng
        .uniforms(0.0, 6.28, 8)
        .into_iter()
        .zip(rng.uniforms(3.0, CH - 3.0, 8))
        .map(|(t, z)| v(CR * t.cos(), CR * t.sin(), z))
        .collect::<Vec<_>>();
    let sp = [[1.0, -1.0]].into_iter().map(|[sx, sy]| v(sx * ab, sy * ab, CH + 1.7)).collect::<Vec<_>>();
    diff(&m, &pits_spalls(cfg, &pp, &sp, rng, 1.0)).rotate(0.0, 0.0, rng.uniform(-3.0, 3.0)).translate(x, y, ZP - 0.2)
}

/// What is left of the entablature over the two left porch columns: two fasciae, a frieze with discs, broken
/// off toward the middle in block steps.
fn architrave(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (x0, x1, y, z) = (-32.6, -8.0, -20.0, ZP + CH + 2.8);
    let mut m = union(&[
        bx(x0, x1, y - 2.5, y + 2.5, z - 0.05, z + 2.0),
        bx(x0, x1, y - 2.8, y + 2.8, z + 1.9, z + 4.0),
        hull(&[bx(x0, x1, y - 2.8, y + 2.8, z + 3.9, z + 4.0), bx(x0 - 0.7, x1, y - 3.6, y + 3.6, z + 4.8, z + 5.6)]),
    ]);
    let r = cfg.pick(0.8, 1.0);
    for x in arange(x0 + 2.4, x1 - 2.0, 3.6) {
        m = &m + &union(&[cyl_y(x, z + 2.95, r, y - 3.2, y + 3.2, cfg.seg(24))]);
    }
    let mut cuts = vec![bx(-9.6, 0.0, y - 9.0, y + 9.0, z + 1.9, z + 9.0), bx(-12.8, 0.0, y - 9.0, y + 9.0, z + 4.4, z + 9.0)];
    cuts.extend(fracture(v(-8.3, y, z + 1.0), v(1.0, 0.0, -0.2), rng, 3, 0.3, 0.8));
    cuts.extend([
        crack(cfg, &[[-22.4, z + 6.0], [-21.4, z + 3.6], [-23.0, z + 1.8], [-22.2, z - 0.5]], y - 2.8, 0.7),
        bx(-20.3 - gap(cfg) / 2.0, -20.3 + gap(cfg) / 2.0, y - 9.0, y - 2.35, z - 1.0, z + 4.0),
    ]);
    cuts.push(bx(-20.3 - gap(cfg) / 2.0, -20.3 + gap(cfg) / 2.0, y + 2.35, y + 9.0, z - 1.0, z + 4.0));
    diff(&m, &cuts)
}

/// Headless robed figure, 25 mm to the broken neck, standing on z = 0 and facing -Y: a bowl in the right hand, the
/// left arm broken off, a mantle over the left shoulder.
fn statue(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let zs = vec![0.0, 1.0, 6.0, 12.0, 15.5];
    let rs = vec![5.0, 4.8, 4.1, 3.3, 3.3];
    let amp = cfg.pick(0.34, 0.42);
    let nf = cfg.choose(13, 9);
    let robe = move |V3([gx, gy, gz]): V3| {
        let r = interp(gz, &zs, &rs);
        let th = (gy / 0.8).atan2(gx);
        let fold = amp
            * (nf as f64 * th + 0.9 * (gz * 0.33).sin() + 0.5 * (3.0 * th).sin()).cos()
            * interp(gz, &[0.0, 9.0, 14.5], &[1.0, 0.8, 0.0]);
        let d = ((gx.powi(2) + (gy / 0.8).powi(2)).sqrt() - r - fold) * 0.82;
        return d.max(gz - 15.5).max(-gz - 0.3);
    };
    let mut ops = vec![
        add(Func(robe, v(-6.0, -5.0, -0.4), v(6.0, 5.0, 15.6)), 0.0),
        add(Ellipsoid(v(0.0, 0.0, 17.0), v(3.7, 2.6, 5.2), M3::ID), 1.2),
        add(Cone(v(-3.4, 0.1, 20.6), v(3.4, 0.1, 20.6), 1.8, 1.8), 1.0),
        add(Cone(v(0.0, 0.0, 21.0), v(0.0, -0.2, 26.0), 1.55, 1.55), 0.8),
        add(Cone(v(-4.6, 0.0, 20.4), v(-5.6, -0.8, 15.4), 1.55, 1.35), 0.6),
        add(Cone(v(-5.6, -0.8, 15.4), v(-1.6, -4.4, 15.0), 1.3, 1.0), 0.3),
        add(Ellipsoid(v(-0.9, -4.7, 15.1), v(1.6, 1.2, 0.9), M3::ID), 0.4),
        add(Cone(v(4.6, 0.0, 20.4), v(5.7, -0.3, 16.0), 1.55, 1.45), 0.6),
    ];
    // toes under the hem
    for q in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(v(q * 1.7, -4.2, 0.5), v(1.2, 1.6, 0.9), M3::ID), 0.2));
    }
    let w = cfg.pick(0.5, 0.9);
    // mantle folds from the left shoulder to the right hip
    for (k, [dz, dy]) in [[0.0, 0.0], [-1.7, 0.0], [-3.4, 0.1]].into_iter().enumerate() {
        let (a, b, c) = (
            v(4.2 - 0.3 * k as f64, -1.0, 21.8 + dz),
            v(0.8 - 0.4 * k as f64, -2.75 + dy, 18.0 + dz * 0.8),
            v(-3.3, -1.9, 13.6 + dz * 0.55),
        );
        ops.extend([add(Cone(a, b, w, w * 1.15), 0.35), add(Cone(b, c, w * 1.15, w), 0.35)]);
    }
    // the mantle's folds down the back
    for x in [1.2, 2.6, -1.5] {
        ops.push(add(Cone(v(x * 0.8, 2.0, 21.0), v(x, 0.8 * (4.2_f64.powi(2) - x * x).sqrt() - 0.1, 5.0), w, w * 1.3), 0.5));
    }
    let m = solid(field(cfg, &ops, 0.22, 0.8));
    let m = diff(
        &m,
        &[
            fracture(v(0.0, 0.0, 24.4), v(0.1, -0.2, 1.0), rng, 3, 0.4, 0.8),
            fracture(v(5.4, -0.2, 16.6), v(0.25, 0.0, -1.0), rng, 3, 0.3, 0.8)
                .into_iter()
                .map(|c| &c ^ &bx(4.2, 20.0, -9.0, 9.0, 13.5, 18.5))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    );
    let s = cfg.seg(32);
    let bowl = diff(
        &(&cone(0.0, 0.0, 0.0, 1.1, 2.4, 1.7, s) + &cyl(0.0, 0.0, 1.69, 2.4, 0.5, s)),
        &[cone(0.0, 0.0, 0.9, 0.9, cfg.pick(1.75, 1.35), 1.4, s)],
    );
    &union(&[
        largest(m),
        bowl.translate(-0.7, -5.0, 15.5),
        hull(&[cyl(-0.7, -5.0, 15.4, 1.1, 0.2, s), sphere(0.5, 12).translate(-0.7, -3.0, 12.6)]),
    ]) ^ &bx(-9.0, 9.0, -9.0, 9.0, -0.3, 40.0)
}

/// Statue plinth: base step, die with a line of marks in front and the eye on both sides, cap.
fn plinth(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let (a, b) = (6.4, 5.8);
    let m = union(&[
        bx(-a - 0.8, a + 0.8, -b - 0.8, b + 0.8, -0.4, 1.4),
        bx(-a, a, -b, b, 0.0, 7.0),
        hull(&[bx(-a, a, -b, b, 5.4, 5.5), bx(-a - 0.8, a + 0.8, -b - 0.8, b + 0.8, 6.3, 7.4)]),
    ]);
    let m = diff(
        &m,
        &[
            vec![inscription(cfg, -5.6, 5.6, 2.2, 1, rng, 2.4, -b)],
            [90.0, 270.0]
                .into_iter()
                .map(|r| bx(-4.4, 4.4, -a - 1.0, -a + 0.4, 2.2, 5.0).rotate(0.0, 0.0, r))
                .collect::<Vec<_>>(),
            vec![halfspace_cut(v(-a + 0.2, -b, 7.4), v(-1.0, -0.8, 1.2), 20.0)],
        ]
        .concat(),
    );
    union(
        &[
            vec![m],
            [90.0, 270.0]
                .into_iter()
                .map(|r| eye(cfg, 1.35, 0.4, false).translate(0.0, -a + 0.4, 3.6).rotate(0.0, 0.0, r))
                .collect::<Vec<_>>(),
        ]
        .concat(),
    )
}

/// The whole pediment lying face up: base line on y = 0, apex at +Y, underside at z = 0.
fn pediment(cfg: &Cfg) -> Manifold {
    let (w, h, t) = (23.0, 13.0, 3.0);
    let tri = section(&[[-w, 0.0], [w, 0.0], [w, 0.9], [0.0, h], [-w, 0.9]]);
    let inner = section(&[[-w + 6.6, 2.0], [w - 6.6, 2.0], [0.0, h - 3.0]]);
    let m = &Manifold::extrude(&tri, t + 1.2) - &Manifold::extrude(&inner, 5.0).translate(0.0, 0.0, t);
    // raking cornice in two fillets
    let step = tri.offset(-0.9, JoinType::Miter, 2.0, 0);
    let m = diff(&m, &[Manifold::extrude(&(&tri - &step), 1.0).translate(0.0, 0.0, t + 0.6)]);
    // eye() is a relief on a front face: laid on its back it looks up
    let e = eye(cfg, cfg.pick(2.5, 2.7), 0.7, false).rotate(-90.0, 0.0, 0.0).translate(0.0, 5.3, t);
    let rays = [-75.0, -98.0, 75.0, 98.0]
        .into_iter()
        .map(|a| {
            prism(&[[0.0, -0.3], [0.0, 0.6], [4.6, 0.6], [4.6, -0.3]], -cfg.pick(0.4, 0.6), cfg.pick(0.4, 0.6))
                .rotate(0.0, 0.0, a)
                .translate(0.0, 5.3, t)
        })
        .collect::<Vec<_>>();
    let dent = {
        let mut list = Vec::new();
        for x in arange(-13.2, 13.3, cfg.pick(2.2, 3.3)) {
            if x.abs() > 3.2 {
                list.push(bx(x - 0.6, x + 0.6, 1.9, 2.0 + cfg.pick(0.8, 1.1), t - 0.1, t + 0.7));
            }
        }
        list
    };
    let dent = dent.iter().map(|d| d ^ &Manifold::extrude(&inner.offset(0.2, JoinType::Miter, 2.0, 0), 9.0)).collect::<Vec<_>>();
    let disc = union(&[cyl(0.0, h - 0.2, 0.0, 2.0, t + 0.4, cfg.seg(32)), cyl(0.0, h - 0.2, 0.0, 1.1, t + 1.1, cfg.seg(24))]);
    let rays = rays.iter().map(|r| r ^ &Manifold::extrude(&inner, 9.0)).collect::<Vec<_>>();
    union(&[vec![m, e, disc], rays, dent].concat())
}

fn pediment_parts(cfg: &Cfg) -> Vec<Manifold> {
    let m = pediment(cfg);
    // jagged break lines in plan
    let ja = vec![[-60.0, -5.0], [-4.6, -5.0], [-3.4, 1.8], [-6.0, 4.2], [-4.2, 7.4], [-5.4, 10.0], [-3.8, 20.0], [-60.0, 20.0]];
    let jb = vec![[-10.4, -5.0], [-11.6, 1.6], [-9.6, 3.4], [-11.0, 5.6], [-9.8, 20.0], [60.0, 20.0], [60.0, -5.0]];
    let a = diff(&m, &[plan(&ja, -1.0, 8.0), bx(-22.0, 21.2, -9.0, 40.0, 9.0, 10.0), bx(21.6, 40.0, -9.0, 40.0, -1.0, 9.0)]);
    let b = diff(&m, &[plan(&jb, -1.0, 8.0)]);
    let sl = RISE.atan2(TREAD).to_degrees();
    let a = a.rotate(sl, 0.0, 0.0).translate(16.2, -37.3, PH - 0.35);
    let b = b.translate(16.0, 0.0, 0.0).rotate(0.0, 0.0, -16.0).rotate(sl, 0.0, 4.0).translate(2.4, -35.9, PH - 0.2);
    vec![a, b]
}

/// Stepped podium: ashlar sides with a base and a cap moulding, three front steps of jointed blocks, flagged top.
fn podium(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let g = gap(cfg);
    let mut parts = vec![
        bx(-PXW, PXW, PYF, PYB, PH - 0.5, ZP - 0.6),
        flags(cfg, -PXW, PXW, PYF, PYB, ZP - 0.7, ZP, rng, 7.4, 0.12, 0.25, None),
    ];
    let c = cfg.pick(1.9, 3.8);
    for (face, l, cx, cy) in [
        ("left", PYB - PYF, -PXW, (PYB + PYF) / 2.0),
        ("right", PYB - PYF, PXW, (PYB + PYF) / 2.0),
        ("back", 2.0 * PXW, 0.0, PYB),
    ] {
        let tex = ashlar_texture(cfg, l, PH, PH + 3.8, rng, 0, false, false, Some([c, c]), [6.0, 9.0]);
        let cap = hull(&[
            bx(-l / 2.0 - 0.7, l / 2.0 + 0.7, -0.7, 0.2, ZP - cfg.pick(0.7, 1.05), ZP - 0.05),
            bx(-l / 2.0, l / 2.0, -0.01, 0.2, ZP - cfg.pick(1.5, 1.85), ZP - 1.4),
        ]);
        parts.extend([place(&tex, face, cx, cy), place(&cap, face, cx, cy)]);
    }
    for k in [1.0, 2.0] {
        let y = PYF - TREAD * (3.0 - k);
        let st = bx(-PXW, PXW, y, PYF + 0.5, PH - 0.5, PH + RISE * k);
        let xs = arange(-PXW + rng.uniform(5.0, 9.0), PXW - 4.0, 10.5);
        let st = diff(
            &st,
            &xs.iter()
                .copied()
                .map(|x| bx(x - g / 2.0, x + g / 2.0, y - 1.0, y + TREAD - 0.02, PH + RISE * (k - 1.0) + 0.2, 20.0))
                .collect::<Vec<_>>(),
        );
        parts.push(st);
    }
    let chips = [[-26.0, 1.0], [-12.4, 2.0], [-19.6, 2.0], [-5.4, 1.0], [-30.0, 3.0], [-9.0, 3.0], [4.0, 3.0]]
        .into_iter()
        .map(|[x, k]| v(x, PYF - TREAD * (3.0 - k), PH + RISE * k))
        .collect::<Vec<_>>();
    diff(&union(&parts), &pits_spalls(cfg, &[], &chips, rng, 1.0))
}

/// (cutter, kerb and contents) of the offering well.
fn well(cfg: &Cfg, rng: &mut Rng) -> (Manifold, Vec<Manifold>, Manifold) {
    let V3([x, y, r]) = WELL;
    let s = cfg.seg(64);
    let cut = cyl(x, y, 1.3, r, 20.0, s);
    let g = (gap(cfg) / (r + 1.0)).to_degrees() / 2.0;
    let kerb = arange(8.0, 368.0, 45.0)
        .into_iter()
        .map(|a| sector(cfg, r - 0.01, r + 2.0, a + g, a + 45.0 - g, ZP - 0.5, ZP + 1.9))
        .collect::<Vec<_>>();
    let kerb =
        union(&[kerb.clone(), vec![&cyl(0.0, 0.0, ZP - 0.5, r + 1.7, 2.1, s) - &cyl(0.0, 0.0, 0.0, r + 0.3, 20.0, s)]].concat())
            .translate(x, y, 0.0);
    let kerb = diff(&kerb, &[halfspace_cut(v(x + 4.6, y - 5.2, ZP + 0.9), v(0.7, -0.8, 1.0), 20.0)]);
    let z = 1.3;
    // masonry rings of the shaft, coins, a bowl, a cup and bones
    let ring = [3.4, 5.3].into_iter().map(|zz| cyl(x, y, zz - 0.15, r + 0.3, cfg.pick(0.3, 0.5), s)).collect::<Vec<_>>();
    let mut gifts = rng
        .uniforms(0.6, 4.0, cfg.choose(16, 9) as usize)
        .into_iter()
        .zip(rng.uniforms(0.0, 6.28, 16))
        .map(|(q, a)| {
            cyl(0.0, 0.0, -0.3, cfg.pick(0.75, 0.95), 0.8, 16)
                .rotate(rng.uniform(-20.0, 20.0), rng.uniform(-20.0, 20.0), 0.0)
                .translate(x + q * a.cos(), y + q * a.sin(), z + 0.1)
        })
        .collect::<Vec<_>>();
    gifts.extend([
        jar(cfg, x + 2.4, y + 1.8, z, 1.4, 3.6, 0.0, rng),
        skull(x - 1.8, y + 1.0, z - 0.2, 1.5, 15.0),
        bone(cfg, v(x - 3.0, y - 2.2, z + 0.5), v(x + 1.4, y - 2.9, z + 0.6), 0.5),
    ]);
    let pool = vec![sphere(1.0, s).scale(3.4, 3.0, 0.9).translate(x + 0.6, y - 0.4, z)];
    (union(&[vec![cut], ring].concat()), vec![kerb], &union(&[gifts, pool].concat()) ^ &cyl(x, y, 1.0, r + 0.2, 9.0, s))
}
