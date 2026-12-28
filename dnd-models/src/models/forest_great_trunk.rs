//! Great Tree Trunk (2x2). Pieces: base, section, crown.
use crate::geom::{v, M3, V3};
use crate::kits::forest::{collar, knot, small_toadstool, socket_cut, spigot};
use crate::kits::village::{bx, chain, cone, cyl_y, diff, hull, sphere, union, G};
use crate::kits::village_organic::{bark_trunk, buttress_roots, leaf_plate};
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

/// trunk radius (bark ridges stand 0.4 mm proud of it)
const RT: f64 = 9.0;
/// moss plate height (top surface)
const PH: f64 = 2.0;
/// base trunk top joint
const Z_BASE: f64 = 38.0;
const TREAD_W: f64 = 6.4;
const TR_IN: f64 = 8.2;
const TR_OUT: f64 = 16.0;
const STEP_RISE: f64 = 3.6;
/// angle of the lowest tread of every module (degrees, about the trunk axis)
const STEP_A0: f64 = -144.0;
const STEP_DA: f64 = 36.0;
/// trunk module height
const SEC: f64 = 36.0;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(315);
    let h = G - 0.2;
    // base: plate, flared foot, roots, one module of stair from the ground
    let r_foot = |z: f64| -> f64 { RT + 5.0 * (-(z - PH) / 4.0).exp() };
    let foot = bark_trunk(cfg, 0.0, 0.0, PH - 0.3, Z_BASE, &r_foot, &mut rng, 16, Some([PH + 0.5, Z_BASE - 3.4]));
    let roots_ = buttress_roots(cfg, 0.0, 0.0, RT + 2.0, &[10.0, 70.0, 130.0, 192.0, 300.0], &mut rng, 9.0, 10.5, 2.0);
    let knots = [[20.0, 40.0], [27.0, 250.0], [15.0, 160.0]]
        .into_iter()
        .map(|[z, a]| knot(cfg, 0.0, 0.0, z, a, &mut rng, RT))
        .collect::<Vec<_>>();
    let steps = stair(cfg, 0.0, 0.0, PH, &mut rng, PH - 0.2);
    // two flat stepping stones lead to the lowest tread
    let a0 = STEP_A0.to_radians();
    let stones = [[18.5, 0.0, 0.0, 2.2], [22.0, 1.5, -1.0, 1.8]]
        .into_iter()
        .map(|[r, dx, dy, rs]| cone(r * a0.cos() + dx, r * a0.sin() + dy, PH - 0.4, rs, rs - 0.5, 1.1, cfg.seg(20)))
        .collect::<Vec<_>>();
    let shrooms = vec![
        small_toadstool(cfg, 18.5, -19.0, PH - 0.2, 3.2, 2.0),
        small_toadstool(cfg, 20.6, -16.4, PH - 0.2, 2.0, 1.3),
        small_toadstool(cfg, -20.0, 19.5, PH - 0.2, 2.8, 1.8),
        small_toadstool(cfg, 19.0, 20.0, PH - 0.2, 2.4, 1.5),
        small_toadstool(cfg, -21.0, -2.0, PH - 0.2, 2.2, 1.4),
    ];
    let rocks = [[21.0, 4.0, 20.0], [-6.0, 21.5, 70.0], [-21.5, -14.0, 140.0]]
        .into_iter()
        .map(|[x, y, a]| sphere(1.0, cfg.seg(20)).scale(2.6, 2.0, 1.4).rotate(0.0, 0.0, a).translate(x, y, PH))
        .collect::<Vec<_>>();
    let plate =
        tree_plate(cfg, h, &mut rng, &[[0.0, 0.0, 21.0], [21.0, 4.0, 3.0], [-6.0, 21.5, 3.0], [-21.5, -14.0, 3.0]], 40.0, 26.0);
    let base = &union(
        &[
            vec![plate, foot, roots_, steps, collar(cfg, 0.0, 0.0, Z_BASE), spigot(cfg, 0.0, 0.0, Z_BASE)],
            knots,
            stones,
            shrooms,
            rocks,
        ]
        .concat(),
    ) ^ &bx(-h, h, -h, h, -1.0, 300.0);
    // section: one stackable module, socket below and spigot above
    let zb = Z_BASE;
    let sec = union(&[trunk_module(cfg, 0.0, 0.0, zb, &mut rng), stair(cfg, 0.0, 0.0, zb, &mut rng, zb)]);
    let sec = &diff(&sec, &[socket_cut(cfg, 0.0, 0.0, zb)]) ^ &bx(-h, h, -h, h, zb, 400.0);
    // crown: socket below, tapering trunk splitting into five leafy limbs
    let zc = zb + SEC;
    let r_crown = |z: f64| -> f64 { RT - 3.4 * ((z - zc - 3.0) / 12.0).max(0.0).min(1.0) };
    let stub = bark_trunk(cfg, 0.0, 0.0, zc, zc + 16.0, &r_crown, &mut rng, 12, Some([zc + 0.6, zc + 12.0]));
    let (mut limbs, mut foliage_) = (Vec::new(), Vec::new());
    for k in 0..5 {
        let a = (30.0 + 72.0 * k as f64 + rng.uniform(-8.0, 8.0)).to_radians();
        let l = rng.uniform(13.0, 15.0);
        let zt = zc + rng.uniform(25.0, 29.0);
        let p0 = [0.8 * a.cos(), 0.8 * a.sin(), zc + 11.0];
        let p1 = [0.55 * l * a.cos(), 0.55 * l * a.sin(), zc + 18.0];
        let p2 = [l * a.cos(), l * a.sin(), zt];
        limbs.push(chain(&[V3(p0), V3(p1), V3(p2)], &[3.0, 2.1, 1.5], cfg.seg(24)));
        foliage_.push(foliage(cfg, p2, &mut rng, 6.5));
    }
    let leader = chain(&[v(0.0, 0.0, zc + 14.0), v(0.6, -0.4, zc + 24.0), v(0.0, 0.0, zc + 31.0)], &[3.0, 2.0, 1.4], cfg.seg(24));
    foliage_.push(foliage(cfg, [0.0, 0.0, zc + 31.5], &mut rng, 7.0));
    let crown = &diff(&union(&[vec![stub, leader], limbs, foliage_].concat()), &[socket_cut(cfg, 0.0, 0.0, zc)])
        ^ &bx(-h, h, -h, h, zc, 400.0);
    Ok(Built { pieces: vec![("base", base), ("section", sec), ("crown", crown)], info: Vec::new() })
}

