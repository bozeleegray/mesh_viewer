//! Allosaurus, Large, 50 mm base: the great hunting theropod of the lost-world plains, a fast,
//! heavy-skulled predator that pounces on its prey. It strides forward in mid-charge, its body level and
//! balanced over the hips, its head low and thrust forward with the jaws gaping in a roar. Its tail is held
//! high behind it and swings to its left so the whole animal fits the base.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::modulo;
use crate::geom::{M3, UP, V3, frame, interp, linspace, rot, v};
use crate::kits::undead::spline;
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::sdf::{Cone, Ellipsoid, Field, Sphere, Tube, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const SCALE: f64 = 1.85;
const H_G: f64 = 0.0;
/// Local-to-world rotation with columns (side, up, along w).
fn turned(w: V3, up: V3) -> M3 {
    let (u, vv, ww) = frame(w, up);
    M3([u, vv, ww])
}

/// Body sweep: one long ellipsoid per sample (half length `over` x the spacing, so neighbours overlap
/// deeply and the surface shows no rings), width rw and depth rh per sample.
fn sweep(f: &mut Field, pts: &[V3], rw: &[f64], rh: &[f64], k: f64, over: f64) {
    for i in 0..pts.len() {
        let a = pts[i.saturating_sub(1)];
        let b = pts[(i + 1).min(pts.len() - 1)];
        let t = b - a;
        let step = t.len() / (if 0 < i && i < pts.len() - 1 { 2.0 } else { 1.0 });
        let ll = (step * over).max(rw[i].min(rh[i]) * 0.9);
        f.add(Ellipsoid(pts[i], v(rw[i], rh[i], ll), turned(t, v(0.0, 0.0, 1.0))), k);
    }
}

/// Theropod leg: heavy thigh, muscled shin, long metatarsus, three toes with claws and a dewclaw.
fn leg(cfg: &Cfg, f: &mut Field, sx: f64, hip: V3, knee: V3, ank: V3, ball: V3, toe_dir: V3) {
    let [hip, knee, ank, ball] = [hip, knee, ank, ball].map(|p| p);
    let th = knee - hip;
    // thigh
    f.add(
        Ellipsoid(hip + th * 0.45 + v(sx * 0.15, 0.25, 0.0), v(1.5, 1.95, th.len() * 0.62), turned(th, v(0.0, -1.0, 0.0))),
        0.6,
    );
    // caudofemoralis
    f.add(Ellipsoid(hip + th * 0.3 + v(0.0, 1.4, 0.2), v(0.95, 1.2, 1.9), turned(v(0.0, 1.0, 0.25), v(0.0, 0.0, 1.0))), 0.7);
    f.add(Sphere(knee, 0.88), 0.35);
    let sh = ank - knee;
    // calf muscle
    f.add(Ellipsoid(knee + sh * 0.35 + v(0.0, 0.25, 0.0), v(0.88, 1.05, sh.len() * 0.45), turned(sh, v(0.0, 1.0, 0.0))), 0.4);
    f.add(Tube::new(&[knee, knee + sh * 0.5, ank], &[0.8, 0.6, 0.5], false), 0.3);
    f.add(Sphere(ank, 0.55), 0.25);
    f.add(Tube::new(&[ank, (ank + ball) * 0.5, ball], &[0.5, 0.42, 0.44], false), 0.2); // metatarsus
    let toe_dir = toe_dir.unit();
    let side = toe_dir.cross(v(0.0, 0.0, 1.0)).unit();
    for (_, [spread, ln]) in [[-0.42, 1.55], [0.0, 1.95], [0.42, 1.5]].into_iter().enumerate() {
        let d = (toe_dir + side * spread).unit();
        let p0 = ball + d * 0.1;
        let mut p1 = ball + d * ln * 0.5 + v(0.0, 0.0, -0.05);
        let mut p2 = ball + d * ln;
        p2[2] = p2[2].max(H_G + 0.22);
        p1[2] = p1[2].max(H_G + 0.28);
        f.add(Tube::new(&[p0, p1, p2], &[0.36, 0.31, 0.26], false), 0.12);
        for t in [0.35, 0.65] {
            // toe scutes: pads under the joints
            f.add(Sphere(p0 + (p2 - p0) * t + v(0.0, 0.0, -0.05), 0.25), 0.08);
        }
        let c1 = p2 + d * 0.35 + v(0.0, 0.0, 0.02);
        let c2 = c1 + d * 0.18 + v(0.0, 0.0, -0.22);
        f.add(Tube::new(&[p2, c1, c2], &[0.2, cfg.r_feature(0.15), cfg.r_feature(0.1)], false), 0.04); // claw
    }
    let dw = ball + v(0.0, 0.0, 0.55) - toe_dir * 0.1 - side * 0.3; // dewclaw on the inner side
    f.add(Cone(dw, dw - side * 0.35 + toe_dir * 0.2 + v(0.0, 0.0, -0.25), 0.18, cfg.r_feature(0.1)), 0.06);
}

/// Short, strong arm held forward under the chest, three hooked claws.
fn arm(cfg: &Cfg, f: &mut Field, sx: f64, sh: V3) {
    let el = sh + v(sx * 0.45, -0.35, -1.25);
    let wr = el + v(sx * 0.05, -1.25, 0.15);
    f.add(Tube::new(&[sh, el], &[0.5, 0.36], false), 0.35);
    f.add(Tube::new(&[el, wr], &[0.34, 0.27], false), 0.15);
    for (j, V3([dx, ln, r])) in [v(-0.22, 0.9, 0.17), v(0.0, 1.05, 0.16), v(0.22, 0.75, 0.14)].into_iter().enumerate() {
        let d = v(sx * dx - sx * 0.1, -1.0, -0.15).unit();
        let k1 = wr + d * ln * 0.5 + v(0.0, 0.0, -0.05);
        let k2 = wr + d * ln;
        f.add(Tube::new(&[wr, k1, k2], &[cfg.r_feature(0.2), cfg.r_feature(r), cfg.r_feature(r * 0.9)], false), 0.08);
        let tip = k2 + d * 0.2 + v(0.0, 0.0, -0.45 - (if j == 0 { 0.1 } else { 0.0 }));
        f.add(
            Tube::new(
                &[k2, k2 + d * 0.25 + v(0.0, 0.0, -0.12), tip],
                &[cfg.r_feature(r), cfg.r_feature(r * 0.8), cfg.r_feature(0.08)],
                false,
            ),
            0.04,
        );
    }
}

/// Long box skull pitched slightly down, lacrimal horns, dropped lower jaw with teeth.
fn head(cfg: &Cfg, f: &mut Field, neck_end: V3) -> f64 {
    let fwd = v(0.04, -1.0, -0.12).unit();
    let mm = turned(fwd, v(0.0, 0.0, 1.0)); // columns: side, up, forward
    let (side, up) = (mm.0[0], mm.0[1]);
    let q = neck_end + fwd * 0.6; // occiput
    let pp = |x: f64, y: f64, z: f64| q + side * x + up * y + fwd * z;
    // cranium and snout: a deep, narrow box tapering forward
    f.add(Ellipsoid(pp(0.0, 0.15, 1.2), v(0.95, 1.05, 1.5), mm), 0.4);
    f.add(Ellipsoid(pp(0.0, 0.05, 3.0), v(0.68, 0.82, 1.9), mm), 0.45);
    f.add(Ellipsoid(pp(0.0, -0.05, 4.4), v(0.5, 0.62, 0.9), mm), 0.35);
    // nasal ridge
    f.add(Tube::new(&[pp(0.0, 0.85, 1.6), pp(0.0, 0.8, 3.2), pp(0.0, 0.62, 4.6)], &[0.24, 0.2, 0.16], false), 0.25);
    for sx in [-1.0, 1.0] {
        f.add(Cone(pp(sx * 0.48, 0.85, 1.35), pp(sx * 0.5, 1.45, 1.2), 0.38, cfg.r_feature(0.12)), 0.2); // lacrimal horn
        f.add(Ellipsoid(pp(sx * 0.62, 0.55, 0.7), v(0.3, 0.24, 0.55), mm), 0.2); // brow
        f.sub(Ellipsoid(pp(sx * 0.82, 0.2, 0.55), v(0.24, 0.3, 0.32), mm), 0.06); // orbit
        f.add(Sphere(pp(sx * 0.6, 0.2, 0.55), 0.24), 0.03); // eye, deep set
        f.sub(Ellipsoid(pp(sx * 0.82, -0.05, 2.25), v(0.2, 0.36, 0.85), mm), 0.2); // antorbital recess
        f.sub(Sphere(pp(sx * 0.36, 0.0, 5.15), 0.12), 0.04); // nostril
        f.add(Ellipsoid(pp(sx * 0.7, -0.5, 0.2), v(0.42, 0.62, 0.75), mm), 0.5); // jaw muscle
    }
    // mouth: cut the gape from under the upper jaw, then hang the lower jaw open
    let gape = 32.0_f64.to_radians();
    let mj = mm * rot(gape.to_degrees(), 0.0, 0.0); // rotate the jaw down about the side axis
    let (jside, jup, jfwd) = (mj.0[0], mj.0[1], mj.0[2]);
    let hinge = pp(0.0, -0.45, 0.4);
    let jt = |x: f64, y: f64, z: f64| hinge + jside * x + jup * y + jfwd * z;
    f.sub(Ellipsoid(pp(0.0, -0.95, 3.0), v(0.45, 0.5, 2.3), mm), 0.15); // palate and gape
    f.add(Ellipsoid(jt(0.0, -0.15, 2.0), v(0.58, 0.38, 2.2), mj), 0.25); // lower jaw
    f.add(Ellipsoid(jt(0.0, -0.3, 1.0), v(0.55, 0.42, 1.0), mj), 0.4);
    f.sub(Ellipsoid(jt(0.0, 0.32, 2.2), v(0.36, 0.3, 1.85), mj), 0.12); // jaw trough
    f.add(Ellipsoid(jt(0.0, 0.08, 1.7), v(0.26, 0.1 + cfg.pick(0.0, 0.1), 1.3), mj), 0.1); // tongue
    // throat
    f.add(Ellipsoid(neck_end + v(0.0, 0.2, -0.9), v(0.75, 1.3, 0.75), turned(fwd + v(0.0, 0.0, -0.6), v(0.0, 0.0, 1.0))), 0.6);
    // teeth: recurved blades along both jaw margins
    let tr = cfg.pick(0.14, 0.28);
    for sx in [-1.0, 1.0] {
        for i in 0..8 {
            let z = 1.4 + 0.44 * i as f64;
            let w = 0.46 - 0.025 * i as f64;
            let ln = if 1 < i && i < 6 { 0.42 } else { 0.32 };
            let a = pp(sx * w, -0.72, z);
            f.add(Cone(a, a - up * ln + fwd * -0.08, tr + 0.04, cfg.r_feature(0.06)), 0.04); // upper teeth point down
        }
        for i in 0..7 {
            let z = 1.3 + 0.44 * i as f64;
            let w = 0.42 - 0.025 * i as f64;
            let ln = if 0 < i && i < 6 { 0.36 } else { 0.28 };
            let a = jt(sx * w, 0.15, z);
            f.add(Cone(a, a + jup * ln - jfwd * 0.06, tr + 0.03, cfg.r_feature(0.06)), 0.04); // lower teeth point up
        }
    }
    pp(0.0, 1.45, 1.2)[2]
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1877;
    let (_, hh, _) = base_dims(25.0);
    let (_, h50, r_top50) = base_dims(50.0);
    let h = cfg.vox(0.06);
    let zz = |z: f64| hh + z;
    let lim = r_top50 / SCALE;
    let mut f = Field::new(v(-lim, -lim, hh - 0.5), v(lim, lim, zz(12.5)), h);
    let sn = Noise3::new(0.35, seed);
    let bn = Noise3::new(1.2, seed + 1);
    // spine: neck, trunk, tail
    let key = [
        v(0.0, -6.6, 6.9),
        v(0.0, -5.6, 7.8),
        v(0.0, -4.0, 8.3),
        v(0.0, -1.8, 8.4),
        v(0.1, 0.8, 8.8),
        v(0.5, 3.2, 8.9),
        v(1.8, 5.6, 8.9),
        v(3.9, 7.4, 8.7),
        v(6.3, 8.3, 8.3),
        v(8.6, 8.0, 7.9),
        v(10.4, 6.8, 7.6),
    ]
    .into_iter()
    .map(|p| p)
    .collect::<Vec<_>>();
    let key = key.iter().copied().map(|k| k + v(0.0, 0.0, hh)).collect::<Vec<_>>();
    let pts = spline(&key, 6);
    let n = pts.len();
    let s = linspace(0.0, 1.0, n).collect::<Vec<_>>();
    // width and depth profiles along the spine (neck -> chest -> hips -> tail tip)
    let prof_w = s
        .iter()
        .map(|&s| {
            interp(s, &[0.0, 0.08, 0.2, 0.33, 0.42, 0.55, 0.75, 0.9, 1.0], &[0.85, 1.0, 1.75, 1.85, 1.65, 1.15, 0.7, 0.4, 0.22])
                .max(cfg.pick(0.22, 0.4))
        })
        .collect::<Vec<_>>();
    let prof_h = s
        .iter()
        .map(|&s| {
            interp(s, &[0.0, 0.08, 0.2, 0.33, 0.42, 0.55, 0.75, 0.9, 1.0], &[0.95, 1.2, 2.35, 2.2, 1.95, 1.45, 0.9, 0.5, 0.24])
                .max(cfg.pick(0.24, 0.45))
        })
        .collect::<Vec<_>>();
    sweep(&mut f, &pts, &prof_w, &prof_h, 0.35, 1.35);
    f.add(Ellipsoid(v(0.0, -2.6, zz(7.2)), v(1.55, 2.2, 1.7), rot(8.0, 0.0, 0.0)), 0.8); // deep chest keel
    f.add(Ellipsoid(v(0.0, 0.9, zz(8.4)), v(1.85, 2.3, 1.55), M3::ID), 0.8); // hips
    f.add(Ellipsoid(v(0.0, -4.3, zz(8.2)), v(1.35, 1.25, 1.25), M3::ID), 0.7); // shoulders
    // dorsal scutes from the neck to two thirds down the tail
    for i in (4..(n as f64 * 0.78) as usize).step_by(2) {
        let p = pts[i];
        let t = (pts[(i + 1).min(n - 1)] - pts[i - 1]).unit();
        let (u, vv, w) = frame(t, UP);
        let top = p + vv * prof_h[i] * 0.96;
        let r = 0.2 + 0.1 * (PI * s[i] / 0.78).sin();
        f.add(Ellipsoid(top, v(cfg.r_feature(0.16) + 0.02, r + 0.05, r * 1.3), M3([u, vv, w])), 0.15);
    }
    // head
    let head_top = head(cfg, &mut f, pts[0]);
    // arms
    for sx in [-1.0, 1.0] {
        arm(cfg, &mut f, sx, v(sx * 1.05, -4.3, zz(7.2)));
    }
    // legs: left forward and planted, right pushing off
    leg(
        cfg,
        &mut f,
        1.0,
        v(1.45, 0.8, zz(7.9)),
        v(1.95, -1.9, zz(4.9)),
        v(2.15, -0.9, zz(1.7)),
        v(2.25, -2.0, zz(0.45)),
        v(0.05, -1.0, 0.0),
    );
    leg(
        cfg,
        &mut f,
        -1.0,
        v(-1.45, 1.0, zz(7.9)),
        v(-1.95, -0.4, zz(4.8)),
        v(-2.2, 3.1, zz(2.6)),
        v(-2.35, 4.0, zz(0.5)),
        v(-0.08, -1.0, 0.0),
    );
    // skin: pebbly scales, beaded flank scales, banding
    f.ripple(0.2, |p| {
        let [xb, yb, zb] = p.0;
        let body = zb > zz(1.0);
        let pebble = 0.035 * sn.at(p);
        let vv = zb * 3.6;
        let row = vv.floor();
        let uu = yb * 3.6 + 0.5 * modulo(row, 2.0) + 0.4 * xb;
        let bead = ((uu - uu.floor() - 0.5).powi(2) + (vv - row - 0.5).powi(2)).sqrt().clamp(0.0, 0.6);
        let flank = xb.abs() > 0.9 && zb > zz(6.0) && yb > -5.0 && yb < 3.5;
        let stripes = if zb > zz(8.4) { 0.03 * (yb * 1.7 + xb * 0.8 + 0.8 * bn.at(p)).sin().clamp(0.0, 1.0) } else { 0.0 };
        let tex = pebble + (if flank { 0.1 * bead.powi(2) } else { 0.0 }) + stripes;
        if body { tex } else { 0.0 }
    });
    let head_topp = (head_top.max(zz(10.4)) - hh) * SCALE;
    // clip, mesh, scale onto the 50 mm base
    f.floor(hh - 0.5);
    f.within(lim - 0.2);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = f.to_solid()?;
    let m = largest(m);
    let m = m.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50);
    // ground: old kill, cycad fronds, stones
    let mut gops = Vec::new();
    let rc = v(-6.2, -6.4, hh); // broken rib cage
    let spine_d = v(1.0, -0.55, 0.0).unit();
    let (sp0, sp1) = (rc - spine_d * 2.3 + v(0.0, 0.0, 0.35), rc + spine_d * 2.3 + v(0.0, 0.0, 0.3));
    gops.push(add(Tube::new(&[sp0, (sp0 + sp1) * 0.5 + v(0.0, 0.0, 0.1), sp1], &[0.38, 0.4, 0.34], false), 0.1));
    for j in 0..6 {
        let t = (j as f64 + 0.5) / 6.0;
        let root = sp0 + (sp1 - sp0) * t + v(0.0, 0.0, 0.15);
        let out = spine_d.cross(v(0.0, 0.0, 1.0)).unit() * (if j % 2 == 1 { 1.0 } else { -1.0 });
        // two ribs snapped short
        let lll = 2.1 - 0.5 * (t - 0.45).abs() * 2.0 - (if [1, 4].contains(&j) { 0.9 } else { 0.0 });
        let mid = root + out * lll * 0.55 + v(0.0, 0.0, 1.7 * lll / 2.1);
        let end = root + out * lll * 0.9 + v(0.0, 0.0, 1.1 * lll / 2.1);
        let r = cfg.pick(0.2, 0.34);
        gops.push(add(Tube::new(&[root, mid, end], &[r + 0.04, r, r * 0.9], false), 0.06));
    }
    let (b0, b1) = (v(7.0, -6.6, hh + 0.32), v(10.0, -3.9, hh + 0.28)); // long bone with knuckled ends
    gops.push(add(Cone(b0, b1, 0.28, 0.26), 0.1));
    for [e, d] in [[b0, (b0 - b1).unit()], [b1, (b1 - b0).unit()]] {
        let sd = d.cross(v(0.0, 0.0, 1.0)).unit();
        for o in [-1.0, 1.0] {
            gops.push(add(Sphere(e + d * 0.1 + sd * o * 0.25 + v(0.0, 0.0, 0.05), 0.32), 0.12));
        }
    }
    for [cx, cy, yaw, ln] in [[-8.3_f64, 3.5_f64, 70.0_f64, 3.6_f64], [5.2, -9.6, -150.0, 3.2]] {
        // low cycad-fern fronds
        let c = v(cx, cy, hh + 0.3);
        let d = v(yaw.to_radians().cos(), yaw.to_radians().sin(), 0.0);
        let sd = v(-d[1], d[0], 0.0);
        let rach = spline(&[c, c + d * ln * 0.5 + v(0.0, 0.0, 0.55), c + d * ln + v(0.0, 0.0, 0.2)], 6);
        gops.push(add(Tube::new(&rach, &vec![cfg.pick(0.17, 0.3); rach.len()], false), 0.05));
        for i in 2..rach.len() - 1 {
            for o in [-1.0, 1.0] {
                let ll = 0.9 * (1.0 - 0.6 * i as f64 / rach.len() as f64);
                let pc = rach[i] + sd * o * ll * 0.55 + d * 0.15 + v(0.0, 0.0, -0.08);
                gops.push(add(
                    Ellipsoid(pc, v(0.18, ll * 0.55, cfg.pick(0.12, 0.26)), rot(0.0, 0.0, yaw + o * 60.0 - 90.0)),
                    0.04,
                ));
            }
        }
        gops.push(add(Sphere(c + v(0.0, 0.0, -0.05), 0.45), 0.2)); // frond crown
    }
    for (x, y, r) in [(8.6, 3.8, 0.75), (-3.2, 9.8, 0.6), (-10.4, -1.2, 0.55), (3.4, 10.6, 0.5), (11.0, -0.4, 0.45)] {
        gops.push(add(Ellipsoid(v(x, y, hh + 0.2), v(r, r * 0.8, r * 0.6), rot(0.0, 0.0, x * 17.0)), 0.2));
    }
    let mut gf = Field::new(v(-lim, -lim, hh - 0.5), v(lim, lim, hh + 2.6), h);
    gf.apply_ops(&gops);
    gf.floor(hh - 0.45);
    gf.within(lim - 0.3);
    gf.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let ground = gf.to_solid()?.translate(0.0, 0.0, -hh).scale(SCALE, SCALE, SCALE).translate(0.0, 0.0, h50);
    let base = textured_base(50.0, Style::Earth, seed, cfg)?;
    figure(base.union(&m).union(&ground), &[("head_top", head_topp)])
}
