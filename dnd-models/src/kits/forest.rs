//! Parts shared by the Forest Village.
use crate::geom::{linspace, v, M3, V3};
use crate::kits::village::{
    arange, at, bx, chain, cone, cyl, cyl_y, diff, hull, prism, revolve, rod, section, sphere, union, CLEAR,
};
use crate::kits::village_organic::leaf;
use crate::kits::village_terrain::moss_plate;
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// plate half-width (2x2)
pub const HP: f64 = 25.2;
pub const PH: f64 = 2.0;
pub const HEDGE_H: f64 = 24.0;
pub const HEDGE_HY: f64 = 6.0;
/// plate half-width
pub const SMALL_HP: f64 = 12.5;
/// trunk radius (bark ridges stand 0.4 mm proud of it)
pub const RT: f64 = 9.0;
/// joint spigot radius
pub const RJ: f64 = 5.0;
/// joint spigot height
pub const HJ: f64 = 3.0;

/// Hanging lantern from the hanging point lz (code block of forest_small.ranger_lookout): cord, body
/// cylinder, top cone and a bottom cone narrowing downwards.
pub fn lantern(cfg: &Cfg, x: f64, y: f64, lz: f64, r: f64, h: f64, cord: f64) -> Manifold {
    union(&[
        rod(v(x, y, lz), v(x, y, lz - cord), cfg.r_haft(0.4), cfg.seg(24)),
        cyl(x, y, lz - cord - h, r, h, cfg.seg(16)),
        cone(x, y, lz - cord - 0.1, r, 0.45, 0.9, cfg.seg(16)),
        cone(x, y, lz - cord - h - 0.6, 0.45, r, 0.65, cfg.seg(16)),
    ])
}

pub fn sack(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let body = sphere(1.0, cfg.seg(24)).scale(2.0, 1.5, 1.25).translate(x, y, z + 1.0);
    let neck = cyl(x, y, z + 1.9, cfg.r_haft(0.7), 1.2, cfg.seg(16));
    let knot = sphere(0.95, cfg.seg(16)).translate(x, y, z + 3.2);
    union(&[body, neck, knot])
}

/// Rounded field stone: hull of a few squashed spheres jittered about the box rx x ry x h.
pub fn rock(cfg: &Cfg, x: f64, y: f64, z: f64, rx: f64, ry: f64, h: f64, rng: &mut Rng, yaw: f64) -> Manifold {
    let s = cfg.seg(16);
    let mut blobs: Vec<Manifold> = Vec::new();
    for _ in 0..5 {
        let (cx, cy) = (rng.uniform(-0.35, 0.35) * rx, rng.uniform(-0.35, 0.35) * ry);
        let cz = rng.uniform(0.3, 0.6) * h;
        blobs.push(sphere(1.0, s).scale(rx * 0.65, ry * 0.65, h * 0.5).translate(cx, cy, cz));
    }
    let r = &hull(&blobs) ^ &bx(-2.0 * rx, 2.0 * rx, -2.0 * ry, 2.0 * ry, 0.0, 2.0 * h);
    r.rotate(0.0, 0.0, yaw).translate(x, y, z)
}

/// Small mushroom: the cap underside rises at 45 degrees from the stalk to the rim.
pub fn toadstool(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, rc: f64) -> Manifold {
    let rs = cfg.r_haft((rc * 0.35).max(0.5));
    let rc = rc.max(rs + 0.6);
    let rim = h + (rc - rs);
    let prof = vec![
        [0.0, -0.3],
        [rs * 1.15, -0.3],
        [rs, h * 0.5],
        [rs, h],
        [rc, rim],
        [rc, rim + 0.5],
        [rc * 0.8, rim + rc * 0.45],
        [rc * 0.4, rim + rc * 0.68],
        [0.0, rim + rc * 0.72],
    ];
    revolve(&section(&prof), cfg.seg(24)).translate(x, y, z)
}

