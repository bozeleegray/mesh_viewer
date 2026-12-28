//! Sled Kennel and Shed (2x2). Pieces: base, shed_roof.
use crate::geom::{V3, v};
use crate::kits::arctic_village::{G, bundle, drift, lying_fish, wedge_roof};
use crate::kits::swamp::round_pile;
use crate::kits::village::{T, arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, flat_rod, prism, revolve, rod, sphere, union};
use crate::kits::village_props::pin;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::planks;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use manifold_csg::CrossSection;

/// kennel row block
const K_X0: f64 = -23.4;
/// kennel row block
const K_X1: f64 = 14.6;
/// kennel row block
const K_Y0: f64 = 11.0;
/// kennel row block
const K_Y1: f64 = 23.4;
/// kennel wall height above the foot
const K_H: f64 = 9.0;
const K_DOORS: [f64; 4] = [-18.65, -9.15, 0.35, 9.85];
/// shed
const S_X0: f64 = -1.5;
/// shed
const S_Y0: f64 = -23.4;
/// shed
const S_Y1: f64 = 4.5;
/// shed
const S_X1: f64 = 23.4;
/// shed post and wall tops
const S_ZT: f64 = SNOW + 26.0;
const S_TF: f64 = 4.0;
const S_SLOPE: f64 = 8.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 197;
    let mut rng = Rng::new(seed as u64);
    let keep = union(&[
        bx(K_X0 - 2.0, K_X1 + 2.0, K_Y0 - 4.5, G, 0.0, 60.0),
        bx(S_X0 - 2.0, G, -G, S_Y1 + 1.0, 0.0, 60.0),
        bx(-19.0, -8.0, -4.0, 4.0, 0.0, 60.0),
    ]);
    let plate = snow_plate(cfg, G, &mut rng, &keep, 3, 2, None);
    let fish = [v(-1.5, -0.8, 20.0), v(1.4, 0.9, 200.0), v(0.2, 2.6, 110.0)]
        .into_iter()
        .map(|V3([dx, dy, yaw])| lying_fish(cfg, -14.5 + dx, dy, SNOW - 0.05, yaw, 4.6))
        .collect::<Vec<_>>();
    let base = &union(&[vec![plate, kennels(cfg, &mut rng), shed(cfg, &mut rng)], fish].concat()) ^ &bx(-G, G, -G, G, 0.0, 200.0);
    let roof = wedge_roof(
        cfg,
        S_X0 - 1.4,
        G - 0.4,
        S_Y0 - 1.2,
        S_Y1 + 1.6,
        S_ZT,
        S_TF,
        S_SLOPE,
        &[
            [S_X0 + 1.4, S_Y0 + 1.4],
            [(S_X0 + S_X1) / 2.0, S_Y0 + 1.4],
            [S_X1 - 1.2, S_Y0 + 1.4],
            [S_X1 - 1.2, S_Y1 - 1.2],
            [S_X0 + 1.4, S_Y1 - 1.2],
        ],
        &mut Rng::new((seed + 1) as u64),
        0.7,
    );
    Ok(Built { pieces: vec![("base", base), ("shed_roof", roof)], info: Vec::new() })
}

/// Torus of radius R (tube r) standing in the XZ plane, centered at (x, y, z).
fn ring(cfg: &Cfg, x: f64, y: f64, z: f64, r: f64, tube: f64) -> Manifold {
    let t = revolve(&CrossSection::circle(tube, cfg.seg(12) as i32).translate(r, 0.0), cfg.seg(32));
    t.rotate(90.0, 0.0, 0.0).translate(x, y, z)
}

