//! Royal Capital (#209): Fountain Plaza (`capital_fountain`, #225).
//!
//! The plaza centerpiece, 2x2 squares, one print:
//!
//!     - a flagstone plaza plate with a ring of radial kerb setts round the basin and four stone
//!       benches (molded seats on solid end blocks) facing the fountain from the four sides;
//!     - a round lower basin (r 15.5 mm) with a molded rim and a coursed outer wall, its water
//!       surface carrying concentric ripple rings and a few splash rings;
//!     - a tiered column: a fluted pedestal with a middle bowl (45-degree underside), a shorter stem
//!       with an upper bowl; from each bowl lip eight streams of falling water drop to the tier below
//!       and land in splash collars;
//!     - on top, a statue of original design, the Lantern Bearer: a robed figure on a round plinth,
//!       one arm raised holding a lantern, the other resting on a shield with the royal star;
//!     - detail pass: two corner lamp posts, two corner planters with clipped shrubs, and pigeons on the
//!       basin rim and the paving.
//!
//! Frame: centerd on the plate, z up; everything inside 50.8 x 50.8 mm.
use crate::geom::{v, V3};
use crate::kits::capital::ripples;
use crate::kits::mountain::flag_joints;
use crate::kits::village::{arange, at, bx, cyl, cylinder, diff, hull, rod, sphere, union};
use crate::rng::Rng;
use crate::{Built, Cfg, Manifold, Result};
use std::f64::consts::PI;

