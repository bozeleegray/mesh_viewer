//! Innkeeper (#34), Medium, 25 mm base: a jovial, portly innkeeper standing on his tavern's flagstones,
//! leaning back a little behind a big belly, raising a foaming tankard in his right hand in a toast, his
//! left fist planted on his hip, a towel thrown over his left shoulder.
use crate::Built;
use crate::Cfg;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::v;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::human;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Disc;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Func;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 31.0;
/// What later parts need to know of earlier ones.
#[derive(Default)]
struct State {
    tankard_top: f64,
    crown: f64,
}

fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.02;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(0.0, 0.6, 0.0),
        pelvis_rot: v(-3.0, 0.0, -3.0),
        chest_rot: v(-9.0, 0.0, 6.0),
        head_rot: v(-8.0, 5.0, -6.0),
        ankle: Sides(v(-2.3, 0.6, za), v(2.35, 0.2, za)),
        toe: Sides(v(-0.4, -1.0, 0.0), v(0.45, -1.0, 0.0)),
        knee_pole: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-2.7, -6.4, h + 19.6), v(4.8, 0.6, h + 14.0)),
        elbow_pole: Sides(v(-1.0, 0.1, -0.8), v(1.0, 0.8, 0.0)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.6, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    let j0 = p.solve();
    let pel = j0.pelvis;
    p.hand[1.0] = pel + j0.rp * v(4.55, 0.55, 1.35) * s; // fist on the hip
    (p, g)
}

/// Jovial features on the naturalistic head: a fleshy nose, apple cheeks, soft bushy brows, crow's
/// feet, plump earlobes. Returns (ops, det).
fn face_ops(cfg: &Cfg, jj: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>) {
    let (s, rr) = (jj.hs, jj.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    // fleshy nose tip
    // well-fed jowls (under the beard)
    let mut ops =
        vec![add(Sphere(p(v(0.0, -2.6, -0.78)), 0.36 * s), 0.14), add(e(v(0.0, -1.25, -1.55), v(1.45, 1.05, 0.9)), 0.5)];
    let mut det: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(p(v(sx * 0.36, -2.44, -0.86)), 0.22 * s), 0.1)); // rounded nostril wings
        ops.push(add(Sphere(p(v(sx * 0.98, -1.78, -0.72)), 0.48 * s), 0.4)); // apple cheeks
        for j in 0..3 {
            // bushy brows, arched and lifted at the inner ends (good humour)
            let x0 = 0.28 + 0.27 * j as f64;
            let b0 = p(v(sx * x0, -2.08 + 0.08 * j as f64, 0.66 + 0.06 * (j as f64 * 0.9).sin()));
            let b1 = p(v(sx * (x0 + 0.36), -2.03 + 0.09 * j as f64, 0.71 + 0.07 * (j as f64 * 0.9 + 0.7).sin()));
            det.push(add(Cone(b0, b1, cfg.r_feature(0.1 * s), cfg.r_feature(0.08 * s)), 0.04));
        }
        if !cfg.fdm {
            for a in [-30.0_f64, -5.0, 22.0] {
                // crow's feet (laughter lines)
                let d = v(sx * a.to_radians().cos(), 0.35, a.to_radians().sin());
                let p0 = v(sx * 1.02, -1.92, -0.02);
                det.push(sub(Cone(p(p0), p(p0 + d * 0.5), 0.045 * s, 0.045 * s), 0.025));
            }
            for z in [1.05, 1.32] {
                // forehead creases running up into the bald crown
                let pts =
                    linspace(-0.85, 0.85, 7).map(|x| p(v(x, -2.0 + 0.16 * x * x - 0.12 * (z - 1.0), z))).collect::<Vec<_>>();
                det.extend(
                    pts[..pts.len() - 1]
                        .iter()
                        .copied()
                        .zip(pts[1..].iter().copied())
                        .map(|(aa, b)| sub(Cone(aa, b, 0.045 * s, 0.045 * s), 0.025)),
                );
            }
        }
        det.push(add(e(v(sx * 1.9, 0.12, -0.72), v(0.24, 0.3, 0.26)), 0.1)); // plump earlobes
    }
    (ops, det)
}

/// Full, rounded beard mass (trimmed to the collarbones), smiling mouth, a moustache combed out to
/// the sides with curled-up ends. Returns (mass ops, mouth ops, moustache ops).
fn beard_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> (Vec<Op>, Vec<Op>, Vec<Op>) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let mut mass = vec![
        add(e(v(0.0, -1.6, -2.15), v(1.5, 0.95, 1.05)), 0.5),
        add(e(v(0.0, -1.25, -2.75), v(1.7, 1.05, 1.05)), 0.5),
        add(e(v(0.0, -1.35, -3.3), v(1.3, 0.85, 0.75)), 0.45),
    ];
    for sx in [-1.0, 1.0] {
        mass.push(add(e(v(sx * 1.32, -0.95, -1.6), v(0.5, 0.85, 1.0)), 0.35)); // over the jaw to the ears
        mass.push(add(e(v(sx * 1.62, -0.2, -1.0), v(0.34, 0.6, 0.7)), 0.25)); // sideburns
    }
    // the lower lip shows in a gap of the beard below the moustache; the mouth smiles at the corners
    let mut mouth =
        vec![sub(e(v(0.0, -2.38, -1.66), v(0.5, 0.36, 0.13)), 0.06), add(e(v(0.0, -2.26, -1.72), v(0.38, 0.16, 0.12)), 0.05)]; // lower lip
    for sx in [-1.0, 1.0] {
        mouth.push(sub(Cone(p(v(sx * 0.3, -2.36, -1.62)), p(v(sx * 0.62, -2.22, -1.48)), 0.06 * s, 0.06 * s), 0.03)); // lifted corners
    }
    let mut mous: Vec<Op> = Vec::new();
    for sx in [-1.0, 1.0] {
        let pts = vec![
            p(v(sx * 0.06, -2.55, -1.2)),
            p(v(sx * 0.55, -2.46, -1.38)),
            p(v(sx * 1.05, -2.2, -1.42)),
            p(v(sx * 1.38, -1.92, -1.22)),
            p(v(sx * 1.46, -1.78, -0.92)),
        ];
        let rr2 = vec![0.3 * s, 0.29 * s, 0.24 * s, cfg.r_feature(0.17 * s), cfg.r_feature(0.13 * s)];
        for i in 0..pts.len() - 1 {
            mous.push(add(Cone(pts[i], pts[i + 1], rr2[i], rr2[i + 1]), 0.1));
        }
    }
    (mass, mouth, mous)
}

