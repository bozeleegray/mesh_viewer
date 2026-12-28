//! Thatched Pole House (#127), 2x2. Pieces: base (plate, platform, walls, hearth, hammocks), roof.
use crate::geom::{linspace, v, V3};
use crate::kits::jungle::{
    bowl, broadleaf, door_cut, door_frame, fern, flags, jar, jungle_plate, litter, metate, palm_thatch, pole_daub_wall, root,
    rpath, slab, three_stone_hearth, vine, Surface,
};
use crate::kits::underdark::{ball, filled, polar, Area, PH};
use crate::kits::village::{bx, cyl_x, diff, hull, hull_points, rod, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 127;
    let mut rng = Rng::new(seed as u64);
    let (cx, cy, ax) = (0.0, 1.5, 5.0);
    let (ri, ro) = (11.0, 14.0);
    // platform top = house floor
    let pz = PH + 3.0;
    let zw = pz + 32.0;
    let plate = jungle_plate(cfg, 2.0, 2.0, seed, &[Area::Rect([-23.4, 23.4, -17.5, 21.0])], Vec::new(), 0.8, 0.2, &[], 0.3);
    // low stone platform: rounded like the house, rubble courses, a step at the door
    let pr = 3.4;
    let plat = slab(cx, cy, ax, 0.0, ro + pr, PH - 0.3, pz, 8);
    let mut pc = vec![
        &flags(cfg, -24.0, 24.0, -20.0, 22.0, pz, &mut rng, cfg.pick(6.5, 8.0), 0.4)
            - &slab(cx, cy, ax, 0.0, ro - 0.5, 0.0, 50.0, 8),
    ];
    for [x, y, nx, ny] in rpath(cx, cy, ax, 0.0, ro + pr, 4.2) {
        let g = cfg.pick(0.4, 0.55);
        pc.push(hull_points(
            &[-0.4, 1.0]
                .into_iter()
                .flat_map(|e| {
                    [-g / 2.0, g / 2.0].into_iter().flat_map(move |w| {
                        [PH - 0.5, pz - 0.8].into_iter().map(move |z| v(x + nx * e - ny * w, y + ny * e + nx * w, z))
                    })
                })
                .collect::<Vec<_>>(),
        ));
    }
    let step = bx(-6.5, 6.5, cy - ro - pr - 2.6, cy - ro - pr + 0.5, PH - 0.3, PH + 1.6);
    let base = union(&[plate, diff(&plat, &pc), step]);
    // walls, door, kerb
    let yf = cy - ro;
    let (dw, dh) = (11.0, 30.0);
    let wall = pole_daub_wall(
        cfg,
        cx,
        cy,
        ax,
        0.0,
        ri,
        ro,
        pz - 0.2,
        zw,
        &mut rng,
        7.0,
        Some(&|x: f64, y: f64| !(y < cy && x.abs() < dw / 2.0 + 1.6)),
    );
    let wall = diff(&wall, &[door_cut(0.0, yf, dw, dh, yf - 2.0, yf + 4.0).translate(0.0, 0.0, pz)]);
    let (roof, kerb, zr) = palm_thatch(cfg, cx, cy, ax, 0.0, ri, zw, 30.0, &mut rng, 3.0, 4.0, 3.2, cfg.pick(2.4, 3.0));
    let base = union(&[base.clone(), wall, kerb, door_frame(cfg, 0.0, yf, dw, dh, pz, 0.9)]);
    // inside: three-stone hearth, two hammocks, a mat, a jar and a bench
    let zi = pz;
    let mut ins = vec![three_stone_hearth(cfg, -7.5, cy - 2.0, zi, 3.0, &mut rng)];
    // wall points (polar: angle from -Y, clockwise)
    let (a1, a2) = (polar(cx - ax, cy, ri, 300.0), [2.0, cy + ri]);
    ins.push(hammock(cfg, v(a1[0], a1[1], zi + 13.0), v(a2[0], a2[1] - 0.2, zi + 13.0), 8.5, 6.0));
    let (b1, b2) = (polar(cx + ax, cy, ri, 40.0), polar(cx + ax, cy, ri, 135.0));
    ins.push(hammock(cfg, v(b1[0], b1[1], zi + 12.0), v(b2[0], b2[1], zi + 12.0), 7.5, 5.4));
    ins.extend([
        bx(-4.0, 4.0, cy - 9.0, cy - 4.4, zi - 0.2, zi + 0.6),
        jar(cfg, -12.6, cy + 5.6, zi, 2.0, 5.0),
        jar(cfg, 9.0, cy - 7.4, zi, 1.9, 4.4),
        bx(10.0, 15.0, cy - 4.0, cy + 2.0, zi - 0.2, zi + 3.6),
        bowl(cfg, 11.4, cy - 1.0, zi + 3.5, 1.5, 1.3, "fruit"),
        bowl(cfg, -4.0, cy - 2.4, zi, 1.6, 1.4, "fruit"),
    ]);
    // woven mat
    if !cfg.fdm {
        ins = vec![diff(
            &union(&ins),
            &(1..5)
                .map(|k| bx(-4.0 + 1.6 * k as f64 - 0.15, -4.0 + 1.6 * k as f64 + 0.15, cy - 9.5, cy - 4.0, zi + 0.3, zi + 1.0))
                .collect::<Vec<_>>(),
        )];
    }
    // outside: water jars by the door, grinding stone, basket
    let out = vec![
        jar(cfg, -9.6, yf - 4.6, pz, 2.3, 6.0),
        jar(cfg, -13.0, yf - 2.8, pz, 2.0, 5.0),
        bowl(cfg, -9.6, yf - 4.6, pz + 6.0, 1.4, 1.2, "dough"),
        metate(cfg, 10.2, yf - 3.6, pz, -12.0, 7.0),
        bowl(cfg, 14.0, yf - 1.2, pz, 1.8, 1.6, "fruit"),
    ];
    let base = union(&[vec![base.clone()], ins, out].concat());
    let sb = Surface::new(&base);
    let gr = vec![
        vine(cfg, &sb, &[[-18.0, PH + 0.6], [-15.0, PH + 2.4]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(cfg, &sb, &[[17.0, PH + 0.4], [15.0, PH + 2.6]], Some(0.0), 1.3, 0.8, 1.8, 0.25),
        vine(cfg, &sb, &[[12.0, PH + 0.6], [16.0, PH + 2.6]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        vine(cfg, &sb, &[[-6.0, PH + 0.6], [-9.0, PH + 2.6]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        broadleaf(cfg, -21.6, -20.4, PH + 0.2, 3.6, &mut rng, 5, 52.0),
        broadleaf(cfg, 21.4, -20.2, PH + 0.2, 3.4, &mut rng, 5, 52.0),
        broadleaf(cfg, 21.8, 22.0, PH + 0.2, 3.0, &mut rng, 5, 52.0),
        fern(cfg, -21.8, 22.0, PH + 0.2, 3.0, &mut rng, 8),
        litter(
            cfg,
            &sb,
            &[[-24.0, -14.0, -24.0, -19.0], [14.0, 24.0, -24.0, -19.0], [-24.0, 24.0, 21.5, 24.0]],
            14,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-25.3, 25.3, -25.3, 25.3, 0.0, 200.0);
    // roof: ridge roll with tied bundles at the ends
    let mut rr = vec![hull(&[
        ball(cfg, cx - ax - 0.6, cy, zr - 0.2, 1.5, [1.0, 1.0, 1.0], 14),
        ball(cfg, cx + ax + 0.6, cy, zr - 0.2, 1.5, [1.0, 1.0, 1.0], 14),
    ])];
    rr.extend([-1.0, 1.0].into_iter().map(|s| ball(cfg, cx + s * (ax + 1.2), cy, zr + 0.2, 1.6, [1.0, 1.0, 1.2], 14)));
    rr.extend(
        [-1.0, 1.0].into_iter().map(|s| cyl_x(cy, zr - 0.2, 1.75, cx + s * (ax - 1.6) - 0.6, cx + s * (ax - 1.6) + 0.6, 16)),
    );
    let roof = union(&[vec![roof.clone()], rr].concat());
    filled(vec![("base", base), ("roof", &roof ^ &bx(-25.3, 25.3, -25.3, 25.3, zw, 200.0))])
}

/// Woven hammock slung between wall points p and q (3D), sagging `sag` mm at the middle: a cupped bed on cords.
fn hammock(cfg: &Cfg, p: V3, q: V3, sag: f64, w: f64) -> Manifold {
    let (p, q) = (p, q);
    let t = linspace(0.18, 0.82, 9).collect::<Vec<_>>();
    let d = q - p;
    let side = d.cross(v(0.0, 0.0, 1.0));
    let side = side / side.len() * w / 2.0;
    let th = cfg.pick(1.2, 1.6);
    let pts = t.iter().copied().map(|s| p + d * s - v(0.0, 0.0, 4.0 * sag * s * (1.0 - s))).collect::<Vec<_>>();
    let mut bed = Vec::new();
    for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
        bed.push(hull_points(
            &[a, b]
                .into_iter()
                .flat_map(|c| {
                    [-1.0, 1.0].into_iter().flat_map(move |e| [0.0, th].into_iter().map(move |z| c + side * e + v(0.0, 0.0, z)))
                })
                .collect::<Vec<_>>(),
        ));
    }
    let rc = cfg.r_haft(0.5);
    let mut cords = [-0.8, 0.0, 0.8]
        .into_iter()
        .map(|e| rod(p, pts[0] + side * e + v(0.0, 0.0, th / 2.0), rc, cfg.seg(24)))
        .collect::<Vec<_>>();
    cords.extend(
        [-0.8, 0.0, 0.8].into_iter().map(|e| rod(q, pts[pts.len() - 1] + side * e + v(0.0, 0.0, th / 2.0), rc, cfg.seg(24))),
    );
    let knots =
        vec![ball(cfg, p[0], p[1], p[2], 0.9, [1.0, 1.0, 1.0], 10), ball(cfg, q[0], q[1], q[2], 0.9, [1.0, 1.0, 1.0], 10)];
    union(&[bed, cords, knots].concat())
}
