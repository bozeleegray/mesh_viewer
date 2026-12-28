//! Veil-Weaver's House (#1498), 2x2. Pieces: house, roof.
use crate::geom::interp;
use crate::geom::{V3, linspace, v};
use crate::kits::eth::{Drift, bank, curl, drift, mark, mist_plate, star, upright};
use crate::kits::eth_house::{
    C8, LIM2, SEAT, T8, ashlar, core, courses, doorway, fade, oct, row_cutters, rows, star_disc, star_finial, steps, window,
};
use crate::kits::eth_house::{Joints, nearest};
use crate::kits::underdark::Area;
use crate::kits::underdark::{PH, ball, crystal, filled, lathe, polar, stool, turn, up};
use crate::kits::village::from_triangles;
use crate::kits::village::{CLEAR, T, bx, cyl, cyl_x, cyl_y, diff, hull, hull_points, prism, revolve, rod, section, union};
use crate::kits::village_walls::floor_flags;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1498;
    let mut rng = Rng::new(seed);
    let (fz, zw, a) = (5.0, 50.0, 16.6);
    let (cx, cy) = (0.0, 6.4);
    let l = LIM2;
    // side of the octagon
    let e = 2.0 * a * T8;
    let mut ops = Vec::new();
    for [x, y, q, h] in [
        [-21.0, -8.0, 4.4, 4.6],
        [21.4, -7.0, 4.2, 4.0],
        [-21.0, 19.6, 4.8, 5.0],
        [20.0, 20.0, 5.2, 4.4],
        [-22.4, 6.0, 3.0, 3.0],
        [17.6, -21.0, 4.4, 3.4],
        [-17.4, -21.6, 4.0, 3.0],
    ] {
        ops.extend(bank(x, y, q, h, &mut rng, 6));
    }
    let plate = mist_plate(
        cfg,
        2,
        2,
        seed,
        &[Area::Rect([-7.4, 7.4, -26.0, -8.0])],
        &[[21.0, 1.0, 4.0, 1.0], [-20.8, -15.0, 4.2, -1.0], [-21.4, 13.0, 3.4, 1.0], [12.4, -17.6, 3.6, -1.0]],
        ops,
        0.3,
    )?;
    let foot = vec![oct(cx, cy, a + 1.6, PH - 0.4, PH + 1.6, None), oct(cx, cy, a + 0.7, PH + 1.5, fz, None)];
    let porch = vec![
        bx(-11.2, 11.2, -22.6, cy - a + 1.0, PH - 0.4, PH + 1.5),
        hull_points(
            &[-11.2, 11.2]
                .into_iter()
                .flat_map(|x| {
                    [[-22.6, PH + 1.4], [-22.2, PH + 1.9], [-9.0, PH + 1.9], [-9.0, PH + 1.4]]
                        .into_iter()
                        .map(move |[y, z]| v(x, y, z))
                })
                .collect::<Vec<_>>(),
        ),
        steps(cfg, -6.8, 6.8, cy - a - 3.6, cy - a + 1.6, PH + 1.8, fz, 1),
        star_disc(cfg, 0.0, -17.4, PH + 1.9, 4.6, 0.4, true, 0.0),
    ];
    // walls, face by face
    let room = oct(cx, cy, a - T, fz, zw + 1.0, None);
    let m = &oct(cx, cy, a, fz - 0.5, zw, None) - &room;
    let mut dress = Vec::new();
    let mut cuts = Vec::new();
    let mut back = Vec::new();
    let mut inner = Vec::new();
    for k in 0..8 {
        let ang = 45.0 * k as f64;
        let at_ = |q: &Manifold| turn(&q.translate(0.0, -a, 0.0), cx, cy, ang);
        let ops_ = if k == 0 {
            vec![doorway(cfg, 0.0, fz, 12.0, 30.4, T, false)]
        } else {
            vec![window(cfg, 0.0, fz + 7.0, 6.6, 29.0, T, true, true, true)]
        };
        let cu = ops_.iter().cloned().map(|(_, c)| at_(&c)).collect::<Vec<_>>();
        let so = ops_.iter().cloned().map(|(s, _)| at_(&s)).collect::<Vec<_>>();
        let w = if k != 0 { e } else { e + 0.2 };
        dress.push(diff(
            &at_(&ashlar(cfg, w, fz, zw, &mut rng, [3.5, 4.3], [5.0, 9.0], false, [0.12, 0.4])),
            &[cu.clone(), so.clone()].concat(),
        ));
        dress.extend(so.clone());
        cuts.extend(cu.clone());
        back.extend(so);
        if k != 0 {
            dress.push(at_(&mark(cfg, k, 2.0, -0.8, 0.3).translate(0.0, 0.0, zw - 3.6)));
        }
        inner.push(turn(
            &courses(cfg, e - 2.2, fz + 0.4, zw - 3.2, &mut rng, 0.35, [3.5, 4.3], [5.5, 9.0]).translate(0.0, a - T, 0.0),
            cx,
            cy,
            ang,
        ));
        // a slim shaft on every corner, with a crystal foot
        let [px, py] = polar(cx, cy, a / C8 - 0.2, ang + 22.5);
        dress.push(lathe(
            cfg,
            &[
                [0.0, 0.0],
                [1.7, 0.0],
                [1.7, 1.2],
                [0.95, 2.2],
                [0.95, zw - fz - 2.6],
                [1.6, zw - fz - 1.6],
                [1.6, zw - fz - 0.2],
                [0.0, zw - fz - 0.2],
            ],
            px,
            py,
            fz,
            20,
        ));
    }
    let m = diff(&m, &[diff(&union(&inner), &cuts.iter().map(|c| c.translate(0.0, 0.0, -1.3)).collect::<Vec<_>>())]);
    let m = union(&[vec![diff(&union(&[vec![m.clone()], dress].concat()), &cuts)], back].concat());
    let m = diff(&m, &[oct(cx, cy, a - T, zw - SEAT, zw + 0.5, Some(a - T + SEAT + 0.5))]);
    // the face first, then the walls on both sides of it
    let gone = |z: f64| 3.4 + 0.27 * (z - fz);
    let mut m = fade(
        &m,
        polar(cx, cy, a, 135.0),
        [fz, zw],
        &|z: f64| gone(z).min(4.8),
        &mut rng,
        [4.8, 4.8, 3.7],
        45.0,
        2.2,
        [-1.0, 0.0],
        T + 0.7,
    );
    for q in [[cx + a * T8, cy + a], [cx + a, cy + a * T8]] {
        // up to the window, no thin jamb
        m = fade(&m, q, [fz, zw], &|z: f64| gone(z) - 11.4, &mut rng, [4.8, 4.8, 3.7], 0.0, 1.6, [-1.0, -1.0], 4.3);
    }
    let fl = &floor_flags(2.0 * a, 2.0 * a, fz, &mut rng, T + 0.4, 5.0).translate(cx, cy, 0.0)
        ^ &oct(cx, cy, a - T - 0.4, 0.0, zw, None);
    let m = union(&[m.clone(), foot[0].clone(), diff(&foot[1], &[fl])]);
    // inside
    let mut fit = vec![loom(cfg, cx - 1.0, cy + 8.2, fz, 15.0, 25.0)];
    // bolts of cloth on shelves under the side windows
    for (k, n) in [(2, 3), (6, 2)] {
        let y0 = -(a - T) + 0.3;
        let mut q = vec![hull_points(
            &[-1, 1]
                .into_iter()
                .flat_map(|s| {
                    [[y0 - 0.6, 0.0 - 0.3], [y0 + 3.6, -0.3], [y0 - 0.6, 1.0], [y0 + 3.6, 1.0]]
                        .into_iter()
                        .map(move |[y, z]| v(s as f64 * 5.0, y, fz + z))
                })
                .collect::<Vec<_>>(),
        )];
        q.extend((0..3).map(|i| cyl_y(-3.2 + 3.2 * i as f64, fz + 2.4, 1.6, y0 - 0.5, y0 + 3.9, 22)));
        q.extend((0..n - 1).map(|i| cyl_y(-1.6 + 3.2 * i as f64, fz + 5.1, 1.55, y0 - 0.5, y0 + 3.5, 22)));
        q.extend((0..3).map(|i| ball(cfg, -3.2 + 3.2 * i as f64, y0 + 3.9, fz + 2.4, 0.7, [1.0, 1.0, 1.0], 12)));
        fit.push(turn(&union(&q), cx, cy, 45.0 * k as f64));
    }
    fit.extend([
        stool(cfg, cx + 6.4, cy - 1.8, fz, 5.0, 2.0),
        lathe(cfg, &[[0.0, -0.3], [1.9, -0.3], [2.2, 2.6], [1.8, 3.2], [0.0, 3.2]], cx - 8.0, cy - 6.6, fz, 24),
    ]);
    fit.extend(
        [[-0.8, 0.2], [0.7, 0.7], [0.3, -0.8]]
            .into_iter()
            .map(|[a_, b]| ball(cfg, cx - 8.0 + a_, cy - 6.6 + b, fz + 3.4, 1.0, [1.0, 1.0, 1.0], 14)),
    );
    fit.push(star_disc(cfg, cx, cy - 6.6, fz, 4.2, 0.35, false, 0.0));
    let m = union(&[m.clone(), &union(&fit) ^ &union(&[oct(cx, cy, a - T + 0.4, fz - 0.6, zw - 4.0, None)])]);
    // porch: two slim columns, a cloth canopy that climbs to the wall at 45 degrees, veils tied back at the columns
    let (zc, yc) = (35.5, -20.6);
    let gx = 9.4;
    let mut por = Vec::new();
    for s in [-1, 1] {
        por.extend([
            lathe(
                cfg,
                &[
                    [0.0, -0.4],
                    [1.9, -0.4],
                    [1.9, 0.8],
                    [1.1, 1.8],
                    [1.1, zc - PH - 5.2],
                    [2.0, zc - PH - 4.0],
                    [2.0, zc - PH - 2.4],
                    [0.0, zc - PH - 2.4],
                ],
                s as f64 * gx,
                yc,
                PH + 1.8,
                24,
            ),
            crystal(cfg, s as f64 * gx, yc, zc - 1.4, 1.35, 8.6, 0.0, 0.0, 0.0),
        ]);
    }
    por.push(cyl_x(yc, zc, cfg.pick(0.9, 1.05), -gx, gx, 18));
    let (yw, zw_) = (cy - a - 0.1, zc + (cy - a - yc) * 1.16);
    let u = linspace(-1.0, 1.0, 15).collect::<Vec<_>>();
    let lo = u.iter().copied().map(|q| v(q * gx * 1.0, yc - 0.2, zc + 0.2 - 1.6 * (1.0 - q * q))).collect::<Vec<_>>();
    let hi = u.iter().copied().map(|q| v(q * gx * 0.78, yw + 0.6, zw_ + 0.4 - 1.0 * (1.0 - q * q))).collect::<Vec<_>>();
    por.push(veil(cfg, &hi, &lo, 4.0, 0.55, 0.7, 0.6, 0.0, 0.6, None));
    por.push(cyl_x(yw, zw_ + 0.2, cfg.pick(1.0, 1.1), -gx * 0.8, gx * 0.8, 18));
    for s in [-1, 1] {
        // swept from the lintel to a tie on the column
        let order = |a: V3, b: V3| if s > 0 { [a, b] } else { [b, a] };
        let k = s as f64;
        let t_ = order(v(k * gx, yc, zc), v(k * gx * 0.24, yc - 0.1, zc - 0.4));
        let b_ = order(v(k * (gx + 1.9), yc + 0.4, PH + 0.6), v(k * gx * 0.62, yc + 0.2, PH + 1.2));
        por.push(veil(cfg, &t_, &b_, cfg.pick(2.0, 1.5), 0.45, 0.0, 0.0, 0.64, 0.55, Some([s as f64 * gx * 0.97, yc])));
        let t_ = order(v(k * gx, yc, zc - 0.2), v(k * gx * 0.8, yw + 0.4, zw_ - 1.0));
        let b_ = order(v(k * (gx + 1.0), yc + 0.4, PH + 0.6), v(k * (gx + 0.6), yw + 0.6, PH + 0.8));
        por.push(veil(cfg, &t_, &b_, 2.5, 0.6, 0.0, 0.0, 0.3, 0.55, None));
        por.push(cyl(s as f64 * gx * 0.93, yc, zc - 14.6, 2.1, 1.5, 24));
    }
    let dr = vec![
        drift(
            cfg,
            &[v(15.8, 2.0, 19.0), v(19.6, 6.4, 26.0), v(20.8, 14.0, 34.0), v(18.6, 18.0, 41.0)],
            &mut rng,
            Drift { n: 4, size: [4.0, 2.2], r: 0.9, end: 5.0, ang: 160.0 },
        ),
        drift(
            cfg,
            &[v(5.0, 22.4, 20.0), v(8.6, 23.2, 27.0), v(13.0, 21.6, 34.0), v(16.4, 17.6, 39.0)],
            &mut rng,
            Drift { n: 3, size: [3.6, 2.4], r: 0.85, end: 0.0, ang: 0.0 },
        ),
        drift(
            cfg,
            &[v(13.6, 17.4, 4.0), v(17.4, 18.6, 10.0), v(17.0, 17.4, 18.0), v(18.4, 13.6, 25.0)],
            &mut rng,
            Drift { n: 3, size: [3.8, 2.6], r: 0.95, end: 0.0, ang: 0.0 },
        ),
    ];
    let cu = vec![
        curl(cfg, v(-21.6, -4.6, PH + 0.6), 7.6, 100.0, 1.0),
        curl(cfg, v(21.8, -10.4, PH + 0.6), 6.8, 90.0, 0.95),
        curl(cfg, v(-18.8, 23.0, PH + 1.6), 7.0, 0.0, 0.95),
        curl(cfg, v(18.0, -22.8, PH + 0.6), 5.6, 0.0, 0.85),
    ];
    let house = &union(&[vec![plate, m], porch, por, dr, cu].concat()) ^ &bx(-l, l, -l, l, 0.0, zw + 12.0);
    // roof
    let h = 41.0;
    let mut jt = Joints::new();
    let rf = spire_roof(cfg, cx, cy, a, zw, h, &mut rng, 11, 1.6, 1.45, 2.6, &mut jt);
    let rf = fade_spire(cfg, &rf, cx, cy, a, zw, h, &mut rng, 11, 1.6, 1.45, 3, 6, &jt, 2.6);
    let rf = union(&[rf, moon_finial(cfg, cx, cy, zw + h + 1.5, 3.8, 2.6)]);
    let [gx_, gy] = polar(cx, cy, 8.4, 135.0);
    let rf = union(&[
        rf.clone(),
        drift(
            cfg,
            &[v(gx_ - 0.6, gy - 0.6, zw + 16.5), v(gx_ + 2.2, gy + 1.6, zw + 21.0), v(gx_ + 2.6, gy + 2.6, zw + 26.0)],
            &mut rng,
            Drift { n: 3, size: [3.2, 1.9], r: 0.9, end: 5.0, ang: 135.0 },
        ),
    ]);
    filled(vec![("house", house), ("roof", &rf ^ &bx(-l, l, -l, l, 0.0, 200.0))])
}