/// Horseshoe fringe: close-cropped hair round the back and sides of the bald head, grown out of the
/// scalp as a thin layer that feathers out to nothing at its upper edge and at the nape (so it reads as
/// hair growing from the scalp, not a roll laid on it), clear of the ears; combed strand grooves run
/// down and back across it (resin).
fn fringe(cfg: &Cfg, f: &mut Field, j: &Joints, p: &dyn Fn(V3) -> V3, rng: &mut Rng) -> Result<()> {
    let (s, r, c) = (j.hs, j.rh, j.head);
    let th = cfg.pick(0.26, 0.4);
    let local = move |q: V3| r.inv(v(q[0] - c[0], q[1] - c[1], q[2] - c[2])) / s;
    let edge = |a: f64| 0.55 + 0.3 * a.cos();
    let region = {
        let edge = edge.clone();
        let local = local.clone();
        move |q: V3| {
            let qq = local(q);
            let a = qq[0].atan2(qq[1] - 0.2);
            let mut d = (qq[2] - edge(a)).max(-1.6 - qq[2]).max(-0.15 - qq[1]);
            for sx in [-1.0, 1.0] {
                // keep the ears clear
                let e = (qq - v(sx * 1.85, 0.32, -0.4)).zip(v(0.6, 0.75, 1.05), |a, b| a / b).len();
                d = d.max((1.0 - e) * 0.6);
            }
            d * s
        }
    };
    let taper = {
        let edge = edge.clone();
        let local = local.clone();
        move |q: V3| {
            let qq = local(q);
            let a = qq[0].atan2(qq[1] - 0.2);
            let top = ((edge(a) - qq[2]) / 0.7).clamp(0.0, 1.0).powf(0.8);
            let bot = ((qq[2] + 1.6) / 0.6).clamp(0.0, 1.0);
            let mut fr = ((qq[1] + 0.15) / 0.5).clamp(0.0, 1.0);
            for sx in [-1.0, 1.0] {
                // thinning out round the ears instead of stopping at a wall
                let e = (qq - v(sx * 1.85, 0.32, -0.4)).zip(v(0.6, 0.75, 1.05), |a, b| a / b).len();
                fr = fr * ((e - 1.0) / 0.45).clamp(0.0, 1.0);
            }
            top * bot * fr
        }
    };
    townsfolk::shell_panel(f, th, region, c - V3::splat(3.0 * s), c + V3::splat(3.0 * s), 0.08, taper);
    if cfg.fdm {
        return Ok(());
    }
    // combed strand grooves
    for a in linspace(-1.75, 1.75, 30).map(|a| a + rng.normal(0.0, 0.02)).collect::<Vec<_>>() {
        let u = v(a.sin(), a.cos(), 0.0);
        let z0 = 0.55 + 0.3 * a.cos() - 0.4;
        let (Some(q0), Some(q1)) = (
            f.surface_point(p(v(0.0, 0.2, z0)), r * u, 4.0 * s),
            f.surface_point(p(v(0.0, 0.2, z0 - 0.55)), r * (u - v(a.sin(), 0.0, 0.0) * 0.1).unit(), 4.0 * s),
        ) else {
            continue;
        };
        // not across the ears
        if [q0, q1].into_iter().map(|q| r.inv(q - c) / s).any(|q| (q[0].abs() - 1.85).abs() < 0.6 && q[1] < 1.0 && q[2] < 0.5) {
            continue;
        }
        f.sub(Cone(q0 - human::grad(f, q0) * 0.02, q1 - human::grad(f, q1) * 0.02, 0.05, 0.05), 0.02);
    }
    Ok(())
}

