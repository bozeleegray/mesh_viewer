//! Trunks, roots, leaves and chains, from `village/vkit_organic.py`.
use crate::geom::{linspace, modulo, v, M3, V3};
use crate::kits::village::{
    arange, at, bounds, bx, chain, cone, cyl, cylinder, hull, place, revolve, rod, section, sphere, union,
};
use crate::rng::Rng;
use crate::{Cfg, Manifold};
use std::f64::consts::PI;

/// One leaf: an elliptic plate t thick (1.0 mm resin, 1.3 mm FDM) with square edges (a lens-shaped
/// leaf thins to nothing at its rim) and a low dome on top, pitched up by tilt degrees towards its tip
/// so no face looks straight down.
pub fn leaf(cfg: &Cfg, p: V3, yaw: f64, tilt: f64, size: f64) -> Manifold {
    let t = cfg.pick(1.0, 1.3);
    let sg = cfg.seg(20);
    let plate = cyl(0.0, 0.0, -t / 2.0, 1.0, t, sg).scale(size, size * 0.48, 1.0);
    let dome = sphere(1.0, cfg.seg(16))
        .scale(size * 0.8, size * 0.32, 0.35)
        .translate(0.0, 0.0, t / 2.0 - 0.1);
    let lf = union(&[plate, dome]).translate(size * 0.85, 0.0, 0.0);
    at(&lf.rotate(0.0, -tilt, yaw), p)
}

/// Flat elliptic leaf plate L x W (half-axes) and t thick, with square edges, laid in the frame whose
/// columns R are (length, width, normal), centerd on point p (half sunk when p is on a surface).
pub fn leaf_plate(cfg: &Cfg, r: M3, p: V3, l: f64, w: f64, t: f64) -> Manifold {
    let lf = cylinder(t, 1.0, 1.0, cfg.seg(16))
        .scale(l, w, 1.0)
        .translate(0.0, 0.0, -t / 2.0);
    place(&lf, r, p)
}

/// Revolved trunk at (x, y) from z0 to z1 with radius r_of_z(z) and (resin and FDM) lengthwise bark
/// ridges standing 0.4 mm proud. z_ridge: height range of the ridges, if not the whole trunk.
pub fn bark_trunk(
    cfg: &Cfg,
    x: f64,
    y: f64,
    z0: f64,
    z1: f64,
    r_of_z: &dyn Fn(f64) -> f64,
    rng: &mut Rng,
    n_ridge: i64,
    z_ridge: Option<[f64; 2]>,
) -> Manifold {
    let zs = linspace(z0, z1, 24).collect::<Vec<_>>();
    let prof = [
        vec![[0.0, z0]],
        zs.iter()
            .copied()
            .map(|z| [r_of_z(z), z])
            .collect::<Vec<_>>(),
        vec![[0.0, z1]],
    ]
    .concat();
    let body = revolve(&section(&prof), cfg.seg(48)).translate(x, y, 0.0);
    let rr = cfg.r_haft(0.55);
    let [zr0, zr1] = z_ridge.unwrap_or([z0 + 0.5, z1 - 1.0]);
    let mut ridges: Vec<Manifold> = Vec::new();
    for k in 0..n_ridge {
        let a = 2.0 * PI * (k as f64 + rng.uniform(-0.25, 0.25)) / n_ridge as f64;
        let za = zr0 + rng.uniform(0.0, 2.0);
        let zb = zr1 - rng.uniform(0.0, 4.0);
        if zb - za < 4.0 {
            continue;
        }
        let mut pts: Vec<V3> = Vec::new();
        for z in linspace(za, zb, 10) {
            let r = r_of_z(z) + 0.4 - rr;
            let aa = a + 0.05 * (z * 0.2 + k as f64).sin();
            pts.push(v(x + r * aa.cos(), y + r * aa.sin(), z));
        }
        ridges.push(chain(&pts, &[rr], cfg.seg(12)));
    }
    union(&[vec![body], ridges].concat())
}