/// Upright loom behind a basin of mist: the warp rises out of the mist, the upper half is woven.
fn loom(cfg: &Cfg, x: f64, y: f64, z: f64, w: f64, h: f64) -> Manifold {
    let p = cfg.pick(1.1, 1.3);
    let mut out = [-1.0, 1.0]
        .into_iter()
        .map(|s| bx(x + s * w / 2.0 - p, x + s * w / 2.0 + p, y - p, y + p, z - 0.3, z + h))
        .collect::<Vec<_>>();
    out.extend([-1.0, 1.0].into_iter().map(|s| {
        hull_points(
            &[-p, p]
                .into_iter()
                .flat_map(|a| {
                    [[-3.0, -0.3], [3.0, -0.3], [-3.0, 1.0], [3.0, 1.0], [-p, 3.4], [p, 3.4]]
                        .into_iter()
                        .map(move |[b, q]| v(x + s * w / 2.0 + a, y + b, z + q))
                })
                .collect::<Vec<_>>(),
        )
    }));
    out.extend([cyl_x(y, z + h - 2.0, 1.5, x - w / 2.0 - 1.6, x + w / 2.0 + 1.6, 24)]);
    out.extend([-1.0, 1.0].into_iter().map(|s| ball(cfg, x + s * (w / 2.0 + 1.8), y, z + h - 2.0, 1.7, [1.0, 1.0, 1.0], 18)));
    out.extend([-1.0, 1.0].into_iter().map(|s| star_finial(cfg, x + s * w / 2.0, y, z + h - 0.2, 1.7, 0.6)));
    let (cw, zm, zt) = (w - 2.0 * p - 2.4, z + h * 0.48, z + h - 2.0);
    // threads gather towards the basin
    let (yb, zb) = (y - 7.0, z + 3.4);
    let n = cfg.choose(7, 5);
    let rr = cfg.pick(0.48, 0.62);
    let cloth = bx(x - cw / 2.0 - 0.3, x + cw / 2.0 + 0.3, y - cfg.pick(0.6, 0.7), y + cfg.pick(0.6, 0.7), zm, zt);
    out.extend([
        cloth,
        upright(&star(cfg, cw * 0.3, 8, 0.4), -cfg.pick(1.05, 1.2), 0.0).translate(x, y, (zm + zt) / 2.0),
        cyl_x(y, zm, cfg.pick(0.85, 1.0), x - w / 2.0, x + w / 2.0, 18),
    ]);
    for k in 0..n {
        let u = (k as f64 - (n - 1) as f64 / 2.0) / (n - 1) as f64;
        out.push(rod(v(x + u * 4.6, yb, zb - 1.0), v(x + u * cw * 0.94, y, zm + 0.3), rr, 12));
    }
    out.extend((0..((zt - zm - 2.0) / 2.4) as i64).map(|k| {
        &bx(x - cw / 2.0, x + cw / 2.0, y - 1.05, y + 1.05, zm + 0.9 + 2.4 * k as f64, zm + 0.9 + 2.4 * k as f64 + 0.5)
            - &bx(x - cw * 0.34, x + cw * 0.34, y - 2.0, y, 0.0, 99.0)
    }));
    let basin = lathe(
        cfg,
        &[[0.0, -0.3], [3.2, -0.3], [2.6, 0.9], [4.4, 2.6], [4.9, 3.6], [4.9, 4.2], [4.0, 4.2], [3.7, 3.3], [0.0, 3.3]],
        x,
        yb,
        z,
        40,
    );
    out.extend([basin, ball(cfg, x, yb, z + 3.2, 2.9, [1.25, 1.25, 0.42], 24)]);
    out.extend([[-105.0, 180.0], [105.0, 0.0]].into_iter().map(|[a, b]| {
        let p = polar(x, yb, 2.6, a);
        curl(cfg, v(p[0], p[1], z + 3.4), 3.2, b, cfg.pick(0.65, 0.75))
    }));
    union(&out)
}