/// Wooden tankard held by its handle in a fist at `hand` (handle along ax, the back of the hand toward
/// `back`). Returns the tankard's top centre.
fn tankard(cfg: &Cfg, f: &mut Field, hand: V3, ax: V3, back: V3, seed: u64) -> V3 {
    let ax = ax.unit();
    let bk = (back - ax * back.dot(ax)).unit();
    let (rm, hm) = (1.2, 3.0); // radius, height
    let c2 = hand - bk * (rm + 1.05); // tankard axis: the body sits on the palm side of the handle
    let (bot, top) = (c2 - ax * hm * 0.5, c2 + ax * hm * 0.5);
    f.add(Cone(bot, top, rm * 1.06, rm * 0.96), 0.05); // body, tapering a little upward
    f.add(Ring(bot + ax * 0.12, ax.unit(), rm * 1.07, cfg.r_feature(0.22)), 0.04); // foot ring
    for t in [0.12, 0.5, 0.86] {
        // iron hoops
        let rr = rm * (1.06 - 0.1 * t) + 0.04;
        let z = bot + ax * hm * t;
        f.add(Cone(z - ax * 0.17, z + ax * 0.17, rr, rr), 0.03);
        f.add(Ring(z, ax.unit(), rr, cfg.r_feature(0.13)), 0.03);
    }
    if !cfg.fdm {
        // stave joints between the hoops
        let m = basis(ax, bk);
        for a in (0..11).map(|i| (2.0 * PI) * i as f64 / 11.0) {
            let d = m.0[0] * a.cos() + m.0[1] * a.sin();
            for (t0, t1) in [(0.2, 0.42), (0.58, 0.78)] {
                let p0 = bot + ax * hm * t0 + d * (rm * (1.06 - 0.1 * t0) + 0.02);
                let p1 = bot + ax * hm * t1 + d * (rm * (1.06 - 0.1 * t1) + 0.02);
                f.sub(Cone(p0, p1, 0.06, 0.06), 0.03);
            }
        }
    }
    // handle: a C from the upper hoop round through the fist to the lower hoop
    let hp = vec![
        bot + ax * hm * 0.82 + bk * rm * 0.9,
        hand + ax * 1.05 + bk * 0.05,
        hand,
        hand - ax * 1.05 + bk * 0.05,
        bot + ax * hm * 0.2 + bk * rm * 0.95,
    ];
    biped::tube(f, &hp, &[cfg.r_haft(0.36)], 0.08, false);
    // rim, then the head of foam: a low, softly domed cap standing a little proud of the rim, rolling over
    // it in an uneven lip, two runs spilling down the side; a few small bubbles on top
    let m = basis(ax, bk);
    let mut rng = Rng::new(seed);
    f.add(Ring(top, ax.unit(), rm * 0.93, cfg.r_feature(0.15)), 0.03);
    f.add(Ellipsoid(top + ax * 0.28, v(rm * 0.92, rm * 0.92, 0.62), m), 0.12); // cap
    let ph = rng.uniforms(0.0, 2.0 * PI, 2);
    for a in (0..14).map(|i| (2.0 * PI) * i as f64 / 14.0) {
        // the lip rolling over the rim
        let d = m.0[0] * a.cos() + m.0[1] * a.sin();
        let w = 0.5 + 0.5 * (2.0 * a + ph[0]).sin() * (3.0 * a + ph[1]).sin();
        f.add(Sphere(top + d * (rm * 0.98 + 0.06 * w) + ax * (0.1 + 0.08 * w), 0.3 + 0.08 * w), 0.2);
    }
    for (x, y, z, r2) in [(0.35, -0.3, 0.72, 0.36), (-0.4, 0.2, 0.68, 0.32), (0.05, 0.45, 0.78, 0.28)] {
        f.add(Sphere(top + m.0[0] * x + m.0[1] * y + ax * z, r2), 0.18); // bubbles, merged into the cap
    }
    for (ang, ln) in [(PI, 1.3), (PI * 0.72, 0.7)] {
        // runs of foam down the outside
        let dd = m.0[0] * ang.cos() + m.0[1] * ang.sin();
        let d0 = top + dd * rm * 1.0 + ax * 0.05;
        let pts = vec![d0, d0 - ax * ln * 0.5 + dd * 0.1, d0 - ax * ln + dd * 0.06];
        biped::tube(f, &pts, &[cfg.pick(0.32, 0.6), cfg.pick(0.26, 0.55), cfg.pick(0.24, 0.55)], 0.1, false);
        f.add(Sphere(pts[pts.len() - 1] - ax * 0.05, cfg.r_feature(0.3)), 0.06); // the gathered drop at the end
    }
    top
}