fn kennels(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z0 = SNOW - 0.3;
    let zt = z0 + K_H;
    let blk = bx(K_X0, K_X1, K_Y0, K_Y1, z0, zt);
    let mut cuts = Vec::new();
    for x in K_DOORS {
        let (hw, hr) = (2.5, 4.0);
        cuts.push(bx(x - hw, x + hw, K_Y0 - 1.0, K_Y0 + 7.0, SNOW + 0.2, SNOW + hr));
        cuts.push(cyl_y(x, SNOW + hr, hw, K_Y0 - 1.0, K_Y0 + 7.0, cfg.seg(32)));
    }
    if !cfg.fdm {
        for x in arange(K_X0 + 2.4, K_X1 - 0.5, 2.4) {
            cuts.push(bx(x - 0.17, x + 0.17, K_Y0 - 0.1, K_Y0 + 0.3, z0, zt + 0.1));
            cuts.push(bx(x - 0.17, x + 0.17, K_Y1 - 0.3, K_Y1 + 0.1, z0, zt + 0.1));
        }
    }
    let blk = diff(&blk, &cuts);
    let mut adds = Vec::new();
    for x in K_DOORS[..3].iter().copied() {
        let xm = x + 4.75;
        // divider battens
        adds.push(bx(xm - 0.6, xm + 0.6, K_Y0 - 0.6, K_Y0 + 0.1, z0, zt));
    }
    for xm in [K_X0 + 0.6, K_X1 - 0.6] {
        adds.push(bx(xm - 0.6, xm + 0.6, K_Y0 - 0.6, K_Y0 + 0.1, z0, zt));
    }
    // gable roof (45 degrees, 45-degree eave undersides) with snow
    let ym = (K_Y0 + K_Y1) / 2.0;
    let o = 1.2;
    let e = 1.1;
    let rise = (K_Y1 - K_Y0) / 2.0 + o;
    let prof = vec![
        [K_Y0 - o, zt - 0.2],
        [K_Y0 - o, zt + e],
        [ym, zt + e + rise],
        [K_Y1 + o, zt + e],
        [K_Y1 + o, zt - 0.2],
        [K_Y1, zt - 0.2 - o],
        [K_Y1, zt - 0.3],
        [K_Y0, zt - 0.3],
        [K_Y0, zt - 0.2 - o],
    ];
    let r = prism(&prof, K_X0 - 0.8, K_X1 + 0.8);
    let s = cfg.pick(2.0, 2.3);
    let z_s = zt + e + 2.2;
    let snow = &(&r.translate(0.0, 0.0, s) - &r) ^ &bx(K_X0 - 0.6, K_X1 + 0.6, K_Y0 - 2.0, K_Y1 + 2.0, z_s, zt + 30.0);
    let sph = sphere(1.0, cfg.seg(16));
    let mut lobes = Vec::new();
    for sg in [-1.0, 1.0] {
        let ye = ym + sg * (zt + e + rise - z_s + s / 2.0);
        for x in arange(K_X0 + 1.5, K_X1 - 1.0, 3.2) {
            lobes.push(sph.scale(rng.uniform(1.5, 2.2), 1.2, 1.2).translate(x, ye, z_s));
        }
    }
    let lobes = &(&union(&lobes) - &r) ^ &bx(K_X0 - 0.6, K_X1 + 0.6, K_Y0 - o, K_Y1 + o, zt, zt + 30.0);
    let ridge = cyl_x(ym, zt + e + rise + 0.2, 1.8, K_X0 - 0.6, K_X1 + 0.6, cfg.seg(24));
    let mut bowls = Vec::new();
    for [x, y] in [[-18.65, 7.6], [-9.15, 7.9]] {
        let b = cone(x, y, SNOW - 0.2, 1.7, 2.0, 1.4, cfg.seg(24));
        bowls.push(&b - &cyl(x, y, SNOW + 0.5, 2.0 - cfg.pick(0.7, 1.0), 2.0, cfg.seg(24)));
    }
    union(&[vec![blk, r, snow, lobes, ridge], adds, bowls].concat())
}

/// Dog sled along X centered on the origin, runners on z = 0: two runners curling up at the front
/// (+X), stanchions, a slatted deck, side rails, a back handlebar and a lashed bundle.
fn sled(cfg: &Cfg) -> Manifold {
    let rr = cfg.r_haft(0.5);
    let mut parts = Vec::new();
    let zr = rr;
    for sy in [-3.0, 3.0] {
        let pts = vec![v(-8.6, sy, zr), v(5.4, sy, zr), v(7.3, sy, zr + 0.8), v(8.4, sy, zr + 2.6), v(8.2, sy, zr + 4.6)];
        for (a, b) in pts[..pts.len() - 1].iter().copied().zip(pts[1..].iter().copied()) {
            parts.push(rod(a, b, rr, cfg.seg(12)));
            parts.push(at(&sphere(rr, cfg.seg(12)), b));
        }
        for x in [-7.2, -2.6, 2.0, 5.6] {
            parts.push(rod(v(x, sy, zr), v(x, sy, 4.9), cfg.pick(0.45, 0.5), cfg.seg(10)));
        }
        // side rail
        parts.push(rod(v(-7.8, sy, 4.9), v(7.0, sy, 4.9), rr, cfg.seg(12)));
        // rail to runner tip
        parts.push(rod(v(7.0, sy, 4.9), v(8.2, sy, zr + 4.6), rr, cfg.seg(12)));
        // handlebar upright
        parts.push(rod(v(-7.2, sy, 3.6), v(-9.0, sy, 10.0), rr, cfg.seg(12)));
    }
    parts.push(rod(v(-9.0, -3.6, 10.0), v(-9.0, 3.6, 10.0), rr, cfg.seg(12)));
    let st = cfg.fdm_min(0.8, 1.1);
    // deck stringers on the stanchions
    for sy in [-1.0_f64, 1.0] {
        parts.push(bx(-7.8, 6.0, (sy * 2.0).min(sy * 3.0), (sy * 2.0).max(sy * 3.0), 2.8, 3.5));
    }
    for x in arange(-7.4, 6.2, 1.8) {
        parts.push(bx(x - 0.6, x + 0.6, -3.4, 3.4, 3.4, 3.4 + st));
    }
    parts.push(bundle(cfg, -0.8, 0.0, 3.4 + st, 4.6, 2.2, 1.8, 0.0, &[-0.5, 0.0, 0.5]));
    union(&parts)
}