const H: f64 = 25.4;
const ZG: f64 = 2.0;
/// lower basin outer / inner radius
const RB: f64 = 15.5;
/// basin rim top, lower water surface
const ZRIM: f64 = 7.2;
/// basin rim top, lower water surface
const ZW1: f64 = 5.8;
/// lower basin outer / inner radius
const RBI: f64 = 13.3;
/// middle bowl lip height, radius
const ZB2: f64 = 18.0;
/// middle bowl lip height, radius
const RB2: f64 = 7.6;
/// upper bowl lip height, radius
const ZB3: f64 = 26.0;
/// upper bowl lip height, radius
const RB3: f64 = 4.2;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let mut rng = Rng::new(225);
    let seg = cfg.seg(128);
    let plate = hull(&[bx(-H, H, -H, H, 0.0, ZG - 0.6), bx(-H + 0.6, H - 0.6, -H + 0.6, H - 0.6, ZG - 0.01, ZG)]);
    let plate = diff(
        &plate,
        &flag_joints(cfg, -H + 0.8, H - 0.8, -H + 0.8, H - 0.8, ZG, &mut rng, 6.0, &[cyl(0.0, 0.0, -1.0, RB + 3.4, 10.0, seg)]),
    );
    // kerb ring of radial setts round the basin
    let kerb = &cyl(0.0, 0.0, ZG - 0.1, RB + 3.0, 0.5, seg) - &cyl(0.0, 0.0, -1.0, RB - 0.5, 5.0, seg);
    let gw = cfg.pick(0.35, 0.55);
    let kj = arange(0.0, 360.0, 360.0 / 40.0)
        .into_iter()
        .map(|a| bx(RB, RB + 3.4, -gw / 2.0, gw / 2.0, ZG + 0.1, ZG + 1.0).rotate(0.0, 0.0, a))
        .collect::<Vec<_>>();
    let kerb = diff(&kerb, &kj);
    // lower basin: coursed wall, molded rim, water
    let wall = cyl(0.0, 0.0, ZG - 0.01, RB, ZRIM - ZG - 0.8, seg);
    let plinth = cylinder(1.0, RB + 0.8, RB, seg).translate(0.0, 0.0, ZG - 0.01);
    let rb = cfg.pick(0.8, 1.2);
    let rim = &cyl(0.0, 0.0, ZRIM - rb - 0.01, RB + 0.6, rb, seg)
        + &cylinder(0.6, RB, RB + 0.6, seg).translate(0.0, 0.0, ZRIM - rb - 0.6);
    let basin = &union(&[wall, plinth, rim]) - &cyl(0.0, 0.0, ZW1, RBI, 10.0, seg);
    let jw = cfg.pick(0.35, 0.55);
    let mut joints = vec![&cyl(0.0, 0.0, ZG + 2.6, RB + 1.0, jw, seg) - &cyl(0.0, 0.0, 0.0, RB - 0.3, 10.0, seg)];
    for (i, z0) in [ZG + 1.0, ZG + 2.6 + jw].into_iter().enumerate() {
        for a in arange(0.0, 360.0, 20.0).into_iter().map(|x| x + (if i != 0 { 10.0 } else { 0.0 })) {
            joints.push(bx(RB - 0.3, RB + 1.0, -jw / 2.0, jw / 2.0, z0, z0 + 1.6).rotate(0.0, 0.0, a));
        }
    }
    let basin = diff(&basin, &joints);
    // pedestal with flutes, middle bowl, stem, upper bowl
    let mut ped = &cyl(0.0, 0.0, ZW1 - 0.01, 2.2, ZB2 - ZW1, seg) + &cylinder(1.2, 3.2, 2.2, seg).translate(0.0, 0.0, ZW1 - 0.01);
    if !cfg.fdm {
        ped = diff(
            &ped,
            &arange(0.0, 360.0, 45.0)
                .into_iter()
                .map(|x| x.to_radians())
                .map(|a| cyl(2.25 * a.cos(), 2.25 * a.sin(), ZW1 + 1.6, 0.35, ZB2 - ZW1 - 7.0, 12))
                .collect::<Vec<_>>(),
        );
    }
    let b2 = bowl(ZB2, RB2, ZB2 - 0.8, seg);
    let stem = cyl(0.0, 0.0, ZB2 - 1.0, 1.4, ZB3 - ZB2, seg);
    let b3 = bowl(ZB3, RB3, ZB3 - 0.8, seg);
    let sheets = vec![water_sheet(cfg, RB2, ZB2 - 1.0, ZW1, 8), water_sheet(cfg, RB3, ZB3 - 1.0, ZB2 - 0.8, 8)];
    let top = statue(cfg, ZB3 - 0.8);
    let m = union(&[vec![plate, kerb, basin, ped, b2, stem, b3, top], sheets].concat());
    let m = union(
        &[
            vec![m],
            [-1.0, 1.0].into_iter().map(|s| bench(0.0, s * 20.5, true)).collect::<Vec<_>>(),
            [-1.0, 1.0].into_iter().map(|s| bench(s * 20.5, 0.0, false)).collect::<Vec<_>>(),
        ]
        .concat(),
    );
    // detail pass: corner lamp posts and planters, pigeons on the basin rim and the paving
    let zr = ZRIM - 0.02;
    let mut birds = [[-118.0_f64, 90.0], [-62.0, 160.0], [40.0, -80.0]]
        .into_iter()
        .map(|[a, d_]| pigeon(cfg, 14.6 * a.to_radians().cos(), 14.6 * a.to_radians().sin(), zr, a + d_))
        .collect::<Vec<_>>();
    birds.extend([pigeon(cfg, -9.5, -21.6, ZG - 0.02, 20.0), pigeon(cfg, 12.0, 20.0, ZG - 0.02, 200.0)]);
    let m = union(
        &[
            vec![
                m,
                lamp_post(cfg, -21.0, -21.0),
                lamp_post(cfg, 21.0, 21.0),
                planter(cfg, 21.0, -21.0, &mut rng),
                planter(cfg, -21.0, 21.0, &mut rng),
            ],
            birds,
        ]
        .concat(),
    );
    // ripples on the three water surfaces
    let splash = [[-6.0, -10.0], [10.5, 3.0], [-3.0, 11.0]].into_iter().map(|[x, y]| [x, y, 0.8]).collect::<Vec<_>>();
    let m = diff(
        &m,
        &[
            ripples(cfg, 0.0, 0.0, ZW1, RB2 + 2.4, RBI, None, &splash),
            ripples(cfg, 0.0, 0.0, ZB2 - 0.8, RB3 + 2.2, RB2 - 1.0, Some(cfg.pick(1.3, 2.2)), &[]),
        ],
    );
    Ok(Built { pieces: vec![("plaza", m)], info: Vec::new() })
}