/// A soft cloth strip laid along the surface points tpts (front end first): a cupped cross-section
/// with ripples along it, the hanging ends lifting a little off the body, a rolled hem and two woven
/// stripes at each end.
fn towel(cfg: &Cfg, f: &mut Field, tpts: &[V3], tw: f64, tt: f64) {
    let p0 = tpts.iter().copied().collect::<Vec<_>>();
    let m = p0.len();
    let n = p0.iter().copied().map(|q| human::grad(f, q)).collect::<Vec<_>>();
    let mut c: Vec<V3> = Vec::new();
    for (i, (q, nq)) in p0.iter().copied().zip(n.iter().copied()).enumerate() {
        let lift = 0.14 * 0.0_f64.max(1.0 - (i as f64).min(m as f64 - 1.0 - i as f64) / 2.0); // the last two points at each end hang free
        c.push(q + nq * (0.5 * tt + 0.12 + lift));
    }
    let c = c.clone();
    let mut segs: Vec<(V3, V3, f64, V3, V3, f64)> = Vec::new();
    let mut arc: f64 = 0.0;
    for i in 0..m - 1 {
        let (a, b) = (c[i], c[i + 1]);
        let tg = (b - a).unit();
        let nq = (n[i] + n[i + 1]).unit();
        let nq = (nq - tg * nq.dot(tg)).unit();
        let wd = tg.cross(nq);
        segs.push((a, b - a, (b - a).dot(b - a), wd, nq, arc));
        arc += (b - a).len();
    }
    let (d_first, d_last) = ((c[0] - c[1]).unit(), (c[c.len() - 1] - c[c.len() - 2]).unit());
    let hw = 0.5 * tw;
    let sdf = {
        let c = c.clone();
        let segs = segs.clone();
        move |w: V3| {
            let mut d: f64 = 1000.0;
            for (a, ab, l2, wd, nq, ph) in segs.iter().copied() {
                let tgtg = ab / l2.sqrt();
                let t = (((w[0] - a[0]) * ab[0] + (w[1] - a[1]) * ab[1] + (w[2] - a[2]) * ab[2]) / l2).clamp(0.0, 1.0);
                let (px, py, pz) = (w[0] - a[0] - ab[0] * t, w[1] - a[1] - ab[1] * t, w[2] - a[2] - ab[2] * t);
                let u = px * wd[0] + py * wd[1] + pz * wd[2];
                let vv = px * nq[0] + py * nq[1] + pz * nq[2];
                let al = (px * tgtg[0] + py * tgtg[1] + pz * tgtg[2]).abs(); // beyond the segment's ends
                let uc = (u / hw).clamp(-1.2, 1.2);
                let sl = ph + t * l2.sqrt(); // arc length along the towel
                let vv = vv + 0.22 * uc * uc - 0.1 * (3.6 * u + 0.8 * sl).sin(); // cupped, rippled cloth
                let rr = 0.4 * tt;
                let q0 = u.abs() - hw + rr;
                let q1 = (vv.abs() - 0.5 * tt) / 1.12 + rr;
                let dd = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2) + al.powi(2)).sqrt() + q0.max(q1).min(0.0) - rr;
                d = d.min(dd);
            }
            for (p2, dn) in [(c[0], d_first), (c[c.len() - 1], d_last)] {
                // square-cut ends
                d = d.max((w[0] - p2[0]) * dn[0] + (w[1] - p2[1]) * dn[1] + (w[2] - p2[2]) * dn[2]);
            }
            d
        }
    };
    let (lo, hi) = (
        c.iter().copied().reduce(V3::min).expect("points") - V3::splat(tw) - V3::splat(1.0),
        c.iter().copied().reduce(V3::max).expect("points") + V3::splat(tw) + V3::splat(1.0),
    );
    f.add(Func(sdf, lo, hi), 0.1);
    for ((e, prev), (_, _abab, _, wd, nq, _ph), sl) in
        [((c[0], c[1]), segs[0], 0.0), ((c[c.len() - 1], c[c.len() - 2]), segs[segs.len() - 1], arc)]
    {
        let dl = (e - prev).unit();
        let mut hem: Vec<V3> = Vec::new();
        for u in linspace(-hw * 0.96, hw * 0.96, 7) {
            // rolled hem following the cupped edge
            let uc = u / hw;
            hem.push(e - dl * 0.2 + wd * u + nq * (-0.22 * uc * uc + 0.1 * (3.6 * u + 0.8 * sl).sin()));
        }
        biped::tube(f, &hem, &[cfg.r_feature(cfg.pick(0.3, 0.55))], 0.05, false);
        for off in [0.6, 0.9] {
            // woven stripes
            let stst = hem.iter().copied().map(|q| q - dl * off + nq * (0.5 * tt - 0.02)).collect::<Vec<_>>();
            biped::tube(f, &stst, &[cfg.pick(cfg.r_feature(0.11), 0.5)], 0.03, false);
        }
    }
}

/// Barrel along axis d (unit) centred at c: length L, end radius r0, bulging to r1 at the middle.
struct Barrel {
    c: V3,
    d: V3,
    ll: f64,
    r0: f64,
    r1: f64,
    lo: V3,
    hi: V3,
}

impl Barrel {
    fn new(c2: V3, d: V3, l: f64, r0: f64, r1: f64) -> Barrel {
        let d_ = d.unit();
        let e = (l / 2.0).max(r1) + 0.6;
        Barrel { c: c2, d: d_, ll: l, r0, r1, lo: c2 - V3::splat(e), hi: c2 + V3::splat(e) }
    }
}

