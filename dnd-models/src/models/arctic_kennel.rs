//! Sled Kennel and Shed (2x2). Pieces: base, shed_roof.
//!
//! Detail pass (#2525): the dogs have the day off, because the musher has crept into the second kennel, where it is warm. Only his
//! legs stick out, one booted, one bare. A pup licks the bare sole; the lead dog sits in front with the missing boot in its
//! jaws; the neighbor in the first kennel cannot sleep for the snoring; and one dog has the furs on the sled to itself.
use crate::geom::{V3, rot, v};
use crate::kits::arctic_village::{G, bundle, drift, lying_fish, wedge_roof};
use crate::kits::place::Local;
use crate::kits::sled_dog::{dog_head, dog_leg};
use crate::kits::swamp::round_pile;
use crate::kits::village::{T, arange, at, bx, cone, cyl, cyl_x, cyl_y, diff, flat_rod, prism, revolve, rod, solid, sphere, union};
use crate::kits::village_props::pin;
use crate::kits::village_terrain::{SNOW, snow_plate};
use crate::kits::village_walls::planks;
use crate::rng::Rng;
use crate::sdf::{Field, Op, Ring, add, sub};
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
        // the pup, and the lead dog with the boot
        bx(-8.0, -2.0, -4.0, 6.5, 0.0, 60.0),
        bx(-17.5, -9.0, -19.5, -8.0, 0.0, 60.0),
    ]);
    let plate = diff(&snow_plate(cfg, G, &mut rng, &keep, 3, 2, None), &tracks(cfg));
    let fish = [v(-1.5, -0.8, 20.0), v(1.4, 0.9, 200.0), v(0.2, 2.6, 110.0)]
        .into_iter()
        .map(|V3([dx, dy, yaw])| lying_fish(cfg, -14.5 + dx, dy, SNOW - 0.05, yaw, 4.6))
        .collect::<Vec<_>>();
    let scene = [musher(cfg), pup(cfg), lead_dog(cfg), neighbor(cfg), sleeper(cfg)].map(|o| solid(Field::from_ops(&o, cfg.vox(0.1), 0.6)));
    let base = &union(&[vec![plate, kennels(cfg, &mut rng), shed(cfg, &mut rng)], fish, scene.to_vec()].concat()) ^ &bx(-G, G, -G, G, 0.0, 200.0);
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
    for [x, y] in [[-22.6, 7.2], [-14.6, 7.6]] {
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

// ---------------------------------------------------------------- the day off
// Each being is modeled in its own frame on the snow and faces -Y there; none of them draws random numbers.

/// Ground of the frames: a little below the surface, so that paws and boots are rooted in the snow.
const SUNK: f64 = SNOW - 0.2;
/// Place and turn of the lead dog.
const LEAD: ([f64; 2], f64) = ([-13.5, -12.5], 12.0);

/// Prints of the lead dog's paws, from the kennel to where it sits.
fn tracks(cfg: &Cfg) -> Vec<Manifold> {
    let (a, b) = (v(-9.6, 0.4, SNOW + 0.1), v(-12.4, -7.6, SNOW + 0.1));
    let (d, r) = ((b - a).unit(), cfg.pick(0.55, 0.7));
    let side = v(-d[1], d[0], 0.0);
    let print = sphere(1.0, cfg.seg(16)).scale(r, 1.35 * r, 0.55);
    (0..6)
        .map(|k| {
            let p = a.lerp(b, k as f64 / 5.0) + side * if k % 2 == 0 { 0.8 } else { -0.8 };
            print.rotate(0.0, 0.0, -19.0).translate(p[0], p[1], p[2])
        })
        .collect()
}

/// Fur boot, its toe toward -Y, its sole at z = 0, 6.4 mm high. A leg that fills it comes after it in the list.
fn boot(cfg: &Cfg, k: &Local) -> Vec<Op> {
    let mut o = vec![
        add(k.cone([0.0, 0.1, 1.05], [0.0, -2.1, 0.9], 1.0, 0.85), 0.0),
        add(k.disc([0.0, 0.2, 0.8], [0.0, 0.35, 5.8], 1.0, 1.3, 0.2), 0.3),
        add(k.cuboid([0.0, -1.0, 0.32], [0.95, 2.05, 0.32], 0.25), 0.04),
        add(Ring(k.p(0.0, 0.35, 5.75), k.dir(0.0, 0.0, 1.0), 1.25 * k.s, cfg.pick(0.45, 0.55)), 0.1),
        sub(k.disc([0.0, 0.35, 4.4], [0.0, 0.35, 7.5], cfg.pick(0.7, 0.55), cfg.pick(0.85, 0.7), 0.1), 0.05),
    ];
    // lashed round the ankle
    for z in cfg.choose(vec![1.9, 2.7], vec![2.2]) {
        o.push(add(Ring(k.p(0.0, 0.25, z), k.dir(0.0, 0.05, 1.0), 1.1 * k.s, cfg.pick(0.3, 0.45)), 0.05));
    }
    o
}

/// The musher from the hips down, on his back in the second kennel; his feet point up. y = 0 is the front of the kennels.
fn musher(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(K_DOORS[1], K_Y0, SUNK), rot(0.0, 0.0, 0.0), 1.0);
    // +X is his left side. The right boot has fallen a little outward.
    let mut o = boot(cfg, &Local::new(k.p(-1.6, -8.2, 1.25), rot(0.0, -14.0, 0.0) * rot(-90.0, 0.0, 0.0), 1.0));
    o.extend([
        // the hips block the kennel and reach into its back wall
        add(k.ell([0.0, 5.6, 1.9], [2.6, 2.0, 1.95]), 0.1),
        add(k.cone([-1.2, 5.0, 1.7], [-1.25, -1.2, 1.55], 1.7, 1.3), 0.4),
        add(k.cone([-1.25, -1.2, 1.5], [-1.5, -4.4, 0.95], 1.3, 0.9), 0.2),
        add(k.cone([1.2, 5.0, 1.7], [1.25, -1.2, 1.55], 1.7, 1.3), 0.15),
        add(k.cone([1.25, -1.2, 1.5], [1.5, -5.4, 1.05], 1.3, 1.0), 0.2),
        // hem, then bare skin
        add(Ring(k.p(1.5, -5.4, 1.05), k.dir(0.06, -1.0, -0.1), 0.85, cfg.pick(0.35, 0.5)), 0.06),
        add(k.cone([1.5, -5.4, 1.0], [1.55, -7.1, 0.9], 0.68, 0.64), 0.05),
        add(k.sphere([1.55, -7.4, 0.75], 0.75), 0.2),
        add(k.cone([1.55, -7.35, 0.9], [1.65, -7.4, 2.9], 0.68, 0.6), 0.2),
        add(k.ell([1.65, -7.45, 2.85], [1.0, 0.6, 0.75]), 0.25),
    ]);
    // toes spread by the tickling, the big one on the inside
    let toes = cfg.choose(
        vec![(-0.85, 0.42, 1.25), (-0.2, 0.31, 1.3), (0.35, 0.3, 1.2), (0.85, 0.3, 1.0), (1.3, 0.3, 0.7)],
        vec![(-0.85, 0.55, 1.2), (0.2, 0.5, 1.25), (1.15, 0.5, 0.85)],
    );
    for (x, r, l) in toes {
        o.push(add(k.cone([1.65 + 0.75 * x, -7.45, 3.05], [1.65 + x, -7.6, 3.05 + l], r, r), 0.06));
    }
    // folds behind the knees
    if !cfg.fdm {
        for (x, y) in [(-1.3, -1.6), (-1.35, -2.4), (1.3, -1.7), (1.38, -2.6), (1.42, -3.5)] {
            o.push(sub(k.tube(&[[x - 1.1, y + 0.2, 2.2], [x, y - 0.15, 2.95 + 0.12 * (y + 1.6)], [x + 1.1, y + 0.25, 2.2]], &[0.13]), 0.08));
        }
    }
    o
}