/// Bowl with a 45-degree underside down to a stem of radius r_stem, a rim band and water.
fn bowl(z_lip: f64, r: f64, z_water: f64, seg: usize) -> Manifold {
    let depth = r - 1.6;
    let body = cylinder(depth, 1.6, r, seg).translate(0.0, 0.0, z_lip - 1.0 - depth);
    let rim = cyl(0.0, 0.0, z_lip - 1.0, r + 0.4, 1.0, seg);
    let inside = cyl(0.0, 0.0, z_water, r - 1.0, 5.0, seg);
    &union(&[body, rim]) - &inside
}

/// Streams of falling water spilling from a bowl lip (r_top) to the tier below: n round
/// streams hanging just outside the rim, a little flattened, each landing in a splash collar.
fn water_sheet(cfg: &Cfg, r_top: f64, z_top: f64, z_bot: f64, n: i64) -> Manifold {
    let rs = cfg.pick(0.6, 0.8);
    // stream axis: overlaps the rim band above
    let rc = r_top + 0.4 + rs * 0.6;
    let mut out: Vec<Manifold> = Vec::new();
    for i in 0..n {
        let a = (360.0 * (i as f64 + 0.5) / n as f64).to_radians();
        let (x, y) = (rc * a.cos(), rc * a.sin());
        let st = cylinder(z_top - z_bot + 0.6, rs, rs, 24).scale(1.0, 1.0, 1.0).translate(x, y, z_bot - 0.01);
        let foot = cylinder(0.7, rs + 0.8, rs, 24).translate(x, y, z_bot - 0.01);
        let lip = hull(&[
            cyl(x, y, z_top - 0.4, rs, 0.01, 24),
            cyl(x * (r_top - 0.4) / rc, y * (r_top - 0.4) / rc, z_top + 0.5, rs, 0.01, 24),
        ]);
        out.extend([st, foot, lip]);
    }
    union(&out)
}

/// The Lantern Bearer (original design), standing on a round plinth at z0, facing -Y.
fn statue(cfg: &Cfg, z0: f64) -> Manifold {
    let seg = cfg.seg(48);
    let parts = vec![cyl(0.0, 0.0, z0 - 0.01, 2.6, 1.0, seg), cylinder(0.6, 2.6, 2.2, seg).translate(0.0, 0.0, z0 + 0.99)];
    let zf = z0 + 1.6;
    let robe = cylinder(6.2, 2.1, 1.25, seg).translate(0.0, 0.0, zf - 0.01);
    let fr = cfg.pick(0.45, 0.6);
    let hem_folds = [200.0_f64, 240.0, 280.0, 320.0, 0.0, 40.0, 80.0, 120.0, 160.0]
        .map(f64::to_radians)
        .into_iter()
        .map(|a| rod(v(1.95 * a.cos(), 1.95 * a.sin(), zf), v(1.05 * a.cos(), 1.05 * a.sin(), zf + 6.0), fr, 12))
        .collect::<Vec<_>>();
    let torso = sphere(1.0, seg).scale(1.25, 0.95, 1.9).translate(0.0, 0.0, zf + 7.0);
    let belt = cyl(0.0, 0.0, zf + 6.0, 1.3, 0.6, seg);
    let head = sphere(1.05, seg).translate(0.0, -0.1, zf + 9.7);
    let hood =
        &sphere(1.2, seg).scale(1.0, 1.0, 1.1).translate(0.0, 0.25, zf + 9.85) - &bx(-3.0, 3.0, -3.0, -0.2, zf + 8.0, zf + 12.0);
    let neck = cyl(0.0, 0.0, zf + 8.2, 0.6, 0.9, 16);
    // raised right arm (character's right = -X) with a lantern
    let ra = cfg.r_haft(0.5);
    let sh_r = [-1.1, 0.0, zf + 8.2];
    let el_r = [-2.0, -0.3, zf + 10.2];
    let hd_r = [-2.1, -0.4, zf + 12.6];
    let arm_r = union(&[
        rod(V3(sh_r), V3(el_r), ra + 0.05, cfg.seg(24)),
        rod(V3(el_r), V3(hd_r), ra, cfg.seg(24)),
        at(&sphere(ra + 0.15, 16), V3(el_r)),
        at(&sphere(ra + 0.2, 16), V3(hd_r)),
    ]);
    let [lx, ly, lz] = hd_r;
    let lantern = union(&[
        cyl(lx, ly, lz + 0.4, 0.9, 0.4, 16),
        bx(lx - 0.75, lx + 0.75, ly - 0.75, ly + 0.75, lz + 0.8, lz + 2.6),
        cylinder(0.9, 1.0, 0.2, 16).translate(lx, ly, lz + 2.6),
        sphere(cfg.pick(0.5, 0.6), 12).translate(lx, ly, lz + 3.6),
    ]);
    let panes = vec![
        bx(lx - 0.45, lx + 0.45, ly - 1.0, ly - 0.55, lz + 1.1, lz + 2.3),
        bx(lx - 1.0, lx - 0.55, ly - 0.45, ly + 0.45, lz + 1.1, lz + 2.3),
    ];
    let lantern = diff(&lantern, &(if !cfg.fdm { panes } else { Vec::new() }));
    // left arm down to a shield resting against the robe
    let sh_l = [1.1, 0.0, zf + 8.2];
    let hd_l = [1.9, -0.6, zf + 5.2];
    let arm_l = union(&[rod(V3(sh_l), V3(hd_l), ra + 0.05, cfg.seg(24)), at(&sphere(ra + 0.2, 16), V3(hd_l))]);
    let (sx, sz) = (2.15, zf + 3.6);
    let shield =
        cylinder(cfg.pick(0.6, 1.0), 1.9, 1.9, seg).rotate(0.0, 90.0, 0.0).scale(1.0, 1.0, 1.25).translate(sx - 0.2, -0.3, sz);
    let mut star: Vec<Manifold> = Vec::new();
    for i in 0..5 {
        let a = PI / 2.0 + i as f64 * 2.0 * PI / 5.0;
        star.push(rod(v(sx + 0.35, -0.3, sz), v(sx + 0.35, -0.3 + 1.1 * a.cos(), sz + 1.3 * a.sin()), 0.3, 8));
    }
    union(&[parts, vec![robe, torso, belt, head, hood, neck, arm_r, lantern, arm_l, shield], hem_folds, star].concat())
}

