//! Kubikajiri, Medium, 25 mm base: the head-gnawer of Japanese folklore, a yokai said to be the restless ghost of one
//! buried without a head, which roams graveyards at night digging up the dead in search of its own head and gnawing on
//! the skulls it finds. A gaunt, hunched figure in a torn white burial kimono crouches on a dug-up grave mound
//! beside a toppled gravestone, an inscribed grave marker and sotoba planks, a skull clutched to its mouth in long bony
//! fingers, its eyes wild under lank, tangled hair.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, modulo, rot, v};
use crate::kits::common::over;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube, smin};
use crate::{Built, Cfg, Result, figure};

const GLYPHS: [&[[f64; 4]]; 4] = [
    &[[0.0, 0.9, 0.0, -0.8], [-0.8, 0.35, -0.8, -0.8], [0.8, 0.35, 0.8, -0.8], [-0.8, -0.8, 0.8, -0.8]],
    &[
        [-0.8, 0.8, 0.8, 0.8],
        [0.8, 0.8, 0.8, -0.8],
        [0.8, -0.8, -0.8, -0.8],
        [-0.8, -0.8, -0.8, 0.8],
        [0.0, 0.8, 0.0, -0.8],
        [-0.8, 0.0, 0.8, 0.0],
    ],
    &[[-0.05, 0.95, 0.2, 0.62], [-0.7, 0.35, 0.65, 0.35], [0.65, 0.35, -0.55, -0.45], [-0.55, -0.45, 0.95, -0.8]],
    &[
        [-0.9, 0.7, 0.9, 0.7],
        [-0.4, 0.95, -0.4, 0.45],
        [0.4, 0.95, 0.4, 0.45],
        [-0.55, 0.3, 0.55, 0.3],
        [0.55, 0.3, 0.55, -0.2],
        [-0.55, -0.2, 0.55, -0.2],
        [-0.55, 0.3, -0.55, -0.2],
        [0.0, -0.2, 0.0, -0.9],
        [-0.9, -0.9, 0.9, -0.9],
    ],
];
fn tube(pts: &[V3], r0: f64, r1: f64) -> impl Prim {
    Tube::new(pts, &linspace(r0, r1, pts.len()).collect::<Vec<_>>(), false)
}