/// The pup: sits beside the bare foot and licks the sole.
fn pup(cfg: &Cfg) -> Vec<Op> {
    // its tongue ends 3.8 mm in front of the origin, in the ball of the foot
    let k = Local::new(v(-5.29, 0.02, SUNK), rot(0.0, 0.0, 216.9), 0.8);
    let mut o = vec![
        add(k.ell([0.0, 1.2, 1.5], [1.4, 1.45, 1.45]), 0.0),
        add(k.ell([0.0, -0.4, 2.8], [1.2, 1.2, 1.5]), 0.6),
        add(k.cone([0.0, -0.7, 3.4], [0.0, -1.3, 4.6], 1.05, 0.9), 0.3),
        add(k.tube(&[[0.0, 2.2, 0.9], [0.7, 3.2, 1.0], [1.3, 3.6, 2.1]], &[0.55, 0.55, cfg.pick(0.4, 0.5)]), 0.15),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.2 * s, 1.0, 1.1], [0.75, 1.35, 1.15]), 0.12));
        o.push(add(k.ell([1.3 * s, -0.4, 0.4], [0.55, 0.95, 0.5]), 0.1));
        o.extend(dog_leg(cfg, &k, [[0.7 * s, -0.6, 2.4], [0.72 * s, -1.1, 1.6], [0.7 * s, -1.1, 1.0], [0.7 * s, -1.2, 0.5]], [0.75, 0.66, 0.62, 0.62]));
    }
    let h = Local::new(k.p(0.0, -1.7, 5.0), k.r * rot(25.0, 0.0, 0.0), 0.8);
    o.extend(dog_head(cfg, &h, false));
    let t = cfg.pick(0.32, 0.5);
    o.push(add(h.tube(&[[0.0, -1.6, -0.5], [0.0, -2.7, -0.8], [0.0, -3.35, -0.35]], &[t]), 0.05));
    o
}