/// Stone bench: two solid end blocks and a molded seat slab (0.5 mm nosing).
fn bench(cx: f64, cy: f64, along_x: bool) -> Manifold {
    let (l, wd) = (12.0, 3.6);
    let mut parts: Vec<Manifold> = Vec::new();
    for s in [-1.0, 1.0] {
        let a = s * (l / 2.0 - 1.4);
        parts.push(bx(a - 0.9, a + 0.9, -wd / 2.0 + 0.4, wd / 2.0 - 0.4, ZG - 0.01, ZG + 3.2));
    }
    parts.push(bx(-l / 2.0, l / 2.0, -wd / 2.0, wd / 2.0, ZG + 3.2, ZG + 4.4));
    parts.push(bx(-l / 2.0 + 0.4, l / 2.0 - 0.4, -wd / 2.0 + 0.4, wd / 2.0 - 0.4, ZG + 3.0, ZG + 3.21));
    let mut m = union(&parts);
    if !along_x {
        m = m.rotate(0.0, 0.0, 90.0);
    }
    m.translate(cx, cy, 0.0)
}

/// A pigeon standing at z facing +X before rotation: body, raised head, beak and a wedge tail.
fn pigeon(cfg: &Cfg, x: f64, y: f64, z: f64, ang: f64) -> Manifold {
    let body = sphere(1.0, 16).scale(0.95, 0.6, 0.6).translate(0.0, 0.0, 0.6);
    let head = sphere(cfg.pick(0.38, 0.5), 12).translate(0.85, 0.0, 1.15);
    let beak = hull(&[
        sphere(cfg.pick(0.25, 0.4), 8).translate(0.95, 0.0, 1.1),
        sphere(cfg.pick(0.18, 0.35), 6).translate(1.3, 0.0, 1.05),
    ]);
    let tw = cfg.pick(0.5, 1.0);
    let tail = hull(&[bx(-0.6, -0.5, -0.35, 0.35, 0.5, 0.5 + tw), bx(-1.5, -1.45, -0.5, 0.5, 0.65, 0.65 + tw)]);
    let legs = vec![cyl(0.0, 0.0, -0.05, cfg.pick(0.35, 0.5), 0.4, 8)];
    // FDM birds a size up
    let k = cfg.pick(1.0, 1.25);
    union(&[vec![body, head, beak, tail], legs].concat()).scale(k, k, k).rotate(0.0, 0.0, ang).translate(x, y, z)
}

