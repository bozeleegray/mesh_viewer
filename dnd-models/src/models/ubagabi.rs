//! Ubagabi, Small, 25 mm base: the old woman's fire of Japanese (Kawachi) folklore, the ghost of an old woman who stole
//! lamp oil from the Hiraoka shrine, who now flies at night as a fireball with her wrinkled face in the flames. A
//! fireball with an old woman's anguished face flares up from beside the shrine's stone lantern on a twisting trail of
//! flame, the oil jar she stole tipped over on the worn shrine steps, a villager fleeing from it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, frame, linspace, modulo, v};
use crate::kits::common::over;
use crate::kits::fiend;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A licking flame: a broad root sweeping into a flickering S-curve and tapering fast to a sharp tip, one hard
/// union along its length (no beads), with an optional side fork two-thirds of the way up.
fn lick(
    cfg: &Cfg,
    f: &mut Field,
    p0: V3,
    d0: V3,
    length: f64,
    r0: f64,
    rng: &mut Rng,
    curl: V3,
    fork: bool,
    n: usize,
    k: f64,
    tips: &mut Vec<V3>,
) {
    let (p0, d0, cu) = (p0, d0.unit(), curl.unit());
    let cr = d0.cross(cu);
    let side = if cr.len() > 0.001 { cr.unit() } else { v(1.0, 0.0, 0.0) };
    let wob = rng.uniform(0.25, 0.45) * (if rng.unit() < 0.5 { 1.0 } else { -1.0 });
    let ctrl = vec![
        p0,
        p0 + d0 * length * 0.35 + side * wob * length * 0.5,
        p0 + (d0 * 0.6 + cu * 0.4).unit() * length * 0.7 - side * wob * length * 0.3,
        p0 + (d0 * 0.35 + cu * 0.65).unit() * length,
    ];
    let ts = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    let pts = ts.iter().copied().map(|t| fiend::cubic(&ctrl, t)).collect::<Vec<_>>();
    let tip = cfg.pick(0.26, 0.32); // resin: a fine point on the last segment only
    let rs = ts.iter().copied().map(|t| tip + (r0 - tip) * (1.0 - t).powf(1.3)).collect::<Vec<_>>();
    f.add(Tube::new(&pts, &rs, false), k);
    tips.push(pts[pts.len() - 1]);
    if fork && length > 2.0 {
        let j = (n as f64 * 0.55) as usize;
        let fd = (pts[j + 1] - pts[j] + side * (if wob < 0.0 { 0.9 } else { -0.9 })).unit();
        lick(cfg, f, pts[j], fd, length * 0.42, rs[j] * 0.95, rng, curl, false, 8, 0.15, tips);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 11515;
    let (_, hh, r_top) = base_dims(25.0);
    let mut rng = Rng::new(seed);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 17.0), cfg.vox(0.065));
    let gg = hh + 0.2;
    let up = v(0.0, 0.0, 1.0);
    // worn shrine steps: rounded, weathered slabs with dished treads, chipped nosings and joints
    let steps = vec![[v(0.0, 5.5, gg + 0.3), v(6.0, 2.4, 0.35)], [v(0.0, 7.1, gg + 0.9), v(6.0, 1.6, 0.95)]];
    let wear = Noise3::new(0.9, seed + 3);
    for [c, e] in steps.iter().copied() {
        f.add(Displace(Cuboid(c, e, 0.32, M3::ID), |p: V3| 0.07 * wear.at(p), 0.08), 0.03);
    }
    for [c, e] in steps.iter().copied() {
        let (top, front) = (c[2] + e[2], c[1] - e[1]);
        f.sub(Ellipsoid(v(0.3, front + 1.3, top + 0.55), v(3.6, 1.0, 0.62), M3::ID), 0.3); // tread dished by feet
        for x in [-4.6, -2.6, 0.9, 3.9, 5.3] {
            // chipped nosing
            let x = x + rng.uniform(-0.4, 0.4);
            f.sub(Sphere(v(x, front + 0.05, top + 0.05), rng.uniform(0.28, 0.42)), 0.06);
        }
    }
    for x in [-1.5, 2.7] {
        // joints between the slabs: across the lower tread and down its riser
        f.sub(Cuboid(v(x, 4.3, gg + 0.67), v(0.07, 1.2, 0.14), 0.0, M3::ID), 0.02);
        f.sub(Cuboid(v(x, 3.1, gg + 0.3), v(0.07, 0.14, 0.32), 0.0, M3::ID), 0.02);
    }
    for x in [-2.4, 3.3] {
        // and across the upper tread and its riser
        f.sub(Cuboid(v(x, 7.1, gg + 1.87), v(0.07, 1.6, 0.14), 0.0, M3::ID), 0.02);
        f.sub(Cuboid(v(x, 5.5, gg + 1.25), v(0.07, 0.14, 0.6), 0.0, M3::ID), 0.02);
    }
    // offering box (saisen-bako) on the upper step: slatted top, rim, banded front, iron corner plates
    let ob = v(0.9, 7.1, gg + 1.85);
    f.add(Cuboid(ob + v(0.0, 0.0, 0.62), v(1.25, 0.8, 0.62), 0.08, M3::ID), 0.03);
    f.add(Cuboid(ob + v(0.0, 0.0, 1.12), v(1.33, 0.88, 0.22), 0.06, M3::ID), 0.04); // top rim
    // the coin slot between two broad slats
    f.sub(Cuboid(ob + v(0.0, 0.0, 1.34), v(1.05, cfg.pick(0.17, 0.3), 0.2), 0.0, M3::ID), 0.02);
    f.add(Cuboid(ob + v(0.0, -0.8, 0.62), v(1.27, 0.08, 0.12), 0.03, M3::ID), 0.02); // front band
    for sx in [-1.0, 1.0] {
        f.add(Cuboid(ob + v(sx * 1.1, -0.8, 0.62), v(0.18, 0.1, 0.58), 0.03, M3::ID), 0.02); // corner plates
    }
    // stone lantern
    let sl = v(4.5, 2.0, gg);
    f.add(Cuboid(sl + v(0.0, 0.0, 0.4), v(1.3, 1.3, 0.45), 0.1, M3::ID), 0.05);
    f.add(Tube::new(&[sl + v(0.0, 0.0, 0.8), sl + v(0.0, 0.0, 4.2)], &[0.6, 0.5], false), 0.05);
    f.add(Cuboid(sl + v(0.0, 0.0, 4.45), v(1.0, 1.0, 0.33), 0.05, M3::ID), 0.05);
    f.add(Cuboid(sl + v(0.0, 0.0, 5.3), v(0.85, 0.85, 0.7), 0.1, M3::ID), 0.05); // firebox
    f.sub(Cuboid(sl + v(0.0, -0.7, 5.3), v(0.3, 0.4, 0.42), 0.05, M3::ID), 0.02); // light window
    // roof
    f.add(
        Func(
            move |p: V3| {
                ((p[0] - sl[0]).abs().max((p[1] - sl[1]).abs()) - (1.6 - 1.2 * ((p[2] - sl[2] - 6.6) / 0.6).clamp(0.0, 1.0)))
                    .max((sl[2] + 5.95 - p[2]).max(p[2] - sl[2] - 7.2))
            },
            sl + v(-1.8, -1.8, 5.85),
            sl + v(1.8, 1.8, 7.3),
        ),
        0.05,
    );
    f.add(Sphere(sl + v(0.0, 0.0, 7.5), 0.4), 0.05); // finial
    // tipped oil jar and spilt oil on the step
    let oj = v(-3.5, 5.0, gg + 1.3);
    let ax = v(1.0, -0.4, 0.1).unit();
    f.add(Tube::new(&[oj - ax * 0.8, oj + ax * 0.6], &[0.8, 0.7], false), 0.2);
    f.add(Tube::new(&[oj + ax * 0.6, oj + ax * 1.2], &[0.45, 0.5], false), 0.1);
    f.add(Ellipsoid(oj + ax * 2.0 + v(0.0, 0.0, -0.55), v(1.3, 0.9, 0.4), M3::ID), 0.1); // spilt oil
    // the fireball, flying forward, its flames streaming back and up
    let fc = v(-2.0, -2.0, gg + 9.0);
    let back = v(0.0, 1.0, 0.45).unit();
    let mut tips: Vec<V3> = Vec::new();
    let flick = Noise3::new(0.8, seed + 5);
    f.add(Displace(Sphere(fc, 2.2), move |p: V3| 0.12 * flick.at(p), 0.15), 0.5);
    let plume = 3.4; // the ball drawn back into a comet's plume of fire
    let pfl = Noise3::new(0.55, seed + 9);
    f.add(Displace(Cone(fc + back * 0.6, fc + back * plume, 1.85, 0.75), move |p: V3| 0.22 * pfl.at(p), 0.26), 0.6);
    // the flame trail: a twisting, flickering tail from the flagstones up into the back of the ball
    let tb = v(2.2, 0.6, gg - 0.3);
    let t1 = fc + v(0.0, 1.0, -0.75).unit() * 1.4;
    let tt =
        spline(&[tb, tb + v(-0.3, -0.6, 1.9), v(1.3, -1.5, gg + 3.7), v(0.2, -0.8, gg + 5.5), v(-1.2, -0.6, gg + 6.9), t1], 6);
    let n_t = tt.len();
    let r_t = (0..n_t).map(|i| 0.6 + 0.9 * (i as f64 / (n_t as f64 - 1.0)).powf(1.3)).collect::<Vec<_>>();
    let tflick = Noise3::new(0.6, seed + 7);
    f.add(Displace(Tube::new(&tt, &r_t, false), move |p: V3| 0.16 * tflick.at(p), 0.2), 0.4);
    for s in 0..3 {
        // three strands of fire twisting round the trail
        let (mut pts, mut rs) = (Vec::new(), Vec::new());
        for i in 1..n_t - 1 {
            let u = i as f64 / (n_t as f64 - 1.0);
            let tg = (tt[i + 1] - tt[i - 1]).unit();
            let (a1, a2, _) = frame(tg, UP);
            let a = 2.0 * PI * s as f64 / 3.0 + 3.2 * PI * u;
            pts.push(tt[i] + (a1 * a.cos() + a2 * a.sin()) * r_t[i] * 0.8);
            rs.push(0.3 + 0.32 * u);
        }
        f.add(Tube::new(&pts, &rs, false), 0.2);
    }
    for (j, u) in [0.18, 0.3, 0.42, 0.55, 0.66, 0.78, 0.88].into_iter().enumerate() {
        // licks peeling up and back off the trail
        let i = (u * (n_t as f64 - 1.0)) as usize;
        let (a1, a2, _) = frame((tt[i + 1] - tt[i - 1]).unit(), UP);
        let a = 2.4 * j as f64 + 0.5;
        let e = a1 * a.cos() + a2 * a.sin();
        lick(
            cfg,
            &mut f,
            tt[i] + e * r_t[i] * 0.7,
            (e + up * 0.8 + back * 0.4).unit(),
            rng.uniform(1.3, 2.2) * (0.7 + 0.6 * u),
            0.35 + 0.35 * u,
            &mut rng,
            back * 0.6 + up,
            false,
            9,
            0.2,
            &mut Vec::new(),
        );
    }
    for j in 0..5 {
        // flames licking up where the trail touches the flagstones
        let a = 2.0 * PI * j as f64 / 5.0 + 0.4;
        let d = v(a.cos(), a.sin(), 0.0);
        lick(
            cfg,
            &mut f,
            tb + d * 0.6 + up * 0.5,
            d * 0.5 + up,
            rng.uniform(1.0, 1.6),
            0.4,
            &mut rng,
            d * 0.4 + up,
            false,
            8,
            0.25,
            &mut Vec::new(),
        );
    }
    // flame tongues sweeping back off the ball: a ring behind the face and a crown over it
    let xa = v(1.0, 0.0, 0.0);
    let za = back.cross(xa).unit();
    for j in 0..14 {
        // broad-rooted tongues of different lengths, fanning off the plume and flickering back
        let u = 0.08 + 0.7 * modulo(j as f64 * 0.618, 1.0);
        let a = 2.0 * PI * j as f64 / 14.0 * 3.0 + rng.uniform(-0.3, 0.3);
        let e = xa * a.cos() + za * a.sin();
        let rad = 2.05 + (0.75 - 2.05) * u;
        let root = fc + back * plume * u + e * rad * 0.8;
        let ln = rng.uniform(1.5, 2.9) * (if a.sin() > 0.0 { 1.15 } else { 0.85 });
        let tw = back.cross(e); // swirl: each tongue twists round the plume as it streams back
        lick(
            cfg,
            &mut f,
            root,
            (e * 0.9 + back * 0.45).unit(),
            ln,
            0.75 + 0.5 * (1.0 - u),
            &mut rng,
            (back * 0.6 + up * 0.45 + tw * 0.65).unit(),
            true,
            12,
            0.25,
            &mut tips,
        );
    }
    // the plume's tip
    lick(cfg, &mut f, fc + back * (plume - 0.6), back, 2.6, 0.75, &mut rng, (back + up * 0.8).unit(), true, 12, 0.3, &mut tips);
    for j in 0..3 {
        // flames rising off the crown
        let a = (-35.0 + 35.0 * j as f64).to_radians();
        let e = v(a.sin(), 0.6, a.cos()).unit();
        lick(
            cfg,
            &mut f,
            fc + e * 1.8,
            (e * 0.4 + up * 0.5 + back * 0.7).unit(),
            rng.uniform(2.0, 2.8),
            0.8,
            &mut rng,
            (back + up * 0.5).unit(),
            true,
            12,
            0.25,
            &mut tips,
        );
    }
    // the old woman's face: aged and anguished
    let fa = fc + v(0.0, -1.75, -0.1);
    let (rx, ry, rz) = (1.45, 0.75, 1.6);
    f.add(Ellipsoid(fa, v(rx, ry, rz), M3::ID), 0.35);
    let fs = |x: f64, z: f64, d: f64| {
        let t = (1.0 - (x / rx).powi(2) - (z / rz).powi(2)).max(0.03);
        fa + v(x, -ry * t.sqrt() + d, z)
    };
    let mut late: Vec<Op> = Vec::new(); // the face's cuts go in after the FDM growth, so the wrinkles and the mouth survive it
    let groove = |xz: &[[f64; 2]], r: f64, d: f64, k: f64| {
        let d = d - cfg.pick(0.0, 0.2); // cut from the grown surface
        sub(Tube::new(&xz.iter().map(|&[x, z]| fs(x, z, d)).collect::<Vec<_>>(), &vec![r; xz.len()], false), k)
    };
    let gr = cfg.pick(0.085, 0.11);
    for z0 in [0.98, 1.32] {
        // forehead furrows, pulled up in the middle by the anguished brow
        late.push(groove(
            &linspace(-0.95, 0.95, 9).map(|x| [x, z0 + 0.12 * (PI * x / 1.9).cos() - 0.04 * x * x]).collect::<Vec<_>>(),
            gr,
            0.03,
            0.035,
        ));
    }
    for sx in [-1.0, 1.0] {
        late.push(groove(&[[sx * 0.12, 0.5], [sx * 0.15, 0.68], [sx * 0.1, 0.88]], gr * 0.9, 0.03, 0.035)); // furrows between the brows
        // brow ridge, the inner end drawn up
        f.add(
            Tube::new(
                &[fs(sx * 0.12, 0.7, -0.1), fs(sx * 0.5, 0.6, -0.12), fs(sx * 0.95, 0.38, -0.08)],
                &[0.17, 0.16, 0.13],
                false,
            ),
            0.06,
        );
        // sunken eye socket
        late.push(sub(Ellipsoid(fs(sx * 0.52, 0.3, cfg.pick(0.02, -0.15)), v(0.34, 0.24, 0.21), M3::ID), 0.06));
        late.push(groove(&[[sx * 0.27, 0.33], [sx * 0.5, 0.27], [sx * 0.76, 0.31]], gr, 0.08, 0.035)); // eye squeezed shut
        late.push(groove(&[[sx * 0.3, 0.06], [sx * 0.52, 0.0], [sx * 0.78, 0.08]], gr * 0.85, 0.03, 0.035)); // bag under the eye
        for dz in [-0.12, 0.05, 0.22] {
            // crow's feet
            late.push(groove(&[[sx * 0.88, 0.28 + dz * 0.5], [sx * 1.15, 0.28 + dz * 1.3]], gr * 0.85, 0.03, 0.035));
        }
        // nasolabial fold
        late.push(groove(
            &[[sx * 0.27, -0.08], [sx * 0.52, -0.45], [sx * 0.62, -0.85], [sx * 0.55, -1.2]],
            gr * 1.1,
            0.03,
            0.035,
        ));
        late.push(groove(&[[sx * 0.85, -0.15], [sx * 1.0, -0.5], [sx * 1.02, -0.85]], gr * 0.9, 0.03, 0.035)); // cheek wrinkle
        f.add(Ellipsoid(fs(sx * 0.78, -1.05, 0.15), v(0.32, 0.25, 0.4), M3::ID), 0.15); // sagging jowl
        f.add(Ellipsoid(fs(sx * 0.17, -0.2, -0.05), v(0.14, 0.13, 0.12), M3::ID), 0.06); // nostril wing
    }
    // hooked nose
    f.add(
        Tube::new(
            &spline(&[fs(0.0, 0.45, -0.05), fs(0.0, 0.05, -0.42), fs(0.0, -0.22, -0.32)], 3),
            &[0.2, 0.22, 0.25, 0.26, 0.24, 0.22, 0.2],
            false,
        ),
        0.06,
    );
    // the gaping mouth: a lipped oval wrenched open, deep into the fire
    let mc = fs(0.0, -0.75, 0.0);
    f.add(Ring(mc + v(0.0, 0.05, 0.0), v(0.0, 1.0, 0.0).unit(), 0.47, cfg.pick(0.13, 0.15)), 0.08); // lips
    late.push(sub(Ellipsoid(mc + v(0.0, 0.25, 0.0), v(0.4, 0.75, 0.5), M3::ID), 0.06));
    late.push(sub(Sphere(mc + v(0.0, 0.85, -0.05), 0.35), 0.1)); // throat
    f.add(Ellipsoid(fs(0.0, -1.42, -0.05), v(0.42, 0.3, 0.3), M3::ID), 0.12); // dropped, pointed chin
    late.push(groove(&[[-0.3, -1.25], [0.0, -1.3], [0.3, -1.25]], gr * 0.8, 0.03, 0.035)); // crease under the lip
    for j in 0..6 {
        // wisps of hair streaming back off the brow into the flames
        let a = (-70.0 + 28.0 * j as f64).to_radians();
        let p = fa + v(1.15 * a.sin(), 0.25, 1.05 * a.cos() * 0.95);
        f.add(
            Tube::new(
                &spline(&[p, p + v(0.45 * a.sin(), 1.0, 0.55), p + v(0.7 * a.sin(), 2.0, 0.75)], 3),
                &[0.3, 0.29, 0.28, 0.27, 0.26, 0.25, cfg.pick(0.22, 0.25)],
                false,
            ),
            0.08,
        );
    }
    // a frightened villager fleeing from it, looking back over his shoulder (for scale)
    let v0 = v(5.7, -5.9, gg - 0.25);
    let fw = v(0.55, -0.85, 0.0).unit();
    let ll = up.cross(fw);
    let lean = (up + fw * 0.35).unit();
    let pp = v0 + up * 3.25 + fw * 0.15; // hips
    let cc = pp + lean * 2.0; // chest
    let nn = cc + lean * 0.55;
    let hd = nn + up * 0.55 + fw * 0.05;
    let rl = cfg.pick(0.34, 0.5);
    for (side, aa, toe) in [
        (1.0, v0 + fw * 1.55 + ll * 0.35 + up * 0.55, v0 + fw * 2.25 + ll * 0.35 + up * 0.25),
        (-1.0, v0 - fw * 1.45 - ll * 0.35 + up * 0.75, v0 - fw * 1.0 - ll * 0.35 + up * 0.25),
    ] {
        let hp = pp + ll * side * 0.38;
        // leading leg: knee up and forward
        let kk;
        if side == 1.0 {
            kk = hp + fw * 1.35 - up * 1.1;
        } else {
            // trailing leg pushing off: knee back, heel raised
            kk = hp - fw * 0.75 - up * 1.45;
        }
        f.add(Tube::new(&[hp, kk, aa], &[cfg.pick(0.46, 0.52), cfg.pick(0.37, 0.5), rl], false), 0.08);
        f.add(Tube::new(&[aa - fw * 0.15, toe], &[cfg.pick(0.3, 0.5), cfg.pick(0.26, 0.45)], false), 0.06); // foot
    }
    f.add(Cone(pp - up * 0.6, cc, 0.78, 0.82), 0.2); // body in a short work coat
    f.add(Ring(pp + lean * 0.5, lean.unit(), 0.62, 0.2), 0.06); // sash
    f.add(Cone(pp + lean * 0.1, pp - up * 1.05 - fw * 0.2, 0.86, 1.0), 0.15); // coat skirt flaring as he runs
    f.add(Tube::new(&[cc + lean * 0.2, hd], &[cfg.pick(0.32, 0.5); 2], false), 0.1); // neck
    for side in [1.0, -1.0] {
        let ss = cc + ll * side * 0.75 + lean * 0.15;
        // left arm flung forward as he runs
        let ee;
        let ww;
        if side == 1.0 {
            (ee, ww) = (ss + fw * 0.9 + up * 0.2 + ll * 0.2, ss + fw * 1.8 + up * 0.75 + ll * 0.25);
        } else {
            // right arm thrown up and back against the fire
            (ee, ww) = (ss - fw * 0.5 + up * 0.85 - ll * 0.4, ss - fw * 0.45 + up * 1.9 - ll * 0.3);
        }
        f.add(Tube::new(&[ss, ee, ww], &[cfg.pick(0.36, 0.5), rl, rl], false), 0.1);
        f.add(Sphere(ww + (ww - ee).unit() * 0.25, cfg.pick(0.32, 0.5)), 0.06); // hand
    }
    let fd = (-fw * 0.55 - ll * 0.85 + up * 0.15).unit(); // face turned back toward the fireball
    f.add(Sphere(hd, 0.62), 0.1);
    f.add(Ellipsoid(hd + fd * 0.55 - up * 0.08, v(0.12, 0.12, 0.16), M3::ID), 0.05); // nose
    f.sub(Sphere(hd + fd * 0.62 - up * 0.32, cfg.pick(0.14, 0.18)), 0.03); // mouth open in a cry
    // topknot folded forward on the crown
    f.add(Tube::new(&[hd + up * 0.5 - fd * 0.4, hd + up * 0.66 + fd * 0.12], &[0.18, 0.17], false), 0.05);
    // his paper lantern, dropped behind him
    let dl = v0 - fw * 2.7 + ll * 1.25 + v(0.0, 0.0, 0.55);
    let lax = (ll + fw * 0.3).unit();
    let lw = up.cross(lax).unit();
    f.add(Ellipsoid(dl, v(0.65, 0.48, 0.48), M3([lax, lw, lax.cross(lw)])), 0.05);
    for t in [-0.42, 0.42] {
        f.add(Tube::new(&[dl + lax * t, dl + lax * t * 1.25], &[0.36, 0.36], false), 0.02); // rims
    }
    let head_top = tips.iter().map(|p| p[2]).fold(f64::MIN, f64::max) - hh;
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    f.apply_each(&late);
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 0.3);
    let base = textured_base(25.0, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