/// Stair tread with its top at zt, at angle ang (degrees) round the trunk axis (x, y): a plank slab
/// from inside the bark out to TR_OUT on a bracket whose underside rises at 46 degrees to the trunk.
fn tread(cfg: &Cfg, x: f64, y: f64, zt: f64, ang: f64, rng: &mut Rng) -> Manifold {
    let t = cfg.pick(1.4, 1.6);
    let hw = TREAD_W / 2.0;
    let slab = bx(TR_IN, TR_OUT, -hw, hw, zt - t, zt);
    let root = bx(TR_IN, TR_IN + 0.5, -hw * 0.8, hw * 0.8, zt - t - 7.6, zt - t);
    let nose = cyl_y(TR_OUT - 0.4, zt - t / 2.0, t / 2.0, -hw, hw, cfg.seg(16));
    let m = union(&[hull(&[slab, root]), nose]);
    m.rotate(0.0, 0.0, ang + rng.uniform(-2.0, 2.0)).translate(x, y, 0.0)
}

/// One module of spiral stair round the trunk axis (x, y) whose module starts at zb: ten treads,
/// tops at zb + 1.8 + 3.6 k, angles STEP_A0 + 36 k. Clipped below z_clip.
fn stair(cfg: &Cfg, x: f64, y: f64, zb: f64, rng: &mut Rng, z_clip: f64) -> Manifold {
    let treads = (0..10)
        .map(|k| tread(cfg, x, y, zb + STEP_RISE * (k as f64 + 0.5), STEP_A0 + STEP_DA * k as f64, rng))
        .collect::<Vec<_>>();
    &union(&treads) ^ &bx(x - 30.0, x + 30.0, y - 30.0, y + 30.0, z_clip, zb + SEC + 20.0)
}