/// Lift-off eight-sided spire for an octagonal room of outer apothem a (flat sides to the axes) and wall head z:
/// concave slate faces, ribs on the hips, seat ring and hollow. Its top is at z + over + H.
fn spire_roof(
    cfg: &Cfg,
    x: f64,
    y: f64,
    a: f64,
    z: f64,
    h: f64,
    rng: &mut Rng,
    n: i64,
    over: f64,
    bow: f64,
    t: f64,
    joints: &mut Joints,
) -> Manifold {
    let lap = cfg.pick(0.75, 0.95);
    let gx = |q: f64| 0.7 + (a + over - 0.7) * (1.0 - q).powf(bow);
    let (line, quads) = rows(cfg, &gx, h, n, lap);
    let prof = [
        vec![[0.0, 0.0], [a, 0.0], [a + over + lap, over + lap], [a + over + lap, over + lap + cfg.pick(0.5, 0.7)]],
        line[2..].iter().map(|[p, q]| [*p, q + over]).collect(),
        vec![[0.7, h + over], [0.0, h + over]],
    ]
    .concat();
    let oct = |p: &[[f64; 2]]| {
        revolve(&section(&p.iter().copied().map(|[p_, q]| [p_ / C8, q]).collect::<Vec<_>>()), 8)
            .rotate(0.0, 0.0, 22.5)
            .translate(x, y, z)
    };
    let m = vec![
        oct(&prof),
        oct(&[[0.0, -3.0], [a - T - CLEAR, -3.0], [a - T - CLEAR, -SEAT], [a - T + SEAT - CLEAR, 0.02], [0.0, 0.02]]),
    ];
    let (mut cu, gw) = (Vec::new(), cfg.pick(0.17, 0.28));
    for k in 0..n as usize {
        let q = quads[k].iter().map(|[p, w]| [-p, w + over + z]).collect::<Vec<_>>();
        // at the top of the row, where it is narrowest
        let l = 2.0 * gx((k + 1) as f64 / n as f64) * (PI / 8.0).tan();
        for f in 0..8 {
            let mut u = -l / 2.0 + 1.3 + rng.uniform(0.0, 2.4);
            let row = joints.entry((f, k)).or_default();
            while u < l / 2.0 - 1.3 {
                row.push(u);
                cu.push(turn(&prism(&q, u - gw, u + gw), x, y, 45.0 * f as f64));
                u += rng.uniform(3.4, 5.2);
            }
        }
    }
    let hollow = [vec![[0.0, -5.0]], core(&gx, h, over, t, a - T - 1.7)].concat();
    let m = diff(&diff(&union(&m), &cu), &[oct(&hollow)]);
    let rr = cfg.pick(0.6, 0.7);
    let mut ribs = Vec::new();
    for f in 0..8 {
        let p = linspace(0.0, 1.0, 13)
            .map(|q| up(polar(x, y, (gx(q) + lap * 0.75) / C8, (45 * f) as f64 + 22.5), z + over + h * q))
            .collect::<Vec<_>>();
        let b = p.iter().copied().map(|p_| ball(cfg, p_[0], p_[1], p_[2], rr, [1.0, 1.0, 1.0], 10)).collect::<Vec<_>>();
        ribs.extend(b[..b.len() - 1].iter().zip(&b[1..]).map(|(p_, q)| hull(&[p_.clone(), q.clone()])));
        ribs.push({
            let p = polar(x, y, (a + over) / C8 - 0.9, (45 * f) as f64 + 22.5);
            crystal(cfg, p[0], p[1], z + over + 0.9, 0.95, 5.2, 0.0, 0.0, 0.0)
        });
    }
    union(&[vec![m], ribs].concat())
}