fn skull(f: &mut Field, c: V3, fwd: V3, s: f64) {
    let fwd = fwd.unit();
    let side = fwd.cross(v(0.0, 0.0, 1.0)).unit();
    let up = side.cross(fwd).unit();
    f.add(Sphere(c, 0.75 * s), 0.1);
    f.add(Ellipsoid(c + fwd * 0.4 * s - up * 0.45 * s, v(0.45 * s, 0.4 * s, 0.3 * s), M3([side, fwd, up])), 0.08); // jaw
    for sx in [-1.0, 1.0] {
        f.sub(Sphere(c + fwd * 0.62 * s + side * sx * 0.34 * s + up * 0.08 * s, (0.2 * s).max(0.17)), 0.03); // sockets
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 11111;
    let (_, hh, r_top) = base_dims(25.0);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 14.0), cfg.vox(0.07));
    let nz = Noise3::new(0.8, seed);
    let mut rng = Rng::new(seed);
    let gg = hh + 0.2;
    // dug-up grave mound with spilled earth and a hole
    let gm = v(0.0, 1.5, gg);
    f.add(
        Displace(Ellipsoid(gm, v(5.0, 4.0, 2.0), M3::ID), |p: V3| 0.25 * nz.at(v(p[0] * 1.5, p[1] * 1.5, p[2] * 1.5)), 0.3),
        0.3,
    );
    let hole = gm + v(3.0, 1.4, 1.45);
    f.sub(Ellipsoid(hole, v(1.3, 1.1, 0.9), M3::ID), 0.3); // the dug hole
    for V3([x, y, s]) in [v(4.0, -3.0, 1.2), v(-4.5, -2.0, 1.0)] {
        // spilled earth
        f.add(
            Displace(
                Ellipsoid(v(x, y, gg), v(s * 1.4, s, s * 0.6), M3::ID),
                |p: V3| 0.15 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)),
                0.18,
            ),
            0.3,
        );
    }
    // the kubikajiri crouched on the mound
    let tt = gg + 1.8;
    let c = vec![-0.5, 0.5];
    let hip = v(c[0], c[1] + 0.8, tt + 1.6);
    for sx in [-1.0, 1.0] {
        // crouched legs, knobbly knees up, long feet
        let kn = v(c[0] + sx * 1.6, c[1] - 1.2, tt + 2.6);
        let ft = v(c[0] + sx * 1.3, c[1] - 1.4, tt + 0.1);
        f.add(Tube::new(&[hip + v(sx * 0.6, 0.0, 0.0), kn, ft + v(0.0, 0.3, 0.3)], &[0.75, 0.45, 0.4], false), 0.2);
        f.add(Sphere(kn, 0.5), 0.12);
        f.add(Ellipsoid(ft + v(0.0, -0.6, 0.12), v(0.48, 1.0, 0.36), M3::ID), 0.1);
    }
    let sp = spline(&[hip, hip + v(0.0, -0.4, 2.0), hip + v(0.0, -1.6, 3.3)], 3);
    f.add(Tube::new(&sp, &[0.95, 0.9, 0.9, 0.95, 1.0, 1.0, 0.95], false), 0.4); // hunched, bony torso
    for i in 0..sp.len() {
        // knobbly spine
        f.add(Sphere(sp[i] + v(0.0, 0.85, 0.2), 0.32), 0.08);
    }
    let ch = sp[sp.len() - 2];
    for j in 0..4 {
        // ribs
        let z = -0.2 - 0.45 * j as f64;
        f.add(
            Tube::new(
                &[ch + v(-0.9, 0.2, z), ch + v(0.0, -0.9, z - 0.2), ch + v(0.9, 0.2, z)],
                &vec![if cfg.r_feature(0.18) == 0.18 { 0.18 } else { 0.22 }; 3],
                false,
            ),
            0.05,
        );
    }
    let top = sp[sp.len() - 1];
    // torn burial kimono (katabira): the torso's own surface thickened by a layer of cloth over the back and the
    // left shoulder (off the right shoulder), falling behind the haunches to a ragged, torn hem on the mound
    let ax = [
        vec![hip + v(0.0, 0.9, -2.6), hip + v(0.0, 0.7, -1.6), hip],
        [2, 4, sp.len() - 1].into_iter().map(|i| sp[i]).collect::<Vec<_>>(),
    ]
    .concat();
    let cx = c[0];
    let ztop = top[2];
    let t_c = 0.34;
    f.map_box(v(cx - 2.8, -2.8, tt - 0.6), v(cx + 2.8, hip[1] + 3.2, ztop + 1.0), |p, d| {
        // d: the bare torso, spine and ribs
        let V3([x, y, z]) = p;
        let xs = cx + (x - cx) / 1.25;
        let (mut best, mut vy) = (1e9, 0.0);
        for w in ax.windows(2) {
            let (a, e) = (w[0], w[1] - w[0]);
            let t = (((xs - a[0]) * e[0] + (y - a[1]) * e[1] + (z - a[2]) * e[2]) / e.dot(e)).clamp(0.0, 1.0);
            let q = a + e * t;
            let dd = ((xs - q[0]).powi(2) + (y - q[1]).powi(2) + (z - q[2]).powi(2)).sqrt();
            if dd < best {
                (best, vy) = (dd, y - q[1]);
            }
        }
        let u = x - cx;
        let ang = u.atan2(vy + 1e-6);
        let low = ((hip[2] + 0.4 - z) / 2.0).clamp(0.0, 1.0);
        let folds = (0.05 + 0.1 * low) * (ang * 7.0 + 1.2 * nz.at(v(x, y, z * 0.3))).sin(); // hanging folds
        let skirt = (best - (1.25 + 0.4 * low)).max(z - (hip[2] + 0.9)) * 0.8; // the fall of cloth behind the haunches
        let cloth = smin(d - t_c, skirt, 0.5) - folds;
        // the back, and the left breast
        let region = (-(vy + 0.1)).min((0.45 + 0.2 * (ztop - z).clamp(0.0, 3.0) - u).max(hip[2] + 0.6 - z));
        let c_top = z - (ztop + 0.6 - (-u - 0.2).max(0.0)); // slipped off the right shoulder
        let saw = (modulo(ang * 0.8 + 0.3, 1.0) - 0.5).abs() * 2.0;
        // torn hem, its tongues trailing into the earth: tongues of cloth with V rips between them
        let zh = if cfg.fdm { tt - 0.5 + 1.2 * saw.max(0.45) } else { tt - 0.6 + 1.6 * saw.max(0.25) };
        smin(d, cloth.max(region * 0.8).max(c_top.max(zh - z) * 0.8), 0.08)
    });
    // earth heaped under the haunches
    f.add(
        Displace(
            Ellipsoid(v(cx, hip[1] + 0.6, tt - 0.1), v(1.9, 2.0, 1.15), M3::ID),
            |p: V3| 0.12 * nz.at(v(p[0] * 3.0, p[1] * 3.0, p[2] * 3.0)),
            0.15,
        ),
        0.3,
    );
    // head: thrust forward off the hunched shoulders, pitched down and rolled to its right so the face shows
    // above the skull it gnaws
    let fwd = v(-0.42, -0.85, -0.3).unit();
    let side0 = fwd.cross(v(0.0, 0.0, 1.0)).unit(); // its right
    let up0 = side0.cross(fwd).unit();
    let roll = 18.0_f64.to_radians();
    let up = (up0 * roll.cos() + side0 * roll.sin()).unit();
    let side = fwd.cross(up).unit();
    let rh = M3([side, fwd, up]);
    let hc = top + v(-0.15, -0.95, 1.05);
    let hp = |a: f64, b: f64, cc: f64| hc + side * a + fwd * b + up * cc;
    f.add(Tube::new(&[top + v(0.0, 0.2, -0.1), hp(0.0, -0.3, -0.55)], &[0.5, 0.42], false), 0.2); // scrawny neck
    f.add(Ellipsoid(hp(0.0, -0.1, 0.12), v(0.85, 0.95, 0.95), rh), 0.2); // cranium
    f.add(Ellipsoid(hp(0.0, 0.45, -0.5), v(0.55, 0.55, 0.42), rh), 0.25); // gaunt jaw and muzzle
    f.add(Ellipsoid(hp(0.0, 0.66, 0.38), v(0.72, 0.24, 0.17), rh), 0.12); // heavy brow ridge
    for sx in [-1.0, 1.0] {
        f.add(Sphere(hp(sx * 0.55, 0.55, -0.02), 0.22), 0.08); // sharp cheekbones
        f.sub(Ellipsoid(hp(sx * 0.5, 0.72, -0.38), v(0.17, 0.2, 0.2), rh), 0.05); // hollow cheeks
        f.sub(Sphere(hp(sx * 0.35, 0.92, 0.17), 0.27), 0.04); // deep sockets
        f.add(Sphere(hp(sx * 0.35, 0.74, 0.17), 0.24), 0.03); // wild, bulging eyes
        f.sub(Sphere(hp(sx * 0.35, 0.99, 0.17), cfg.pick(0.09, 0.12)), 0.01); // pupils
    }
    f.add(Cone(hp(0.0, 0.8, 0.22), hp(0.0, 1.02, -0.12), 0.15, 0.13), 0.06); // hooked nose
    let mp = hp(0.0, 0.9, -0.55);
    f.sub(Ellipsoid(mp + fwd * 0.08, v(0.36, 0.3, 0.19), rh), 0.04); // gaping, gnawing mouth
    if !cfg.fdm {
        for t in linspace(-0.24, 0.24, 5) {
            // bared teeth
            f.add(Sphere(hp(t, 0.86, -0.42), 0.1), 0.01);
            f.add(Sphere(hp(t * 0.9, 0.86, -0.68), 0.09), 0.01);
        }
    }
    // the skull it gnaws, its crown in the mouth, held out by long fingers
    let sk = mp + (fwd + v(0.0, 0.0, -0.75)).unit() * 0.72;
    let skf = v(-0.25, -1.0, 0.35).unit();
    skull(&mut f, sk, skf, 0.85);
    let sks = skf.cross(v(0.0, 0.0, 1.0)).unit();
    // lank, tangled strands of hair: parted on the crown, lying over the scalp, then hanging straight down
    let nh = 15;
    for j in 0..nh {
        let th = (-150.0 + 300.0 * j as f64 / (nh as f64 - 1.0)).to_radians() + rng.uniform(-0.08, 0.08);
        if th.abs() > 115.0_f64.to_radians() {
            // leave the face clear
            continue;
        }
        let dr = side * th.sin() - fwd * th.cos();
        let p0 = hp(0.0, -0.15, 1.04) + dr * 0.15;
        let p1 = hp(0.0, -0.15, 0.78) + dr * 0.72;
        let p2 = hp(0.0, -0.1, 0.05) + dr * 1.0;
        // shorter at the sides
        let ll = rng.uniform(0.9, 1.9) * (if th.abs() < 80.0_f64.to_radians() { 1.0 } else { 0.6 });
        let (jx, jy) = (rng.uniform(-0.35, 0.35), rng.uniform(-0.35, 0.35));
        let p3 = p2 + dr * 0.15 + v(jx * 0.5, jy * 0.5, -0.7);
        let p4 = p3 + v(jx, jy, -ll); // strands wander and cross (tangles)
        f.add(tube(&spline(&[p0, p1, p2, p3, p4], 3), cfg.pick(0.36, 0.32), cfg.pick(0.34, 0.3)), 0.05);
    }
    // long thin arms, long fingers curled round the skull
    for sx in [-1.0, 1.0] {
        let sh = top + v(sx * 1.1, 0.1, -0.1);
        let hd = sk + sks * sx * 0.7 - skf * 0.25 + v(0.0, 0.0, -0.15);
        let el = sh + v(sx * 1.05, -0.8, -1.5);
        f.add(Tube::new(&[sh, el, hd], &[cfg.pick(0.45, 0.52), cfg.pick(0.34, 0.5), cfg.pick(0.3, 0.5)], false), 0.12);
        f.add(Sphere(el, cfg.pick(0.36, 0.55)), 0.08);
        for k in 0..3 {
            // round the back of the
            let q = sk + ((hd - sk) * 0.9 - skf * 0.5 + v(0.0, 0.0, 0.5 * (k as f64 - 1.0))).unit() * 0.7;
            // skull, its face clear
            let q2 = sk + ((hd - sk) * 0.15 - skf * 1.0 + v(0.0, 0.0, 0.45 * (k as f64 - 1.0))).unit() * 0.66;
            f.add(tube(&spline(&[hd, q, q2], 2), cfg.pick(0.33, 0.3), cfg.pick(0.33, 0.3)), 0.03);
        }
        if sx == 1.0 {
            f.add(Cone(sh, el, 0.62, 0.55), 0.12); // the kimono's sleeve over the left arm
            for t in [-0.35_f64, 0.0, 0.35] {
                // its torn, hanging end
                let b = el + v(t * 0.8, 0.25 + t * 0.3, -0.1);
                f.add(Cone(b, b + v(0.15 * t, 0.25, -0.55 - 0.25 * t.abs()), 0.33, cfg.pick(0.3, 0.3)), 0.08);
            }
        }
    }
    let head_top = hp(0.0, -0.1, 1.07)[2] + 0.35 - hh;
    // toppled gravestone, leaning sotoba, a stone lantern, scattered bones
    f.add(Cuboid(v(6.0, 1.0, gg + 0.7), v(0.8, 2.2, 0.75), 0.15, rot(0.0, 0.0, 70.0)), 0.05); // toppled stone
    for (_, V3([x, y, tilt])) in [v(-6.0, 4.5, 8.0), v(-5.0, 5.5, -10.0), v(-3.8, 6.2, 14.0)].into_iter().enumerate() {
        f.add(Cuboid(v(x, y, gg + 2.6), v(0.35, 0.32, 3.2), 0.05, rot(tilt, tilt * 0.5, 0.0)), 0.02);
        f.add(
            Cone(
                v(x + tilt * 0.03, y - tilt * 0.05, gg + 5.7),
                v(x + tilt * 0.035, y - tilt * 0.055, gg + 6.3),
                0.35,
                cfg.r_feature(0.2),
            ),
            0.02,
        );
    }
    // stone toro: base, pole with rings, platform, firebox with fire windows, flared roof with upturned corners, jewel
    let sl = v(6.5, -4.0, gg);
    f.add(Cuboid(sl + v(0.0, 0.0, 0.35), v(1.2, 1.2, 0.4), 0.15, M3::ID), 0.05); // kiso
    f.add(Tube::new(&[sl + v(0.0, 0.0, 0.7), sl + v(0.0, 0.0, 2.7)], &[0.55, 0.5], false), 0.08); // sao
    for &z in if cfg.fdm { &[][..] } else { &[1.0, 2.4] } {
        f.add(Ring(sl + v(0.0, 0.0, z), UP, 0.55, 0.12), 0.04); // rings
    }
    f.add(Cuboid(sl + v(0.0, 0.0, 2.95), v(0.95, 0.95, cfg.pick(0.3, 0.47)), 0.1, M3::ID), 0.05); // chudai
    f.add(Cuboid(sl + v(0.0, 0.0, 3.8), v(0.8, 0.8, 0.6), 0.08, M3::ID), 0.05); // hibukuro
    for d in [[0.0, -1.0], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]].into_iter().take(if cfg.fdm { 2 } else { 4 }) {
        let wo = cfg.pick(0.8, 0.95);
        let ww = cfg.pick(0.3, 0.4);
        let dp = cfg.pick(0.2, 0.25);
        // fire windows
        f.sub(
            Cuboid(
                sl + v(d[0] * wo, d[1] * wo, 3.85),
                v(if d[0] == 0.0 { ww } else { dp }, if d[0] == 0.0 { dp } else { ww }, cfg.pick(0.33, 0.36)),
                0.05,
                M3::ID,
            ),
            0.02,
        );
    }
    let ez = cfg.pick(0.62, 0.95);
    let kasa = |p: V3| {
        let m = (p[0] - sl[0]).abs().max((p[1] - sl[1]).abs());
        let corner = (((p[0] - sl[0]).abs().min((p[1] - sl[1]).abs()) - 0.7) / 0.9).clamp(0.0, 1.0);
        let z0 = sl[2] + 4.35 + 0.3 * corner; // eaves turned up at the corners
        let hw = 1.6 + 0.2 * corner - 0.95 * ((p[2] - z0 - ez) / 0.7).clamp(0.0, 1.0);
        (m - hw).max((p[2] - (sl[2] + 5.45)).max(z0 - p[2])) * 0.8
    };
    f.add(Func(kasa, sl + v(-2.2, -2.2, 3.9), sl + v(2.2, 2.2, 5.6)), 0.05); // kasa
    f.add(Sphere(sl + v(0.0, 0.0, 5.8), cfg.pick(0.42, 0.52)), 0.1); // hoju
    f.add(Cone(sl + v(0.0, 0.0, 6.05), sl + v(0.0, 0.0, 6.6), cfg.pick(0.3, 0.47), cfg.r_feature(0.15)), 0.06);
    // grave marker (haka) standing behind the dug hole: two-step plinth, pillar with a pointed top
    let mk = v(4.0, 5.6, gg);
    let rm = rot(5.0, 0.0, -22.0);
    let mw = |x: f64, y: f64, z: f64| mk + rm * v(x, y, z);
    f.add(Cuboid(mw(0.0, 0.0, 0.35), v(1.6, 1.25, 0.5), 0.12, rm), 0.05);
    f.add(Cuboid(mw(0.0, 0.0, 1.05), v(1.3, 1.0, 0.25), 0.08, rm), 0.04);
    f.add(Cuboid(mw(0.0, 0.0, 4.4), v(1.0, 0.75, 3.1), 0.08, rm), 0.04);
    f.add(Cone(mw(0.0, 0.0, 7.45), mw(0.0, 0.0, 7.95), 0.95, 0.35), 0.04);
    f.add(Cuboid(mw(0.0, -0.98, 1.52), v(0.45, 0.27, 0.25), 0.05, rm), 0.03); // offering ledge
    for V3([x, y, a]) in [v(-3.0_f64, -6.0_f64, 20.0_f64), v(2.0, -7.5, -40.0), v(-6.5, -2.0, 70.0)] {
        let r = a.to_radians();
        let d = v(r.cos(), r.sin(), 0.0);
        let b = v(x, y, gg - 0.05);
        f.add(Tube::new(&[b - d * 0.9, b + d * 0.9], &[0.3, 0.3], false), 0.03);
        for e in [-1.0, 1.0] {
            f.add(Sphere(b + d * e * 1.0, 0.4), 0.05); // knobbed bone ends
        }
    }
    skull(&mut f, v(3.5, -5.5, gg + 0.6), v(0.5, -1.0, 0.1), 0.9);
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    // carved inscription, cut after the FDM growth so the grooves keep their width
    let yf = -0.75 - cfg.pick(0.0, 0.2);
    let (sg, rs, dg) = (0.64, cfg.pick(0.1, 0.2), cfg.pick(0.1, 0.13)); // groove radius, depth
    for (i, g) in GLYPHS.iter().enumerate() {
        let zc = 6.75 - 1.42 * i as f64;
        for &[x0, z0, x1, z1] in *g {
            f.sub(Cone(mw(x0 * sg, yf - rs + dg, zc + z0 * sg), mw(x1 * sg, yf - rs + dg, zc + z1 * sg), rs, rs), 0.0);
        }
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 0.3);
    let base = textured_base(25.0, Style::Rocky, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
