//! Berserker (#1047), Medium, 25 mm base: a northern bear-warrior gone over into the rage.
use crate::bases::{Style, base_dims, bevel_base, heightfield};
use crate::geom::{M3, Pair, UP, V3, basis, interp, linspace, modulo, rot, smoothstep, v};
use crate::kits::courtly::{self, Sheet};
use crate::kits::fur::{Cap, FurRegion, LockFur, fur_pass};
use crate::kits::outfit::AxeBlade;
use crate::kits::pose::{self, Joints};
use crate::kits::{claws, common, ghoul, plate, undead};
use crate::mesh::no_specks;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, Tube, add, smax};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
/// waist; left shoulder forward, leaning in
const O: V3 = v(0.1, -0.2, 12.2);
/// waist; left shoulder forward, leaning in
const RT: M3 = M3([
    v(0.9135454576426009, -0.4067366430758002, 0.0),
    v(0.39631200926429655, 0.8901313467474784, 0.224951054343865),
    v(-0.09149583670018556, -0.20550301388775175, 0.9743700647852352),
]);
/// top of the shield under the left foot
const STEP: f64 = 1.55;
const HIP: Pair<V3> = Pair([v(-1.65, 0.75, 11.0), v(1.75, -0.2, 11.0)]);
const ANK: Pair<V3> = Pair([v(-3.7, 5.2, 1.3), v(2.7, -4.0, 2.85)]);
const TOE: Pair<V3> = Pair([v(-0.682318250360011, -0.7310552682428689, 0.0), v(0.09950371902099893, -0.9950371902099893, 0.0)]);
const KNEE: Pair<V3> = Pair([
    v(-3.5669501119991525, 1.9895105406964662, 5.8863989315152105),
    v(3.21138663164027, -4.859157258732018, 8.258357654385266),
]);
const SH: Pair<V3> = Pair([
    v(-3.807690534424381, 0.24290836704881358, 17.776404474710226),
    v(3.0439003978951256, -2.807616456019688, 17.776404474710226),
]);
/// the right grips the haft, the left is the wrist
const HAND: Pair<V3> = Pair([v(-6.7, 0.7, 20.4), v(7.0, -5.3, 18.4)]);
const EL: Pair<V3> = Pair([
    v(-7.580502758344947, 2.0152007052913565, 16.08086096573078),
    v(6.649958359204422, -2.3916941121914, 15.116826578956424),
]);
/// haft, from the butt to the eye
const AX: V3 = v(0.13958188059934606, 0.41874564179803814, 0.8973120895672246);
const EYE: V3 = v(-5.63917770744497, 3.88246687766509, 27.219571880710905);
const HC: V3 = v(-1.1854283643842471, -3.332978710183992, 20.860520672659945);
const RH: M3 = M3([
    v(0.9993908270190958, -0.03489949670250097, 0.0),
    v(0.034005024862987974, 0.9737765048683662, -0.224951054343865),
    v(0.007850678579297833, 0.2248140202395328, 0.9743700647852352),
]);
const HS: f64 = 0.9;
/// the bear's head is pushed back on his own
const RB: M3 =
    M3([v(1.0, 0.0, 0.0), v(0.0, 0.9455185755993168, -0.3255681544571567), v(0.0, 0.3255681544571567, 0.9455185755993168)]);
fn w(x: f64, y: f64, z: f64) -> V3 {
    O + RT * v(x, y, z)
}

fn d_(x: f64, y: f64, z: f64) -> V3 {
    RT * v(x, y, z)
}

fn f_p(x: f64, y: f64, z: f64) -> V3 {
    HC + RH * (v(x, y, z) * HS)
}

fn f_b(x: f64, y: f64, z: f64) -> V3 {
    let q = RB * v(x, y, z) + v(0.0, 0.45, 0.15);
    f_p(q[0], q[1], q[2])
}

fn hood(f: &mut Field) {
    let e = |c: V3, r: V3, rr: M3| Ellipsoid(f_b(c[0], c[1], c[2]), v(r[0], r[1], r[2]) * HS, RH * RB * rr);
    let ff = |c: V3, r: V3| Ellipsoid(f_p(c[0], c[1], c[2]), v(r[0], r[1], r[2]) * HS, RH);
    f.add(e(v(0.0, 0.75, 1.0), v(2.6, 2.75, 2.35), M3::ID), 0.0); // skull of the bear over his own
    f.add(e(v(0.0, -1.75, 2.35), v(1.75, 1.5, 1.0), M3::ID), 0.6); // forehead
    f.add(e(v(0.0, -2.8, 1.95), v(1.15, 1.55, 0.8), rot(8.0, 0.0, 0.0)), 0.5); // muzzle
    for s in [-1.0, 1.0] {
        f.add(e(v(s * 0.95, -2.2, 1.75), v(0.75, 1.5, 0.62), M3::ID), 0.35); // upper lip
        f.add(e(v(s * 1.05, -1.75, 2.95), v(0.62, 0.8, 0.4), rot(0.0, s * 22.0, 0.0)), 0.3); // brow
        f.add(ff(v(s * 2.15, 0.6, -0.9), v(0.75, 1.55, 2.2)), 0.5); // cheek of the hide beside his face
        f.add(e(v(s * 1.95, 0.7, 3.05), v(0.95, 0.6, 0.95), rot(0.0, s * 28.0, 0.0)), 0.25); // ears
        f.sub(e(v(s * 2.05, 0.1, 3.2), v(0.52, 0.42, 0.52), rot(0.0, s * 28.0, 0.0)), 0.12);
    }
    f.add(ff(v(0.0, 1.9, -1.4), v(2.2, 1.5, 2.4)), 0.8); // neck of the hide
    f.sub(ff(v(0.0, -2.7, -0.75), v(1.8, 2.8, 2.15)), 0.25); // room for the face
}

