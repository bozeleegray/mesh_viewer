//! Trophy Skull Rack (#126), 2x1, one piece (solid scenery): skull-frieze platform, timber rack, two standards.
use crate::geom::{v, V3};
use crate::kits::deepworks::{on_side, side_len};
use crate::kits::jungle::{broadleaf, flags, jar, jungle_plate, litter, root, serpent_head, stair, tier, vine, Surface, SIDES};
use crate::kits::underdark::{ball, filled, inset, lathe, polar, Area, PH};
use crate::kits::village::{bx, cyl, cyl_x, diff, hull_points, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 126;
    let mut rng = Rng::new(seed as u64);
    let r0 = [-23.6, 23.6, -4.6, 11.8];
    let zp = PH + 12.0;
    let w = 9.0;
    let sk = w / 2.0 + 2.4 + 1.0;
    let plate = jungle_plate(
        cfg,
        2.0,
        1.0,
        seed,
        &[Area::Rect(inset(r0, -0.3)), Area::Rect([-7.0, 7.0, -12.5, -4.0])],
        Vec::new(),
        0.8,
        0.2,
        &[],
        0.3,
    );
    let body = tier(cfg, r0, PH, zp, "stud", &mut rng, &[], 0.4, &[]);
    let zt = PH + 0.4 * (zp - PH);
    let rt = inset(r0, 0.45 * (zt - PH) - 0.9);
    // borders of at least 1.1 mm round the sunk band
    let (za, zb) = (zt + 2.0, zp - 1.4);
    let mut cut = Vec::new();
    let mut add_ = Vec::new();
    // skull size that fills the band
    let hs = (zb - za) / 1.3 * 0.92;
    for s in SIDES.iter().copied() {
        let l = side_len(s, rt);
        let spans =
            if s == "front" { vec![[-l / 2.0 + 1.5, -sk], [sk, l / 2.0 - 1.5]] } else { vec![[-l / 2.0 + 1.5, l / 2.0 - 1.5]] };
        for [c, d] in spans.iter().copied() {
            cut.push(on_side(&bx(c, d, -1.0, 0.7, za, zb), s, rt));
            let k = (((d - c) / (hs * 1.25)).floor() as i64).max(1);
            add_.extend((0..k).map(|i| {
                on_side(
                    &skull_relief(cfg, c + (i as f64 + 0.5) * (d - c) / k as f64, (za + zb) / 2.0 + 0.1, hs, -0.1, 1.0),
                    s,
                    rt,
                )
            }));
        }
    }
    let body = union(&[vec![diff(&body, &cut)], add_].concat());
    let st = stair(cfg, 0.0, w, -12.2, PH, -2.6, zp, 7, 2.4, 1.3);
    let m = union(&[plate, body, st]);
    let m = diff(&m, &[flags(cfg, r0[0] + 0.6, r0[1] - 0.6, r0[2] + 0.6, r0[3] - 0.6, zp, &mut rng, 5.5, 0.4)]);
    // rack: four posts, a top beam, three poles of skulls
    let yr = 5.4;
    let pw = 1.25;
    let zr0 = zp;
    let h = 27.0;
    let xs = [-18.0, -6.0, 6.0, 18.0];
    let mut rk = xs.into_iter().map(|x| bx(x - pw, x + pw, yr - pw, yr + pw, zr0 - 0.3, zr0 + h)).collect::<Vec<_>>();
    rk.extend(
        xs.into_iter().map(|x| lathe(cfg, &[[0.0, -0.2], [2.4, -0.2], [2.4, 0.8], [1.6, 1.6], [0.0, 1.6]], x, yr, zr0, 20)),
    );
    rk.push(bx(-20.6, 20.6, yr - 1.5, yr + 1.5, zr0 + h - 0.1, zr0 + h + 2.4));
    // cord bindings, 45-degree edges
    rk.extend(xs.into_iter().flat_map(|x| {
        [zr0 + 4.0, zr0 + 7.5, zr0 + 15.0, zr0 + 22.5].into_iter().map(move |z0| {
            hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|a| {
                        [-1.0, 1.0].into_iter().flat_map(move |b| {
                            [(pw, -0.4), (pw + 0.4, 0.0), (pw + 0.4, 1.1), (pw, 1.5)]
                                .into_iter()
                                .map(move |(e, c)| v(x + a * e, yr + b * e, z0 + c))
                        })
                    })
                    .collect::<Vec<_>>(),
            )
        })
    }));
    let mut rk = vec![union(&rk)];
    let rp = cfg.pick(0.6, 0.65);
    let mut sk_n = 0.0;
    for zz in [zr0 + 8.0, zr0 + 15.5, zr0 + 23.0] {
        rk.push(cyl_x(yr, zz, rp, -19.4, 19.4, 16));
        for [x0, x1] in [[-16.75, -7.25], [-4.75, 4.75], [7.25, 16.75]] {
            let k = if x1 - x0 < 10.0 { 2 } else { 3 };
            for i in 0..k {
                let xc = x0 + (i as f64 + 0.5) * (x1 - x0) / k as f64;
                rk.push(skull(cfg, xc, yr, zz - 0.2, if k == 2 { 3.4 } else { 3.0 }, rng.uniform(-14.0, 14.0)));
                sk_n += 1.0;
            }
        }
    }
    assert!(sk_n >= 12.0);
    // two feathered standards and offering bowls at the front
    let mut fx = [-1.0, 1.0].into_iter().map(|q| standard(cfg, q * 20.4, -1.6, zp - 0.1, 26.0)).collect::<Vec<_>>();
    fx.extend([-1.0, 1.0].into_iter().map(|q| jar(cfg, q * 12.0, -2.0, zp - 0.1, 2.0, 5.0)));
    fx.extend([-1.0, 1.0].into_iter().map(|q| serpent_head(cfg, q * 6.2, -11.4, PH - 0.1, 0.62, 0.0)));
    let m = union(&[vec![m.clone()], rk, fx].concat());
    let sf = Surface::new(&m);
    let gr = vec![
        vine(cfg, &sf, &[[-22.0, PH + 1.0], [-19.0, PH + 5.0], [-21.0, PH + 10.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[20.0, PH + 1.0], [17.0, PH + 6.0], [20.0, PH + 10.0]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(cfg, &sf, &[[10.0, PH + 0.5], [13.0, PH + 6.0], [11.0, PH + 11.0]], Some(180.0), 1.6, 0.8, 1.8, 0.25),
        vine(cfg, &sf, &[[-8.0, PH + 1.0], [-12.0, PH + 6.0], [-9.0, PH + 10.0]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sf, &[[0.0, PH + 1.0], [3.0, PH + 6.0], [0.5, PH + 10.0]], &mut rng, Some(90.0), 2, 3.0, 1.6),
        root(cfg, &sf, &[[2.0, PH + 0.5], [-1.0, PH + 6.0], [2.0, PH + 11.0]], Some(-90.0), 1.5, 0.8, 1.8, 0.25),
        broadleaf(cfg, -21.0, -9.4, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        broadleaf(cfg, 21.0, -9.4, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        litter(cfg, &sf, &[[-24.0, -8.0, -12.2, -6.0], [8.0, 24.0, -12.2, -6.0]], 8, &mut rng, [2.6, 3.8]),
    ];
    filled(vec![("rack", &union(&[vec![m], gr].concat()) ^ &bx(-25.3, 25.3, -12.6, 12.6, 0.0, 200.0))])
}

/// Carved skull in face-local relief, about 1.1 s wide and 1.3 s tall, centered on (u, z): domed cranium, deep
/// eye sockets, a nose hole and a jaw.
fn skull_relief(cfg: &Cfg, u: f64, z: f64, s: f64, y0: f64, y1: f64) -> Manifold {
    let rz = 0.55 * s;
    let mut m = vec![
        &ball(cfg, u, y1, z + 0.18 * s, rz, [1.0, (y1 - y0) / rz, 0.95], 20) ^ &bx(u - s, u + s, y0 - 1.0, y1, z - s, z + s),
    ];
    m.push(hull_points(
        &[y0 + 0.25 * (y1 - y0), y1]
            .into_iter()
            .flat_map(|y| {
                [[-0.36, -0.2], [0.36, -0.2], [0.3, -0.62], [-0.3, -0.62]]
                    .into_iter()
                    .map(move |[a, b]| v(u + a * s, y, z + b * s))
            })
            .collect::<Vec<_>>(),
    ));
    let er = (0.15 * s).max(cfg.pick(0.4, 0.45));
    let mut cut = [-1.0, 1.0]
        .into_iter()
        .map(|q| ball(cfg, u + q * cfg.pick(0.24, 0.3) * s, y0 - 0.15, z + 0.08 * s, er, [1.0, 1.0, 1.1], 12))
        .collect::<Vec<_>>();
    // nose hole (FDM: the bridge to the eyes would be too thin)
    if !cfg.fdm {
        cut.push(hull_points(
            &[y0 - 1.0, y0 + 0.45]
                .into_iter()
                .flat_map(|y| {
                    [[-0.08, -0.12], [0.08, -0.12], [0.0, 0.0]].into_iter().map(move |[a, b]| v(u + a * s, y, z + b * s))
                })
                .collect::<Vec<_>>(),
        ));
    }
    diff(&union(&m), &cut)
}

/// Free-standing skull facing local -Y (turned by ang), cranium centered on (x, y, z): about 0.85 s wide. Cranium and
/// jaw are ellipsoids; the eye sockets and nose hole are dimples centered on the cranium's surface.
fn skull(cfg: &Cfg, x: f64, y: f64, z: f64, s: f64, ang: f64) -> Manifold {
    let (rx, ry, rz) = (0.425 * s, 0.5 * s, 0.46 * s);
    let m = vec![
        ball(cfg, 0.0, 0.0, 0.0, 1.0, [rx, ry, rz], 24),
        ball(cfg, 0.0, -0.24 * s, -0.36 * s, 1.0, [0.27 * s, 0.27 * s, 0.22 * s], 18),
    ];
    let (er, xo) = ((0.13 * s).max(cfg.pick(0.4, 0.5)), cfg.pick(0.24, 0.27) * s);
    // FDM: no nose hole
    let holes = [
        vec![v(-xo, -0.02 * s, er), v(xo, -0.02 * s, er)],
        if cfg.fdm { Vec::new() } else { vec![v(0.0, -0.2 * s, (0.08 * s).max(0.3))] },
    ]
    .concat();
    let mut cut = Vec::new();
    for V3([xe, ze, r]) in holes.iter().copied() {
        let ye = -ry * (1.0 - (xe / rx).powi(2) - (ze / rz).powi(2)).max(0.0).sqrt();
        cut.push(ball(cfg, xe, ye - 0.1, ze, r, [1.0, 1.0, 1.1], 12));
    }
    diff(&union(&m), &cut).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Flat feather in the XZ plane rising from the origin along +Z: narrow quill, broad vane, blunt tip.
fn feather(l: f64, w: f64, t: f64) -> Manifold {
    hull_points(
        &[-t / 2.0, t / 2.0]
            .into_iter()
            .flat_map(|q| {
                [[-0.25 * w, 0.0], [0.25 * w, 0.0], [-0.5 * w, 0.6 * l], [0.5 * w, 0.6 * l], [-0.3 * w, l], [0.3 * w, l]]
                    .into_iter()
                    .map(move |[a, b]| v(a, q, b))
            })
            .collect::<Vec<_>>(),
    )
}

/// Feathered standard: stone socket, bound pole, a collar of plumes and a fan of feathers over a knob.
fn standard(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64) -> Manifold {
    let t = cfg.pick(1.15, 1.35);
    let r = cfg.pick(0.95, 1.05);
    let mut m =
        vec![lathe(cfg, &[[0.0, -0.3], [2.6, -0.3], [2.6, 1.0], [1.8, 2.2], [0.0, 2.2]], x, y, z, 24), cyl(x, y, z, r, h, 16)];
    m.extend([6.0, 6.0 + 0.6 * h / 2.0, h * 0.62].into_iter().map(|q| cyl(x, y, z + q, r + 0.35, 1.0, 16)));
    // plume collar, rising 25 degrees out
    let zc = z + h * 0.62 + 0.8;
    m.extend(
        (0..360)
            .step_by(60)
            .map(|a| feather(5.0, 1.8, t).rotate(25.0, 0.0, 0.0).rotate(0.0, 0.0, a as f64).translate(x, y, zc - 0.6)),
    );
    let zt = z + h;
    m.push(ball(cfg, x, y, zt, 1.4, [1.0, 1.0, 1.1], 14));
    m.extend(
        [-40.0, -26.0, -13.0, 0.0, 13.0, 26.0, 40.0]
            .into_iter()
            .map(|a: f64| feather(if a.abs() < 30.0 { 6.4 } else { 5.4 }, 2.0, t).rotate(0.0, a, 0.0).translate(x, y, zt + 0.4)),
    );
    m.extend((0..360).step_by(60).map(|a| {
        let p = polar(x, y, 0.9, a as f64);
        ball(cfg, p[0], p[1], zt - 1.0, cfg.pick(0.55, 0.7), [1.0, 1.0, 1.0], 10)
    }));
    union(&m)
}