/// The lead dog sits with the boot in its jaws. The sole stands on the snow, so nothing hangs in the air.
fn lead_dog(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(LEAD.0[0], LEAD.0[1], SUNK), rot(0.0, 0.0, LEAD.1), 1.0);
    let mut o = vec![
        add(k.ell([0.0, 1.8, 1.95], [1.75, 1.9, 1.95]), 0.0),
        add(k.cone([0.0, 1.2, 2.8], [0.0, -0.5, 4.6], 1.6, 1.55), 0.6),
        add(k.ell([0.0, -0.8, 4.4], [1.6, 1.45, 1.9]), 0.5),
        add(k.cone([0.0, -1.0, 5.3], [0.0, -1.8, 6.5], 1.5, 1.15), 0.4),
        // the tail lies round its left side
        add(k.tube(&[[0.0, 3.2, 1.0], [1.4, 4.2, 0.8], [3.0, 3.5, 0.8], [3.5, 1.9, 0.75]], &[0.8, 0.95, 0.95, 0.5]), 0.2),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.ell([1.45 * s, 1.3, 1.75], [0.95, 1.9, 1.75]), 0.15));
        o.push(add(k.ell([1.75 * s, -0.5, 0.42], [0.55, 1.15, 0.5]), 0.12));
        o.extend(dog_leg(cfg, &k, [[0.95 * s, -1.1, 4.0], [1.05 * s, -1.3, 2.8], [1.0 * s, -1.4, 1.5], [1.0 * s, -1.5, 0.5]], [0.95, 0.7, 0.56, 0.54]));
    }
    // ruff: locks round the neck, pointing down
    let n = cfg.choose(9, 6);
    let (thick, thin) = (cfg.pick(0.42, 0.55), cfg.pick(0.28, 0.5));
    for i in 0..n {
        let (s, c) = ((i as f64 + 0.5) * std::f64::consts::TAU / n as f64).sin_cos();
        let lock = [[1.1 * s, -1.55 - 1.05 * c, 6.1], [1.5 * s, -1.15 - 1.4 * c, 5.3], [1.7 * s, -0.9 - 1.6 * c, 4.4]];
        o.push(add(k.tube(&lock, &[thick, thick, thin]), cfg.pick(0.12, 0.25)));
    }
    // and down the back
    for (y, z, x) in cfg.choose(vec![(0.7, 5.3, 0.4), (1.5, 4.6, -0.45), (2.0, 4.0, 0.5), (2.6, 3.5, -0.4)], vec![(1.0, 5.0, 0.0), (2.2, 3.9, 0.0)]) {
        o.push(add(k.tube(&[[x, y, z - 0.35], [1.2 * x, y + 0.75, z - 0.75], [1.3 * x, y + 1.3, z - 1.1]], &[thick, thick, thin]), cfg.pick(0.12, 0.25)));
    }
    // the boot, its back wall between the jaws, its toe to the dog's left; before the head, which its hollow would cut
    let h = Local::new(k.p(0.0, -2.2, 7.0), k.r * rot(10.0, 0.0, 0.0), 1.05);
    o.extend(boot(cfg, &Local::new(k.p(0.0, -4.4, -0.1), k.r * rot(0.0, 0.0, 62.0), 1.0)));
    o.extend(dog_head(cfg, &h, false));
    o.push(add(h.cone([0.0, -0.6, -0.65], [0.0, -1.7, -1.25], 0.5, 0.42), 0.1));
    o
}