const NU: usize = 110;
const NV: usize = 150;

fn cape(cfg: &Cfg, f: &mut Field) -> Vec<V3> {
    let c = undead::spline(&[w(0.0, 1.7, 7.3), w(0.1, 2.75, 4.6), w(0.3, 3.7, 1.6), v(1.6, 6.0, 8.6), v(2.7, 7.6, 5.0)], 20);
    let t = linspace(0.0, 1.0, c.len()).collect::<Vec<_>>();
    let sd = (v(RT.0[0][0], RT.0[0][1], 0.0) + v(0.0, 0.12, 0.0)).unit();
    let bk = UP.cross(sd);
    let mut ss = Vec::with_capacity(NU * NV);
    for u in linspace(-1.0, 1.0, NU) {
        let hem = interp(
            u,
            &[-1.0, -0.8, -0.55, -0.35, -0.12, 0.1, 0.35, 0.6, 0.82, 1.0],
            &[0.98, 1.0, 0.82, 0.9, 0.85, 0.95, 0.84, 0.88, 1.0, 0.97],
        );
        for vv in linspace(0.0, 1.0, NV) {
            let q = vv * hem;
            let cc = V3(std::array::from_fn(|i| interp(q, &t, &c.iter().map(|p| p[i]).collect::<Vec<_>>())));
            let wd = interp(q, &[0.0, 0.15, 0.45, 0.75, 1.0], &[2.6, 3.5, 3.5, 3.9, 4.5]);
            let fold = 0.55 * (5.2 * u + 1.6 * q).sin() * q;
            ss.push(cc + sd * (wd * u) + bk * (fold - 0.9 * u * u * (1.0 - 0.6 * q)));
        }
    }
    f.add(Sheet::new(ss.clone(), cfg.pick(1.15, 1.5)), 0.3);
    for i in [0, NU - 1] {
        // hind paws at the corners
        let (a, b) = (ss[i * NV + (NV as f64 * 0.8) as usize], ss[i * NV + NV - 1]);
        let d = (b - a).unit();
        f.add(Cone(a, b + d * 0.7, 0.85, 0.75), 0.35);
        f.add(Ellipsoid(b + d * 0.9, v(0.95, 0.72, 0.75), basis(d, bk)), 0.2);
    }
    ss
}

/// Shoulders of the hide, and the forelegs hanging down over the chest. Returns the paws.
fn mantle(f: &mut Field) -> Vec<(V3, V3)> {
    let mut out: Vec<(V3, V3)> = Vec::new();
    for s in [-1.0, 1.0] {
        f.add(Ellipsoid(w(s * 2.35, 0.95, 6.35), v(2.2, 1.8, 1.15), RT * rot(0.0, s * 16.0, 0.0)), 0.6);
        let q =
            undead::spline(&[w(s * 2.4, 0.4, 7.0), w(s * 2.75, -1.35, 6.6), w(s * 2.85, -2.45, 5.3), w(s * 2.75, -2.75, 4.1)], 6);
        f.add(Tube::new(&q, &linspace(1.0, 0.68, q.len()).collect::<Vec<_>>(), false), 0.25);
        let d = (q[q.len() - 1] - q[q.len() - 3]).unit();
        f.add(Ellipsoid(q[q.len() - 1] + d * 0.35, v(0.98, 0.68, 0.8), basis(d, d_(0.0, -1.0, 0.0))), 0.15);
        out.push((q[q.len() - 1] + d * 0.35, d));
    }
    out
}

fn kilt(cfg: &Cfg, f: &mut Field) {
    let (nu, nv) = (300, 80);
    let mut pts = Vec::with_capacity(nu * nv);
    for g in linspace(0.0, 2.0 * PI, nu) {
        for vv in linspace(0.0, 1.0, nv) {
            let q = vv * (1.0 - 0.14 * (4.5 * g + 0.6).sin().abs() - 0.12 * (2.0 * g + 1.0).sin());
            let fold = 0.24 * (8.0 * g).sin() * q;
            let x = (2.4 + 1.6 * q + fold) * g.sin() + 0.15;
            let y = -(1.9 + 1.7 * q + fold) * g.cos() + 0.15;
            // over the lifted, leading thigh the hide rides forward
            let y = y - 0.9 * q * (-((g - 0.5) / 0.6).powi(2)).exp();
            pts.push(v(x, y, 11.9 - 4.3 * q));
        }
    }
    f.add(Sheet::new(pts, cfg.pick(1.1, 1.45)), 0.1);
}

