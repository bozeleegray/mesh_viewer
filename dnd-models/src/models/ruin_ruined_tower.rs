//! ruin_ruined_tower
use crate::geom::{V3, linspace, modulo, v};
use crate::kits::ruin::{
    PH, beam, block, column_stump, course, creeper, drum, flags, halfspace_cut, paving_plate, round_wall, rubble, sector, tuft,
};
use crate::kits::ruin_props::{FIT, H, LIP, SLAB, arch_poly, barrel, pebbles, wooden_crate};
use crate::kits::village::{T, bx, cyl, diff, hull, prism, union};
use crate::kits::village_masonry::ashlar_texture;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

/// outer radius
const RT: f64 = 17.4;
const RI: f64 = RT - T;
/// tower axis
const TX: f64 = -7.4;
/// tower axis
const TY: f64 = 7.4;
/// direction of the breach (front right)
const BA: f64 = -45.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2622;
    let mut rng = Rng::new(seed);
    Ok(Built {
        pieces: vec![
            ("base", tower_base(cfg, &mut rng)),
            ("upper", tower_upper(cfg, &mut rng)),
            ("fallen", tower_fallen(cfg, &mut rng)),
        ],
        info: Vec::new(),
    })
}

/// (ground-floor top, wall top of the base) on whole courses for the print target.
fn tower_heights(cfg: &Cfg) -> [f64; 2] {
    let c = course(cfg);
    [PH + 2.0 * c, PH + c * cfg.choose(12, 10) as f64]
}

/// Profile over |angle from the breach| -> list of (angle, z) over BA .. BA + 360.
fn t_prof(pts: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let a = pts.iter().copied().map(|[p, z]| [BA + p, z]).collect::<Vec<_>>();
    [a, pts.iter().copied().map(|[p, z]| [BA + 360.0 - p, z]).collect::<Vec<_>>()].concat()
}

/// Arrow loop at angle ang: cutter (splayed inward) and dressed surround.
fn slit(cfg: &Cfg, ang: f64, z: f64, h: f64) -> Vec<Manifold> {
    let sw = cfg.pick(1.4, 1.6);
    // FDM: plain slit
    let cross = if cfg.fdm { Manifold::empty() } else { bx(RI - 2.0, RT + 3.0, -2.0, 2.0, z + h * 0.45, z + h * 0.45 + sw) };
    let cut = union(&[
        bx(RI - 2.0, RT + 3.0, -sw / 2.0, sw / 2.0, z, z + h),
        cross,
        hull(&[bx(RI - 2.0, RI - 1.9, -2.6, 2.6, z - 0.6, z + h + 0.6), bx(RT - 1.2, RT - 1.1, -sw / 2.0, sw / 2.0, z, z + h)]),
    ]);
    let sur = sector(cfg, RT - 0.5, RT + 0.55, -9.5, 9.5, z - 1.8, z + h + 1.8);
    let clr = sector(cfg, RI - 1.0, RT + 2.0, -12.6, 12.6, z - 2.4, z + h + 2.4);
    [cut.clone(), sur.clone(), clr.clone()].into_iter().map(|m| m.rotate(0.0, 0.0, ang)).collect::<Vec<_>>()
}

