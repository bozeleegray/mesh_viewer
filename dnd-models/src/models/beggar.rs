//! Beggar (#50), Medium, 25 mm base: a hunched, gaunt old beggar shuffling forward, leaning on a shepherd's
//! crook in the right hand and holding a wooden begging bowl out in the left.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, basis, linspace, rot, v};
use crate::kits::common::arange;
use crate::kits::outfit::Layer;
use crate::kits::prims::Diff;
use crate::kits::prims::Disc;
use crate::kits::undead::Garment;
use crate::kits::{bandit, biped, human, outfit, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Local, Op, Ring, Sphere, add, bounds, ops_bounds, smax, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const HS: f64 = 0.95;
const CRANIUM: (V3, V3) = (v(0.0, 0.3, 0.2), v(1.82, 2.2, 2.15));

/// Stitched patch laid on the surface hit by the ray: a thin rounded plate with a row of stitch holes.
/// darn: a woven darn instead, a low pad cross-hatched with fine grooves.
fn patch(cfg: &Cfg, f: &mut Field, origin: V3, direction: V3, w: f64, hgt: f64, seed: u64, up: V3, darn: bool) {
    let Some(p) = f.surface_point(origin, direction, 8.0) else { return };
    let n = f.normal(p);
    let u = up.cross(n).unit();
    let vv = n.cross(u);
    let mut rng = Rng::new(seed);
    let rot_ = rng.uniform(-0.3, 0.3);
    let (u, vv) = (u * rot_.cos() + vv * rot_.sin(), u * -rot_.sin() + vv * rot_.cos());
    let th = cfg.fdm_min(if darn { 0.15 } else { 0.22 }, 0.4);
    f.add(
        Cuboid(p - n * 0.4, v(w / 2.0, hgt / 2.0, 0.4 + th), if darn { 0.3 } else { 0.15 }, M3([u, vv, n])),
        if darn { 0.15 } else { 0.1 },
    );
    if cfg.fdm {
        return;
    }
    if darn {
        for t in linspace(-0.5, 0.5, 6) {
            for (aa, b, across, along) in [(u, vv, w, hgt), (vv, u, hgt, w)] {
                let c = p + n * th + aa * t * across * 0.85;
                let ll = along * 0.42;
                f.sub(Cone(c - b * ll, c + b * ll, 0.06, 0.06), 0.02);
            }
        }
        return;
    }
    for a in arange(0.0, 360.0, 24.0).map(f64::to_radians).collect::<Vec<_>>() {
        let q = p + u * (w / 2.0 - 0.25) * a.cos() * 1.08 + vv * (hgt / 2.0 - 0.25) * a.sin() * 1.08 + n * th;
        f.sub(Sphere(q, 0.09), 0.02);
    }
}

/// Hanging threads along an edge: short drooping cones from points [(p, outward n)].
fn fringe(cfg: &Cfg, f: &mut Field, pts_n: &[(V3, V3)], length: f64, every: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    let r = cfg.r_feature(0.3);
    for (i, (p, n)) in pts_n.iter().copied().enumerate() {
        if i % every != 0 {
            continue;
        }
        let ln = length * rng.uniform(0.6, 1.2);
        let end = p + v(0.0, 0.0, -ln) + n * 0.15 + rng.normal3(0.0, 0.08);
        f.add(Cone(p - v(0.0, 0.0, 0.1), end, r, cfg.r_feature(r * 0.85)), 0.12);
    }
}

/// Frayed, bitten edge: erode the surface voxels of the layer dl that lie within w of the edge
/// surface edge(X, Y, Z) = 0 by positive noise, so the edge gets ragged notches instead of a clean cut.
fn fray(f: &mut Field, layer: &Layer, edge: impl Fn(V3) -> f64 + Sync, amp: f64, cell: f64, seed: u64, w: f64) {
    let noise = Noise3::new(cell, seed);
    let old = f.clone();
    f.ripple(0.45, |p| {
        let e = edge(p).abs();
        if e < w && layer.on(&old, p) { amp * (noise.at(p) * 2.2 - 0.15).clamp(0.0, 1.0) * (1.0 - e / w) } else { 0.0 }
    });
}

/// Surface points (outermost crossing) of rays [(origin, direction)], lifted by `out` along the normal.
fn trace(f: &Field, rays: &[(V3, V3)], out: f64, t_max: f64) -> Vec<V3> {
    outfit::surface_path(f, rays, t_max, out)
}

/// Tapered groove along a polyline of surface points (deepest in the middle).
fn grooves(f: &mut Field, pts: &[V3], r0: f64, k: f64) {
    for (j, (a, b)) in pts.windows(2).map(|w| (w[0], w[1])).enumerate() {
        let taper = (PI * (j as f64 + 0.5) / (pts.len() as f64 - 1.0).max(1.0)).sin();
        f.sub(Cone(a, b, r0 * (0.45 + 0.55 * taper), r0 * (0.45 + 0.55 * taper)), k);
    }
}

/// Age and hunger on the bandit-kit face: sunken cheeks, bags, brow furrows, a downturned mouth.
fn face_ops(cfg: &Cfg, pp: impl Fn(V3) -> V3, hs: f64) -> Vec<Op> {
    let mut ops = Vec::new();
    let cran = |x: f64, z: f64, out: f64| {
        pp(v(x, 0.3 - (2.2 + out) * (1.0 - (x / 1.82).powi(2) - ((z - 0.2) / 2.15).powi(2)).max(0.05).sqrt(), z))
    };
    for sx in [-1.0, 1.0] {
        ops.push(sub(Sphere(pp(v(sx * 1.02, -1.66, -1.12)), 0.4 * hs), 0.3)); // hollow under the cheekbone
        ops.push(add(Ellipsoid(pp(v(sx * 1.08, -1.5, -0.42)), v(0.42, 0.4, 0.26) * hs, M3::ID), 0.18)); // sharp cheekbone
    }
    if cfg.fdm {
        return ops;
    }
    for sx in [-1.0, 1.0] {
        // bag under the eye
        ops.push(sub(Cone(pp(v(sx * 0.32, -2.08, -0.45)), pp(v(sx * 0.92, -1.86, -0.38)), 0.055 * hs, 0.055 * hs), 0.03));
        // downturned corner
        ops.push(sub(Cone(pp(v(sx * 0.5, -2.24, -1.43)), pp(v(sx * 0.66, -2.04, -1.78)), 0.05 * hs, 0.05 * hs), 0.03));
    }
    for (z, w) in [(0.85, 0.75), (1.08, 0.85), (1.32, 0.7)] {
        // furrows across the brow
        let xs = linspace(-w, w, 7).collect::<Vec<_>>();
        let pts = xs.iter().copied().map(|x| cran(x, z + 0.06 * (x * 2.2).cos(), 0.03)).collect::<Vec<_>>();
        for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(a, b, 0.05 * hs, 0.05 * hs), 0.03));
        }
    }
    ops.push(sub(Cone(cran(0.1, 0.5, -0.05), cran(0.13, 0.78, -0.02), 0.05 * hs, 0.05 * hs), 0.03)); // frown crease
    ops.push(sub(Cone(cran(-0.1, 0.5, -0.05), cran(-0.12, 0.78, -0.02), 0.05 * hs, 0.05 * hs), 0.03));
    ops
}