fn pelt(cfg: &Cfg, f: &mut Field, seed: u64) {
    hood(f);
    let ss = cape(cfg, f);
    let mut paws = mantle(f);
    kilt(cfg, f);
    let a = cfg.pick(0.2, 0.13);
    let (mid, end) = (ss[NU / 2 * NV + 60], ss[NU / 2 * NV + NV - 1]);
    let back = vec![(w(-1.8, 2.6, 5.5), v(0.2, 6.2, 6.0), 3.2), (w(1.8, 2.6, 5.5), v(5.0, 6.2, 6.0), 3.2)];
    let strands = |caps: &[Cap], flow: V3, width: f64, length: f64, amp: f64, seed: u64, strand: f64| {
        LockFur::plain(caps, flow, width, length, amp, seed).strands(cfg, seed, 0.8, strand)
    };
    let regs = [
        strands(&back, (end - mid).unit(), 0.55, 1.6, a, seed + 1, 0.26),
        strands(&[(w(-3.4, 0.6, 6.4), w(3.4, 0.6, 6.4), 2.4)], d_(0.0, 0.1, -1.0), 0.5, 1.2, a, seed + 2, 0.26),
        strands(&[(f_p(0.0, 1.0, 1.4), f_p(0.0, 1.4, -2.0), 3.3)], RH * v(0.0, 0.75, -0.7).unit(), 0.45, 1.2, a, seed + 3, 0.24),
        strands(&[(f_b(0.0, -1.6, 2.4), f_b(0.0, -2.9, 2.2), 1.7)], RH * v(0.0, 1.0, 0.1), 0.35, 0.8, a * 0.45, seed + 4, 0.22),
        strands(
            &[(v(-2.6, 0.0, 11.0), v(-2.6, 0.0, 8.0), 3.0), (v(2.6, 0.0, 11.0), v(2.6, -0.6, 8.0), 3.0)],
            v(0.0, 0.0, -1.0),
            0.5,
            1.4,
            a,
            seed + 5,
            0.26,
        ),
    ];
    let rest = FurRegion::new(&[], v(0.0, 0.0, 1.0), 1.0, 1.0, 0.0, seed);
    fur_pass(f, &regs, &rest, &[(f_b(0.0, -4.1, 2.0), f_b(0.0, -4.1, 2.0), 0.7)], 0.9);
    // nose, dead eyes, fangs
    f.add(Ellipsoid(f_b(0.0, -4.2, 2.3), v(0.62, 0.42, 0.42) * HS, RH * RB), 0.08);
    for s in [-1.0, 1.0] {
        f.sub(Sphere(f_b(s * 0.27, -4.58, 2.25), cfg.pick(0.13, 0.15)), 0.04);
        f.sub(Ellipsoid(f_b(s * 0.98, -2.6, 2.8), v(0.3, 0.42, 0.24) * HS, RH * RB), 0.08);
        f.add(Cone(f_b(s * 0.72, -3.5, 1.6), f_b(s * 0.74, -3.65, 0.45), cfg.pick(0.45, 0.54), cfg.pick(0.33, 0.52)), 0.05);
        for y in (if !cfg.fdm { vec![-2.75, -2.15] } else { vec![] }).into_iter() {
            f.add(Cone(f_b(s * 1.12, y, 1.45), f_b(s * 1.1, y, 0.85), 0.36, 0.3), 0.04);
        }
    }
    // claws
    for i in [0, NU - 1] {
        let b = ss[i * NV + NV - 1];
        let d = (b - ss[i * NV + (NV as f64 * 0.8) as usize]).unit();
        paws.push((b + d * 0.9, d));
    }
    for (c, d) in paws.iter().copied() {
        let fr = if c[1] < 2.0 { d_(0.0, -1.0, 0.0) } else { v(0.2, 1.0, 0.0) };
        let m = basis(d, fr);
        for j in (if !cfg.fdm { vec![-1.5, -0.5, 0.5, 1.5] } else { vec![-1.0, 0.0, 1.0] }).into_iter() {
            let p = c + m * v(j * cfg.pick(0.42, 0.62), 0.15, 0.55);
            f.add(Cone(p, p + m * v(j * 0.06, 0.18, 0.62), cfg.pick(0.36, 0.55), cfg.pick(0.34, 0.53)), 0.05);
            let e = p + m * v(j * 0.06, 0.18, 0.62);
            f.add(Cone(e, e + m * v(0.0, -0.22, 0.4), cfg.pick(0.34, 0.53), cfg.pick(0.24, 0.5)), 0.02);
        }
    }
}