/// Square moss plate of half-width h (vkit_terrain.moss_plate).
fn tree_plate(cfg: &Cfg, h: f64, rng: &mut Rng, keep_out: &[[f64; 3]], n_tuft: f64, n_leaf: f64) -> Manifold {
    moss_plate(cfg, h, h, rng, keep_out, &[], n_tuft, n_leaf, [400.0, 400.0], 2.2, 1.6, [1.6, 0.8])
}

/// Constant-radius barked trunk from zb to zb + SEC with knots, the joint collar and (top) the
/// spigot.
fn trunk_module(cfg: &Cfg, x: f64, y: f64, zb: f64, rng: &mut Rng) -> Manifold {
    let body = bark_trunk(cfg, x, y, zb, zb + SEC, &(|_: f64| RT), rng, 14, Some([zb + 0.6, zb + SEC - 3.4]));
    let knots = [rng.uniform(0.0, 360.0), rng.uniform(0.0, 360.0), rng.uniform(0.0, 360.0)]
        .into_iter()
        .map(|a| {
            let z_a = zb + rng.uniform(6.0, SEC - 8.0);
            knot(cfg, x, y, z_a, a, rng, RT)
        })
        .collect::<Vec<_>>();
    let mut parts = [vec![body, collar(cfg, x, y, zb + SEC)], knots].concat();
    parts.push(spigot(cfg, x, y, zb + SEC));
    union(&parts)
}

/// Frame (length, width, normal) for a leaf pointing at azimuth a, tilted up by el degrees.
fn tree_frame(a_deg: f64, el_deg: f64) -> M3 {
    let (a, e) = (a_deg.to_radians(), el_deg.to_radians());
    let d = v(e.cos() * a.cos(), e.cos() * a.sin(), e.sin());
    let u = v(-a.sin(), a.cos(), 0.0);
    M3([d, u, d.cross(u)])
}

/// Leaf cluster round point p: a core of overlapping flattened lobes (undersides tucked in at 45
/// degrees by a cone) studded with leaves.
fn foliage(cfg: &Cfg, p: [f64; 3], rng: &mut Rng, r: f64) -> Manifold {
    let [x, y, z] = p;
    let mut lobes = vec![sphere(r * 0.7, cfg.seg(28)).scale(1.0, 1.0, 0.8).translate(x, y, z + 1.0)];
    for k in 0..5 {
        let a = 2.0 * PI * k as f64 / 5.0 + rng.uniform(-0.3, 0.3);
        let d = r * 0.42;
        lobes.push(sphere(r * 0.45, cfg.seg(24)).scale(1.0, 1.0, 0.75).translate(
            x + d * a.cos(),
            y + d * a.sin(),
            z + rng.uniform(-0.6, 1.2),
        ));
    }
    let under = cone(x, y, z - r * 0.55, 1.0, r * 0.6, r * 0.55, cfg.seg(24));
    let mut leaves: Vec<Manifold> = Vec::new();
    for _ in 0..14 {
        let a = rng.uniform(0.0, 360.0);
        let el = rng.uniform(-10.0, 60.0);
        let (ca, sa) = (a.to_radians().cos(), a.to_radians().sin());
        let (ce, se) = (el.to_radians().cos(), el.to_radians().sin());
        let q = [x + r * 0.78 * ce * ca, y + r * 0.78 * ce * sa, z + 0.6 + r * 0.55 * se];
        leaves.push(leaf_plate(cfg, tree_frame(a, el), V3(q), 1.9, 1.0, cfg.pick(1.0, 1.3)));
    }
    union(&[lobes, vec![under], leaves].concat())
}