/// 2x2 moss plate (vkit_terrain.moss_plate) keeping clear of keep_out discs [(x, y, r)].
pub fn glade_plate(cfg: &Cfg, rng: &mut Rng, keep_out: &[[f64; 3]]) -> Manifold {
    moss_plate(cfg, HP, HP, rng, keep_out, &[], 34.0, 22.0, [300.0, 300.0], 2.2, 1.8, [1.7, 0.85])
}

/// Small mushroom standing at z: stalk radius rs, cap radius rc whose underside rises at 45 degrees
/// from the stalk to the rim (prints without supports), domed on top.
pub fn small_toadstool(cfg: &Cfg, x: f64, y: f64, z: f64, h: f64, rc: f64) -> Manifold {
    let rs = cfg.r_haft((rc * 0.35).max(0.5));
    let rc = rc.max(rs + 0.6);
    let rim = h + (rc - rs);
    let prof = vec![
        [0.0, -0.3],
        [rs * 1.15, -0.3],
        [rs, h * 0.5],
        [rs, h],
        [rc, rim],
        [rc, rim + 0.5],
        [rc * 0.8, rim + rc * 0.45],
        [rc * 0.4, rim + rc * 0.68],
        [0.0, rim + rc * 0.72],
    ];
    revolve(&section(&prof), cfg.seg(24)).translate(x, y, z)
}

/// Moss plate of half-sizes hx, hy (vkit_terrain.moss_plate), kept off the discs and boxes given.
pub fn crafts_plate(
    cfg: &Cfg,
    hx: f64,
    hy: f64,
    rng: &mut Rng,
    keep_out: &[[f64; 3]],
    keep_box: &[[f64; 4]],
    n_tuft: f64,
    n_leaf: f64,
) -> Manifold {
    moss_plate(cfg, hx, hy, rng, keep_out, keep_box, n_tuft, n_leaf, [600.0, 600.0], 2.2, 1.8, [1.7, 0.85])
}

/// Leaf frame on a roof slope running up along sdir, across u: pitched lift_deg so the down-slope tip
/// of each leaf stands proud of the one below (overlapping shingles).
pub fn shingle_frame(sdir: V3, u: [f64; 3], lift_deg: f64) -> (M3, V3) {
    let sdir = sdir / sdir.len();
    let u = V3(u);
    let n = u.cross(sdir);
    let n = if n[2] > 0.0 { n } else { -n };
    let a = lift_deg.to_radians();
    let s2 = sdir * a.cos() + n * a.sin();
    let n2 = n * a.cos() - sdir * a.sin();
    (M3([s2, u, n2]), n)
}

/// Envelope half-width at height h above the plate.
pub fn env_w(h: f64) -> f64 {
    if h < 8.0 {
        6.0 + h / 8.0
    } else {
        7.0 - 5.0 * (h - 8.0) / 16.0
    }
}