fn trunk(cfg: &Cfg, f: &mut Field) -> Result<()> {
    let e = |c: V3, r: V3, rr: M3| Ellipsoid(w(c[0], c[1], c[2]), r, RT * rr);
    let mut o = Vec::<Op>::new();
    o.push(add(Ellipsoid(v(0.1, 0.2, 11.0), v(2.75, 2.0, 1.8), M3::ID), 0.0));
    o.push(add(e(v(0.0, 0.0, 1.4), v(2.6, 1.85, 2.4), M3::ID), 0.9));
    o.push(add(e(v(0.0, 0.0, 4.1), v(3.15, 2.15, 2.6), M3::ID), 1.0));
    for s in [-1.0, 1.0] {
        o.push(add(e(v(s * 2.55, 0.45, 3.5), v(1.0, 1.45, 2.5), rot(0.0, -s * 14.0, 0.0)), 0.6)); // lats
        o.push(add(e(v(s * 1.45, -1.5, 4.75), v(1.62, 0.95, 1.2), rot(6.0, -s * 10.0, 0.0)), 0.3)); // pectorals
        o.push(add(Cone(w(s * 0.8, 0.6, 7.3), w(s * 3.2, 0.2, 6.2), 1.1, 0.95), 0.6)); // trapezius
        for (i, z) in [2.55, 1.6, 0.65].into_iter().enumerate() {
            // belly
            o.push(add(e(v(s * 0.58, -1.62 + 0.04 * i as f64, z), v(0.58, 0.45, 0.5), M3::ID), 0.13));
        }
        for z in [3.25, 2.6, 1.95] {
            // serratus
            o.push(add(e(v(s * 2.35, -1.15, z), v(0.3, 0.6, 0.32), rot(25.0, 0.0, -s * 35.0)), 0.15));
        }
        o.push(add(e(v(s * 1.75, -1.15, 1.0), v(0.8, 0.75, 1.5), rot(0.0, s * 10.0, 0.0)), 0.35)); // obliques
        o.push(add(Cone(w(s * 0.35, -1.85, 5.95), w(s * 2.9, -0.7, 6.35), 0.36, 0.34), 0.25)); // collarbones
    }
    o.push(add(Cone(w(0.0, 0.1, 6.1), f_p(0.0, 0.1, -1.2), 1.35, 1.2), 0.6));
    f.apply_ops(&o);
    // scar: a sunk line with raised lips from the right pectoral to the left hip
    let mut pts: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 11) {
        if let Some(p) = f.surface_point(w(-1.6 + 2.9 * t, -0.6, 4.4 - 3.4 * t), d_(0.0, -1.0, 0.0), 4.0) {
            pts.push(p);
        }
    }
    if pts.len() > 2 {
        f.add(
            Tube::new(
                &pts.iter().copied().map(|p| p + d_(0.0, 0.12, 0.0)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.3, 0.34); pts.len()],
                false,
            ),
            0.1,
        );
        f.sub(
            Tube::new(
                &pts.iter().copied().map(|p| p + d_(0.0, -0.14, 0.0)).collect::<Vec<_>>(),
                &vec![cfg.pick(0.15, 0.2); pts.len()],
                false,
            ),
            0.05,
        );
    }
    Ok(())
}

fn legs(cfg: &Cfg, f: &mut Field) {
    let mut j = Joints { s: 1.0, ..Joints::default() };
    for s in [-1.0, 1.0] {
        let (h, k, a) = (HIP[s], KNEE[s], ANK[s]);
        let fr = ((k - h).unit() - (a - k).unit() + TOE[s] * 0.3).unit();
        f.add(
            ghoul::seg(
                cfg,
                h,
                k,
                fr,
                &[[0.0, 1.7, 1.75, 0.0], [0.3, 1.62, 1.7, 0.1], [0.7, 1.2, 1.25, 0.05], [1.0, 1.02, 1.05, 0.0]],
                None,
            ),
            0.5,
        );
        f.add(
            ghoul::seg(
                cfg,
                k,
                a,
                fr,
                &[[0.0, 1.0, 1.05, 0.0], [0.28, 1.12, 1.28, -0.2], [0.65, 0.85, 0.92, -0.08], [1.0, 0.75, 0.78, 0.0]],
                None,
            ),
            0.25,
        );
        f.add(Ellipsoid(k + fr * 0.55, v(0.72, 0.5, 0.75), basis((k - h).unit() + (a - k).unit(), fr)), 0.25);
        for i in 0..(if s < 0.0 { 3 } else { 0 }) {
            // trouser creases behind the knee and over the thigh
            let c = h + (k - h) * (0.55 + 0.15 * i as f64);
            f.sub(Ring(c - fr * 0.35, ((k - h).unit() + fr * 0.35).unit(), 1.42 - 0.13 * i as f64, 0.12), 0.12);
        }
        // leg wraps: a flat band wound up the calf, crossed by a cord
        let ax = (a - k).unit();
        for i in 0..6 {
            let t = 0.24 + 0.115 * i as f64;
            let r = interp(t, &[0.2, 0.3, 0.65, 1.0], &[1.18, 1.2, 0.93, 0.82]);
            let c = k + (a - k) * t - fr * 0.13;
            let tilt = (ax + ax.cross(fr) * 0.22).unit();
            f.add(Cone(c - tilt * 0.14, c + tilt * 0.2, r + cfg.pick(0.04, 0.06), r - 0.04), 0.07);
        }
        let c = k + (a - k) * 0.17;
        f.add(Ring(c - fr * 0.1, ax.unit(), 1.08, cfg.pick(0.33, 0.45)), 0.08);
        j.knee[s] = k;
        j.ankle[s] = a;
        j.toe[s] = TOE[s];
        let (body, det) = pose::boot_ops(&j, s, false, 0.2, a[2] - 1.3);
        f.apply_ops(&body);
        f.apply_ops(&det);
    }
}

fn belt(cfg: &Cfg, f: &mut Field) {
    let c = v(0.1, 0.05, 12.15);
    let n = v(0.02, -0.12, 1.0).unit();
    let ext = v(4.2, 4.0, 1.8);
    let band = move |p: V3| {
        let (x, y, z) = (p[0] - c[0], p[1] - c[1], (p[0] - c[0]) * n[0] + (p[1] - c[1]) * n[1] + (p[2] - c[2]) * n[2]);
        let r = ((x / 3.15).powi(2) + (y / 2.65).powi(2)).sqrt();
        let edge = 0.1 * smoothstep(0.42, 0.55, z.abs());
        smax((r - 1.0) * 2.8 - 0.25 - edge, z.abs() - 0.74, 0.3) * 0.85
    };
    f.add(Func(band, c - ext, c + ext), 0.05);
    let b = c + v(0.0, -2.95, 0.36);
    f.add(Ring(b, v(0.0, -1.0, 0.1).unit(), 0.72, cfg.pick(0.3, 0.42)), 0.05);
    f.add(Cone(b + v(0.0, 0.0, 0.72), b + v(0.1, -0.12, -0.75), cfg.pick(0.24, 0.42), cfg.pick(0.24, 0.42)), 0.05);
    // drinking horn hung at the right hip
    let q =
        undead::spline(&[c + v(-3.0, -1.5, 0.1), c + v(-3.6, -2.0, -1.2), c + v(-3.7, -2.7, -2.4), c + v(-3.3, -3.5, -3.2)], 5);
    f.add(Tube::new(&q, &linspace(0.8, cfg.pick(0.28, 0.5), q.len()).collect::<Vec<_>>(), false), 0.06);
    f.add(Ring(q[0], (q[1] - q[0]).unit(), 0.68, cfg.pick(0.24, 0.36)), 0.05);
    f.add(Ring(q[7], (q[8] - q[6]).unit(), 0.55, cfg.pick(0.22, 0.34)), 0.05);
}