/// The dog in the first kennel, its head out of the door and turned to the noise next door. y = 0 is the front of the kennels.
fn neighbor(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(K_DOORS[0], K_Y0, SUNK), rot(0.0, 0.0, 0.0), 1.0);
    let mut o = vec![
        // reaches into the back wall
        add(k.ell([0.0, 3.8, 1.9], [2.0, 3.8, 1.9]), 0.0),
        add(k.cone([0.0, 0.9, 2.1], [0.2, -0.8, 2.4], 1.4, 1.1), 0.5),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(k.tube(&[[0.95 * s, 1.0, 0.9], [1.0 * s, -1.6, 0.6], [0.95 * s, -2.8, 0.5]], &[0.75, 0.6, 0.55]), 0.2));
        o.push(add(k.ell([0.95 * s, -3.1, 0.42], [0.58, 0.85, 0.5]), 0.12));
        if !cfg.fdm {
            for x in [-0.18, 0.18] {
                o.push(sub(k.cone([0.95 * s + x, -4.0, 0.6], [0.95 * s + x, -3.4, 0.95], 0.08, 0.08), 0.03));
            }
        }
    }
    o.extend(dog_head(cfg, &Local::new(k.p(0.3, -1.4, 2.4), rot(0.0, 0.0, 48.0), 1.0), false));
    o
}

/// The dog on the sled: curled up on the bundle, its nose on its tail, its head toward the open front of the shed.
fn sleeper(cfg: &Cfg) -> Vec<Op> {
    let k = Local::new(v(9.6, -9.0, SNOW + 6.3 + cfg.pick(0.0, 0.3)), rot(0.0, 0.0, 0.0), 1.0);
    // `deg` round the curl from -X toward the back
    let curl = |deg: f64| {
        let (s, c) = f64::to_radians(deg).sin_cos();
        [-2.6 * c, 1.25 * s, 0.9]
    };
    let mut o = vec![
        add(k.ell([0.0, 0.0, 0.3], [2.6, 1.5, 1.2]), 0.0),
        add(k.vine(&[215.0, 180.0, 140.0, 95.0, 50.0, 10.0].map(curl), &[1.25, 1.4, 1.35, 1.3, 1.4, 1.25]), 0.2),
        add(k.cone(curl(10.0), [-1.3, -1.7, 1.15], 1.25, 1.0), 0.3),
        // thigh, and a forepaw over the edge of the furs
        add(k.ell([2.3, -0.7, 0.7], [1.3, 1.2, 1.1]), 0.15),
        add(k.tube(&[[-2.6, -1.1, 0.5], [-2.9, -2.2, 0.2], [-2.8, -2.8, -0.4]], &[0.65, 0.55, 0.55]), 0.12),
    ];
    let h = Local::new(k.p(-1.3, -1.95, 1.2), k.r * rot(0.0, 0.0, 90.0), 0.95);
    o.extend(dog_head(cfg, &h, false));
    for s in [-1.0, 1.0] {
        // the lids closed over the eyes
        o.push(add(h.ell([0.5 * s, -0.95, 0.3], [cfg.pick(0.36, 0.44), cfg.pick(0.38, 0.46), 0.36]), 0.05));
        if !cfg.fdm {
            o.push(sub(h.tube(&[[0.25 * s, -1.28, 0.24], [0.55 * s, -1.33, 0.12], [0.82 * s, -1.12, 0.24]], &[0.09]), 0.03));
        }
    }
    o.push(add(k.tube(&[[2.7, -0.9, 0.5], [2.6, -2.3, 0.2], [1.2, -2.6, 0.1], [0.0, -2.5, 0.15]], &[0.75, 0.75, 0.7, 0.5]), 0.12));
    o
}