/// Hedge body between x0 and x1 centerd on y = 0: lumps on a grid cut to a never-overhanging envelope,
/// leafy front and back faces and pleached stems at the foot. Ends are cut flat by the box.
pub fn hedge(cfg: &Cfg, x0: f64, x1: f64, rng: &mut Rng, flush: [bool; 2]) -> Manifold {
    let sg = cfg.seg(20);
    let mut lumps: Vec<Manifold> = Vec::new();
    for x in arange(x0, x1 + 0.01, 4.0) {
        for (z, ys, [ra, rb]) in [
            (PH + 6.0, vec![-3.0, 0.0, 3.0], [3.6, 4.4]),
            (PH + 13.0, vec![-3.0, 0.0, 3.0], [3.0, 3.6]),
            (PH + 19.5, vec![0.0], [4.0, 4.8]),
        ] {
            for y in ys.iter().copied() {
                lumps.push(sphere(rng.uniform(ra, rb), sg).translate(x, y, z));
            }
        }
    }
    let core = prism(
        &[
            [-5.4, PH - 0.3],
            [5.4, PH - 0.3],
            [5.4, PH],
            [6.4, PH + 8.0],
            [1.4, PH + HEDGE_H],
            [-1.4, PH + HEDGE_H],
            [-6.4, PH + 8.0],
            [-5.4, PH],
        ],
        x0 - 1.0,
        x1 + 1.0,
    );
    let env = prism(
        &[
            [-HEDGE_HY, PH - 0.3],
            [HEDGE_HY, PH - 0.3],
            [HEDGE_HY, PH],
            [HEDGE_HY + 1.0, PH + 8.0],
            [2.0, PH + HEDGE_H],
            [-2.0, PH + HEDGE_H],
            [-HEDGE_HY - 1.0, PH + 8.0],
            [-HEDGE_HY, PH],
        ],
        x0 - 1.0,
        x1 + 1.0,
    );
    let body =
        &(&union(&[lumps, vec![core]].concat()) ^ &env) ^ &bx(x0, x1, -HEDGE_HY - 1.0, HEDGE_HY + 1.0, PH - 0.3, PH + HEDGE_H);
    let mut parts = vec![body];
    // surface leaves, about 1 per 9 mm^2 on the front and back faces
    let xa = x0 + (if flush[0] { 4.2 } else { 0.5 });
    let xb = x1 - (if flush[1] { 4.2 } else { 0.5 });
    let n = ((x1 - x0) * 20.0 / 9.0) as i64;
    for sgn in [-1.0, 1.0] {
        for _ in 0..n {
            let x = rng.uniform(xa, xb);
            let h = rng.uniform(1.5, 21.0);
            let y = sgn * (env_w(h) - 0.4);
            let yaw = 90.0 * sgn + rng.uniform(-70.0, 70.0);
            parts.push(leaf(cfg, v(x, y, PH + h), yaw, rng.uniform(25.0, 40.0), rng.uniform(1.8, 2.4)));
        }
    }
    let mut parts = vec![&union(&parts) ^ &bx(x0, x1, -12.0, 12.0, PH - 0.3, PH + HEDGE_H + 3.0)];
    // pleached stems every 12 mm at the foot, front and back
    for x in arange(x0 + 6.0, x1 - 4.0, 12.0) {
        for sgn in [-1.0, 1.0] {
            parts.push(chain(
                &[v(x, sgn * 6.4, PH - 0.3), v(x + 0.4, sgn * 6.1, PH + 4.0), v(x + 0.9, sgn * 5.0, PH + 8.5)],
                &[1.4, 1.2, 1.0],
                cfg.seg(16),
            ));
        }
    }
    union(&parts)
}

/// Moss plate of half-sizes hx, hy (vkit_terrain.moss_plate).
pub fn gate_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, keep_out: &[[f64; 3]], n_tufts: f64, n_leaves: f64) -> Manifold {
    moss_plate(cfg, hx, hy, rng, keep_out, &[], n_tufts, n_leaves, [900.0, 900.0], 2.2, 1.8, [1.7, 0.85])
}

/// Outline (u, z) of a lancet (pointed) arch opening w wide and h tall from z0. The arcs have radius
/// 1.75 w, so the tangent at the apex is steeper than 45 degrees and the head prints without supports.
pub fn lancet(w: f64, h: f64, z0: f64, n: usize) -> Vec<[f64; 2]> {
    let r = 1.75 * w;
    let rise = (r * r - (r - w / 2.0).powi(2)).sqrt();
    let zs = z0 + h - rise;
    let phi = rise.atan2(r - w / 2.0);
    let right = linspace(0.0, phi, n).map(|t| [w / 2.0 - r + r * t.cos(), zs + r * t.sin()]).collect::<Vec<_>>();
    let left = right.iter().copied().rev().map(|[u, z]| [-u, z]).collect::<Vec<_>>();
    [vec![[-w / 2.0, z0], [w / 2.0, z0]], right, left[1..].to_vec()].concat()
}

/// Lancet opening as a solid spanning y0..y1 (u along X).
pub fn lancet_prism(w: f64, h: f64, z0: f64, y0: f64, y1: f64) -> Manifold {
    let pts = lancet(w, h, z0, 10);
    let cs = section(&pts);
    Manifold::extrude(&cs, y1 - y0).rotate(90.0, 0.0, 0.0).translate(0.0, y1, 0.0)
}