fn arms(cfg: &Cfg, f: &mut Field) {
    for s in [-1.0, 1.0] {
        let (sh, e, h) = (SH[s], EL[s], HAND[s]);
        let wr = e + (h - e) * (if s < 0.0 { 0.8 } else { 1.0 });
        let inn = ((h - e).unit() - (e - sh).unit()).unit(); // inside of the elbow: the biceps side
        let (ua, fa) = ((e - sh).unit(), (wr - e).unit());
        f.add(
            ghoul::seg(
                cfg,
                sh,
                e,
                inn,
                &[
                    [0.0, 1.2, 1.25, 0.0],
                    [0.25, 1.05, 1.15, 0.02],
                    [0.52, 0.95, 1.18, 0.1],
                    [0.8, 0.78, 0.85, 0.0],
                    [1.0, 0.82, 0.76, -0.05],
                ],
                None,
            ),
            0.45,
        );
        let lat = (d_(s, 0.0, 0.7) - ua * d_(s, 0.0, 0.7).dot(ua)).unit();
        f.add(Ellipsoid(sh + ua * 0.55 + lat * 0.35, v(1.2, 1.1, 1.65), basis(ua, lat)), 0.3); // deltoid
        f.add(Ellipsoid(sh + ua * 1.95 - inn * 0.5, v(0.72, 0.62, 1.4), basis(ua, inn)), 0.25); // triceps
        f.add(
            ghoul::seg(
                cfg,
                e,
                wr,
                inn,
                &[
                    [0.0, 0.8, 0.76, 0.0],
                    [0.24, 1.02, 0.92, 0.1],
                    [0.55, 0.82, 0.74, 0.03],
                    [0.88, 0.6, 0.55, 0.0],
                    [1.0, 0.6, 0.54, 0.0],
                ],
                None,
            ),
            0.3,
        );
        f.add(Ellipsoid(e - inn * 0.55, v(0.36, 0.3, 0.42), basis((ua + fa).unit(), inn)), 0.2);
        // arm ring and bracer
        let c = sh + (e - sh) * 0.7;
        for t in [-0.2, 0.2] {
            f.add(Ring(c + ua * t + inn * 0.03, ua.unit(), 0.98, cfg.pick(0.21, 0.36)), 0.05);
        }
        let l = (wr - e).len();
        f.add(
            ghoul::seg(
                cfg,
                e + fa * l * 0.42,
                e + fa * l * 0.86,
                inn,
                &[[0.0, 1.02, 0.95, 0.04], [0.5, 0.88, 0.82, 0.03], [1.0, 0.8, 0.74, 0.0]],
                None,
            ),
            0.05,
        );
        for t in [0.42, 0.86] {
            f.add(Ring(e + fa * l * t + inn * 0.03, fa.unit(), 0.98 - 0.42 * (t - 0.42), cfg.pick(0.19, 0.34)), 0.05);
        }
        if !cfg.fdm {
            let sd = fa.cross(inn);
            for i in 0..4 {
                // lacing on the outside
                let t = 0.5 + 0.09 * i as f64;
                let p = e + fa * l * t - inn * (0.93 - 0.35 * (t - 0.42));
                f.add(Cone(p - sd * 0.38 - fa * 0.12, p + sd * 0.38 + fa * 0.12, 0.13, 0.13), 0.04);
            }
        }
    }
    let mut o = Vec::<Op>::new();
    let fd = (HAND[1.0] - EL[1.0]).unit();
    let fwd = (fd + v(0.1, -0.35, 0.25)).unit();
    claws::hand(cfg, &mut o, HAND[1.0], fwd, v(-0.45, -0.75, 0.55), 1.2, 15.0, 17.0, 0.32, 14.0);
    f.apply_ops(&o);
}