/// Break the lower rows of one face of a spire_roof of the same measures away between its hips; face: 0 = front,
/// counted anticlockwise.
fn fade_spire(
    cfg: &Cfg,
    m: &Manifold,
    x: f64,
    y: f64,
    a: f64,
    z: f64,
    h: f64,
    rng: &mut Rng,
    n: i64,
    over: f64,
    bow: f64,
    face: i64,
    rows: i64,
    joints: &Joints,
    t: f64,
) -> Manifold {
    let gx = |q: f64| 0.7 + (a + over - 0.7) * (1.0 - q).powf(bow);
    let mut cut = Vec::new();
    for (k, (c, _)) in row_cutters(&gx, z, h, n, over, t, a - T - 1.7, cfg.pick(0.75, 0.95), rows).into_iter().enumerate() {
        // half width between the hip ribs
        let w = (gx((k + 1) as f64 / n as f64) * T8 - 1.7) * (1.0 - 0.45 * k as f64 / rows as f64);
        let ends = [-1.0, 1.0].map(|s| {
            let q = joints[&(face, k)].iter().copied().filter(|u| u * s > 0.0).collect::<Vec<_>>();
            nearest(s * w * rng.uniform(0.7, 1.0), &q)
        });
        let block = hull_points(&c.iter().flat_map(|&[p, q]| ends.map(|u| v(u, -p, q))).collect::<Vec<_>>());
        cut.push(turn(&block, x, y, 45.0 * face as f64));
    }
    largest(diff(m, &cut))
}