/// Corner lamp post: a molded stone footing, a tapered iron post with two collars, a scroll bracket
/// ring and a four-paned lantern with a cap and finial on top.
fn lamp_post(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let seg = cfg.seg(32);
    let mut parts = vec![
        bx(x - 1.5, x + 1.5, y - 1.5, y + 1.5, ZG - 0.01, ZG + 1.4),
        hull(&[
            bx(x - 1.5, x + 1.5, y - 1.5, y + 1.5, ZG + 1.39, ZG + 1.4),
            bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, ZG + 2.1, ZG + 2.11),
        ]),
    ];
    let zt = ZG + 19.0;
    parts.push(cylinder(zt - ZG - 2.0, 0.75, cfg.pick(0.5, 0.6), seg).translate(x, y, ZG + 2.0));
    for z in [ZG + 3.2, ZG + 12.0, zt - 0.4] {
        parts.push(cyl(x, y, z, 0.95, cfg.pick(0.6, 1.1), seg));
    }
    let lz = zt + 0.1;
    let mut lan = bx(x - 1.0, x + 1.0, y - 1.0, y + 1.0, lz, lz + 2.6);
    // recessed panes on all four sides
    if !cfg.fdm {
        lan = diff(
            &lan,
            &[
                bx(x - 0.45, x + 0.45, y - 1.1, y - 0.75, lz + 0.4, lz + 2.2),
                bx(x - 0.45, x + 0.45, y + 0.75, y + 1.1, lz + 0.4, lz + 2.2),
                bx(x - 1.1, x - 0.75, y - 0.45, y + 0.45, lz + 0.4, lz + 2.2),
                bx(x + 0.75, x + 1.1, y - 0.45, y + 0.45, lz + 0.4, lz + 2.2),
            ],
        );
    }
    let ct = cfg.pick(0.7, 1.1);
    parts.extend([
        lan,
        hull(&[
            bx(x - 1.35, x + 1.35, y - 1.35, y + 1.35, lz + 2.55, lz + 2.55 + ct),
            bx(x - 0.2, x + 0.2, y - 0.2, y + 0.2, lz + 4.0, lz + 4.05),
        ]),
        sphere(cfg.pick(0.45, 0.6), 12).translate(x, y, lz + 4.3),
        hull(&[cyl(x, y, lz - 1.0, 0.7, 0.05, 16), bx(x - 1.15, x + 1.15, y - 1.15, y + 1.15, lz, lz + 0.05)]),
    ]);
    union(&parts)
}

/// Round stone planter on a footing with a molded lip, earth and a clipped shrub of clustered domes.
fn planter(cfg: &Cfg, x: f64, y: f64, rng: &mut Rng) -> Manifold {
    let seg = cfg.seg(48);
    let w = cfg.pick(0.8, 1.1);
    let pot = cylinder(3.6, 2.2, 2.7, seg).translate(x, y, ZG + 0.6);
    let pot =
        union(&[cyl(x, y, ZG - 0.01, 2.5, cfg.pick(0.7, 1.1), seg), pot, cyl(x, y, ZG + 3.6, 3.0, cfg.pick(0.8, 1.2), seg)]);
    let pot = &pot - &cyl(x, y, ZG + 3.4, 3.0 - w, 3.0, seg);
    let mut parts = vec![pot, cyl(x, y, ZG + 3.3, 3.0 - w + 0.05, 0.6, seg)];
    for _ in 0..9 {
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(0.0, 1.3);
        let z = ZG + 4.6 + rng.uniform(0.0, 2.6);
        parts.push(sphere(1.0, 20).scale(1.3, 1.3, 1.1).translate(x + r * a.cos(), y + r * a.sin(), z));
    }
    parts.push(sphere(1.5, 20).translate(x, y, ZG + 6.8));
    union(&parts)
}