fn axe(cfg: &Cfg, f: &mut Field) {
    let rh = cfg.r_haft(0.52);
    let butt = HAND[-1.0] - AX * 6.2;
    let out = (v(-0.75, -0.6, 0.0) - AX * v(-0.75, -0.6, 0.0).dot(AX)).unit(); // the edge leads the swing
    let nrm = AX.cross(out);
    let det = out.dot(nrm.cross(AX));
    let m = M3([out, if det > 0.0 { nrm } else { -nrm }, AX]);
    f.add(Tube::new(&[butt, EYE + AX * 1.7], &[rh * 1.08, rh], false), 0.03);
    f.add(Ellipsoid(butt, v(0.78, 0.7, 0.75), m), 0.08);
    for t in common::arange(-1.9, 2.3, cfg.pick(0.42, 0.75)) {
        // bound grip
        f.add(Ring(HAND[-1.0] + AX * t, (AX + out * 0.18).unit(), rh + 0.02, cfg.pick(0.17, 0.26)), 0.05);
    }
    f.add(Cuboid(EYE, v(0.85, 0.78, 1.25), 0.3, m), 0.1);
    for z in [-1.25, 1.2] {
        f.add(Cuboid(EYE + AX * z, v(0.98, 0.9, cfg.pick(0.24, 0.4)), 0.12, m), 0.05);
    }
    let edge = vec![(3.7, 3.55), (3.05, 4.35), (1.7, 4.95), (0.2, 5.15), (-1.4, 5.0), (-3.0, 4.45), (-4.3, 3.5)];
    let prof = {
        let mut all: Vec<(f64, f64)> = vec![(1.05, 0.4), (1.25, 1.5), (2.1, 2.7)];
        all.extend(edge.clone());
        all.extend(vec![(-3.2, 2.95), (-2.1, 2.15), (-1.35, 1.35), (-1.05, 0.4)]);
        all
    };
    let body = (cfg.pick(1.45, 1.7), cfg.pick(0.95, 1.3), 3.0);
    let outline: Vec<[f64; 2]> = prof.iter().map(|&(a, b)| [a, b]).collect();
    f.add(AxeBlade::new(EYE, AX, out, nrm, &outline, body, (cfg.pick(0.6, 1.0), 0.24), 9), 0.12);
    for (a, b, r) in [(1.0, 5.1, 0.3), (-0.6, 5.2, 0.2), (-2.3, 4.72, 0.26)] {
        // nicks
        f.sub(Sphere(EYE + AX * a + out * (b + 0.12), r), 0.03);
    }
    if !cfg.fdm {
        // a line cut along the cheek of the blade
        for s in [-1.0, 1.0] {
            let q =
                edge.iter().copied().map(|(a, b)| EYE + AX * a * 0.62 + out * (b - 1.75) + nrm * s * 0.58).collect::<Vec<_>>();
            f.sub(Tube::new(&q, &vec![0.17; q.len()], false), 0.03);
        }
    }
    let q = undead::spline(&[EYE - out * 0.6, EYE - out * 1.7 + AX * 0.1, EYE - out * 2.9 - AX * 0.5], 5);
    f.add(Tube::new(&q, &linspace(0.72, cfg.pick(0.24, 0.5), q.len()).collect::<Vec<_>>(), false), 0.12); // spike behind the eye
    // right fist
    let (h, el) = (HAND[-1.0], EL[-1.0]);
    let fo = h - el;
    let ft = (fo - AX * fo.dot(AX)).unit();
    let bck = AX.cross(ft);
    let bck = bck * (if bck.dot(v(-1.0, 0.2, 0.0)) > 0.0 { 1.0 } else { -1.0 });
    let mut m = M3([bck, ft, AX]);
    if bck.dot(ft.cross(AX)) < 0.0 {
        m.0[0] = -m.0[0];
    }
    f.add(Ellipsoid(h + bck * 0.78 - ft * 0.35, v(0.56, 1.0, 1.05), m), 0.15);
    f.add(Cone(el + fo * 0.78, h + bck * 0.65 - ft * 0.5, 0.6, 0.66), 0.2);
    for i in 0..4 {
        let z = 0.84 - 0.56 * i as f64;
        f.apply_ops(&plate::finger(
            &[0.3_f64, 1.25, 2.25, 3.2]
                .into_iter()
                .map(|g| h + AX * z + bck * (0.86 * g.cos()) + ft * (0.92 * g.sin()))
                .collect::<Vec<_>>(),
            cfg.pick(0.32, 0.42),
        ));
    }
    f.apply_ops(&plate::finger(
        &[h + AX * 0.85 - ft * 0.7 + bck * 0.3, h + AX * 0.95 - ft * 0.86 - bck * 0.45, h + AX * 0.55 - bck * 0.95],
        cfg.pick(0.35, 0.5),
    ));
}