/// Puddle round the crook's foot, a broken crust of bread, two dropped coins, straw tufts.
fn base_props(cfg: &Cfg, hh: f64, seed: u64) -> Vec<Op> {
    let mut ops = Vec::new();
    // rain puddle: a smooth flat sheet filling the joints between the cobbles
    for (c, r) in [([-5.9, -3.1], 1.9), ([-6.9, -1.6], 1.3), ([-4.6, -4.6], 1.05)] {
        ops.push(add(Disc(v(c[0], c[1], hh + 0.2), UP, r, 0.3, 0.2), 0.35));
    }
    // crust of bread: the end of a loaf, rounded crust on top with slashes, the broken face crumbly
    let (bc, yaw) = (v(5.6, -4.6, hh + 0.2), 28.0_f64.to_radians());
    let fw = v(yaw.cos(), yaw.sin(), 0.0);
    let mm = basis(UP, fw);
    let loaf = Ellipsoid(bc, v(1.05, 1.6, 0.95), mm);
    ops.push(add(Diff(loaf, Cuboid(bc - fw * 1.35, v(2.0, 0.8, 2.0), 0.0, mm), 0.12), 0.05));
    let mut rng = Rng::new(seed + 21);
    for t in [0.15, 0.75] {
        // baker's slashes across the crust
        let c0 = bc + fw * (t - 0.2) * 1.1 + UP * 0.92;
        ops.push(sub(Cone(c0 - UP.cross(fw) * 0.65 - UP * 0.15, c0 + UP.cross(fw) * 0.65 - UP * 0.15, 0.12, 0.12), 0.05));
    }
    for _ in 0..5 {
        // crumb pits in the broken face
        let q = bc - fw * 0.58 + UP.cross(fw) * rng.uniform(-0.55, 0.55) + UP * rng.uniform(-0.1, 0.55);
        ops.push(sub(Sphere(q, 0.15), 0.04));
    }
    for q in [[4.2, -5.8], [6.6, -6.1]] {
        // crumbs
        ops.push(add(Sphere(v(q[0], q[1], hh + 0.3), cfg.r_feature(0.32)), 0.08));
    }
    // two dropped coins, one flat and one tilted against a cobble, each on a hidden plug
    for (c, n) in [(v(-2.6, -6.6, hh + 0.48), v(0.08, -0.05, 1.0)), (v(3.1, -7.7, hh + 0.62), v(0.35, 0.3, 1.0))] {
        ops.push(add(Disc(c, n.unit(), 0.55, cfg.pick(0.225, 0.35), 0.12), 0.03));
        ops.push(add(Cone(c - UP * 0.1, c - UP * 0.85, 0.32, 0.4), 0.05));
    }
    // straw: loose tufts of stalks lying on the stones
    for (k, [cx, cy]) in [[4.6, 4.9], [-3.8, 6.2], [7.6, 0.4]].into_iter().enumerate() {
        let mut rng = Rng::new(seed + 40 + k as u64);
        let a0 = rng.uniform(0.0, 2.0 * PI);
        for _ in 0..7 {
            let a = a0 + rng.normal(0.0, 0.45);
            let ln = rng.uniform(1.6, 2.8);
            let off = rng.normal3(0.0, 0.35);
            let p0 = v(cx + off[0], cy + off[1], hh + 0.28);
            let p1 = p0 + v(a.cos() * ln, a.sin() * ln, rng.uniform(0.0, 0.15));
            let pm = (p0 + p1) / 2.0 + UP * 0.1;
            let r = cfg.pick(0.17, 0.5);
            ops.push(add(Cone(p0, pm, cfg.r_feature(r), cfg.r_feature(r)), 0.04));
            ops.push(add(Cone(pm, p1, cfg.r_feature(r), cfg.r_feature(r * 0.8)), 0.04));
        }
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 50;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.102, 0.107));
    let z_at = |z: f64| hh + z;
    let g = hh + 0.05;
    let waist = v(0.0, 0.9, z_at(19.4));
    let lean = rot(37.0, 0.0, 0.0); // bent well forward from the waist
    let ll = Local { c: waist, r: lean, s: 1.0 };
    let mut ops = Vec::new();
    // body under the rags: waist, sunken chest, hunched back, bony shoulders
    // hunch: the upper back bowed
    let trunk = [
        (ll.p(v(0.0, 0.0, 0.4)), v(2.6, 2.0, 2.3), lean, 0.0),
        (ll.p(v(0.0, -0.5, 3.6)), v(2.85, 1.9, 2.6), lean, 1.2),
        (ll.p(v(0.0, 2.05, 5.0)), v(2.85, 2.35, 2.45), lean, 2.0),
    ];
    ops.extend(trunk.iter().copied().map(|(c, rr, rrr, k)| add(Ellipsoid(c, rr, rrr), k)).collect::<Vec<_>>());
    let sh = Pair([-1.0, 1.0].map(|sx: f64| ll.p(v(sx * 2.8, -0.3, 5.5)))); // shoulders rolled forward
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(sh[sx], 1.2), 1.0));
    }
    let head_c = ll.p(v(0.0, -1.5, 9.6));
    let head_r = rot(-27.0, 0.0, 6.0); // chin lifted toward the passer-by, turned a little to the bowl
    // thin neck craned forward
    ops.push(add(Cone(ll.p(v(0.0, 0.2, 5.8)), head_c + head_r * v(0.0, 0.3, -1.4), 1.05, 0.78), 0.6));
    // under-robe: a core and tubular folds from the waist to mid-calf
    let (robe_top, robe_bot) = (z_at(17.0), z_at(4.6));
    let mut robe = vec![add(Cone(v(0.0, 0.2, robe_top), v(0.0, 0.3, robe_bot - 1.0), 2.6, 4.2), 1.0)];
    let mut rng = Rng::new(seed);
    let n_f = 9;
    for i in 0..n_f {
        let a = 2.0 * PI * (i as f64 + rng.uniform(-0.2, 0.2)) / n_f as f64;
        let a2 = a + rng.uniform(-0.12, 0.12);
        let top = v(2.3 * a.cos(), 0.2 + 1.8 * a.sin(), z_at(16.3));
        let bot = v(4.25 * a2.cos(), 0.3 + 4.0 * a2.sin(), robe_bot + 0.2);
        robe.push(add(Cone(top, bot - v(0.0, 0.0, 1.2), 0.6, rng.uniform(1.25, 1.5)), 0.55));
    }
    robe.push(add(Ellipsoid(v(1.3, -2.0, z_at(11.0)), v(1.7, 1.7, 2.4), M3::ID), 1.2)); // left knee pushing the robe forward
    // legs below the robe: thin shins and wrapped feet
    let knees = Pair([v(-1.35, -0.4, z_at(10.2)), v(1.35, -2.1, z_at(10.4))]);
    let ankles = Pair([v(-1.5, 1.2, z_at(1.45)), v(1.5, -2.6, z_at(1.45))]);
    let fwds = Pair([v(-0.25, -1.0, 0.0), v(0.15, -1.0, 0.0)]);
    let mut feet = Pair([[V3::default(); 3]; 2]);
    for sx in [-1.0, 1.0] {
        ops.extend(biped::limb_ops(&[knees[sx], ankles[sx]], &[0.95, 0.68], 0.3, 1.04));
        // calf
        ops.push(add(Ellipsoid(knees[sx] + (ankles[sx] - knees[sx]) * 0.3 + v(0.0, 0.25, 0.0), v(0.85, 0.85, 1.6), M3::ID), 0.3));
        let fw = fwds[sx].unit();
        let mm = basis(v(0.0, 0.0, 1.0), fw);
        let a = ankles[sx];
        let fc = a + fw * 1.35;
        ops.push(add(Ellipsoid(a + v(0.0, 0.0, -0.45), v(0.85, 0.9, 0.9), mm), 0.35)); // ankle and heel
        ops.push(add(Ellipsoid(v(fc[0], fc[1], g + 0.6), v(1.05, 1.9, 0.62), mm), 0.4)); // foot
        feet[sx] = [a, fw, fc];
    }
    // arms in wide ragged sleeves
    let bowl_c = v(1.55, -7.0, z_at(16.1));
    let hand_r = v(-4.0, -4.6, z_at(18.2)); // grip on the crook
    let arms = Pair([
        [sh[-1.0], v(-4.6, -1.8, z_at(19.3)), hand_r + v(0.15, 0.95, -0.2)],
        [sh[1.0], v(3.9, -2.7, z_at(19.0)), bowl_c + v(0.75, 1.7, -0.6)],
    ]);
    let mut cuffs = Vec::new();
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        ops.extend(biped::limb_ops(&jt, &[1.1, 1.15, 1.45], 0.5, 1.04));
        ops.push(add(Cone(jt[1] + v(0.0, 0.2, -0.5), jt[2] + v(0.0, 0.3, -1.1), 0.8, 1.05), 0.6)); // hanging drape
        cuffs.push((jt[2], (jt[2] - jt[1]).unit()));
    }
    let props = base_props(cfg, hh, seed);
    // field
    let (lo, mut hi) = {
        let (lo, hi) = bounds([ops_bounds(&ops), ops_bounds(&props)]);
        {
            let (lo, hi) = (lo - V3::splat(2.0), hi + V3::splat(2.0));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    hi[2] = hi[2].max(z_at(32.5));
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops);
    let robe_hem = |p: V3| {
        let ang = (p[1] - 0.3).atan2(p[0]);
        robe_bot + 0.3 * (3.0 * ang + 1.0).sin() + 0.12 * (11.0 * ang).sin()
    };
    let robe_cut = |p: V3, d: f64| smax(d, robe_hem(p) - p[2], cfg.pick(0.3, 0.4));
    let dr = Layer::over(&mut f, &robe, robe_cut);
    // cloth: soft undulation and creases
    let (n_a, n_b) = (Noise3::new(2.0, seed), Noise3::new(0.6, seed + 1));
    f.ripple(0.6, |p: V3| if p[2] > z_at(4.0) { 0.08 * n_a.at(p) + 0.03 * n_b.at(p) } else { 0.0 });
    // robe hem: torn notches and an uneven, frayed line, a few threads hanging from it
    let mut hem_pts = Vec::new();
    for a in arange(0.0, 360.0, 9.0).map(f64::to_radians).collect::<Vec<_>>() {
        let d = v(a.cos(), a.sin(), 0.0);
        let zc = robe_bot + 0.5 + 0.3 * (3.0 * a + 1.0).sin() + 0.12 * (11.0 * a).sin();
        if let Some(p) = f.surface_point(v(0.0, 0.3, zc), d, 8.0) {
            hem_pts.push((p, d));
        }
    }
    for (i, (p, d)) in hem_pts.iter().copied().enumerate() {
        if i % 3 == 1 {
            f.sub(Ellipsoid(p + v(0.0, 0.0, -0.55) - d * 0.2, v(0.55, 0.55, 0.75), basis(v(0.0, 0.0, 1.0), d)), 0.15); // tears
        }
    }
    fray(&mut f, &dr, |p: V3| p[2] - robe_hem(p), cfg.pick(0.25, 0.22), 0.45, seed + 30, 0.45);
    fringe(
        cfg,
        &mut f,
        &hem_pts
            .iter()
            .copied()
            .enumerate()
            .filter(|&(i, (_p, _d))| i % 3 != 1)
            .map(|(_i, (p, d))| (p - d * 0.25 + v(0.0, 0.0, -0.35), d))
            .collect::<Vec<_>>(),
        0.75,
        4,
        seed,
    );
    // hollow cuffs with bony wrists emerging, torn edges
    for (c0, d) in cuffs.iter().copied() {
        f.sub(Cone(c0 + d * 0.5, c0 + d * 2.2, 0.85, 0.95), 0.15);
        f.add(Cone(c0 - d * 1.0, c0 + d * 1.0, 0.46, 0.4), 0.15); // thin wrist
        let u = d.cross(v(0.0, 0.0, 1.0)).unit();
        let vv = d.cross(u);
        f.add(Sphere(c0 + d * 0.75 + vv * 0.3 + u * 0.12, 0.24), 0.1); // knob of the wrist bone
        if !cfg.fdm {
            for o in [-0.18, 0.15] {
                // tendons on the inside of the wrist
                f.add(Cone(c0 + d * 0.2 - vv * 0.33 + u * o, c0 + d * 1.0 - vv * 0.3 + u * o * 0.8, 0.09, 0.09), 0.06);
            }
        }
        for a in [20.0_f64, 150.0, 260.0].map(f64::to_radians) {
            f.sub(Sphere(c0 + d * 0.65 + (u * a.cos() + vv * a.sin()) * 1.45, 0.42), 0.1); // notches in the cuff
        }
    }
    // over-tunic to the hips: the trunk grown by the cloth thickness, ragged hem
    let gr = cfg.pick(0.4, 0.5);
    let mut sops = trunk.iter().copied().map(|(c, rr, rrr, k)| add(Ellipsoid(c, rr + V3::splat(gr), rrr), k)).collect::<Vec<_>>();
    sops.push(add(Cone(v(0.0, 0.25, z_at(17.0)), v(0.0, 0.3, z_at(13.4)), 2.85 + gr, 3.2 + gr), 1.0));
    for sx in [-1.0, 1.0] {
        sops.push(add(Sphere(sh[sx], 1.2 + gr), 0.9));
    }
    let tun_hem_z = |p: V3| {
        let ang = p[0].atan2(-(p[1] - 0.3));
        z_at(13.5) + 0.35 * (ang * 5.0 + 0.5).sin() + 0.15 * (ang * 13.0).sin()
    };
    let cut = |p: V3, d: f64| smax(d, tun_hem_z(p) - p[2], cfg.pick(0.25, 0.35));
    let dt = Layer::over(&mut f, &sops, cut);
    outfit::texture(&mut f, |f, p| dt.on(f, p), 0.04, 0.5, seed + 4, v(1.0, 1.0, 0.4), 0.35);
    fray(&mut f, &dt, |p: V3| p[2] - tun_hem_z(p), cfg.pick(0.35, 0.3), 0.4, seed + 31, 0.45);
    // rope belt over the tunic, knotted at the left hip
    let mut belt = Vec::new();
    for a in arange(0.0, 360.0, 12.0).map(f64::to_radians).collect::<Vec<_>>() {
        if let Some(p) = f.surface_point(v(0.0, 0.3, z_at(16.6)), v(a.cos(), a.sin(), 0.0), 8.0) {
            belt.push(p + f.normal(p) * 0.25);
        }
    }
    f.apply_each(&biped::rope_ops(&[&belt[..], &belt[..1]].concat(), cfg.pick(0.42, 0.62), 3.2));
    if let Some(kp) =
        f.surface_point(v(0.0, 0.3, z_at(16.6)), v((-35.0_f64).to_radians().cos(), (-35.0_f64).to_radians().sin(), 0.0), 8.0)
    {
        let nk = f.normal(kp);
        let knot = kp + nk * 0.45;
        f.add(Sphere(knot, 0.7), 0.15);
        for (i, a) in [-25.0_f64, -45.0].into_iter().enumerate() {
            let mut pts = vec![knot];
            for dz in arange(0.8, 4.8, 0.8).collect::<Vec<_>>() {
                if let Some(q) =
                    f.surface_point(v(0.0, 0.3, z_at(16.6) - dz), v(a.to_radians().cos(), a.to_radians().sin(), 0.0), 9.0)
                {
                    pts.push(q + f.normal(q) * (0.42 + 0.05 * i as f64));
                }
            }
            f.apply_each(&biped::rope_ops(&pts, cfg.pick(0.36, 0.58), 2.6));
        }
    }
    // tin cup hanging by its handle from the belt on the right hip
    let ca = 196.0_f64.to_radians();
    if let Some(cp) = f.surface_point(v(0.0, 0.3, z_at(15.0)), v(ca.cos(), ca.sin(), 0.0), 8.0) {
        let nc = f.normal(cp).zip(v(1.0, 1.0, 0.0), |a, b| a * b).unit();
        let cc = cp + nc * 0.72 - UP * 0.4;
        let wall = cfg.pick(0.45, 0.76); // FDM: a shallow dish of a mouth rather than a thin-walled cup
        let inner = Cone(cc - UP * (if !cfg.fdm { 0.3 } else { -0.4 }), cc + UP * 0.95, 0.66 - wall + 0.05, 0.76 - wall + 0.05);
        f.add(Diff(Cone(cc - UP * 0.65, cc + UP * 0.65, 0.66, 0.76), inner, 0.08), 0.12);
        f.add(Ring(cc + UP * 0.62, UP.unit(), 0.74, cfg.r_feature(0.13)), 0.04); // rolled rim
        f.sub(Sphere(cc + nc * 0.85 + UP.cross(nc) * 0.3 + UP * 0.1, 0.32), 0.15); // dent
        let tg = UP.cross(nc);
        let hcc = cc + tg * 0.85 + UP * 0.15;
        f.add(Ring(hcc, nc.unit(), 0.45, cfg.pick(0.34, 0.5)), 0.05); // handle
        if let Some(bp) = f.surface_point(v(0.0, 0.3, z_at(16.6)), v((ca + 0.25).cos(), (ca + 0.25).sin(), 0.0), 8.0) {
            // thong to the belt
            f.add(Cone(hcc + UP * 0.45, bp + f.normal(bp) * 0.3, cfg.pick(0.36, 0.5), cfg.pick(0.36, 0.5)), 0.06);
        }
    }
    // head (naturalistic, aged and gaunt)
    let jh = pose::Joints { rh: head_r, head: head_c, hs: HS, ..pose::Pose::default().solve() };
    let (mut hb, hd) = bandit::head_ops(cfg, &jh, false, false, 0.9, 1.0, false);
    let pp = |q: V3| jh.on_head(q);
    hb.extend(hd);
    hb.extend(face_ops(cfg, pp, HS));
    f.apply_ops(&hb);
    let jaw = |_: &Field, p: V3| {
        // stubble: fine bumps on the jaw, chin and upper lip
        let q = head_r.inv(p - head_c) / HS;
        q[1] < -0.9 && q[2] < -0.95 && q[2] > -2.5
    };
    if !cfg.fdm {
        outfit::texture(&mut f, jaw, 0.022, 0.12, seed + 6, v(1.0, 1.0, 1.0), 0.2);
    }
    // shawl: flat wool lying close over the hunched back and shoulders, zig-zag hem, frayed
    let mut sh_parts: Vec<Box<dyn Prim>> = Vec::new();
    for &(c, r, m, _) in &trunk[1..] {
        sh_parts.push(Box::new(Ellipsoid(c, r, m)));
    }
    for sx in [-1.0, 1.0] {
        sh_parts.push(Box::new(Sphere(sh[sx] + v(0.0, 0.1, 0.0), 0.75)));
    }
    let keep_s = move |p: V3| {
        let lz = lean.inv(p - waist)[2];
        let ang = (p[0] - waist[0]).atan2(-(p[1] - waist[1]));
        let zz = 3.5 + 0.45 * (ang * 4.0).sin().abs() + 0.12 * (ang * 11.0).sin();
        zz - lz
    };
    let shawl = Garment::new(cfg, sh_parts, gr + cfg.pick(0.5, 0.6)).blend(1.0).keep(keep_s);
    let ds = Layer::over(&mut f, &[add(shawl, 0.0)], |_, d| d);
    outfit::texture(&mut f, |f, p| ds.on(f, p), 0.025, 0.9, seed + 8, v(1.0, 1.0, 0.6), 0.35);
    fray(&mut f, &ds, keep_s, cfg.pick(0.4, 0.35), 0.4, seed + 33, 0.45);
    if !cfg.fdm {
        // fold grooves radiating from the neck over the shoulders and down the back
        for a in (-160..181).step_by(22) {
            if -40 < a && a < 40 {
                continue; // under the chin, hidden by the head
            }
            let ar = (a as f64).to_radians();
            let rays =
                linspace(6.6, 4.0, 6).map(|z| (ll.p(v(0.0, 0.4, z)), lean * v(ar.sin(), -ar.cos(), -0.15))).collect::<Vec<_>>();
            let line = trace(&f, &rays, 0.02, 7.0);
            grooves(&mut f, &line, 0.13, 0.08);
        }
    }
    // patches and a darn
    patch(cfg, &mut f, v(0.0, 0.3, z_at(8.0)), v(-0.4, -1.0, 0.0), 1.9, 1.6, seed + 11, v(0.0, 0.0, 1.0), false); // robe front
    patch(cfg, &mut f, v(0.0, 0.3, z_at(7.0)), v(0.3, 1.0, 0.0), 1.7, 2.0, seed + 12, v(0.0, 0.0, 1.0), false); // robe back
    // tunic, left flank
    patch(cfg, &mut f, ll.p(v(0.0, 0.3, 2.5)), lean * v(1.0, 0.1, 0.0), 1.4, 1.2, seed + 13, v(0.0, 0.0, 1.0), false);
    // shawl, back left
    patch(cfg, &mut f, ll.p(v(0.0, 0.6, 5.0)), lean * v(0.55, 1.0, 0.4), 1.5, 1.3, seed + 14, v(0.0, 0.0, 1.0), false);
    // shawl, left shoulder blade
    patch(cfg, &mut f, ll.p(v(1.4, 0.6, 4.8)), lean * v(0.6, 0.5, 0.8), 1.2, 1.1, seed + 15, v(0.0, 0.0, 1.0), true);
    // sack on the back, slung from a rope over the right shoulder
    if let Some(q) = f.surface_point(ll.p(v(-0.3, 0.8, 3.0)), lean * v(-0.2, 1.0, -0.2).unit(), 8.0) {
        let nq = f.normal(q);
        let sc = q + nq * 1.2 - UP * 0.1;
        let ms = basis(UP, -nq);
        f.add(Ellipsoid(sc, v(2.2, 1.3, 1.85), ms), 0.45); // body of the sack, slumped against the back
        f.add(Ellipsoid(sc + ms * v(1.0, -0.25, -0.8), v(1.1, 0.95, 1.0), ms), 0.35); // lumps of the contents
        f.add(Ellipsoid(sc + ms * v(-1.1, -0.3, 0.3), v(0.95, 0.85, 0.9), ms), 0.35);
        f.add(Ellipsoid(sc + ms * v(0.2, -0.35, 0.9), v(0.9, 0.8, 0.75), ms), 0.35);
        if !cfg.fdm {
            for [aa, bb] in [[[-0.35, 1.5], [-1.3, -0.4]], [[0.0, 1.6], [0.15, -1.0]], [[0.35, 1.5], [1.4, -0.2]]] {
                // gathers fanning from the neck
                let (p0, p1) = (sc + ms * v(aa[0], -1.25, aa[1]), sc + ms * v(bb[0], -1.25, bb[1]));
                let line = trace(
                    &f,
                    &[
                        (sc, p0 - sc),
                        (sc + ms * v((aa[0] + bb[0]) / 2.0, 0.0, (aa[1] + bb[1]) / 2.0), (p0 + p1) / 2.0 - sc),
                        (sc, p1 - sc),
                    ],
                    0.0,
                    4.0,
                );
                grooves(&mut f, &line, 0.12, 0.08);
            }
        }
        let neck = sc + ms * v(-0.3, 0.1, 2.05);
        f.add(Cone(sc + ms * v(-0.1, 0.05, 1.0), neck, 0.7, 0.42), 0.25); // gathered neck
        f.add(Cone(neck, neck + ms * v(-0.2, -0.1, 0.55), 0.42, 0.62), 0.1); // ruffled mouth above the tie
        f.add(Ring(neck - ms * v(0.0, 0.0, 0.05), ms.0[2].unit(), 0.46, cfg.r_feature(0.16)), 0.04); // cinch cord
        if !cfg.fdm {
            for a in arange(0.0, 360.0, 40.0).map(f64::to_radians).collect::<Vec<_>>() {
                // gathers below the tie
                let dd = ms * v(a.cos(), a.sin(), 0.0);
                f.sub(Cone(neck - ms.0[2] * 0.15 + dd * 0.47, sc + ms.0[2] * 0.55 + dd * 1.05, 0.07, 0.07), 0.04);
            }
        }
        // the rope: from the sack's neck up the back, over the right shoulder, ending tucked under the shawl
        let rays = [
            (ll.p(v(-0.9, 0.6, 5.0)), lean * v(-0.2, 1.0, 0.25)),
            (ll.p(v(-1.5, 0.4, 5.6)), lean * v(-0.25, 0.6, 1.0)),
            (ll.p(v(-1.9, 0.0, 5.7)), lean * v(-0.15, 0.0, 1.0)),
            (ll.p(v(-1.8, -0.3, 5.4)), lean * v(-0.15, -0.7, 0.8)),
        ];
        let pts = [vec![neck + ms.0[2] * 0.05], trace(&f, &rays, 0.3, 6.0)].concat();
        f.apply_each(&biped::rope_ops(&pts, cfg.pick(0.34, 0.55), 2.6));
    }
    // hood: loose over the skull and drawn forward round the face, a soft point sagging down the
    // back, sides falling to the shoulders; open under the chin so the scrawny throat shows
    let lh = Local { c: head_c, r: head_r, s: HS };
    // the point, sagging down the back sides falling to the shoulders lies on the shawl
    let hood_parts: Vec<Box<dyn Prim>> = vec![
        Box::new(lh.ell(v(0.0, 0.35, 0.3), v(1.95, 2.28, 2.15), M3::ID)),
        Box::new(lh.cone(v(0.0, 1.8, 1.2), v(0.15, 3.4, -1.7), 1.05, 0.45)),
        Box::new(Cone(lh.p(v(0.0, 0.8, -0.7)), ll.p(v(0.0, 0.7, 6.5)), 1.7 * HS, 1.9)),
        Box::new(Ellipsoid(ll.p(v(0.0, 1.0, 6.1)), v(2.4, 2.2, 0.9), lean)),
    ];
    let keep = move |p: V3| {
        // the hood ends at the jaw in front, lower down the sides and back
        let V3([_, ly, lz]) = head_r.inv(p - head_c) / HS;
        let V3([_, ty, tz]) = lean.inv(p - waist);
        let k_head = -1.9 - (ly + 1.6).clamp(0.0, 1.0) * 0.3 - (ly + 0.6).clamp(0.0, 1.0).powf(1.5) * 2.0 - lz;
        // nothing below the collarbones in front
        let k_chest = 6.9 - tz - (ty + 0.2).clamp(0.0, 1.0) * 3.0;
        k_head.max(k_chest)
    };
    let opening = || lh.ell(v(0.0, -2.85, -0.7), v(1.6, 1.75, 2.05), M3::ID);
    let holes: Vec<Box<dyn Prim>> = vec![Box::new(opening()), Box::new(lh.ell(v(-2.25, 0.9, 0.7), v(0.45, 0.55, 0.7), M3::ID))]; // face opening, rip in the side
    let hood = Garment::new(cfg, hood_parts, cfg.pick(0.6, 0.7)).blend(0.9).keep(keep).holes(holes);
    let dh = Layer::over(&mut f, &[add(hood, 0.0)], |_, d| d);
    outfit::texture(&mut f, |f, p| dh.on(f, p), 0.03, 0.8, seed + 7, v(1.0, 1.0, 0.5), 0.35);
    let mouth = opening();
    fray(&mut f, &dh, |p| mouth.at(p), cfg.pick(0.22, 0.2), 0.42, seed + 32, 0.35);
    fray(&mut f, &dh, keep, cfg.pick(0.3, 0.25), 0.4, seed + 34, 0.35);
    if !cfg.fdm {
        // drape grooves (resin: at FDM size they leave walls under the minimum)
        let hc = head_c + head_r * (v(0.0, 0.5, 0.3) * HS);
        for a in [-62.0_f64, -36.0, -12.0, 14.0, 40.0, 66.0] {
            // from the opening back over the crown
            let ar = a.to_radians();
            let rays = linspace(0.25, 1.0, 6)
                .map(|u| (hc, head_r * v(ar.sin() * 0.95, -0.55 + 1.3 * u, ar.cos() * (0.95 - 0.3 * u))))
                .collect::<Vec<_>>();
            let line = trace(&f, &rays, 0.02, 5.0);
            grooves(&mut f, &line, 0.11 * HS, 0.08);
        }
        for sx in [-1.0, 1.0] {
            // folds hanging from the point and down the sides
            let rays = linspace(0.0, 1.0, 5)
                .map(|u| (hc, head_r * v(sx * (0.5 + 0.4 * u), 0.9 + 0.3 * u, 0.6 - 1.5 * u)))
                .collect::<Vec<_>>();
            let line = trace(&f, &rays, 0.02, 5.0);
            grooves(&mut f, &line, 0.12 * HS, 0.08);
            let rays =
                linspace(0.0, 1.0, 5).map(|u| (hc, head_r * v(sx * 1.0, -0.3 + 0.4 * u, -0.2 - 1.2 * u))).collect::<Vec<_>>();
            let line = trace(&f, &rays, 0.02, 5.0);
            grooves(&mut f, &line, 0.12 * HS, 0.08);
        }
    }
    // cloth bands on the shins, wrapped feet with the toes out
    for sx in [-1.0, 1.0] {
        let (kkk, aa) = (knees[sx], ankles[sx]);
        let ax = (aa - kkk).unit();
        let u = ax.cross(v(0.3, 0.6, 0.2)).unit();
        let vv = ax.cross(u);
        for (j, t) in linspace(0.62, 0.98, 5).enumerate() {
            // spiral bands, overlapping
            let c0 = kkk + (aa - kkk) * t;
            let tilt = ax * 0.3 * (if j % 2 == 1 { 1.0 } else { -1.0 });
            let mut ring = Vec::new();
            for a in arange(0.0, 361.0, 30.0).map(f64::to_radians).collect::<Vec<_>>() {
                let d = u * a.cos() + vv * a.sin() + tilt * a.cos();
                if let Some(p) = f.surface_point(c0, d, 3.0) {
                    ring.push(p);
                }
            }
            biped::tube_even(&mut f, &ring, cfg.r_feature(0.33), 0.12, false);
        }
        let [a, fw, fc] = feet[sx];
        let sd = fw.cross(v(0.0, 0.0, 1.0));
        for t in [-0.4, 0.15, 0.7] {
            // wrapping bands across the foot
            let along = 1.35 + t * 1.2;
            let c0 = v(a[0] + fw[0] * along, a[1] + fw[1] * along, g + 0.7);
            let mut ring = Vec::new();
            for b in arange(0.0, 181.0, 20.0).map(f64::to_radians).collect::<Vec<_>>() {
                let d = sd * b.cos() + v(0.0, 0.0, 1.0) * b.sin() + fw * 0.25 * (if t > 0.0 { 1.0 } else { -1.0 });
                if let Some(p) = f.surface_point(c0, d, 3.0) {
                    ring.push(p);
                }
            }
            biped::tube_even(&mut f, &ring, cfg.r_feature(0.33), 0.12, false);
        }
        for (j, x) in [-0.6_f64, -0.2, 0.2, 0.55, 0.85].into_iter().enumerate() {
            // bare toes poking out of the wrappings
            let mut tp = fc + fw * (1.75 - 0.25 * x.abs()) + sd * x * 1.0 * -sx;
            tp[2] = g + 0.32 - 0.04 * j as f64;
            let rr = if j == 0 { 0.36 } else { 0.3 };
            f.add(Ellipsoid(tp, v(rr, rr * 1.25, rr), basis(v(0.0, 0.0, 1.0), fw)), 0.15);
            if !cfg.fdm {
                // nails
                f.sub(
                    Ellipsoid(tp + fw * rr * 0.9 + v(0.0, 0.0, 0.12), v(rr * 0.6, 0.1, rr * 0.4), basis(fw, v(0.0, 0.0, 1.0))),
                    0.04,
                );
            }
        }
    }
    // crook: knotted staff from the ground, hook curling forward, rag tied below it
    let hdd = v(0.08, -0.05, 1.0).unit();
    let base_p = v(hand_r[0] - hdd[0] * (hand_r[2] - g) / hdd[2], hand_r[1] - hdd[1] * (hand_r[2] - g) / hdd[2], hh - 0.2);
    let rs = cfg.r_haft(0.5);
    let top = hand_r + hdd * 7.6;
    biped::tube(
        &mut f,
        &[base_p, base_p + (top - base_p) * 0.5 + v(0.08, 0.05, 0.0), top],
        &[rs * 1.1, rs, rs * 0.95],
        0.05,
        false,
    );
    for t in [0.18, 0.42, 0.86] {
        // knots
        f.add(Sphere(base_p + (top - base_p) * t + v(0.12, -0.08, 0.0), rs * 1.35), 0.1);
    }
    let ccc = top + v(0.0, -1.25, 0.0);
    let hook = linspace(-90.0, 120.0, 12)
        .map(f64::to_radians)
        .map(|a| ccc + (v(0.0, a.sin(), 0.0) * -1.0 + v(0.0, 0.0, a.cos())) * 1.25)
        .collect::<Vec<_>>();
    biped::tube_even(&mut f, &[&[top][..], &hook].concat(), rs * 0.95, 0.05, false);
    f.add(Sphere(hook[hook.len() - 1], rs * 1.05), 0.06);
    let rag = top - hdd * 0.8;
    f.add(Cone(rag - hdd * 0.35, rag + hdd * 0.35, rs + 0.35, rs + 0.35), 0.12); // rag knot
    for (j, d) in [v(0.35, 0.5, -1.0), v(-0.1, 0.65, -1.0)].into_iter().enumerate() {
        // rag ends
        let e = rag + d * (1.8 - 0.4 * j as f64);
        f.add(
            Cuboid(
                rag + (e - rag) * 0.5,
                v(0.35, 0.25 + cfg.pick(0.0, 0.1), (e - rag).len() / 2.0),
                0.12,
                basis(e - rag, v(1.0, 0.0, 0.0)),
            ),
            0.1,
        );
    }
    f.apply_ops(&human::grip_ops(cfg, hand_r, hdd, v(-1.0, 0.1, 0.1), rs, 1.08, 1.0, 245.0, true));
    // bowl on the upturned left palm, fingers curled up its side
    f.apply_ops(&pose::open_hand(cfg, bowl_c + v(0.05, 0.75, -0.9), v(0.0, -1.0, 0.1), v(0.0, 0.0, 1.0), 1.08, 0.6));
    let (rb, hbb) = (1.65, 0.95);
    let outer = Ellipsoid(bowl_c, v(rb, rb, hbb * 1.4), M3::ID);
    let above = Cuboid(bowl_c + v(0.0, 0.0, 2.0), v(3.0, 3.0, 2.0), 0.0, M3::ID);
    let inner =
        Ellipsoid(bowl_c + v(0.0, 0.0, 0.1), v(rb - cfg.pick(0.45, 0.7), rb - cfg.pick(0.45, 0.7), hbb * 1.4 - 0.45), M3::ID);
    f.add(Diff(Diff(outer, above, 0.05), inner, 0.08), 0.08);
    f.add(Cone(bowl_c + v(0.0, 0.0, -hbb * 1.3), bowl_c + v(0.0, 0.0, -hbb * 1.05), 0.8, 0.8), 0.12); // foot ring
    let ring = arange(0.0, 361.0, 15.0)
        .map(f64::to_radians)
        .map(|a| bowl_c + v((rb - 0.2) * a.cos(), (rb - 0.2) * a.sin(), -0.05))
        .collect::<Vec<_>>();
    biped::tube_even(&mut f, &ring, cfg.r_feature(0.32), 0.06, false); // rolled rim
    for (qq, n) in [(v(0.2, 0.1, -0.85), v(0.15, 0.0, 1.0)), (v(-0.45, -0.3, -0.75), v(-0.3, 0.2, 1.0))] {
        // coins
        f.add(Disc(bowl_c + qq, n.unit(), 0.48, cfg.pick(0.15, 0.3), 0.1), 0.03);
    }
    for x in [-0.6, -0.2, 0.2, 0.6] {
        // fingertips curled up the bowl's side
        let qq = bowl_c + v(x * 1.6, -rb * 0.55 - 0.1, -0.55);
        f.add(Cone(qq + v(0.0, 0.45, -0.45), qq + v(0.0, -0.25, 0.2), cfg.r_feature(0.26), cfg.r_feature(0.23)), 0.12);
    }
    // base vignette
    f.apply_ops(&props);
    if !cfg.fdm {
        // ripple rings round the crook's foot in the puddle
        for rr in [0.75, 1.2] {
            f.sub(Ring(v(base_p[0], base_p[1], hh + 0.5), UP.unit(), rr, 0.07), 0.03);
        }
    }
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let cz = head_c + head_r * (CRANIUM.0 * HS);
    let head_top = cz[2] + HS * head_r.inv(UP).zip(CRANIUM.1, |a, b| a * b).len() - hh;
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