/// Arrow shaft from a (point, buried) to b (nock) with three fletching vanes near the nock.
pub fn arrow(cfg: &Cfg, a: [f64; 3], b: [f64; 3]) -> Manifold {
    let r = cfg.r_haft(cfg.pick(0.4, 0.6));
    let (a, b) = (V3(a), V3(b));
    let shaft = rod(a, b, r, cfg.seg(12));
    let d = (b - a) / (b - a).len();
    let vt = cfg.pick(0.6, 1.2);
    let mut vanes: Vec<Manifold> = Vec::new();
    let mut side = d.cross(v(0.0, 0.0, 1.0));
    if side.len() < 1e-06 {
        side = v(1.0, 0.0, 0.0);
    }
    side = side / side.len();
    let up = side.cross(d);
    for k in 0..3 {
        let ang = 2.0 * PI * k as f64 / 3.0;
        let v_ = side * ang.cos() + up * ang.sin();
        let (p0, p1) = (b - d * 3.2, b - d * 0.6);
        vanes.push(hull(&[
            at(&sphere(vt / 2.0, cfg.seg(12)), p0 + v_ * r),
            at(&sphere(vt / 2.0, cfg.seg(12)), p1 + v_ * r),
            at(&sphere(vt / 2.0, cfg.seg(12)), p1 + v_ * (r + 1.0)),
        ]));
    }
    union(&[vec![shaft], vanes].concat())
}

/// Round coiled-straw target (radius 6.5) on a tripod, leaning back 12 degrees, its face turned to
/// face_deg (direction it looks, degrees from +X). Coil rings and a bullseye; three arrows.
pub fn coil_target(cfg: &Cfg, x: f64, y: f64, face_deg: f64) -> Manifold {
    let (big_r, dep) = (6.5, 3.6);
    let zc = PH + 3.4 + big_r;
    let sg = cfg.seg(48);
    let boss = cyl_y(0.0, 0.0, big_r, 0.0, dep, sg);
    let (gw, gd) = (cfg.pick(0.5, 0.9), cfg.fdm_min(0.4, 0.6));
    let rings = cfg
        .choose(vec![1.7, 3.3, 4.9], vec![2.2, 4.4])
        .into_iter()
        .map(|r| &cyl_y(0.0, 0.0, r + gw / 2.0, -1.0, gd, sg) - &cyl_y(0.0, 0.0, r - gw / 2.0, -2.0, 2.0, sg))
        .collect::<Vec<_>>();
    let mut boss = diff(&boss, &rings);
    // straw ends on the rim
    if !cfg.fdm {
        boss = diff(
            &boss,
            &(0..40)
                .map(|k| bx(-0.2, 0.2, 0.4, dep - 0.4, big_r - 0.35, big_r + 1.0).rotate(0.0, 360.0 * k as f64 / 40.0, 0.0))
                .collect::<Vec<_>>(),
        );
    }
    let eye = sphere(1.0, cfg.seg(16)).scale(1.2, 0.5, 1.2);
    let arrows = [[0.6, 0.4, 0.8, 1.2], [-2.8, 2.2, -0.9, 1.6], [3.1, -2.6, 1.4, -0.2]]
        .into_iter()
        .map(|[ax, az, dx, dz]| arrow(cfg, [ax, 1.5, az], [ax + dx, -6.5, az + dz]))
        .collect::<Vec<_>>();
    let tgt = union(&[vec![boss, eye], arrows].concat()).rotate(-12.0, 0.0, 0.0).translate(0.0, 0.0, zc);
    // tripod: two front legs from the boss rim to the ground, one back leg
    let rl = cfg.r_haft(0.7);
    let mut legs = [-1.0, 1.0]
        .into_iter()
        .map(|sx| rod(v(sx * 4.6, 1.6, zc - 3.6), v(sx * 6.0, -1.0, PH - 0.2), rl, cfg.seg(10)))
        .collect::<Vec<_>>();
    legs.push(rod(v(0.0, 3.6, zc + 3.0), v(0.0, 9.5, PH - 0.2), rl, cfg.seg(10)));
    legs.push(rod(v(-5.3, 0.6, PH + 2.2), v(5.3, 0.6, PH + 2.2), rl, cfg.seg(10)));
    let t = union(&[vec![tgt], legs].concat());
    t.rotate(0.0, 0.0, face_deg + 90.0).translate(x, y, 0.0)
}