impl Prim for Barrel {
    fn bbox(&self) -> (V3, V3) {
        (self.lo, self.hi)
    }
    fn at(&self, p: V3) -> f64 {
        let (px, py, pz) = (p[0] - self.c[0], p[1] - self.c[1], p[2] - self.c[2]);
        let a = px * self.d[0] + py * self.d[1] + pz * self.d[2];
        let rr = (px * px + py * py + pz * pz - a * a).max(0.0).sqrt();
        let u = (2.0 * a / self.ll).clamp(-1.0, 1.0);
        let q0 = (rr - (self.r0 + (self.r1 - self.r0) * (1.0 - u * u))) * 0.95;
        let q1 = a.abs() - self.ll / 2.0;
        let rnd: f64 = 0.12;
        let (q0, q1) = (q0 + rnd, q1 + rnd);
        (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rnd
    }
}

/// A small ale keg lying on its side (staves, four hoops, a bung, a wooden tap in one head) and a
/// cork dropped on the flagstones.
fn base_props(cfg: &Cfg, f: &mut Field, h: f64) {
    let up = v(0.0, 0.0, 1.0);
    let d = v(62.0_f64.to_radians().cos(), 62.0_f64.to_radians().sin(), 0.0).unit();
    let (l, r0, r1) = (4.0, 1.35, 1.6);
    let c2 = v(-6.9, 4.6, h + r0 - 0.15);
    f.add(Barrel::new(c2, d, l, r0, r1), 0.15);
    for t in [-0.43, -0.25, 0.25, 0.43] {
        // iron hoops
        let u = 2.0 * t;
        let r2 = r0 + (r1 - r0) * (1.0 - u * u);
        f.add(Ring(c2 + d * l * t, d.unit(), r2 + 0.02, cfg.pick(0.17, 0.45)), 0.04);
    }
    for sg in [-1.0, 1.0] {
        // chime: the stave ends standing proud of the recessed head
        let e = c2 + d * sg * (l / 2.0 - 0.05);
        if !cfg.fdm {
            // (the thin rim of the chime is left off for FDM: a flat head)
            f.add(Ring(e, d.unit(), r0 - 0.12, 0.2), 0.04);
            f.sub(Cone(e - d * sg * 0.35, e + d * sg * 0.3, r0 - 0.42, r0 - 0.42), 0.06);
        }
    }
    if !cfg.fdm {
        let m = basis(d, up);
        for a in common::arange(0.0, 360.0, 24.0).map(|w| w.to_radians()) {
            // stave joints
            let vv = m.0[0] * a.cos() + m.0[1] * a.sin();
            if vv.dot(up) < -0.55 {
                continue; // under the keg, buried in the base
            }
            let mut pts: Vec<V3> = Vec::new();
            for u in linspace(-0.92, 0.92, 7) {
                let r2 = r0 + (r1 - r0) * (1.0 - u * u);
                pts.push(c2 + d * u * l / 2.0 + vv * (r2 + 0.02));
            }
            biped::tube(f, &pts, &[0.05], 0.02, true);
        }
    }
    f.add(Cone(c2 + up * (r1 - 0.2), c2 + up * (r1 + 0.25), cfg.pick(0.36, 0.55), cfg.pick(0.3, 0.52)), 0.05); // bung in the top stave
    let tap = c2 + d * (l / 2.0 - 0.1) - up * 0.35; // wooden tap low in the front head
    f.add(Cone(tap, tap + d * 1.0, cfg.pick(0.3, 0.5), cfg.pick(0.3, 0.5)), 0.05);
    f.add(Cone(tap + d * 0.75 - up * 0.05, tap + d * 0.75 - up * 0.55, cfg.pick(0.26, 0.45), cfg.pick(0.22, 0.42)), 0.04); // spout
    f.add(Cuboid(tap + d * 0.45 + up * 0.38, v(0.16, 0.3, 0.26), 0.06, basis(d, up)), 0.04); // handle
    // a cork dropped on the floor, lying on its side
    let q = v(6.4, -6.0, h + 0.45);
    let cd = v(1.0, 0.45, 0.0).unit();
    f.add(Cone(q - cd * 0.55, q + cd * 0.55, 0.48, 0.4), 0.06);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 34;
    let mut st = State::default();
    let dd = DIAM;
    let (_r_b, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.115);
    let (p2, g) = pose(hh);
    let j = p2.solve();
    let s = j.s;
    let (hs, rhrh, rc, rp) = (j.hs, j.rh, j.rc, j.rp);
    let pel = j.pelvis;
    let mut rng = Rng::new(seed);
    let pcpc = |q: V3| j.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let (mut ops, det) = (vec![], vec![]);
    ops.extend(pose::torso(&j, 1.6, 1.08));
    ops.push(add(Ellipsoid(pp(v(0.0, -1.75, 2.35)), v(3.55, 3.3, 3.05) * s, rp), 1.0 * s)); // big belly
    ops.push(add(Ellipsoid(pcpc(v(0.0, -0.4, 0.4)), v(3.45, 2.5, 2.6) * s, rc), 1.0 * s)); // heavy chest
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&j, sx, 1.12, true));
        ops.extend(pose::leg(&j, sx, 1.2));
        let (b, _dd2) = pose::boot_ops(&j, sx, false, 0.33, g); // ankle creases dropped: the breeches hide them
        ops.extend(b);
    }
    let (hb, hd) = bandit::head_ops(cfg, &j, false, false, 1.12, 0.55, true);
    let p = |q: V3| j.on_head(q);
    let (fo, fd) = face_ops(cfg, &j, &p);
    let (mass, mouth, mous) = beard_ops(cfg, &j, &p);
    let (rh, lh) = (j.hand[-1.0], j.hand[1.0]);
    let t_ax = v(0.04, -0.18, 1.0).unit();
    let t_bk = v(-0.9, 0.05, 0.05);
    let (fb_r, fd_r) = pose::fist(cfg, rh, t_ax, t_bk, s * 1.08);
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.0, -0.25, 1.0), v(0.85, 0.35, -0.25), s * 1.08);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &fo, &fd, &mass, &fb_r, &fb_l], &[]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.4), (his) + V3::splat(1.4));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(rh[2] + 4.5);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    // shirt: rolled sleeves above the elbows; thick bare forearms with hair streaking along them
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (j.sh[sx], j.elbow[sx], j.wrist[sx]);
        let ax_u = (el - sh).unit();
        f.add(Cone(sh + up_c * 0.2, el - ax_u * 1.2, 1.38 * s, 1.2 * s), 0.45); // loose upper sleeve
        let roll = el - ax_u * 1.25;
        f.add(Ring(roll, ax_u.unit(), 1.15 * s, cfg.r_feature(0.44 * s)), 0.18);
        f.add(Ring(roll - ax_u * 0.58, ax_u.unit(), 1.2 * s, cfg.r_feature(0.38 * s)), 0.15);
        pose::sleeve_folds(&mut f, sh, el, 1.32 * s, 2, s, up_c);
        let axf = (wr - el).unit();
        f.add(Ellipsoid(el.lerp(wr, 0.33), v(0.92, 0.92, 1.7) * s, basis(axf, v(0.0, 0.0, 1.0))), 0.35);
        f.add(Sphere(wr + axf.cross(up_c).unit() * sx * 0.45 * s, 0.24 * s), 0.12); // wrist bone
    }
    // waistcoat: grown out of the shirt over the chest, back and belly; open V, armholes, points
    let zt_v = j.neck[2] - 0.5;
    let z_close = pcpc(v(0.0, 0.0, -1.6))[2];
    let z_hem = pp(v(0.0, 0.0, 1.3))[2];
    let neck_c = j.neck;
    let arms = [-1.0, 1.0].into_iter().map(|sx| (j.sh[sx], j.elbow[sx])).collect::<Vec<_>>();
    let vest_region = move |q: V3| {
        let (x, y) = (q[0] - pel[0], q[1] - pel[1]);
        let front = y < -0.4;
        let hem = z_hem - 0.9 * (1.0 - (x.abs() - 1.3).abs() / 1.3).clamp(0.0, 1.0) * f64::from(front); // front points
        let d = hem - q[2]; // no top cut: the waistcoat runs over the shoulders to the neck
        let vw = 1.45 * ((q[2] - z_close) / (zt_v - z_close).max(0.001)).clamp(0.0, 1.0).powf(0.8);
        let d_v = if front { vw - (x - 0.0).abs() } else { -1000.0 }; // the open V at the neck
        let d = d.max(d_v);
        let d = d.max(1.25 * s - ((q[0] - neck_c[0]).powi(2) + (q[1] - neck_c[1]).powi(2)).sqrt()); // neck
        d
    };
    let vest_taper = move |q: V3| {
        let mut w: f64 = 1.0;
        for (c2, e) in arms.iter().copied() {
            let ab = e - c2;
            let tt = (((q[0] - c2[0]) * ab[0] + (q[1] - c2[1]) * ab[1] + (q[2] - c2[2]) * ab[2]) / ab.dot(ab)).clamp(-0.3, 1.0);
            let dd20 =
                ((q[0] - c2[0] - ab[0] * tt).powi(2) + (q[1] - c2[1] - ab[1] * tt).powi(2) + (q[2] - c2[2] - ab[2] * tt).powi(2))
                    .sqrt();
            w = w.min(((dd20 - 1.9 * s) / 0.9).clamp(0.0, 1.0));
        }
        w
    };
    let vlo = v(pel[0] - 6.0, pel[1] - 7.5, z_hem - 1.5);
    let vhi = v(pel[0] + 6.0, pel[1] + 5.0, zt_v + 0.5);
    townsfolk::shell_panel(&mut f, cfg.pick(0.42, 0.55), vest_region, vlo, vhi, 0.05, vest_taper);
    garb::cloth_noise(&mut f, seed, 0.03, 1.2, &[(j.head, 3.2 * hs), (rh, 1.8), (lh, 1.8)]);
    // buttons straining across the belly (on his left front edge), pull creases fanning out between them
    let mut btn: Vec<V3> = Vec::new();
    for t in linspace(0.0, 1.0, 4) {
        let z = z_close - 0.2 - (z_close - 0.2 - (z_hem + 0.6)) * t;
        let q = f.surface_point(v(pel[0] + 0.55, pel[1] - 1.0, z), v(0.0, -1.0, 0.0), 8.0).ok_or("no surface here")?;
        btn.push(q);
    }
    for q in btn.iter().copied() {
        let nq = human::grad(&f, q);
        f.add(Disc(q + nq * 0.1, nq.unit(), cfg.r_feature(0.34).max(0.36), (cfg.pick(0.32, 0.6)) / 2.0, 0.12), 0.05);
        f.add(Sphere(q + nq * 0.2, cfg.r_feature(0.24).max(0.3)), 0.04);
        if !cfg.fdm {
            // strain creases from the button toward the far edge
            let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
            for dz in [-0.25, 0.0, 0.25] {
                let a0 = q - uu * 0.5 + v(0.0, 0.0, dz * 0.6);
                let a1 = q - uu * 1.9 + v(0.0, 0.0, dz * 1.7);
                f.sub(Cone(a0 + nq * 0.03, a1 + nq * 0.03, 0.065, 0.04), 0.03);
            }
        }
    }
    // shirt collar: open neck with a lacing
    let collar = pose::surface_ring(&f, j.neck - up_c * 0.5 * s, up_c, fwd_c, 30, 0.0, 4.0, None);
    for (aa, bb) in collar.iter().copied().zip(collar.iter().copied().cycle().skip(1)) {
        if (bb - aa).len() < 1.4 {
            f.add(Cone(aa, bb, cfg.r_feature(0.28), cfg.r_feature(0.28)), 0.12);
        }
    }
    if !collar.is_empty() {
        let front = collar.iter().copied().max_by(|&a, &b| a.dot(fwd_c).total_cmp(&b.dot(fwd_c))).expect("a point");
        f.sub(Cone(front + fwd_c * 0.15, front + fwd_c * 0.15 - up_c * 2.0, 0.3, 0.12), 0.12);
        if !cfg.fdm {
            // two small shirt buttons down the placket below the open neck
            for z in [1.35, 2.0] {
                let q0 = f
                    .surface_point(front - up_c * z - fwd_c * 1.2 + rc * v(0.22, 0.0, 0.0), fwd_c, 3.5)
                    .ok_or("no surface here")?;
                let nq = human::grad(&f, q0);
                f.add(Disc(q0 + nq * 0.04, nq.unit(), 0.2, 0.18 / 2.0, 0.07), 0.03);
            }
        }
    }
    // waist apron: a sheet hanging straight off the belly to below the knee
    let z_at = pp(v(0.0, 0.0, 1.05))[2]; // apron top (the ties), under the belly
    let belly_front = f.surface_point(v(pel[0], pel[1], z_at + 0.3), v(0.0, -1.0, 0.0), 9.0).ok_or("no surface here")?;
    let y0 = belly_front[1] + 0.25;
    let z_ab = j.knee[1.0][2] - 1.6;
    let t_ap = cfg.pick(0.85, 1.3);
    let cx = pel[0] - 0.1;
    // centre (y) of the sheet at width u and depth dep below the ties: gathered into small pleats at the ties, opening
    // into a few deep, slightly slanting drape folds toward the hem
    let apron_yc = move |u: f64, dep: f64| {
        let ramp = (dep / 4.5).clamp(0.0, 1.0);
        let top = (1.0 - dep / 1.6).clamp(0.0, 1.0);
        let edge = (1.0 - (u.abs() / 3.3).powi(4)).clamp(0.25, 1.0); // the folds die out at the side edges
        let folds = (0.42 * (1.9 * u + 0.5 + 0.1 * dep).sin() + 0.2 * (3.3 * u + 2.1 - 0.08 * dep).sin()) * ramp.powf(1.2) * edge;
        y0 + 0.08 * u * u + 0.04 * dep + folds + 0.08 * (6.5 * u).sin() * top * edge
    };
    let apron = {
        let cfg = *cfg;
        move |pt: V3| {
            let u = pt[0] - cx;
            let dep = (z_at - pt[2]).max(0.0);
            let yc = apron_yc(u, dep);
            let e: f64 = 0.02;
            let gu = (apron_yc(u + e, dep) - yc) / e;
            let gz = (apron_yc(u, dep + e) - yc) / e;
            let lip = (1.0 + gu * gu + gz * gz).sqrt(); // keep the distance (near) Lipschitz across the folds
            let d_sheet = ((pt[1] - yc).abs() - 0.5 * t_ap * lip) / lip; // constant thickness across the folds
            let w = 3.0 + 0.1 * dep;
            let d_side = u.abs() - w;
            let zb = z_ab + 0.22 * (1.9 * u + 0.5).sin() + 0.1 * (3.3 * u + 2.1).sin(); // hem rises over each fold
            let d_z = (pt[2] - z_at).max(zb - pt[2]);
            let rr = 0.3 * t_ap;
            let q0 = d_side.max(d_z) + rr;
            let q1 = d_sheet + rr;
            let d = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - rr;
            let bead = (((pt[1] - yc).powi(2) + (pt[2] - zb - 0.32).powi(2)).sqrt() - cfg.pick(0.42, 0.62)) / lip; // rolled hem
            d.min(bead.max(d_side))
        }
    };
    let alo = v(cx - 5.5, y0 - 3.0, z_ab - 1.2);
    let ahi = v(cx + 5.5, y0 + 3.0, z_at + 0.6);
    f.add(Func(apron, alo, ahi), 0.15);
    // waist ties round the waist over the apron top, bow at the back with two tails
    let wc = v(pel[0], pel[1] - 0.6, z_at + 0.15);
    let ties = pose::surface_ring(&f, wc, v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0), 44, 0.05, 8.0, None);
    pose::add_strap(&mut f, &ties, wc, cfg.fdm_min(0.65, 1.15), cfg.fdm_min(0.5, 0.9), true, 0.08, 2.5);
    if !ties.is_empty() {
        let back = ties.iter().copied().max_by(|&a, &b| a[1].total_cmp(&b[1])).expect("a point");
        let nb = human::grad(&f, back);
        for sg in [-1.0, 1.0] {
            // bow loops
            let lc = back + nb * 0.35 + v(sg * 0.8, 0.0, 0.1);
            f.add(Ring(lc, (nb + v(sg * 0.2, 0.0, 0.0)).unit(), 0.55, cfg.r_feature(0.3)), 0.06);
        }
        f.add(Ellipsoid(back + nb * 0.35, v(0.42, 0.32, 0.38), M3::ID), 0.06); // knot
        for (sg, ln) in [(-1.0, 4.0), (1.0, 3.2)] {
            // tails
            let mut pts = vec![back + nb * 0.35];
            for dz in linspace(0.7, ln, 5) {
                let o = v(back[0] + sg * 0.3 * dz / ln, pel[1], back[2] - dz);
                let q2 = f.surface_point(o, v(sg * 0.15, 1.0, 0.0), 8.0).ok_or("no surface here")?;
                pts.push(q2);
            }
            if pts.len() > 1 {
                townsfolk::band_panel(&mut f, &pts, cfg.fdm_min(0.7, 1.1), cfg.pick(0.45, 0.8), 0.05);
            }
        }
        // keys on the right hip, hanging from the ties
        let side = ties.iter().copied().min_by(|&a, &b| a[0].total_cmp(&b[0])).expect("a point");
        let ns = human::grad(&f, side);
        let kr = side + ns * 0.55 - v(0.0, 0.0, 0.75);
        f.add(Ring(kr, v(0.15, 1.0, 0.0).unit(), 0.62, cfg.r_feature(0.15)), 0.05);
        for (j2, (dx, ln, ang)) in [(-0.25, 2.0, -0.25), (0.05, 2.3, 0.0), (0.3, 1.8, 0.3)].into_iter().enumerate() {
            let top = kr - v(0.0, 0.0, 0.55) + v(dx, 0.0, 0.0) + ns * 0.1 * j2 as f64;
            let dirk = v(ang, 0.0, -1.0).unit();
            let e = top + dirk * (0.55 + ln);
            f.add(Ring(top + dirk * 0.25, v(0.15, 1.0, 0.0).unit(), 0.32, cfg.r_feature(0.13)), 0.04); // bow
            f.add(Cone(top + dirk * 0.5, e, cfg.r_feature(0.17), cfg.r_feature(0.17)), 0.04); // shaft
            f.add(Cuboid(e - dirk * 0.25 + ns * 0.18, v(0.12, 0.22, 0.2), 0.04, basis(dirk, ns)), 0.03); // bit
        }
    }
    // apron pocket with a wooden spoon in it; soft fold grooves
    let pc = v(cx + 1.4, y0 - 0.2, z_at - 2.3);
    let mut q = f.surface_point(pc + v(0.0, 2.0, 0.0), v(0.0, -1.0, 0.0), 5.0).ok_or("no surface here")?;
    let nq = human::grad(&f, q);
    let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
    let mq = M3([uu, nq.cross(uu), nq]);
    f.add(Cuboid(q + nq * 0.02, v(1.05, 0.95, cfg.fdm_min(0.16, 0.55)), 0.12, mq), 0.04);
    if !cfg.fdm {
        f.sub(Cuboid(q + nq * 0.2 + nq.cross(uu) * 0.68, v(0.95, 0.05, 0.08), 0.02, mq), 0.02); // hem stitch
    }
    let sp0 = q + nq * 0.35 + uu * 0.35 + v(0.0, 0.0, 0.2);
    let sp1 = sp0 + v(0.35, -0.05, 2.0);
    f.add(Cone(sp0, sp1, cfg.r_haft(0.3), cfg.r_haft(0.3)), 0.05); // spoon handle
    f.add(Ellipsoid(sp0 - v(0.0, 0.0, 0.2), v(0.55, 0.32, 0.65), M3::ID), 0.06); // bowl in the pocket
    // breeches: folds behind and over the knee
    for sx in [-1.0, 1.0] {
        let (kn, _hp, an) = (j.knee[sx], j.hip[sx], j.ankle[sx]);
        let ax = (an - kn).unit();
        let cuff = kn + ax * 0.75 * s; // breeches end below the knee in a buttoned cuff over the stockings
        f.add(Ring(cuff, ax.unit(), 1.08 * s * 1.2, cfg.r_feature(0.32 * s)), 0.1);
        q = f.surface_point(cuff, rp * v(sx * 1.0, -0.25, 0.0), 3.0).ok_or("no surface here")?;
        f.add(Sphere(q, cfg.r_feature(0.26)), 0.03);
    }
    // towel over the left shoulder
    let mut rays: Vec<(V3, V3)> = Vec::new();
    for z in linspace(-3.0, 1.4, 7) {
        rays.push((pcpc(v(2.35, 0.2, z)), fwd_c + up_c * 0.05));
    }
    for a in linspace(0.15, PI - 0.15, 7) {
        rays.push((pcpc(v(2.45, 0.35, 1.6)), (fwd_c * a.cos() + up_c * a.sin()).unit()));
    }
    for z in linspace(1.4, -2.8, 6) {
        rays.push((pcpc(v(2.35, 0.35, z)), -fwd_c + up_c * 0.05));
    }
    let tpts = townsfolk::surface_path(&f, &rays, 7.0, 0.0);
    let (tw, tt) = (2.4, cfg.pick(0.75, 1.0));
    if tpts.len() > 3 {
        towel(cfg, &mut f, &tpts, tw, tt);
    }
    // head, beard, fringe
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&fo);
    f.apply_each(&fd);
    f.apply_each(&mass);
    // groomed beard: locks combed down from the cheeks and chin, of uneven width and length, curving in
    // to a rounded end; fine strand grooves run along each lock (resin)
    let mut brng = Rng::new(seed + 6);
    let mut locks: Vec<(Vec<V3>, Vec<V3>, Vec<f64>)> = Vec::new();
    for (j2, mut a0) in linspace(-1.25, 1.25, 11).enumerate() {
        a0 += brng.uniform(-0.05, 0.05);
        let zend = -3.7 + 0.5 * a0.abs().powi(2) + brng.uniform(-0.2, 0.2);
        let (mut pts, mut dirs) = (vec![], vec![]);
        for (i, zz) in linspace(-1.95, zend, 6).enumerate() {
            let t = i as f64 / 5.0;
            let a = a0 * (1.0 - 0.32 * t) + 0.07 * (2.4 * t + 1.7 * j2 as f64).sin();
            let d_loc = v(a.sin() * 1.2, -a.cos(), 0.0);
            let sp = f.surface_point(p(v(0.0, -0.7, zz)), rhrh * d_loc, 4.5).ok_or("no surface here")?;
            pts.push(sp - (rhrh * d_loc).unit() * (if i == 0 { 0.55 } else { 0.2 })); // the first point tucked under the moustache
            dirs.push((rhrh * d_loc).unit());
        }
        if pts.len() > 2 {
            let r0 = brng.uniform(0.4, 0.52);
            let rr = (0..pts.len())
                .map(|i| ((r0 - 0.22 * (i as f64 / (pts.len() as f64 - 1.0)).powf(1.5)) * hs).max(cfg.pick(0.3, 0.5)))
                .collect::<Vec<_>>();
            biped::tube(&mut f, &pts, &rr, cfg.pick(0.22, 0.26), false);
            locks.push((pts, dirs, rr));
        }
    }
    f.apply_each(&mouth);
    f.apply_each(&mous);
    fringe(cfg, &mut f, &j, &p, &mut rng)?;
    // forearm hair, then the hands and the tankard
    if !cfg.fdm {
        for sx in [-1.0, 1.0] {
            let (el, wr) = (j.elbow[sx], j.wrist[sx]);
            townsfolk::streak_texture(
                &mut f,
                el,
                wr,
                1.35 * s,
                0.05,
                (seed as f64 + 10.0 + sx) as u64,
                0.2,
                0.2,
                (0.2, 0.85),
                0.2,
            );
        }
    }
    let top = tankard(cfg, &mut f, rh, t_ax, t_bk, seed + 2);
    st.tankard_top = top[2] - hh;
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    base_props(cfg, &mut f, hh);
    f.map(|w, d| d.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    st.crown = j.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", st.crown), ("tankard_top", st.tankard_top)])
}