fn tower_base(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let [zg, zt] = tower_heights(cfg);
    let n = cfg.choose(12, 10);
    let at_ = |m: &Manifold| m.translate(TX, TY, 0.0);
    // wall, with an arrow loop and a blocked doorway at the back left
    let ad = 135.0;
    let slits = vec![slit(cfg, 74.0, zg + 14.0, 9.0), slit(cfg, 200.0, zg + 13.0, 9.0)];
    let (dw, dh) = (11.0, 24.0);
    let niche = prism(&arch_poly(dw, dh, 14).into_iter().map(|[a, b]| [a, zg - 2.0 + b]).collect::<Vec<_>>(), RT - 1.1, RT + 4.0);
    let frame = diff(
        &prism(
            &arch_poly(dw + 3.6, dh + 1.8, 14).into_iter().map(|[a, b]| [a, zg - 2.0 + b]).collect::<Vec<_>>(),
            RI + 0.6,
            RT + 0.6,
        ),
        &[niche.clone()],
    );
    let dclr = prism(
        &arch_poly(dw + 4.6, dh + 3.4, 14).into_iter().map(|[a, b]| [a, zg - 3.0 + b]).collect::<Vec<_>>(),
        RT - 1.2,
        RT + 4.0,
    );
    let w = round_wall(
        cfg,
        RT,
        PH,
        n,
        rng,
        &t_prof(&[
            [0.0, zg],
            [50.0, zg],
            [56.0, zg + 5.0],
            [62.0, zg + 12.0],
            [68.0, zg + 21.0],
            [74.0, zt - 4.0],
            [79.0, zt],
            [180.0, zt],
        ]),
        BA,
        BA + 360.0,
        2.4,
        None,
        &[slits.iter().map(|s| s[2].clone()).collect::<Vec<_>>(), vec![dclr.rotate(0.0, 0.0, ad)]].concat(),
        &slits.iter().map(|s| s[0].clone()).collect::<Vec<_>>(),
    );
    let tw = vec![
        w,
        diff(
            &union(&slits.iter().map(|s| s[1].clone()).collect::<Vec<_>>()),
            &slits.iter().map(|s| s[0].clone()).collect::<Vec<_>>(),
        ),
    ];
    let infill = ashlar_texture(cfg, dw + 2.0, zg - 2.0, zg - 2.0 + dh, rng, 0, false, false, Some([2.6, 3.4]), [3.0, 5.0]);
    let infill = &infill.rotate(0.0, 0.0, 90.0).translate(RT - 1.1, 0.0, 0.0)
        ^ &prism(&arch_poly(dw, dh, 14).into_iter().map(|[a, b]| [a, zg - 2.0 + b]).collect::<Vec<_>>(), 0.0, RT + 1.0);
    let mut tw = vec![diff(&union(&tw), &[niche.rotate(0.0, 0.0, ad)]), union(&[frame, infill]).rotate(0.0, 0.0, ad)];
    // doorstep and threshold
    tw.push(
        union(&[bx(RT - 1.0, RT + 3.4, -5.4, 5.4, PH - 0.3, PH + 2.6), bx(RT - 1.0, RT + 1.6, -6.0, 6.0, PH - 0.3, zg - 2.0)])
            .rotate(0.0, 0.0, ad),
    );
    // raised ground floor
    tw.push(
        &flags(cfg, -RT, RT, -RT, RT, PH - 0.5, zg, rng, 5.8, 0.12, 0.35, None)
            ^ &cyl(0.0, 0.0, 0.0, RT - 0.4, 60.0, cfg.seg(96)),
    );
    // spiral stair, counter-clockwise from the right jamb
    let (n_st, rise, da, a0) = (12, (zt + SLAB - zg) / 12.0, 17.6, 24.0);
    for k in 1..n_st {
        let (aa, ab, z1) = (a0 + da * (k - 1) as f64, a0 + da * k as f64 + 1.2, zg + rise * k as f64);
        let ri = match k {
            5 => 11.0,
            8 => 11.6,
            _ => 9.4,
        };
        let mut s;
        if k <= 3 {
            s = sector(cfg, ri, RI + 0.2, aa, ab, zg - 0.8, z1);
        } else {
            let dp = RI - ri;
            s = hull(&[
                sector(cfg, ri, RI + 0.2, aa, ab, z1 - 1.5, z1),
                sector(cfg, RI - 0.4, RI + 0.2, aa, ab, z1 - 1.5 - dp, z1),
            ]);
        }
        if matches!(k, 5 | 8 | 10) {
            let am = (ab - 2.0).to_radians();
            s = diff(
                &s,
                &[halfspace_cut(v((ri + 0.9) * am.cos(), (ri + 0.9) * am.sin(), z1), v(-am.cos(), -am.sin(), 0.5), 20.0)],
            );
        }
        tw.push(s.clone());
    }
    // inside: a barrel and arrows' chest against the left wall, stones at the jambs
    tw.extend([
        barrel(cfg, 11.6 * 236.0_f64.to_radians().cos(), 11.6 * 236.0_f64.to_radians().sin(), zg, 2.2, 5.6, false),
        wooden_crate(cfg, 11.6 * 212.0_f64.to_radians().cos(), 11.6 * 212.0_f64.to_radians().sin(), zg, 32.0, 3.8),
    ]);
    for V3([a, r, s]) in
        [v(8.0, 16.4, 3.4), v(2.0, 13.6, 2.4), v(-97.0, 16.4, 3.6), v(-101.0, 13.4, 2.6), v(12.0, 13.6, 2.0), v(-94.0, 14.6, 2.0)]
    {
        tw.push(block(cfg, r * a.to_radians().cos(), r * a.to_radians().sin(), zg + 0.8, s, rng, 25.0));
    }
    tw.push(
        diff(
            &creeper(
                cfg,
                &[[0.0, PH], [1.2, PH + 7.0], [-0.8, PH + 14.0], [1.6, PH + 21.0], [0.4, PH + 28.0]],
                rng,
                Some(RT),
                None,
                1.7,
            ),
            &[],
        )
        .rotate(0.0, 0.0, 90.0 + 100.0),
    );
    tw.push(creeper(cfg, &[[0.0, PH], [-1.4, PH + 6.0], [0.6, PH + 12.0], [-0.6, PH + 18.0]], rng, Some(RT), None, 1.7).rotate(
        0.0,
        0.0,
        90.0 + 168.0,
    ));
    let mut parts = vec![paving_plate(cfg, H, H, rng, 6.4), at_(&union(&tw))];
    // rubble slope from the front right corner up to the breach, with a level resting place on it
    let hz = zg - PH;
    let slope = |x: f64, y: f64| {
        let (dx, dy) = (x - TX, y - TY);
        let r = dx.hypot(dy);
        let f = (modulo(dy.atan2(dx).to_degrees() - BA + 180.0, 360.0) - 180.0).abs();
        if r < RT - 1.5 {
            return -1.0;
        }
        let t = ((r - RT) / 25.0).clamp(0.0, 1.0);
        let side = ((58.0 - f * (0.72 + 0.28 * RT / r) - 3.0) / 14.0).clamp(0.0, 1.0);
        // runs out beside the fallen section
        let fade = ((x - 1.6) / 6.0).max((y + 11.5) / 3.0).clamp(0.0, 1.0);
        return hz * (1.0 - t).powf(0.85) * side.powf(0.8) * fade - 0.05;
    };
    let (ux, uy) = (BA.to_radians().cos(), BA.to_radians().sin());
    let pads = vec![[TX + ux * 24.6, TY + uy * 24.6, 4.4, hz * 0.62]];
    let st = rubble(
        cfg,
        &slope,
        [-14.0, 25.2, -25.2, 14.0],
        rng,
        46,
        [1.8, 3.8],
        2.0,
        &pads,
        0.35,
        &[cyl(TX, TY, 0.0, RT - 1.2, 60.0, cfg.seg(64)), cyl(TX + ux * 12.0, TY + uy * 12.0, zg, 9.4, 40.0, cfg.seg(48))],
    );
    parts.push(diff(&st, &[bx(-26.0, 1.6, -26.0, -10.6, 0.0, 60.0)]));
    parts.push(beam(cfg, v(23.4, 1.0, PH + 0.7), v(8.7, 14.6, 17.0), 2.2, rng, [false, true], false, None, 0.0));
    parts.extend(pebbles(
        cfg,
        &[[-23.6, 23.6], [12.6, 22.0], [18.6, 17.0], [23.0, 22.4], [15.6, 12.5], [-23.6, -8.0], [-6.0, 25.0]],
        rng,
        [1.3, 2.4],
        PH,
    ));
    parts.extend([drum(cfg, 17.4, 20.4, PH, 1.7, 5.0, 62.0), column_stump(cfg, 21.8, 14.6, PH, 7.0, 1.6, rng)]);
    parts.extend(
        [[-24.0, 17.0], [13.0, 24.0], [23.8, 6.4], [-23.8, -5.0], [-15.0, 24.2]]
            .into_iter()
            .map(|[x, y]| tuft(cfg, x, y, PH, rng, 2.8, None)),
    );
    let m = &union(&parts) ^ &bx(-H, H, -H, H, 0.0, 120.0);
    diff(&m, &[sector(cfg, 0.01, RT + 1.2, BA + 78.0, BA + 282.0, zt, 120.0).translate(TX, TY, 0.0)])
}