/// Moss plate of half-sizes hx, hy (vkit_terrain.moss_plate) keeping clear of keep_out discs [(x, y, r)].
pub fn grove_plate(cfg: &Cfg, hx: f64, hy: f64, rng: &mut Rng, keep_out: &[[f64; 3]], n_tufts: f64, n_leaves: f64) -> Manifold {
    moss_plate(cfg, hx, hy, rng, keep_out, &[], n_tufts, n_leaves, [600.0, 600.0], 2.2, 1.8, [1.7, 0.85])
}

/// (x, z, half-width) along a C-shaped arc of radius r opening towards +X, the stroke swelling from
/// w0 at the round-ended horns to w1 at the back: a crescent with no knife-edge horns.
pub fn crescent_pts(r: f64, w0: f64, w1: f64, n: i64, a0: f64, a1: f64) -> Vec<[f64; 3]> {
    let mut out: Vec<[f64; 3]> = Vec::new();
    for k in 0..n {
        let f = k as f64 / (n as f64 - 1.0);
        let a = (a0 + (a1 - a0) * f).to_radians();
        out.push([r * a.cos(), r * a.sin(), w0 + (w1 - w0) * (PI * f).sin()]);
    }
    out
}

/// Cuts for the carved face of a standing stone of height h, with the face plane at y = 0 and the
/// stone behind it (+Y): a crescent moon high up and a ring of six dots under it, cut depth mm in.
pub fn glyphs(cfg: &Cfg, h: f64, wide: f64, depth: f64) -> Vec<Manifold> {
    // crescent stroke width at its widest
    let cw = cfg.pick(0.8, 1.2);
    let zc = h * 0.66;
    let r = (wide * 0.36).min(2.2);
    let mut cuts: Vec<Manifold> = Vec::new();
    let pts = crescent_pts(r * 0.75, cw * 0.4, cw * 0.75, 9, 55.0, 305.0);
    let blobs = pts
        .iter()
        .copied()
        .map(|[x, z, w]| {
            [depth - w, -4.0].into_iter().map(|yy| sphere(w, cfg.seg(12)).translate(x, yy, zc + z)).collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    for (a, b) in blobs.windows(2).map(|w| (&w[0], &w[1])) {
        cuts.push(hull(&[a.to_vec(), b.to_vec()].concat()));
    }
    let dr = cfg.pick(0.45, 0.6);
    for k in 0..6 {
        let a = 2.0 * PI * k as f64 / 6.0;
        cuts.push(sphere(dr, cfg.seg(12)).translate(1.5 * a.cos(), depth - dr, zc - 4.8 + 1.5 * a.sin()));
    }
    cuts
}

/// Tapered menhir standing on the plate at (x, y), its carved face turned to face_deg (the direction
/// its face looks, degrees from +X). Built from stacked jittered slices hulled pairwise, with a sloped,
/// rounded top, a sunk base of packing stones and a moss cushion at the foot.
pub fn standing_stone(cfg: &Cfg, x: f64, y: f64, h: f64, wide: f64, deep: f64, rng: &mut Rng, face_deg: f64) -> Manifold {
    let s = cfg.seg(16);
    let mut slices: Vec<Manifold> = Vec::new();
    for (_, f) in [0.0, 0.3, 0.62, 0.85, 1.0].into_iter().enumerate() {
        let w = wide * (1.0 - 0.28 * f) * rng.uniform(0.95, 1.05);
        let dd = deep * (1.0 - 0.2 * f);
        let z = h * f;
        let ox = rng.uniform(-0.3, 0.3);
        // tip: a rounded, sloped crown
        if f == 1.0 {
            slices.push(sphere(1.0, s).scale(w * 0.42, dd * 0.42, 1.2).translate(ox + w * 0.15, 0.0, z - 1.2));
        } else {
            slices.push(sphere(1.0, s).scale(w / 2.0, dd / 2.0, 0.8).translate(ox, 0.0, z.max(0.8)));
        }
    }
    let body = &union(&slices.windows(2).map(|w| (&w[0], &w[1])).map(|(a, b)| hull(&[a.clone(), b.clone()])).collect::<Vec<_>>())
        ^ &bx(-20.0, 20.0, -20.0, 20.0, 0.0, h + 5.0);
    // glyphs on the -Y face (the stone's front, before turning)
    let body = diff(
        &body,
        &glyphs(cfg, h, wide, cfg.fdm_min(0.5, 0.7)).into_iter().map(|c| c.translate(0.0, -deep * 0.44, 0.0)).collect::<Vec<_>>(),
    );
    // lichen patches standing 0.3 mm proud on the back
    let lich = (V3([rng.uniform(0.25, 0.75), rng.uniform(0.25, 0.75), rng.uniform(0.25, 0.75)]) * h)
        .0
        .into_iter()
        .map(|z| sphere(1.0, cfg.seg(12)).scale(1.2, 0.5, 0.9).translate(rng.uniform(-1.0, 1.0) * wide * 0.25, deep * 0.4, z))
        .collect::<Vec<_>>();
    let foot = [[-1.0, -0.6], [1.0, 0.4], [0.2, 1.0]]
        .into_iter()
        .map(|[sx, sy]| {
            ({
                let yaw_a = rng.uniform(0.0, 180.0);
                rock(cfg, sx * wide * 0.55, sy * deep * 0.5, PH - 0.4, 1.4, 1.1, 1.6, rng, yaw_a)
            })
            .translate(0.0, 0.0, -PH + 0.4)
        })
        .collect::<Vec<_>>();
    let moss = sphere(1.0, s).scale(wide * 0.55, deep * 0.6, 0.7).translate(0.0, deep * 0.35, 0.2);
    let st = union(&[vec![body], lich, foot, vec![moss]].concat());
    st.rotate(0.0, 0.0, face_deg + 90.0).translate(x, y, PH - 0.3)
}

/// Low stone bowl on a stubby foot, heaped with fruit (three berries and an apple with a stalk).
pub fn offering_bowl(cfg: &Cfg, x: f64, y: f64) -> Manifold {
    let sg = cfg.seg(32);
    let wt = cfg.pick(0.8, 1.2);
    let foot = cone(x, y, PH - 0.2, 1.8, 1.4, 1.4, sg);
    let outer = sphere(1.0, sg).scale(3.4, 3.4, 2.4).translate(x, y, PH + 3.4);
    let bowl = &(&outer ^ &bx(x - 4.0, x + 4.0, y - 4.0, y + 4.0, PH + 1.0, PH + 3.4)) - &cyl(x, y, PH + 2.3, 3.4 - wt, 3.0, sg);
    let rim = &cyl(x, y, PH + 3.0, 3.45, 0.6, sg) - &cyl(x, y, PH + 2.0, 3.4 - wt, 3.0, sg);
    let mut fruit = vec![sphere(1.3, cfg.seg(20)).translate(x + 0.4, y - 0.3, PH + 3.4)];
    fruit.push(rod(v(x + 0.4, y - 0.3, PH + 4.4), v(x + 0.6, y - 0.2, PH + 5.4), cfg.r_haft(0.35), cfg.seg(24)));
    for k in 0..3 {
        let a = 2.0 * PI * k as f64 / 3.0 + 0.6;
        fruit.push(sphere(cfg.pick(0.75, 0.85), cfg.seg(16)).translate(x + 1.7 * a.cos(), y + 1.7 * a.sin(), PH + 3.0));
    }
    union(&[vec![foot, bowl, rim], fruit].concat())
}

/// 1x1 moss plate (vkit_terrain.small_plate). keep_out: [(x, y, r)] discs left clear for stalks, trunks
/// and paths.
pub fn small_plate(cfg: &Cfg, rng: &mut Rng, keep_out: &[[f64; 3]]) -> Manifold {
    moss_plate(cfg, SMALL_HP, SMALL_HP, rng, keep_out, &[], 16.0, 10.0, [60.0, 40.0], 2.0, 1.6, [1.6, 0.8])
}

/// Bark knot: a swelling with a sunken heart, on the trunk surface at angle a (degrees).
pub fn knot(cfg: &Cfg, x: f64, y: f64, z: f64, a: f64, rng: &mut Rng, r: f64) -> Manifold {
    let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
    let k = rng.uniform(1.1, 1.5);
    let sw = sphere(1.0, cfg.seg(20)).scale(1.1 * k, 1.3 * k, 1.7 * k).rotate(0.0, 0.0, a).translate(
        x + (r + 0.2) * c,
        y + (r + 0.2) * s,
        z,
    );
    let pit = sphere(0.55 * k, cfg.seg(16)).translate(x + (r + 1.25 * k) * c, y + (r + 1.25 * k) * s, z);
    &sw - &pit
}

/// Raised bark collar band under a trunk joint at z_top (45-degree chamfers both ends).
pub fn collar(cfg: &Cfg, x: f64, y: f64, z_top: f64) -> Manifold {
    let s = cfg.seg(64);
    union(&[
        cone(x, y, z_top - 3.2, RT, RT + 0.8, 0.8, s),
        cyl(x, y, z_top - 2.4, RT + 0.8, 1.4, s),
        cone(x, y, z_top - 1.0, RT + 0.8, RT, 0.8, s),
    ])
}

/// Keyed joint spigot standing on a trunk top at height z: a round boss (chamfered top) with one key
/// tab on the +Y side.
pub fn spigot(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = cfg.seg(48);
    let boss = union(&[cyl(x, y, z - 0.1, RJ, HJ - 0.5 + 0.1, s), cone(x, y, z + HJ - 0.5, RJ, RJ - 0.5, 0.5, s)]);
    let key = bx(x - 1.2, x + 1.2, y + RJ - 1.5, y + RJ + 2.0, z - 0.1, z + HJ - 0.6);
    union(&[boss, key])
}

/// Keyed socket opening downward from height z, matching `spigot` with CLEAR per side; the bore and
/// the key slot have 45-degree roofs, so the piece prints upright without supports.
pub fn socket_cut(cfg: &Cfg, x: f64, y: f64, z: f64) -> Manifold {
    let s = cfg.seg(48);
    let (rs, hs) = (RJ + CLEAR, HJ + 0.3);
    let w = 1.2 + CLEAR;
    let (y0, y1) = (y + RJ - 2.0, y + RJ + 2.0 + CLEAR);
    let slot = hull(&[bx(x - w, x + w, y0, y1, z - 0.5, z + hs), bx(x - 0.05, x + 0.05, y0, y1, z + hs, z + hs + w - 0.05)]);
    union(&[cyl(x, y, z - 0.5, rs, hs + 0.5, s), cone(x, y, z + hs - 0.01, rs, 0.05, rs, s), slot])
}

/// Hanging lantern whose hook is at z_hook: hanger rod, conical cap, cylindrical body, 45-degree
/// foot cone.
pub fn tree_lantern(cfg: &Cfg, x: f64, y: f64, z_hook: f64) -> Manifold {
    let lr = cfg.pick(1.2, 1.3);
    let s = cfg.seg(20);
    union(&[
        rod(v(x, y, z_hook + 0.3), v(x, y, z_hook - 1.6), cfg.r_haft(0.45), cfg.seg(12)),
        cyl(x, y, z_hook - 2.9, lr + 0.3, 0.6, s),
        cone(x, y, z_hook - 2.31, lr + 0.3, 0.5, 0.9, s),
        cyl(x, y, z_hook - 6.0, lr, 3.45, s),
        cone(x, y, z_hook - 6.0 - lr + 0.45, 0.45, lr, lr - 0.45 + 0.01, s),
    ])
}