/// Buttress roots of a trunk of radius r0 at (x, y), one per angle (degrees): each a hull from a bulge on
/// the trunk foot at z_top down to a flattened tip `reach` mm out on the plate, whose top is z_plate.
pub fn buttress_roots(
    cfg: &Cfg,
    x: f64,
    y: f64,
    r0: f64,
    angles: &[f64],
    rng: &mut Rng,
    z_top: f64,
    reach: f64,
    z_plate: f64,
) -> Manifold {
    let mut out: Vec<Manifold> = Vec::new();
    for a in angles.iter().copied() {
        let (c, s) = (a.to_radians().cos(), a.to_radians().sin());
        let l = r0 + reach * rng.uniform(0.85, 1.1);
        let inner =
            sphere(1.7, cfg.seg(16)).translate(x + (r0 - 0.6) * c, y + (r0 - 0.6) * s, z_top);
        let mid = sphere(1.0, cfg.seg(16)).scale(1.9, 1.9, 1.3).translate(
            x + (r0 + 0.45 * (l - r0)) * c,
            y + (r0 + 0.45 * (l - r0)) * s,
            z_plate + 1.0,
        );
        let tip = sphere(1.0, cfg.seg(16)).scale(1.3, 1.3, 0.8).translate(
            x + l * c,
            y + l * s,
            z_plate - 0.1,
        );
        out.extend([hull(&[inner, mid.clone()]), hull(&[mid, tip])]);
    }
    union(&out)
}

/// Leaves round a branch point p, fanned about azimuth d: flattened ellipsoids 1.0 mm (resin) / 1.2 mm
/// (FDM) thick, tilted so no face looks straight down.
pub fn leaf_spray(cfg: &Cfg, p: V3, d: f64, rng: &mut Rng, n: i64, size: f64) -> Manifold {
    let t = cfg.pick(1.0, 1.2);
    let mut out: Vec<Manifold> = Vec::new();
    for _ in 0..n {
        let a = d + rng.uniform(-70.0, 70.0);
        let tilt = rng.uniform(25.0, 40.0);
        let off = v(a.to_radians().cos(), a.to_radians().sin(), 0.0) * size * 0.9;
        let lf = sphere(1.0, cfg.seg(16)).scale(size, size * 0.5, t / 2.0);
        out.push(at(
            &lf.rotate(0.0, -tilt, a),
            p + off + V3([0.0, 0.0, rng.uniform(-0.5, 0.8)]),
        ));
    }
    union(&out)
}

/// Pointed leaf shingle lying on a surface: base at p, tip pointing along unit d (down-slope), face
/// normal n. Tip lifted by `lift` degrees off the surface; a raised midrib on top.
pub fn leaf_shingle(cfg: &Cfg, p: V3, d: V3, n: V3, l: f64, w: f64, t: f64, lift: f64) -> Manifold {
    let sg = cfg.seg(16);
    let blade = hull(&[
        cyl(0.0, 0.0, -t / 2.0, 1.0, t, sg)
            .scale(l * 0.42, w / 2.0, 1.0)
            .translate(l * 0.45, 0.0, 0.0),
        sphere(t / 2.0, cfg.seg(12)).translate(l, 0.0, 0.0),
    ]);
    let rib = rod(
        v(0.6, 0.0, t / 2.0 - 0.15),
        v(l * 0.85, 0.0, t / 2.0 - 0.15),
        cfg.pick(0.35, 0.5),
        cfg.seg(8),
    );
    let lf = union(&[blade, rib]).rotate(0.0, -lift, 0.0);
    let d = d;
    let n = n;
    let y = n.cross(d);
    let m = (M3([d, y, n]), p);
    place(&lf, m.0, m.1)
}