fn tower_upper(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let [_, zt] = tower_heights(cfg);
    let zu = zt + SLAB;
    let n = (21.6 / c).round_ties_even() as i64;
    let top = zu + n as f64 * c;
    let (a0, a1) = (BA + 79.0, BA + 281.0);
    let slits = vec![slit(cfg, 100.0, zu + 5.0, 9.0), slit(cfg, 172.0, zu + 4.0, 9.0)];
    let pr = vec![
        [79.0, zu + 1.0],
        [88.0, zu + 6.0],
        [96.0, zu + 10.0],
        [106.0, zu + 13.0],
        [118.0, zu + 18.0],
        [130.0, top],
        [180.0, top],
    ];
    let w = round_wall(
        cfg,
        RT,
        zu,
        n,
        rng,
        &[
            pr.iter().copied().map(|[p, z]| [BA + p, z]).collect::<Vec<_>>(),
            vec![
                [BA + 215.0, zu + 19.0],
                [BA + 236.0, zu + 18.0],
                [BA + 248.0, zu + 13.0],
                [BA + 264.0, zu + 7.0],
                [BA + 281.0, zu + 2.0],
            ],
        ]
        .concat(),
        a0,
        a1,
        2.4,
        Some(cfg.pick(7.4, 14.0)),
        &slits.iter().map(|s| s[2].clone()).collect::<Vec<_>>(),
        &slits.iter().map(|s| s[0].clone()).collect::<Vec<_>>(),
    );
    let mut parts = vec![
        w,
        diff(
            &union(&slits.iter().map(|s| s[1].clone()).collect::<Vec<_>>()),
            &slits.iter().map(|s| s[0].clone()).collect::<Vec<_>>(),
        ),
        sector(cfg, RI - 0.4, RT + 0.6, a0, a1, zt, zu),
    ];
    // floor: boards parallel to the break, ragged toward the breach, open over the stair
    // local x = toward the breach
    let rot = |m: &Manifold| m.rotate(0.0, 0.0, BA);
    let disc = cyl(0.0, 0.0, zt, RI + 0.2, SLAB, cfg.seg(96));
    let bs = linspace(-RI, RI, cfg.choose(12, 7) as usize).collect::<Vec<_>>();
    let g = cfg.pick(0.35, 0.55);
    let ends = rng.uniforms(-2.2, 1.0, 11).iter().map(|q| 4.6 + q).collect::<Vec<_>>();
    let boards = union(
        &ends
            .iter()
            .copied()
            .zip(bs[..bs.len() - 1].iter().copied())
            .zip(bs[1..].iter().copied())
            .map(|((e, ya), yb)| bx(-20.0, e, ya, yb + 0.01, zt, zu))
            .collect::<Vec<_>>(),
    );
    let boards = diff(
        &boards,
        &[
            bs[1..bs.len() - 1]
                .iter()
                .copied()
                .map(|y| bx(-20.0, 20.0, y - g / 2.0, y + g / 2.0, zu - 0.4, zu + 1.0))
                .collect::<Vec<_>>(),
            {
                let mut list = Vec::new();
                for (k, x) in (0..bs.len() as i64 - 1).zip(rng.uniforms(-11.0, 0.0, 11)) {
                    if !cfg.fdm {
                        list.push(bx(x - g / 2.0, x + g / 2.0, bs[k as usize], bs[(k + 1) as usize], zu - 0.4, zu + 1.0));
                    }
                }
                list
            },
        ]
        .concat(),
    );
    let well = sector(cfg, 8.8, RI + 0.5, 140.0, 219.0, zt - 9.0, zu + 9.0);
    let zj = zt - LIP;
    let joists = [[-6.8, -3.0], [-2.4, -20.0], [2.0, -20.0]]
        .into_iter()
        .map(|[x, y0]| bx(y0, 20.0, -1.0, 1.0, zj, zt + 0.1).rotate(0.0, 0.0, 90.0).translate(x, 0.0, 0.0))
        .collect::<Vec<_>>();
    let tail = bx(-7.0, 0.0, -1.0, 1.0, zj, zt + 0.1);
    let inner = cyl(0.0, 0.0, zj - 1.0, RI - FIT, 20.0, cfg.seg(96));
    let fl = union(&[
        &rot(&boards) ^ &disc,
        union(&[
            &rot(&union(&[joists, vec![tail]].concat())) ^ &inner,
            sector(cfg, RI - FIT - 1.6, RI - FIT, a0 + 2.0, 114.0, zj, zt + 0.1),
        ]),
    ]);
    let stairs = sector(cfg, 8.8, RI + 0.5, 116.0, 225.0, zj - 1.0, zt);
    parts.push(diff(&fl, &[well, stairs]));
    // on the floor: a fallen beam, stones, a rack stub; growth outside
    parts.extend([
        wooden_crate(cfg, 9.6 * 112.0_f64.to_radians().cos(), 9.6 * 112.0_f64.to_radians().sin(), zu, 20.0, 3.6),
        block(cfg, -3.0, 7.0, zu + 0.6, 2.2, rng, 25.0),
        block(cfg, 6.4, 9.4, zu + 0.6, 2.6, rng, 25.0),
        block(cfg, -6.5, -9.2, zu + 0.6, 2.2, rng, 25.0),
    ]);
    parts.push(
        &creeper(cfg, &[[0.0, zt + 0.5], [1.4, zu + 5.0], [-0.4, zu + 10.0], [1.0, zu + 15.0]], rng, Some(RT), None, 1.7).rotate(
            0.0,
            0.0,
            90.0 + 140.0,
        ) ^ &bx(-60.0, 60.0, -60.0, 60.0, zt + 0.1, 200.0),
    );
    let m = union(&parts).translate(TX, TY, 0.0);
    &m ^ &bx(-H, H, -H, H, 0.0, 140.0)
}