/// Crescent on a stem, horns up, with a long crystal standing between the horns.
fn moon_finial(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, h: f64) -> Manifold {
    let w = cfg.pick(1.3, 1.6);
    let m = &cyl_y(0.0, 0.0, r, -w / 2.0, w / 2.0, cfg.seg(48)) - &cyl_y(0.0, r * 0.42, r * 0.72, -w, w, cfg.seg(48));
    let m = &m ^ &bx(-r, r, -w, w, -r, r * 0.62);
    union(&[
        lathe(cfg, &[[0.0, -0.8], [1.5, -0.8], [0.8, h * 0.7], [0.8, h + 0.6], [0.0, h + 0.6]], x, y, z, 16),
        m.translate(x, y, z + h + r),
        crystal(cfg, x, y, z + h + r * 0.55, 0.8, r * 1.7, 0.0, 0.0, 0.0),
    ])
}

/// Differences along a row of points (`np.gradient`): central, one-sided at the ends.
fn gradient(p: &[V3]) -> Vec<V3> {
    let last = p.len() - 1;
    (0..=last)
        .map(|i| match i {
            0 => p[1] - p[0],
            i if i == last => p[i] - p[i - 1],
            i => (p[i + 1] - p[i - 1]) / 2.0,
        })
        .collect()
}

