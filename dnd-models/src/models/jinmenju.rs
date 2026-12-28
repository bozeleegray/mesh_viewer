//! Jinmenju, Medium, 25 mm base: the human-faced tree of Japanese folklore (Toriyama Sekien, after Chinese tales), a
//! tree that grows in deep mountain valleys and bears flowers shaped like human heads, which say nothing but laugh
//! constantly, and if they laugh too much they fall from the branch. A gnarled old tree spreads its branches over a
//! valley stream on the left edge of the base, hung with laughing human-headed fruits on stalks round its front and
//! sides, one fallen fruit lying at the water's edge.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, V3, linspace, v};
use crate::kits::common::over;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Displace, Ellipsoid, Field, Func, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const TRUNK_AXIS: V3 = v(0.5, 2.7, 0.0);
/// Rotate v about the unit axis by deg (Rodrigues).
fn rot_part(vv: V3, axis: V3, deg: f64) -> V3 {
    let a = deg.to_radians();
    let axis = axis.unit();
    vv * a.cos() + axis.cross(vv) * a.sin() + axis * axis.dot(vv) * (1.0 - a.cos())
}

/// A flat pointed ovate leaf from base along a (half-length ln, half-width w), face normal nrm.
fn leaf(cfg: &Cfg, f: &mut Field, base: V3, a: V3, nrm: V3, ln: f64, w: f64) {
    let t = 0.37;
    let nn = (nrm - a * nrm.dot(a)).unit();
    let sd = nn.cross(a);
    let c = base + a * ln;
    let tmin = cfg.r_feature(0.3) * 0.9; // tip half-width, so the point stays printable
    let blade = move |p: V3| {
        // pointed ovate outline in the leaf plane, even thickness 2 t, rounded rim
        let (dx, dy, dz) = (p[0] - c[0], p[1] - c[1], p[2] - c[2]);
        let u = dx * sd[0] + dy * sd[1] + dz * sd[2];
        let vv = (dx * a[0] + dy * a[1] + dz * a[2]) / ln;
        let wv = (1.0 - vv * vv).clamp(0.0, 1.0);
        let half = (w * wv.sqrt() * (1.0 - 0.3 * vv)).max(tmin); // broadest below the middle, drawn out to a blunt tip
        let d2 = (u.abs() - half).max((vv.abs() - 1.0) * ln * 0.5);
        let dn = (dx * nn[0] + dy * nn[1] + dz * nn[2]).abs() - (t - 0.12);
        ((d2 + 0.12).max(0.0).powi(2) + dn.max(0.0).powi(2)).sqrt() + (d2 + 0.12).max(dn).min(0.0) - 0.12
    };
    let e = ln + 0.3;
    f.add(Func(blade, c - V3::splat(e), c + V3::splat(e)), 0.05);
    f.add(Cone(base - a * 0.2, c - a * ln * 0.75, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05); // leaf stalk
    if !cfg.fdm {
        // midrib
        f.sub(Cone(c - a * ln * 0.6 + nn * (t + 0.03), c + a * ln * 0.8 + nn * (t + 0.03), 0.08, 0.06), 0.02);
    }
}

/// A five-petalled blossom centred c facing nrm, with a domed centre.
fn flower(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, s: f64) {
    let nrm = nrm.unit();
    let e1 = (if nrm[2].abs() < 0.95 { nrm.cross(v(0.3, 0.2, 0.9)) } else { nrm.cross(v(1.0, 0.0, 0.0)) }).unit();
    let e2 = nrm.cross(e1);
    for i in 0..5 {
        let ang = 2.0 * PI * i as f64 / 5.0;
        let d = e1 * ang.cos() + e2 * ang.sin();
        let rr = M3([nrm.cross(d), d, nrm]);
        f.add(Ellipsoid(c + d * 0.48 * s + nrm * 0.12 * s, v(0.36 * s, 0.42 * s, 0.32), rr), 0.06);
    }
    f.add(Sphere(c + nrm * 0.25 * s, 0.34 * s), 0.08);
    if !cfg.fdm {
        for i in 0..5 {
            // stamen beads
            let ang = 2.0 * PI * (i as f64 + 0.5) / 5.0;
            let d = e1 * ang.cos() + e2 * ang.sin();
            f.sub(Sphere(c + nrm * 0.58 * s + d * 0.2 * s, 0.09), 0.02);
        }
    }
}

/// A leaf spray on a short twig from bough point p heading out: a fan of six or seven leaves, and a blossom.
fn spray(cfg: &Cfg, f: &mut Field, p: V3, out: V3, rng: &mut Rng, blossom: bool) -> V3 {
    let out = v(out[0], out[1], 0.0).unit();
    let q = p + out * 0.9 + v(0.0, 0.0, 0.9);
    f.add(
        Tube::new(
            &[p, p + out * 0.5 + v(0.0, 0.0, 0.6), q],
            &[cfg.r_feature(0.38), cfg.r_feature(0.32), cfg.r_feature(0.3)],
            false,
        ),
        0.12,
    );
    let n = rng.integers(5, 6) as usize + usize::from(rng.unit() < 0.3);
    for i in 0..n {
        let yaw = -150.0 + 300.0 * i as f64 / (n - 1) as f64 + rng.uniform(-10.0, 10.0);
        let a = rot_part(out, UP, yaw);
        let a = (a + v(0.0, 0.0, rng.uniform(-0.3, 0.5))).unit();
        let side = a.cross(v(0.0, 0.0, 1.0));
        let nrm = rot_part(rot_part(v(0.0, 0.0, 1.0), side, rng.uniform(-15.0, 15.0)), a, rng.uniform(-30.0, 30.0));
        leaf(cfg, f, q, a, nrm, rng.uniform(1.35, 1.65), rng.uniform(0.8, 0.95));
    }
    if blossom {
        flower(cfg, f, q + v(0.0, 0.0, 0.85) + out * 0.3, (out * 0.6 + v(0.0, 0.0, 1.0)).unit(), 1.6);
    }
    q
}

/// A laughing human head-fruit centred c facing fwd, scale s (head radius ~0.95 s).
/// expr: giggle (crescent eyes, small open smile, round cheeks), guffaw (head thrown back, wide-open mouth with
/// teeth and tongue, raised brows), smirk (one eye laughing, one half-lidded, lopsided grin and a dimple) or
/// chortle (squeezed eyes, broad toothy grin). Every face carries crow's-feet laugh lines at the eye corners and
/// nasolabial folds. Returns the crown point (where the stalk and calyx meet the head).
fn face(cfg: &Cfg, f: &mut Field, c: V3, fwd: V3, s: f64, expr: &str, hair: &str, roll: f64, crown_up: Option<V3>) -> [V3; 2] {
    let mut fwd = fwd.unit();
    let mut side = fwd.cross(v(0.0, 0.0, 1.0)).unit();
    if expr == "guffaw" {
        // thrown back
        fwd = rot_part(fwd, side, 24.0).unit();
    }
    let mut up = side.cross(fwd).unit();
    if roll != 0.0 {
        (side, up) = (rot_part(side, fwd, roll), rot_part(up, fwd, roll));
    }
    let rh = M3([side, fwd, up]);
    let ll = |u: f64, w: f64, vv: f64| c + side * u * s + fwd * w * s + up * vv * s;
    let g = cfg.pick(0.07 * s + 0.025, 0.24); // groove radius
    // head, jaw, cheeks, ears
    f.add(Ellipsoid(c, v(0.88 * s, 0.9 * s, 1.0 * s), rh), 0.0);
    f.add(Sphere(ll(0.0, 0.38, -0.5), 0.48 * s), 0.3); // jaw and chin
    let ch = match expr {
        "giggle" => [0.34, -0.12],
        "guffaw" => [0.32, -0.08],
        "smirk" => [0.3, -0.18],
        _ => [0.34, -0.1],
    };
    for sx in [-1.0, 1.0] {
        let [mut r_c, mut v_c] = ch;
        if expr == "smirk" && sx == 1.0 {
            (r_c, v_c) = (0.34, -0.06); // the smirking side's cheek pushed up
        }
        f.add(Sphere(ll(sx * 0.42, 0.52, v_c), r_c * s), 0.18);
        // ear
        f.add(
            Ellipsoid(
                ll(sx * 0.86, -0.05, 0.0),
                v((0.15 * s).max(cfg.r_feature(0.3) * 0.6), (0.2 * s).max(cfg.r_feature(0.3) * 0.7), 0.3 * s),
                rh,
            ),
            0.08,
        );
    }
    f.add(Sphere(ll(0.0, 0.88, 0.02), 0.17 * s), 0.1); // nose
    f.add(Cone(ll(0.0, 0.84, 0.24), ll(0.0, 0.9, 0.04), (0.1 * s).max(cfg.r_feature(0.3) * 0.5), 0.14 * s), 0.1); // bridge
    for sx in [-1.0, 1.0] {
        f.add(Sphere(ll(sx * 0.13, 0.82, -0.04), 0.1 * s), 0.06); // nostril wings
    }
    if expr == "guffaw" {
        for sx in [-1.0, 1.0] {
            // raised brows
            f.add(
                Tube::new(
                    &[ll(sx * 0.14, 0.86, 0.44), ll(sx * 0.33, 0.82, 0.5), ll(sx * 0.5, 0.7, 0.44)],
                    &vec![0.09 * s; 3],
                    false,
                ),
                0.08,
            );
        }
    }
    let sp = |f: &Field, u: f64, vv: f64, out: f64| {
        let w = (1.0 - (u / 0.9).powi(2) - vv.powi(2)).max(0.04).sqrt();
        let d = (side * u + fwd * w + up * vv).unit();
        let q = f.surface_point(c, d, 1.5 * s);
        let q = q.map_or(c + d * 0.92 * s, |q| q);
        q + d * out
    };
    let groove = |f: &mut Field, pts: &[[f64; 2]], r: f64| {
        f.sub(
            Tube::new(&pts.iter().copied().map(|[u, vv]| sp(f, u, vv, 0.0)).collect::<Vec<_>>(), &vec![r; pts.len()], false),
            cfg.pick(0.03, 0.12),
        );
    };
    // eyes
    for sx in [-1.0, 1.0] {
        if expr == "smirk" && sx == -1.0 {
            // half-lidded, open eye
            let e = sp(f, -0.33, 0.2, 0.0);
            f.sub(Ellipsoid(e, v(0.17 * s, 0.1 * s, 0.09 * s), rh), 0.03);
            f.add(Sphere(e - fwd * 0.05 * s, 0.09 * s), 0.02);
            groove(f, &[[-0.5, 0.25], [-0.33, 0.31], [-0.16, 0.26]], g * 0.8); // lid crease
        } else {
            let sq = if ["guffaw", "chortle"].contains(&expr) { 0.12 } else { 0.09 };
            groove(f, &[[sx * 0.17, 0.2], [sx * 0.33, 0.2 + sq], [sx * 0.5, 0.2]], g); // closed, laughing crescent
        }
        // crow's feet: three laugh lines fanning out of the outer eye corner
        for dv in cfg.choose(&[0.12, 0.0, -0.12][..], &[0.0]).iter().copied() {
            groove(f, &[[sx * cfg.pick(0.56, 0.64), 0.2 + dv * 0.3], [sx * 0.76, 0.2 + dv]], g * 0.7);
        }
        // nasolabial fold from the nose wing round the cheek to the mouth corner
        let mc = if !(expr == "smirk" && sx == 1.0) { 0.42 } else { 0.46 };
        groove(f, &[[sx * 0.2, 0.0], [sx * 0.34, -0.16], [sx * mc, -0.36]], g * 0.75);
    }
    if expr == "guffaw" && !cfg.fdm {
        // brow creases
        for vv in [0.6, 0.7] {
            groove(f, &[[-0.3, vv], [0.0, vv + 0.03], [0.3, vv]], g * 0.6);
        }
    }
    // mouths
    if expr == "giggle" {
        f.sub(Ellipsoid(sp(f, 0.0, -0.38, 0.0), v(0.26 * s, 0.22 * s, 0.11 * s), rh), 0.04);
        groove(f, &[[-0.34, -0.3], [0.0, -0.48], [0.34, -0.3]], g * 0.8); // smile line
    } else if expr == "guffaw" {
        let m = sp(f, 0.0, -0.4, 0.0);
        f.sub(Ellipsoid(m, v(0.32 * s, 0.4 * s, 0.26 * s), rh), 0.05);
        f.add(Ellipsoid(m - fwd * 0.2 * s - up * 0.15 * s, v(0.2 * s, 0.14 * s, 0.1 * s), rh), 0.04); // tongue
        if !cfg.fdm {
            f.add(Ellipsoid(m - fwd * 0.12 * s + up * 0.2 * s, v(0.24 * s, 0.13 * s, (0.07 * s).max(0.08)), rh), 0.03); // teeth
        }
    } else if expr == "smirk" {
        groove(f, &[[-0.3, -0.42], [-0.05, -0.44], [0.2, -0.38], [0.36, -0.26]], g * 1.1);
        f.sub(Sphere(sp(f, 0.44, -0.3, 0.0), g * 1.2), 0.03); // dimple
    } else {
        // chortle: broad toothy grin
        f.sub(
            Tube::new(
                &[[-0.36, -0.28], [0.0, -0.44], [0.36, -0.28]].into_iter().map(|[u, vv]| sp(f, u, vv, 0.0)).collect::<Vec<_>>(),
                &vec![0.11 * s; 3],
                false,
            ),
            0.04,
        );
        if !cfg.fdm {
            // teeth
            f.add(
                Tube::new(
                    &[[-0.3, -0.3], [0.0, -0.42], [0.3, -0.3]]
                        .into_iter()
                        .map(|[u, vv]| sp(f, u, vv, -0.13 * s))
                        .collect::<Vec<_>>(),
                    &vec![0.07 * s; 3],
                    false,
                ),
                0.02,
            );
        }
    }
    // hair
    let cu = crown_up.map_or((up - fwd * 0.25).unit(), |crown_up| crown_up.unit());
    if hair == "cap" {
        f.add(Ellipsoid(c - fwd * 0.12 * s + up * 0.1 * s, v(0.92 * s, 0.86 * s, 0.96 * s), rh), 0.06);
        if !cfg.fdm {
            for u in [-0.6, -0.3, 0.0, 0.3, 0.6] {
                groove(f, &[[u * 0.8, 0.78], [u, 0.55]], g * 0.6);
            }
        }
    } else if hair == "tuft" {
        let b = sp(f, 0.45, 0.62, 0.0);
        f.add(Cone(b - up * 0.1 * s, b + side * 0.22 * s + up * 0.12 * s, 0.25 * s, cfg.r_feature(0.3)), 0.1);
    } else if hair == "forelock" {
        f.add(
            Tube::new(
                &spline(&[sp(f, 0.05, 0.85, -0.05 * s), sp(f, 0.18, 0.7, 0.05 * s), sp(f, 0.1, 0.55, 0.02 * s)], 2),
                &vec![(0.14 * s).max(cfg.r_feature(0.3) * 0.7); 5],
                false,
            ),
            0.06,
        );
    }
    [c + cu * 0.95 * s, cu]
}

/// Calyx where the stalk meets the head: a domed cup and five pointed sepals lying over the crown.
fn calyx(cfg: &Cfg, f: &mut Field, crown: V3, cu: V3, s: f64) {
    f.add(Sphere(crown + cu * 0.05 * s, 0.26 * s), 0.05);
    let e1 = cu.cross(v(0.31, 0.53, 0.2)).unit();
    let e2 = cu.cross(e1);
    for i in 0..5 {
        let ang = 2.0 * PI * i as f64 / 5.0;
        let d = e1 * ang.cos() + e2 * ang.sin();
        let tip = crown - cu * 0.28 * s + d * 0.6 * s;
        f.add(
            Cone(crown + cu * 0.12 * s + d * 0.12 * s, tip, (0.16 * s).max(cfg.r_feature(0.3)), cfg.r_feature(0.3) * 0.9),
            0.03,
        );
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 8585;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 20.0), cfg.vox(cfg.pick(0.088, 0.096)));
    let nz = Noise3::new(0.8, seed);
    let mut rng = Rng::new(seed);
    let gg = hh + 0.2;
    let xc = |yy: f64| -5.0 + 0.8 * (0.45 * yy + 0.5).sin();
    // stones: on the right, and along the stream bank on the left
    let mut stones = vec![v(7.5, -4.5, 1.2), v(4.0, -8.5, 0.9), v(-3.0, -8.8, 0.8), v(8.4, 2.5, 0.9)];
    for y in [-7.6, -2.2, 2.4, 6.6] {
        stones.push(v(xc(y) + 1.7, y, 0.75 + 0.15 * ((y * 7.0) as usize % 3) as f64));
    }
    for V3([x, y, s]) in stones.iter().copied() {
        f.add(
            Displace(
                Ellipsoid(v(x, y, gg), v(s * 1.3, s, s * 0.7), M3::ID),
                |p: V3| 0.12 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)),
                0.15,
            ),
            0.2,
        );
    }
    // gnarled, twisting trunk with roots
    let tb = v(0.5, 3.5, gg - 0.4);
    let tt = spline(&[tb, tb + v(-0.8, -0.2, 4.0), tb + v(0.6, -0.6, 8.0), tb + v(0.0, -0.8, 11.0)], 4);
    f.add(
        Displace(
            Tube::new(&tt, &linspace(1.9, 1.2, tt.len()).collect::<Vec<_>>(), false),
            |p: V3| 0.2 * nz.at(v(p[0] * 2.5, p[1] * 2.5, p[2] * 0.8)),
            0.25,
        ),
        0.3,
    );
    for a in [-150.0_f64, -90.0, -30.0, 30.0, 90.0, 150.0] {
        let r = a.to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        let b = tb + v(0.0, 0.0, 1.4) + d * 1.4;
        f.add(
            Tube::new(
                &spline(&[b, b + d * 1.6 + v(0.0, 0.0, -1.0), b + d * 2.8 + v(0.0, 0.0, -1.6)], 2),
                &[0.85, 0.7, 0.55, 0.5, 0.45],
                false,
            ),
            0.3,
        );
    }
    // spreading boughs, each with leaf sprays and blossoms along it
    let top = tt[tt.len() - 1];
    let mut boughs = Vec::new();
    let mut tops = Vec::new();
    for (bi, V3([dx, dy, dz])) in
        [v(-7.6, -2.4, 0.8), v(7.0, -3.0, 1.2), v(-4.0, -7.2, 1.6), v(3.8, -7.4, 2.0), v(1.2, 3.6, 3.0), v(-4.6, 3.0, 2.4)]
            .into_iter()
            .enumerate()
    {
        let e = top + v(dx, dy, dz);
        let pp = spline(&[tt[tt.len() - 3], tt[tt.len() - 3] + v(dx * 0.4, dy * 0.4, dz * 0.6 + 0.6), e], 3);
        f.add(Tube::new(&pp, &linspace(0.9, 0.45, pp.len()).collect::<Vec<_>>(), false), 0.3);
        let hd = v(dx, dy, 0.0).unit();
        let last = pp[2..].iter().step_by(2).len() - 1;
        for (j, p) in pp[2..].iter().copied().step_by(2).enumerate() {
            let side = v(-hd[1], hd[0], 0.0) * (if (j + bi) % 2 == 1 { 1.0 } else { -1.0 });
            let out = if j < last { hd * 0.6 + side * 0.8 } else { hd };
            let q = spray(cfg, &mut f, p, out, &mut rng, (j + bi) % 2 == 0 || j == last);
            tops.push(q[2] + 1.4);
        }
        boughs.push(pp);
    }
    // FDM: thicken the tree and canopy
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    // head-fruits on stalks, spread round the front and sides, each with its calyx
    // bough, point index, drop, scale, expression, hair, roll
    let spec = vec![
        (0, 4, 2.3, 1.35, "guffaw", "cap", 0.0),
        (0, 8, 2.0, 1.15, "giggle", "tuft", 12.0),
        (1, 4, 2.6, 1.5, "chortle", "forelock", -8.0),
        (1, 8, 2.0, 1.2, "smirk", "", 0.0),
        (2, 4, 2.4, 1.6, "giggle", "cap", -10.0),
        (2, 8, 2.1, 1.1, "guffaw", "forelock", 0.0),
        (3, 2, 3.2, 1.45, "smirk", "tuft", 8.0),
        (3, 8, 2.4, 1.25, "chortle", "", 0.0),
        (4, 7, 2.2, 1.2, "guffaw", "", 0.0),
        (5, 7, 2.3, 1.3, "giggle", "cap", 10.0),
    ];
    let stalk_r = cfg.r_feature(cfg.pick(0.3, 0.5));
    for (bi, idx, drop, s, expr, hair, roll) in spec.iter().copied() {
        let pp: &[V3] = &boughs[bi];
        let p = pp[idx.min(pp.len() - 1)] - v(0.0, 0.0, 0.3);
        let hd = v(p[0], p[1], 0.0) - TRUNK_AXIS;
        let hd = hd.unit();
        let c = p + v(hd[0] * 0.5, hd[1] * 0.5, -(drop + 0.95 * s));
        let fwd = v(hd[0], hd[1] - 0.9, 0.0).unit();
        let [crown, cu] = face(cfg, &mut f, c, fwd, s, expr, hair, roll, None);
        let mid = (p + crown) / 2.0 + v(hd[0] * 0.25, hd[1] * 0.25, 0.0);
        // stalk
        f.add(
            Tube::new(&spline(&[p, mid, crown + cu * 0.3 * s], 2), &[vec![stalk_r * 1.2], vec![stalk_r; 4]].concat(), false),
            0.1,
        );
        calyx(cfg, &mut f, crown, cu, s);
    }
    // the fallen fruit at the water's edge, still laughing
    let fc = v(xc(-5.0) + 1.0, -5.0, hh + 0.75);
    let [crown, cu] = face(cfg, &mut f, fc, v(0.55, -0.8, 0.55), 1.3, "giggle", "tuft", 0.0, Some(v(-0.9, 0.3, -0.1)));
    calyx(cfg, &mut f, crown, cu, 1.3);
    // snapped stalk stub
    f.add(Tube::new(&[crown + cu * 0.3, crown + cu * 0.9 + v(0.0, 0.0, 0.1)], &[stalk_r, stalk_r], false), 0.08);
    let head_top = tops.iter().copied().fold(f64::MIN, f64::max) - hh;
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Rocky, seed, cfg)?;
    // the valley stream along the left edge: a channel cut into the base with sloped banks, smooth water
    // with ripple lines and a stepping stone; a 1.5 mm lip of rock is left at the rim
    let zb = hh - 1.0;
    let channel = |p: V3| {
        ((p[0] - xc(p[1]) - 1.3 * (p[2] - zb)) * 0.6)
            .max(zb - p[2])
            .max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - cfg.pick(1.5, 2.2)))
    };
    let (lo, hi) = (v(-r_top, -r_top, zb - 0.3), v(-3.0, r_top, hh + 1.0));
    let mut cf = Field::new(lo, hi, cfg.vox(0.08));
    cf.add(Func(channel, lo, hi), 0.0);
    let base = base.difference(&cf.to_solid()?);
    let wt = hh - 0.4;
    let mut wf = Field::new(lo, v(-3.0, r_top, hh + 1.5), cfg.vox(0.09));
    wf.add(Func(move |p: V3| (channel(p) - 0.1).max(p[2] - wt), lo, v(-3.0, r_top, wt + 0.1)), 0.0);
    for (x0, y0, y1) in [(-6.4, -8.5, -3.0), (-8.4, -5.5, 4.5), (-6.6, 1.5, 8.5), (-9.8, -2.5, 1.5), (-7.4, -1.0, 2.0)] {
        // ripples
        let pts = linspace(y0, y1, 9)
            .map(|y| v(x0 + 0.25 * (y * 0.9 + x0).sin() + 0.8 * (0.45 * y + 0.5).sin(), y, wt - 0.08))
            .collect::<Vec<_>>();
        wf.add(Tube::new(&pts, &vec![cfg.r_feature(cfg.pick(0.3, 0.5)); 9], false), 0.05);
    }
    // stepping stone
    wf.add(
        Displace(
            Ellipsoid(v(-8.0, 0.0, wt), v(1.1, 0.9, 0.55), M3::ID),
            move |p: V3| 0.08 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)),
            0.1,
        ),
        0.15,
    );
    wf.floor(zb - 0.2);
    figure(base.union(&wf.to_solid()?).union(&m), &[("head_top", head_top)])
}
