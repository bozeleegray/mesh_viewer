//! Spirit-Healer's Hut (#138), 2x2. Pieces: base (plate, platform, round pole-and-daub hut, totems, healing mat,
//! smoking brazier, hanging herbs, gourds and masks), roof (conical palm thatch with a carved finial).
use crate::geom::v;
use crate::kits::jungle::{
    Surface, bowl, brazier, broadleaf, door_cut, door_frame, fern, flags, jaguar_mask, jar, jungle_plate, litter, palm_thatch,
    pole_daub_wall, root, rpath, slab, stone_head, sun_disk, vine,
};
use crate::kits::underdark::{Area, PH, ball, filled, lathe, polar};
use crate::kits::village::{arange, bx, cyl, cyl_x, diff, hull, hull_points, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 138;
    let mut rng = Rng::new(seed as u64);
    let (cx, cy) = (0.0, 2.0);
    let (ri, ro) = (13.0, 16.0);
    let pz = PH + 2.6;
    let zw = pz + 32.0;
    let plate = jungle_plate(cfg, 2.0, 2.0, seed, &[Area::Rect([-23.4, 23.4, -23.4, 23.4])], Vec::new(), 0.8, 0.2, &[], 0.3);
    let pr = 3.0;
    let plat = slab(cx, cy, 0.0, 0.0, ro + pr, PH - 0.3, pz, 8);
    let mut pc = vec![
        &flags(cfg, -24.0, 24.0, -24.0, 24.0, pz, &mut rng, cfg.pick(6.5, 8.0), 0.4)
            - &slab(cx, cy, 0.0, 0.0, ro - 0.5, 0.0, 50.0, 8),
    ];
    for [x, y, nx, ny] in rpath(cx, cy, 0.0, 0.0, ro + pr, 4.2) {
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
    let yf = cy - ro;
    let step = bx(-7.0, 7.0, yf - pr - 2.8, yf - pr + 0.5, PH - 0.3, PH + 1.4);
    let base = union(&[plate, diff(&plat, &pc), step]);
    let (dw, dh) = (11.0, 30.0);
    let wall = pole_daub_wall(
        cfg,
        cx,
        cy,
        0.0,
        0.0,
        ri,
        ro,
        pz - 0.2,
        zw,
        &mut rng,
        7.0,
        Some(&|x: f64, y: f64| !(y < cy && x.abs() < dw / 2.0 + 1.6)),
    );
    // door lining: covers the cut ends of the wall poles and ribs
    let lw = 1.2;
    let wall = diff(&wall, &[door_cut(0.0, yf, dw + 2.0 * lw, dh + lw, yf - 2.0, yf + 6.5).translate(0.0, 0.0, pz)]);
    let lining = &(&door_cut(0.0, yf, dw + 2.0 * lw, dh + lw, yf - 0.6, cy - ri + 1.6)
        - &door_cut(0.0, yf, dw, dh, yf - 2.0, yf + 8.0))
        ^ &bx(-20.0, 20.0, yf - 0.6, cy - ri + 1.6, pz - 0.2 - pz, 60.0);
    let wall = union(&[wall.clone(), lining.translate(0.0, 0.0, pz)]);
    let (roof, kerb, ridge) = palm_thatch(cfg, cx, cy, 0.0, 0.0, ri, zw, 26.0, &mut rng, 3.0, 3.0, 3.2, cfg.pick(2.4, 3.0));
    let base = union(&[base.clone(), wall, kerb, door_frame(cfg, 0.0, yf, dw + 2.0 * lw, dh, pz, 0.9)]);
    // totem posts beside the door, on the platform
    // standing in the ground by the platform
    let tp = [-1.0, 1.0].into_iter().map(|s| totem(cfg, s * 11.4, yf - 1.2, PH, 28.6, 0.0)).collect::<Vec<_>>();
    // inside: healing mat by a smoking brazier, a herb rack with bundles and gourds, masks on the wall, jars and bowls
    let zi = pz;
    let mut mat = bx(-5.0, 5.0, cy - 6.0, cy + 2.0, zi - 0.2, zi + 0.7);
    if !cfg.fdm {
        mat = diff(
            &mat,
            &(1..7)
                .map(|k| bx(-5.0 + 1.6 * k as f64 - 0.15, -5.0 + 1.6 * k as f64 + 0.15, cy - 6.5, cy + 2.5, zi + 0.4, zi + 1.0))
                .collect::<Vec<_>>(),
        );
    }
    // head rest
    let mut ins = vec![
        mat,
        bx(-4.6, -1.4, cy - 0.4, cy + 1.8, zi + 0.6, zi + 1.8),
        brazier(cfg, 7.6, cy - 4.0, zi, 6.0, 2.4),
        smoke(cfg, 7.6, cy - 4.0, zi + 8.6, 10.0, 0.9, 1.8),
        bowl(cfg, -7.4, cy - 3.0, zi, 1.6, 1.4, "fruit"),
        jar(cfg, -8.6, cy + 6.4, zi, 1.9, 4.8),
        jar(cfg, -5.6, cy + 9.0, zi, 1.6, 4.0),
        bowl(cfg, 3.6, cy + 5.6, zi, 1.4, 1.2, "fruit"),
    ];
    // herb rack: a pole across the back of the hut on two forked uprights
    let yr = cy + 6.0;
    let zr = zi + 22.0;
    let rp = cfg.r_haft(0.85);
    ins.extend([-1.0, 1.0].into_iter().map(|s| cyl(s * 8.0, yr, zi - 0.2, rp, zr - zi + 1.0, 14)));
    ins.extend([cyl_x(yr, zr, rp, -10.0, 10.0, 14)]);
    ins.extend(
        [-1.0, 1.0]
            .into_iter()
            .map(|s| lathe(cfg, &[[0.0, 0.0], [rp + 0.4, 0.0], [rp + 0.4, 1.0], [0.0, 1.0]], s * 8.0, yr, zr - 0.5, 14)),
    );
    for (i, x) in arange(-6.0, 6.1, 2.4).into_iter().enumerate() {
        ins.push(if i % 3 != 1 {
            herb_bundle(cfg, x, yr, zr - rp + 0.3, 4.4 + 0.8 * (i % 2) as f64, 1.1)
        } else {
            gourd(cfg, x, yr, zr - rp + 0.3, 1.7)
        });
    }
    // masks hung on the inner wall, either side of the rack, and one over the door outside
    for a in [230.0, 130.0] {
        let [px, py] = polar(cx, cy, ri, a);
        ins.push(jaguar_mask(cfg, 0.0, zi + 16.0, 2.6, -1.2, 0.6).rotate(0.0, 0.0, a + 180.0).translate(px, py, 0.0));
    }
    // in the peak of the door, clear of the thatch (#1649)
    ins.push(jaguar_mask(cfg, 0.0, pz + dh - 2.6, 2.6, -1.2, 0.6).translate(0.0, yf, 0.0));
    let base = union(&[vec![base.clone()], tp, ins].concat());
    let sb = Surface::new(&base);
    let mut gr = vec![
        vine(cfg, &sb, &[[-18.0, PH + 0.4], [-15.0, PH + 2.4]], &mut rng, Some(0.0), 2, 3.0, 1.6),
        root(cfg, &sb, &[[17.0, PH + 0.4], [14.0, PH + 2.4]], Some(0.0), 1.3, 0.8, 1.8, 0.25),
        vine(cfg, &sb, &[[10.0, PH + 0.6], [14.0, PH + 2.6]], &mut rng, Some(180.0), 2, 3.0, 1.6),
        fern(cfg, 21.6, -20.8, PH + 0.2, 3.2, &mut rng, 8),
        fern(cfg, -21.6, 21.8, PH + 0.2, 3.0, &mut rng, 8),
        litter(
            cfg,
            &sb,
            &[[-24.0, -15.0, -24.0, -19.0], [15.0, 24.0, -24.0, -19.0], [-24.0, 24.0, 21.5, 24.0]],
            12,
            &mut rng,
            [2.6, 3.8],
        ),
    ];
    // FDM: too fine at this size
    if !cfg.fdm {
        gr.extend([
            broadleaf(cfg, -21.6, -20.6, PH + 0.2, 3.6, &mut rng, 5, 52.0),
            broadleaf(cfg, 21.4, 21.6, PH + 0.2, 3.2, &mut rng, 5, 52.0),
        ]);
    }
    let base = &union(&[vec![base.clone()], gr].concat()) ^ &bx(-25.3, 25.3, -25.3, 25.3, 0.0, 200.0);
    // carved finial on the roof point: a post of turned rings and a bird-headed cap
    let zt = ridge;
    let fin = lathe(
        cfg,
        &[
            [0.0, -2.0],
            [1.6, -2.0],
            [1.6, 0.2],
            [1.2, 0.8],
            [1.5, 1.6],
            [1.1, 2.4],
            [1.4, 3.2],
            [0.9, 4.2],
            [1.2, 5.0],
            [0.7, 6.0],
            [1.1, 7.0],
            [0.8, 7.8],
            [0.0, 8.2],
        ],
        cx,
        cy,
        zt,
        20,
    );
    // beak
    let fin = union(
        &[
            vec![fin.clone()],
            vec![hull_points(
                &[-1.0, 1.0]
                    .into_iter()
                    .flat_map(|q| {
                        [[-0.6, 6.3], [-2.6, cfg.pick(6.8, 6.9)], [-2.6, cfg.pick(6.8, 7.4)], [-0.4, 7.6]]
                            .into_iter()
                            .map(move |[b, c]| v(cx + q * cfg.pick(0.4, 0.6), cy + b, zt + c))
                    })
                    .collect::<Vec<_>>(),
            )],
        ]
        .concat(),
    );
    let roof = union(&[roof.clone(), fin]);
    filled(vec![("base", base), ("roof", &roof ^ &bx(-25.3, 25.3, -25.3, 25.3, zw, 200.0))])
}

/// Bundle of drying herbs hung head down from a cord at z: a tied stem knot over a fan of leafy stalks.
fn herb_bundle(cfg: &Cfg, x: f64, y: f64, z: f64, l: f64, r: f64) -> Manifold {
    let mut m = vec![
        cyl(x, y, z - 1.4, cfg.r_haft(0.5), 1.5, 10),
        lathe(cfg, &[[0.0, -1.6], [0.75, -1.6], [0.75, -0.6], [0.0, -0.6]], x, y, z, 12),
    ];
    m.push(lathe(cfg, &[[0.0, -l - 0.3], [r * 0.8, -l], [r, -l * 0.55], [r * 0.7, -1.2], [0.0, -0.9]], x, y, z, 14));
    let rs = cfg.pick(0.45, 0.6);
    m.extend((0..360).step_by(60).enumerate().map(|(k, a)| {
        let p = polar(x, y, r * 0.9, a as f64);
        ball(cfg, p[0], p[1], z - l * (0.5 + 0.08 * k as f64), rs * 1.4, [1.0, 1.0, 1.0], 8)
    }));
    union(&m)
}

/// Bottle gourd hung by its neck from a cord at z.
fn gourd(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64) -> Manifold {
    union(&[
        cyl(x, y, z - 1.6, cfg.r_haft(0.5), 1.7, 10),
        lathe(
            cfg,
            &[
                [0.0, -8.8],
                [r * 0.5, -8.6],
                [r * 0.95, -7.6],
                [r, -6.0],
                [r * 0.5, -4.8],
                [r * 0.65, -4.2],
                [r * 0.6, -3.4],
                [0.7, -2.6],
                [0.6, -1.4],
                [0.0, -1.4],
            ],
            x,
            y,
            z,
            18,
        ),
    ])
}

/// Column of curling smoke rising from (x, y, z): a chain of swelling puffs.
fn smoke(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, r0: f64, r1: f64) -> Manifold {
    let n = 7;
    let pts = (0..n)
        .map(|k| v(x + 0.9 * (1.4 * k as f64).sin(), y + 0.7 * (1.1 * k as f64).cos(), z + h * k as f64 / (n - 1) as f64))
        .collect::<Vec<_>>();
    let b = pts
        .iter()
        .copied()
        .enumerate()
        .map(|(k, p)| ball(cfg, p[0], p[1], p[2], r0 + (r1 - r0) * k as f64 / (n - 1) as f64, [1.0, 1.0, 1.0], 14))
        .collect::<Vec<_>>();
    union(&b[..b.len() - 1].iter().zip(&b[1..]).map(|(p, q)| hull(&[p.clone(), q.clone()])).collect::<Vec<_>>())
}

/// Carved totem post: round trunk, two stacked guardian heads and a sun disk cap, facing local -Y turned by ang.
fn totem(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, ang: f64) -> Manifold {
    let mut m = vec![cyl(x, y, z - 0.4, 2.0, h + 0.4, 20)];
    // FDM: larger heads
    m.extend([h * 0.33, h * 0.62].into_iter().map(|zz| stone_head(cfg, x, y, z + zz, cfg.pick(2.4, 3.0), ang)));
    m.push(lathe(cfg, &[[0.0, 0.0], [2.4, 0.0], [2.4, 0.8], [1.6, 1.6], [0.0, 1.6]], x, y, z + h, 20));
    m.push(sun_disk(cfg, 0.0, 0.0, 2.6, -0.6, 1.2, 16).rotate(0.0, 0.0, ang).translate(x, y, z + h + 3.6));
    union(&m)
}