/// Cloth of thickness t through a grid of points.
fn sheet(p: &[Vec<V3>], t: f64) -> Manifold {
    let (n, m) = (p.len(), p[0].len());
    let across = p.iter().map(|row| gradient(row)).collect::<Vec<_>>();
    let down = (0..m).map(|j| gradient(&p.iter().map(|row| row[j]).collect::<Vec<_>>())).collect::<Vec<_>>();
    let mut sides = [Vec::new(), Vec::new()];
    for i in 0..n {
        for j in 0..m {
            let k = down[j][i].cross(across[i][j]);
            let k = k / k.len() * (t / 2.0);
            sides[0].push(p[i][j] + k);
            sides[1].push(p[i][j] - k);
        }
    }
    let at = |i: usize, j: usize| i * m + j;
    let o = n * m;
    let mut f = Vec::new();
    for i in 0..n - 1 {
        for j in 0..m - 1 {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            f.extend([[a, b, c], [a, c, d], [a + o, c + o, b + o], [a + o, d + o, c + o]]);
        }
    }
    let rim = (0..n)
        .map(|i| at(i, 0))
        .chain((1..m).map(|j| at(n - 1, j)))
        .chain((0..n - 1).rev().map(|i| at(i, m - 1)))
        .chain((1..m - 1).rev().map(|j| at(0, j)))
        .collect::<Vec<_>>();
    for (k, &a) in rim.iter().enumerate() {
        let b = rim[(k + 1) % rim.len()];
        f.extend([[a, a + o, b + o], [a, b + o, b]]);
    }
    let verts = sides.concat();
    let s = from_triangles(&verts, &f);
    if s.volume() < 0.0 { from_triangles(&verts, &f.iter().map(|[a, b, c]| [*c, *b, *a]).collect::<Vec<_>>()) } else { s }
}