/// Overlapping rows of leaf shingles for a conical roof on the Z axis, from the eave (radius r_e) up to
/// radius r_min. z_of_r(r): height of the cone's outer face; pitch: its slope in degrees; row: spacing of
/// the rows down the slope. Alternate rows are offset by half a leaf. Returns a list of solids, sunk 0.25 mm
/// into the face; union them with the cone.
pub fn leaf_shingle_cone(
    cfg: &Cfg,
    r_e: f64,
    z_of_r: &dyn Fn(f64) -> f64,
    rng: &mut Rng,
    pitch: f64,
    l: f64,
    w: f64,
    row: f64,
    r_min: f64,
) -> Vec<Manifold> {
    let big_p = pitch.to_radians();
    let t = cfg.pick(0.9, 1.3);
    let s_len = r_e / big_p.cos();
    let (mut leaves, mut k, mut s) = (Vec::new(), 0, 2.2);
    while s < s_len - 4.0 {
        let r = r_e - (s + l * 0.8) * big_p.cos();
        if r < r_min {
            break;
        }
        let n = ((2.0 * PI * r / (w * 0.82)) as i64).max(5);
        let off = 0.5 * modulo(k as f64, 2.0);
        for j in 0..n {
            let phi = 2.0 * PI * (j as f64 + off + rng.uniform(-0.08, 0.08)) / n as f64;
            let u = v(phi.cos(), phi.sin(), 0.0);
            let dvec = u * big_p.cos() + v(0.0, 0.0, -big_p.sin());
            let nvec = u * big_p.sin() + v(0.0, 0.0, big_p.cos());
            let p = v(r * phi.cos(), r * phi.sin(), z_of_r(r)) - nvec * 0.25;
            let lk = l * rng.uniform(0.92, 1.08);
            leaves.push(leaf_shingle(
                cfg,
                p,
                dvec,
                nvec,
                lk,
                w * rng.uniform(0.92, 1.08),
                t,
                8.0,
            ));
        }
        s += row;
        k += 1;
    }
    leaves
}

/// Living branches woven over a round wall of outer radius R centerd on c, from z0 to z1: n shoots lean
/// left and n lean right (`lean` degrees off vertical), and at each crossing one passes over the other,
/// alternating along every shoot (a plain weave). They stand on root knuckles at the wall foot. Union the
/// result with the wall before its openings are cut. skip(a_deg, z) -> True leaves a stretch out, for
/// example round a window.
pub fn living_wall(
    cfg: &Cfg,
    c: [f64; 2],
    big_r: f64,
    z0: f64,
    z1: f64,
    n: i64,
    lean: f64,
    r: f64,
    amp: f64,
    skip: Option<&dyn Fn(f64, f64) -> bool>,
) -> Manifold {
    // radians of turn per mm of height
    let k = lean.to_radians().tan() / big_r;
    // height between crossings along a shoot
    let hc = PI / (n as f64 * k);
    let nz = (((z1 - z0) / (hc / 8.0)).ceil() as i64 + 1).max(8) as usize;
    let zs = linspace(z0, z1, nz).collect::<Vec<_>>();
    let mut out: Vec<Manifold> = Vec::new();
    for i in 0..n {
        for s in [-1.0, 1.0] {
            let mut run: Vec<V3> = Vec::new();
            for z in zs.iter().copied() {
                let a = 2.0 * PI * i as f64 / n as f64 + s * k * (z - z0);
                let rr = big_r + 0.15 + s * amp * (PI * (z - z0) / hc).cos();
                if skip.is_some_and(|f| f(a.to_degrees(), z)) {
                    if run.len() > 1 {
                        out.push(chain(&run, &[r], cfg.seg(16)));
                    }
                    run = Vec::new();
                    continue;
                }
                run.push(v(c[0] + rr * a.cos(), c[1] + rr * a.sin(), z));
            }
            if run.len() > 1 {
                out.push(chain(&run, &[r], cfg.seg(16)));
            }
        }
        let a = 2.0 * PI * i as f64 / n as f64;
        if !skip.is_some_and(|f| f(a.to_degrees(), z0)) {
            out.push(sphere(1.0, cfg.seg(16)).scale(2.0, 2.0, 1.2).translate(
                c[0] + (big_r + 0.6) * a.cos(),
                c[1] + (big_r + 0.6) * a.sin(),
                z0 - 0.2,
            ));
        }
    }
    union(&out)
}