fn shed(cfg: &Cfg, rng: &mut Rng) -> Manifold {
    let z0 = SNOW - 0.3;
    let t = T;
    let back = planks(S_X0, S_X1, z0, S_ZT, S_Y1 - t, S_Y1, true, 2.6, 0.3);
    let mut walls = union(&[back.clone(), bx(S_X1 - t, S_X1, S_Y0, S_Y1, z0, S_ZT)]);
    if !cfg.fdm {
        walls = diff(
            &walls,
            &arange(S_Y0 + 2.6, S_Y1 - 0.5, 2.6)
                .into_iter()
                .map(|y| bx(S_X1 - 0.3, S_X1 + 0.1, y - 0.17, y + 0.17, z0, S_ZT + 0.1))
                .collect::<Vec<_>>(),
        );
    }
    let walls = union(&[walls, back]);
    let pins = vec![[S_X1 - 1.2, S_Y0 + 1.4], [S_X1 - 1.2, S_Y1 - 1.2], [S_X0 + 1.4, S_Y1 - 1.2]];
    let adds = pins.iter().copied().map(|[x, y]| pin(cfg, x, y, S_ZT)).collect::<Vec<_>>();
    let posts = vec![
        round_pile(cfg, S_X0 + 1.4, S_Y0 + 1.4, SNOW - 0.4, S_ZT, 1.4, rng, true),
        round_pile(cfg, (S_X0 + S_X1) / 2.0, S_Y0 + 1.4, SNOW - 0.4, S_ZT, 1.4, rng, true),
        round_pile(cfg, S_X0 + 1.4, (S_Y0 + S_Y1) / 2.0, SNOW - 0.4, S_ZT, 1.4, rng, false),
    ];
    // front beam joining the front posts to the right wall, just under the roof
    let beam = bx(S_X0 + 0.4, S_X1 - 0.5, S_Y0 + 0.6, S_Y0 + 2.2, S_ZT - 2.0, S_ZT);
    // harness pegs on the inside of the back wall, with harness loops and traces
    let yf = S_Y1 - t;
    let zp = SNOW + 15.0;
    let pr = cfg.r_haft(0.5);
    let mut har = Vec::new();
    for (k, x) in [2.0, 6.5, 11.0, 15.5, 20.0].into_iter().enumerate() {
        har.push(rod(v(x, yf + 0.3, zp), v(x, yf - 2.4, zp + 0.5), pr, cfg.seg(12)));
        har.push(sphere(pr * 1.4, cfg.seg(12)).translate(x, yf - 2.4, zp + 0.5));
        if k % 2 == 0 {
            let rt = cfg.pick(0.45, 0.6);
            let r = 1.9;
            har.push(ring(cfg, x, yf - 1.6, zp - r + 0.2, r, rt));
            let hh = cfg.pick(0.35, 0.55);
            har.push(flat_rod(
                cfg,
                v(x + 0.8, yf - hh + 0.05, zp - 2.4),
                v(x + 1.4, yf - hh + 0.05, zp - 9.5),
                0.6,
                hh,
                v(0.0, -1.0, 0.0),
            ));
        }
    }
    let sled_ = sled(cfg).translate(11.0, -9.0, SNOW - 0.1);
    let snow = vec![
        drift(cfg, S_X0 + 1.4, S_Y0 - 0.6, SNOW - 0.1, 2.0, 1.4, 1.2, 0.0),
        drift(cfg, (S_X0 + S_X1) / 2.0, S_Y0 - 0.6, SNOW - 0.1, 2.0, 1.4, 1.2, 0.0),
    ];
    union(&[vec![walls], adds, posts, vec![beam], har, vec![sled_], snow].concat())
}