/// Points of the polyline c at the fractions u of its length.
fn along(c: &[V3], u: &[f64]) -> Vec<V3> {
    let mut s = vec![0.0];
    for w in c.windows(2) {
        s.push(s[s.len() - 1] + (w[1] - w[0]).len());
    }
    let total = s[s.len() - 1];
    let s = s.iter().map(|a| a / total).collect::<Vec<_>>();
    let axis = [0, 1, 2].map(|k| c.iter().map(|p| p[k]).collect::<Vec<_>>());
    u.iter().map(|&u| V3([0, 1, 2].map(|k| interp(u, &s, &axis[k])))).collect()
}

/// Hanging veil between the curve `top` and the curve `bottom` (left to right), with upright folds that deepen downward.
/// pinch: how far it is gathered at the fraction `at` of its height, towards its middle or towards the point `to` = (x, y).
fn veil(
    cfg: &Cfg,
    top: &[V3],
    bottom: &[V3],
    folds: f64,
    amp: f64,
    sag: f64,
    phase: f64,
    pinch: f64,
    at: f64,
    to: Option<[f64; 2]>,
) -> Manifold {
    let (n, m) = if cfg.draft { (20, 13) } else { (40, 26) };
    let u = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let (a, b) = (along(top, &u), along(bottom, &u));
    let normals = gradient(&a).into_iter().map(|d| v(d[1], -d[0], 0.0) / d[0].hypot(d[1]).max(1e-9)).collect::<Vec<_>>();
    let mut grid = Vec::new();
    for t in linspace(0.0, 1.0, m) {
        let mut w = a.iter().zip(&b).map(|(&a, &b)| a + (b - a) * t).collect::<Vec<_>>();
        let g = pinch * (-((t - at) / 0.22).powi(2)).exp();
        if pinch != 0.0 {
            let mean = w.iter().fold(V3::default(), |s, &p| s + p) / n as f64;
            let c = to.map_or(mean, |[x, y]| v(x, y, mean[2]));
            w = w.into_iter().map(|p| p + (c - p) * g).collect();
        }
        // shallow folds where the cloth is gathered
        let q = amp * (1.0 - g).powi(3) * (0.35 + 0.65 * t);
        let drop = v(0.0, 0.0, sag * (PI * t).sin());
        grid.push(
            w.into_iter()
                .zip(&normals)
                .zip(&u)
                .map(|((p, &k), u)| p + k * (q * (2.0 * PI * folds * u + phase).sin()) - drop)
                .collect::<Vec<_>>(),
        );
    }
    sheet(&grid, cfg.pick(1.0, 1.25))
}