fn face(cfg: &Cfg, f: &mut Field) {
    let j = Joints { s: HS, hs: HS, head: HC, rh: RH, ..Joints::default() };
    let (body, det) = pose::head(cfg, &j, false, false, 1.0, false);
    f.apply_ops(&body);
    let ee = |c: V3, r: V3, rr: M3| Ellipsoid(f_p(c[0], c[1], c[2]), v(r[0], r[1], r[2]) * HS, RH * rr);
    f.add(ee(v(0.0, -0.85, -2.5), v(1.35, 1.3, 0.95), M3::ID), 0.3); // the jaw dropped wide open
    f.add(ee(v(0.0, -1.75, -3.1), v(0.8, 0.6, 0.5), M3::ID), 0.25);
    f.apply_ops(&det[..det.len() - 2]); // without the kit's closed lips
    f.sub(ee(v(0.0, -2.15, -1.95), v(0.8, 1.05, 0.72), M3::ID), 0.12);
    f.add(ee(v(0.0, -1.65, -2.45), v(0.45, 0.65, 0.2), M3::ID), 0.08); // tongue
    if !cfg.fdm {
        for (z, _up) in [(-1.45, -1.0), (-2.55, 1.0)] {
            for a in [-48.0_f64, -24.0, 0.0, 24.0, 48.0] {
                let a = a.to_radians();
                let p = f_p(0.66 * a.sin(), -1.42 - 0.72 * a.cos(), z);
                f.add(Cuboid(p, v(0.15, 0.13, 0.17), 0.05, RH * rot(0.0, 0.0, a.to_degrees())), 0.03);
            }
        }
    }
    for s in [-1.0, 1.0] {
        f.add(
            Tube::new(
                &[f_p(s * 0.22, -2.4, 0.18), f_p(s * 0.75, -2.38, 0.5), f_p(s * 1.3, -1.95, 0.55)],
                &[0.26, 0.28, 0.2],
                false,
            ),
            0.08,
        ); // knitted brows
        f.add(
            Tube::new(
                &[f_p(s * 0.1, -2.6, -1.1), f_p(s * 0.8, -2.5, -1.2), f_p(s * 1.25, -2.15, -2.0), f_p(s * 1.35, -1.9, -3.0)],
                &[cfg.pick(0.3, 0.42), cfg.pick(0.36, 0.46), cfg.pick(0.33, 0.46), cfg.pick(0.26, 0.44)],
                false,
            ),
            0.08,
        ); // moustache
    }
    // beard: locks from the jaw line, two braids bound with rings swinging to his left
    f.add(ee(v(0.0, -1.55, -3.6), v(1.3, 0.85, 0.8), M3::ID), 0.25);
    for (i, a) in linspace(-1.0, 1.0, 9).enumerate() {
        let r = f_p(1.55 * a, -2.05 + 1.35 * a * a, -3.0 + 1.5 * a * a);
        let ln = 1.45 - 0.5 * a.abs() + 0.25 * (i % 2) as f64;
        let w = 0.2 * (if i % 2 != 0 { 1.0 } else { -1.0 });
        let q = undead::spline(&[r, r + v(0.25 + w, -0.3, -ln * 0.5), r + v(0.45 - w * 0.5, -0.3, -ln)], 5);
        f.add(
            Tube::new(
                &q,
                &linspace(0.0, 1.0, q.len())
                    .map(|t| interp(t, &[0.0, 0.4, 1.0], &[0.36, cfg.pick(0.38, 0.5), cfg.pick(0.18, 0.44)]))
                    .collect::<Vec<_>>(),
                false,
            ),
            cfg.pick(0.07, 0.14),
        );
    }
    for s in [-1.0, 1.0] {
        let c =
            undead::spline(&[f_p(s * 0.45, -2.2, -3.4), f_p(s * 1.0 + 0.25, -2.9, -4.4), f_p(s * 1.25 + 0.6, -3.0, -5.6)], 14);
        let n = c.len();
        // plait: strands crossing over in turn, a row of slanted lobes on either side of the middle
        f.add(Tube::new(&c, &vec![cfg.pick(0.34, 0.5); n], false), 0.03);
        for i in (2..n - 2).step_by(cfg.choose(3, 5)) {
            let t = (c[i + 1] - c[i - 1]).unit();
            let sx = if (i / cfg.choose(3, 5)) % 2 != 0 { 1.0 } else { -1.0 };
            let e = t.cross(v(0.0, -1.0, 0.0)).unit() * sx;
            f.add(
                Ellipsoid(
                    c[i] + e * 0.2,
                    v(cfg.pick(0.32, 0.45), cfg.pick(0.44, 0.55), cfg.pick(0.52, 0.6)),
                    basis((t - e * 0.75).unit(), v(0.0, -1.0, 0.0)),
                ),
                0.03,
            );
        }
        let d = (c[c.len() - 1] - c[c.len() - 4]).unit();
        f.add(Cone(c[c.len() - 1] - d * 0.2, c[c.len() - 1] + d * 0.25, cfg.pick(0.5, 0.6), cfg.pick(0.5, 0.6)), 0.04);
        f.add(Cone(c[c.len() - 1] + d * 0.2, c[c.len() - 1] + d * 1.05, cfg.pick(0.36, 0.5), cfg.pick(0.18, 0.44)), 0.06);
    }
}