/// Branches that cradle a platform whose flat underside is at z_top. Each limb leaves the trunk at (x, y) (radius r_of_z(z)),
/// sweeps up and out no flatter than 45 degrees, and forks into two arms, spread `fork` degrees either side, that end in flat
/// pads `reach` mm from the trunk axis. The pads stop `gap` below z_top, so piles or a joint carry the platform and set its
/// height. angles in degrees; r: limb radius.
#[allow(clippy::too_many_arguments)]
pub fn cradle(
    cfg: &Cfg,
    x: f64,
    y: f64,
    r_of_z: &dyn Fn(f64) -> f64,
    z_top: f64,
    angles: &[f64],
    reach: f64,
    rng: &mut Rng,
    r: f64,
    fork: f64,
    gap: f64,
) -> Manifold {
    let seg = cfg.seg(20);
    let on = |rad: f64, ang: f64, z: f64| v(x + rad * ang.to_radians().cos(), y + rad * ang.to_radians().sin(), z);
    let z_pad = z_top - gap;
    let rt = r_of_z(z_pad);
    let rf = rt + 0.45 * (reach - rt); // fork radius
    let mut out = Vec::new();
    for &a in angles {
        let tip = [-1.0, 1.0].map(|s| on(reach, a + s * fork * rng.uniform(0.9, 1.1), z_pad));
        let f = on(rf, a, z_pad);
        let arm = tip.iter().map(|p| (p[0] - f[0]).hypot(p[1] - f[1])).fold(0.0, f64::max);
        let zf = z_pad - 1.08 * arm; // arms rise just over 45 degrees
        let z0 = zf - 1.15 * (rf - rt) - 1.0;
        let root = on(r_of_z(z0) - 0.8, a, z0);
        let mid = on((rt + rf) / 2.0, a, (z0 + zf) / 2.0 - 0.3);
        out.push(chain(&[root, mid, on(rf, a, zf)], &[r * 1.25, r, r * 0.9], seg));
        for p in tip {
            out.push(chain(&[on(rf, a, zf), p - v(0.0, 0.0, 1.2)], &[r * 0.9, r * 0.68], seg));
            out.push(cone(p[0], p[1], z_pad - 1.2, 0.7 * r, r, 1.2, seg));
        }
    }
    let m = union(&out);
    let b = bounds(&m);
    &m ^ &bx(b[0] - 1.0, b[3] + 1.0, b[1] - 1.0, b[4] + 1.0, b[2] - 1.0, z_top - gap)
}

/// Pie slice of radius r between the angles a0 and a1 (radians) round the Z axis.
fn pie(r: f64, a0: f64, a1: f64, z0: f64, z1: f64) -> Manifold {
    let n = (((a1 - a0) / 0.2).ceil() as usize).max(2);
    let pts: Vec<[f64; 2]> = std::iter::once([0.0, 0.0]).chain(linspace(a0, a1, n + 1).map(|a| [r * a.cos(), r * a.sin()])).collect();
    Manifold::extrude(&section(&pts), z1 - z0).translate(0.0, 0.0, z0)
}

/// Woven-reed texture round a round wall of outer radius r: vertical stakes, and horizontal withies passing alternately in
/// front of and behind them, rows offset by one stake.
pub fn woven_wall(cfg: &Cfg, r: f64, z0: f64, z1: f64, n_stakes: usize) -> Manifold {
    let seg = cfg.seg(128);
    let h = cfg.pick(1.0, 1.2);
    let rows = arange(z0 + 0.1, z1 - h, h + 0.14);
    let ann = |ro: f64, z: f64| &cyl(0.0, 0.0, z, ro, h, seg) - &cyl(0.0, 0.0, z - 1.0, r - 0.6, h + 2.0, seg);
    let da = 2.0 * PI / n_stakes as f64;
    let mut parts = vec![union(&rows.iter().map(|&z| ann(r + 0.15, z)).collect::<Vec<_>>())];
    for p in 0..2 {
        let hi = union(&rows.iter().skip(p).step_by(2).map(|&z| ann(r + 0.45, z)).collect::<Vec<_>>());
        let wedge = |j: usize| pie(r + 2.0, j as f64 * da, (j + 1) as f64 * da, z0 - 1.0, z1 + 1.0);
        parts.push(&hi ^ &union(&(p..n_stakes).step_by(2).map(wedge).collect::<Vec<_>>()));
    }
    let sr = cfg.pick(0.55, 0.65);
    parts.extend((0..n_stakes).map(|j| j as f64 * da).map(|a| cyl((r + 0.2) * a.cos(), (r + 0.2) * a.sin(), z0, sr, z1 - z0, cfg.seg(12))));
    union(&parts)
}