/// Battlemented section of the tower top lying on its broken edges, packed with rubble inside, the
/// merlons toward the front.
fn tower_fallen(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let c = course(cfg);
    let n = 2;
    let ha = 44.0;
    let l = cfg.pick(n as f64 * c + 6.2, 13.7);
    let w = round_wall(cfg, RT, 0.0, n, rng, &[], 90.0 - ha, 90.0 + ha, 2.4, None, &[], &[]);
    let band = sector(cfg, RI - 0.2, RT + 0.8, 90.0 - ha, 90.0 + ha, n as f64 * c - 0.01, n as f64 * c + 1.4);
    let pz = n as f64 * c + 1.39;
    let mut mer = vec![sector(cfg, RI + 0.4, RT, 90.0 - ha, 90.0 + ha, pz, pz + 1.6)];
    for a in [-17.0, 6.0, 29.0] {
        mer.push(sector(cfg, RI + 0.4, RT, 90.0 + a - 7.2, 90.0 + a + 7.2, pz + 1.5, l));
    }
    let brk = vec![halfspace_cut(
        v(RT * (90.0_f64 - 41.0).to_radians().cos(), RT * (90.0_f64 - 41.0).to_radians().sin(), l - 4.6),
        v(1.0, 0.0, 0.45),
        30.0,
    )];
    let shell = diff(&union(&[vec![w, band], mer].concat()), &brk);
    let mut fill = vec![sector(cfg, 3.0, RI + 0.3, 90.0 - ha + 3.0, 90.0 + ha - 3.0, 1.4, l - 5.0)];
    // plain packing, radial joints instead of tumbled stones
    if cfg.fdm {
        fill = vec![diff(
            &fill[0],
            &[-27.0, -9.0, 9.0, 27.0]
                .into_iter()
                .flat_map(|a| {
                    [0.9, l - 5.5].into_iter().map(move |z0| bx(0.0, 40.0, -0.3, 0.3, z0, z0 + 1.0).rotate(0.0, 0.0, 90.0 + a))
                })
                .collect::<Vec<_>>(),
        )];
    }
    for z in if cfg.fdm { [Vec::new()[0], Vec::new()[1]] } else { [1.4, l - 5.0] } {
        for a in linspace(-32.0, 32.0, 8) {
            let r = 13.4 + rng.uniform(-0.5, 0.3);
            fill.push(block(
                cfg,
                r * (90.0 + a).to_radians().cos(),
                r * (90.0 + a).to_radians().sin(),
                z,
                rng.uniform(2.4, 3.2),
                rng,
                25.0,
            ));
        }
    }
    let m = union(&[vec![shell], fill].concat());
    // radius up, tower axis along -Y
    let m = m.rotate(90.0, 0.0, 0.0);
    let lev = RI * ha.to_radians().cos() + 0.3;
    let m = m.translate(-11.8, -11.4, PH - lev);
    &m ^ &bx(-25.2, 1.4, -25.2, -10.9, PH, 60.0)
}