fn ground(cfg: &Cfg, f: &mut Field, seed: u64) {
    let height = heightfield(Style::Earth, seed);
    let fl = move |p: V3| {
        let h = height(p[0], p[1]) + 0.12;
        p[2] - h.max(0.02) * ((11.4 - p[0].hypot(p[1])) / 0.8).clamp(0.0, 1.0)
    };
    f.add(Func(fl, v(-12.0, -12.0, -0.7), v(12.0, 12.0, 1.2)), 0.05);
    let n1 = Noise3::new(1.6, seed);
    f.add(
        Func(
            move |p: V3| {
                ((((p[0] - 4.6) / 5.0).powi(2) + ((p[1] + 4.2) / 4.6).powi(2) + (p[2] / 0.95).powi(2)).sqrt() - 1.0) * 0.9
                    + 0.12 * n1.at(p)
            },
            v(-1.5, -10.0, -0.5),
            v(10.5, 1.5, 1.5),
        ),
        0.4,
    ); // mud heaped under the shield
    courtly::block(f, v(-7.6, 1.2, 0.7), v(1.7, 1.4, 1.2), rot(8.0, -10.0, 30.0), 11);
    courtly::block(f, v(-8.6, -2.0, 0.4), v(1.0, 0.9, 0.8), rot(-12.0, 8.0, 10.0), 12);
    courtly::block(f, v(7.4, 4.3, 0.5), v(1.5, 1.1, 1.0), rot(10.0, 12.0, -25.0), 13);
    // round shield, planked, with a boss; an axe has split it to the boss
    let rr = rot(3.0, 4.0, 0.0) * rot(0.0, 0.0, 32.0);
    let c = v(5.3, -4.0, STEP - 0.52);
    let cf = *cfg;
    let disc = move |p: V3| {
        let V3([u, vv, w]) = rr.inv(p - c);
        let r = u.hypot(vv);
        let groove = (-((modulo(u + 0.6, 1.2) - 0.6) / cf.pick(0.1, 0.15)).powi(2)).exp();
        let top = 0.45 - cf.pick(0.13, 0.12) * groove * (if r < 3.75 { 1.0 } else { 0.0 });
        let top = top + 0.2 * smoothstep(3.6, 3.75, r);
        let d = smax((w - top).max(-w - 0.9), r - 4.25, 0.12);
        let gash = (u - 0.6 - 0.25 * (2.4 * vv).sin()).abs() - interp(vv, &[-4.4, -1.2, -1.1], &[0.62, 0.16, -0.4]);
        d.max(-gash.max(vv + 1.1)) * 0.9
    };
    f.add(Func(disc, c - V3::splat(4.7), c + V3::splat(4.7)), 0.04);
    f.add(Ellipsoid(c + rr * v(0.0, 0.0, 0.4), v(1.15, 1.15, 0.95), rr), 0.06);
    f.add(Ring(c + rr * v(0.0, 0.0, 0.45), rr.0[2].unit(), 1.3, cfg.pick(0.24, 0.36)), 0.05);
    for a in common::arange(0.0, 12.0, 1.0).map(|t| t * PI / 6.0 + 0.2) {
        f.add(Sphere(c + rr * v(3.98 * a.cos(), 3.98 * a.sin(), 0.55), cfg.pick(0.34, 0.52)), 0.05);
    }
    // helmet on its side: bowl, brow band, ridge, nasal
    let (h, rm) = (v(-5.6, -6.2, 1.05), rot(0.0, 0.0, 35.0) * rot(-28.0, 14.0, 0.0));
    let qq = |p: V3| h + rm * v(p[0], p[1], p[2]);
    f.add(Ellipsoid(qq(v(0.0, 0.0, 0.2)), v(1.75, 2.0, 1.85), rm), 0.05);
    f.add(Ring(qq(v(0.0, 0.0, 0.0)), rm.0[2].unit(), 1.82, cfg.pick(0.32, 0.42)), 0.05);
    f.add(
        Tube::new(
            &linspace(0.0, PI, 13).map(|a| qq(v(0.0, 2.05 * a.cos(), 0.2 + 1.9 * a.sin()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.3, 0.42); 13],
            false,
        ),
        0.05,
    );
    f.add(
        Tube::new(
            &linspace(0.0, PI, 13).map(|a| qq(v(-1.85 * a.cos(), 0.0, 0.2 + 1.88 * a.sin()))).collect::<Vec<_>>(),
            &vec![cfg.pick(0.27, 0.42); 13],
            false,
        ),
        0.05,
    );
    f.add(Cone(qq(v(0.0, -2.0, 0.1)), qq(v(0.0, -2.15, -1.3)), cfg.pick(0.42, 0.52), cfg.pick(0.34, 0.5)), 0.08);
    // broken spear
    let r = cfg.pick(0.36, 0.55);
    let (a, b) = (v(0.0, 9.2, 0.55), v(5.0, 8.4, 0.6));
    f.add(Cone(a, b, r, r), 0.05);
    let d = (b - a).unit();
    f.add(Ellipsoid(b + d * 1.3, v(0.75, cfg.pick(0.4, 0.5), 1.6), basis(d, UP)), 0.1);
    let mut rng = Rng::new(seed);
    for _ in 0..14 {
        let (g, q) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(5.0, 10.2));
        let s = rng.uniform(0.3, 0.6);
        let [a, b, c] = std::array::from_fn(|_| rng.uniform(-30.0, 30.0));
        f.add(Ellipsoid(v(q * g.cos(), q * g.sin(), 0.2), v(s * 1.2, s, s * 0.9), rot(a, b, c)), 0.08);
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1047;

    let (_, h, r_top) = base_dims(DIAM);
    let mut f = Field::new(v(-r_top, -r_top, -0.7), v(r_top, r_top, 34.0), cfg.vox(cfg.pick(0.088, 0.092)));
    pelt(cfg, &mut f, seed);
    trunk(cfg, &mut f)?;
    legs(cfg, &mut f);
    belt(cfg, &mut f);
    arms(cfg, &mut f);
    face(cfg, &mut f);
    axe(cfg, &mut f);
    ground(cfg, &mut f, seed);
    courtly::arrow(cfg, &mut f, SH[1.0] + v(0.9, -0.5, 0.75), v(0.45, -0.5, 0.95), 3.7);
    let th = HIP[-1.0] + (KNEE[-1.0] - HIP[-1.0]) * 0.72;
    courtly::arrow(cfg, &mut f, th + v(-0.8, -0.7, 0.2), v(-0.95, -0.6, 0.35), 3.6);
    if cfg.fdm {
        f.map(|_, d| d - 0.06); // grow every surface a little, as the roster's FDM_GROW does
    }
    f.map(|p, d| d.max(-0.55 - p[2]));
    f.map(|p, d| d.max((p[0].powi(2) + p[1].powi(2)).sqrt() - (r_top - 0.12)));
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    f.fill_voids();
    let ears = f_b(1.95, 0.7, 4.0)[2];
    let m = bevel_base(DIAM, cfg).union(&f.to_solid()?.translate(0.0, 0.0, h));
    let m = common::one_piece(m, 0.05)?;
    figure(no_specks(&m.simplify(cfg.vox(0.004)), 60)?, &[("ears", ears)])
}
