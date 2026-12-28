//! Gnome Bard (#28), Small, 25 mm base: a cheerful gnome bard playing a lute, the weight on the right
//! leg, the left heel raised with only the ball of the pointed shoe on the ground, hips cocked, the
//! shoulders leaning back a little and the head tilted, grinning.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, V3, basis, linspace, v};
use crate::kits::common::reorder;
use crate::kits::folk::Union;
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::prims::Skirt;
use crate::kits::{bandit, biped, garb, pose};
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere, add, bounds, ops_bounds, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 19.0;
const RAISE: f64 = 0.95;
fn pose(hh: f64) -> (Pose, f64) {
    let s = 0.68;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.5,
        torso_mul: 0.85,
        leg_mul: 0.95,
        arm_mul: 0.92,
        span_mul: 1.05,
        pelvis: v(0.0, 0.3, 0.0),
        pelvis_rot: v(0.0, -5.0, 8.0),
        chest_rot: v(-6.0, 4.0, -12.0),
        head_rot: v(-8.0, 9.0, 10.0),
        ankle: Sides(v(-1.5, 0.5, za), v(2.0, -1.3, za + RAISE)),
        toe: Sides(v(-0.35, -0.94, 0.0), v(0.45, -0.9, 0.0)),
        knee_pole: Sides(v(-0.15, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-1.0, -3.0, hh + 7.0), v(3.0, -3.0, hh + 9.0)),
        elbow_pole: Sides(v(-0.8, 0.5, -0.5), v(0.6, 0.4, -0.7)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.3, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Long pointed shoe whose toe curls up. pitch (rad) tips the foot forward about the ball (heel up).
pub fn shoe_ops(cfg: &Cfg, an: V3, fwd: V3, _ground: f64, sf: f64, pitch: f64) -> (Vec<Op>, Vec<Op>, V3) {
    let f = v(fwd[0], fwd[1], 0.0).unit();
    let z = v(0.0, 0.0, 1.0);
    let f3 = (f * pitch.cos() - z * pitch.sin()).unit();
    let u3 = (z * pitch.cos() + f * pitch.sin()).unit();
    let sd = f3.cross(u3);
    let mm = M3([sd, f3, u3]);
    let heel = an - u3 * 0.55 * sf - f3 * 0.15 * sf;
    // hose into the shoe
    let body = vec![
        add(Cone(an + u3 * 0.9 * sf, an, 0.62 * sf, 0.66 * sf), 0.2),
        add(Ellipsoid(heel + f3 * 0.95 * sf, v(0.72, 1.55, 0.56) * sf, mm), 0.3),
        add(Ellipsoid(heel, v(0.66, 0.7, 0.62) * sf, mm), 0.25),
    ];
    let tb = heel + f3 * 2.2 * sf - u3 * 0.08 * sf;
    let pts = vec![
        tb,
        tb + f3 * 0.75 * sf + u3 * 0.02 * sf,
        tb + f3 * 1.35 * sf + u3 * 0.25 * sf,
        tb + f3 * 1.7 * sf + u3 * 0.62 * sf,
        tb + f3 * 1.75 * sf + u3 * 0.98 * sf,
    ];
    let rr = vec![0.55 * sf, 0.42 * sf, cfg.r_feature(0.3 * sf), cfg.r_feature(0.22 * sf), cfg.r_feature(0.16)];
    let mut det = (0..pts.len() - 1).map(|i| add(Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.12)).collect::<Vec<_>>();
    det.push(add(Sphere(pts[pts.len() - 1], cfg.r_feature(0.2)), 0.05));
    det.push(add(Ring(an + u3 * 0.25 * sf, u3.unit(), 0.66 * sf, cfg.r_feature(0.16)), 0.06)); // shoe top edge
    // sole line
    det.push(sub(Cone(heel - u3 * 0.38 * sf + f3 * 2.3 * sf, heel - u3 * 0.38 * sf - f3 * 0.5 * sf, 0.06, 0.06), 0.03));
    (body, det, pts[pts.len() - 1])
}

/// The lute: soundboard center c; m: width, soundboard normal, long axis toward the neck.
struct Lute {
    c: V3,
    w: V3,
    nl: V3,
    a: V3,
    m: M3,
}

impl Lute {
    const NECK: f64 = 4.5;
    /// Height of the fingerboard above the soundboard.
    const BOARD: f64 = 0.22;

    fn new(c: V3, a: V3, nl: V3) -> Lute {
        let nl = (nl - a * nl.dot(a)).unit();
        let w = nl.cross(a);
        Lute { c, w, nl, a, m: M3([w, nl, a]) }
    }
    fn p(&self, x: f64, y: f64, z: f64) -> V3 {
        self.c + self.m * v(x, y, z)
    }
    /// Point t along the neck, y off the soundboard, x across.
    fn neck(&self, t: f64, y: f64, x: f64) -> V3 {
        self.p(x, y, 3.0 + t)
    }
    fn body(&self) -> impl Prim + 'static {
        let low = Ellipsoid(self.p(0.0, 0.0, -0.4), v(2.55, 1.7, 2.7), self.m);
        let high = Ellipsoid(self.p(0.0, 0.0, 1.5), v(1.6, 1.2, 1.75), self.m);
        Inter(Union(vec![Box::new(low), Box::new(high)], 0.7), Plane(self.c, self.nl), 0.05)
    }
}

fn build_lute(cfg: &Cfg, f: &mut Field, ll: &Lute) {
    let (w, nl, a) = (ll.w, ll.nl, ll.a);
    f.add(ll.body(), 0.0);
    // ribs on the bowl's back (resin only)
    if !cfg.fdm {
        for xx in [-1.5, -0.75, 0.0, 0.75, 1.5] {
            let mut pts = Vec::new();
            for zz in linspace(-2.7, 2.7, 9) {
                let o = ll.p(xx * 0.9, 0.2, zz);
                if let Some(q) = f.surface_point(o, -nl, 3.0) {
                    pts.push(q);
                }
            }
            for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(p0, p1, 0.05, 0.05), 0.02);
            }
        }
    }
    // neck and fingerboard
    let nt = cfg.fdm_min(0.7, 1.0);
    f.add(Cuboid(ll.neck(Lute::NECK / 2.0, -nt / 2.0 + 0.05, 0.0), v(0.5, nt / 2.0, Lute::NECK / 2.0 + 0.3), 0.15, ll.m), 0.15);
    f.add(
        Cuboid(
            ll.neck(Lute::NECK / 2.0 - 0.6, Lute::BOARD / 2.0, 0.0),
            v(0.52, Lute::BOARD / 2.0 + 0.06, Lute::NECK / 2.0 + 0.6),
            0.06,
            ll.m,
        ),
        0.04,
    );
    if !cfg.fdm {
        for t in [0.9, 1.6, 2.2, 2.7, 3.15] {
            // frets
            f.sub(Cone(ll.neck(t, Lute::BOARD + 0.06, -0.55), ll.neck(t, Lute::BOARD + 0.06, 0.55), 0.05, 0.05), 0.02);
        }
    }
    // pegbox bent sharply back, three pegs on each side
    let top = ll.neck(Lute::NECK, 0.0, 0.0);
    let ang = 68.0_f64.to_radians();
    let pb = (a * ang.cos() - nl * ang.sin()).unit();
    let pn = pb.cross(w);
    let mp = M3([w, pn, pb]);
    let pt = cfg.fdm_min(0.62, 1.0);
    f.add(Cuboid(top + pb * 1.0 - nl * 0.2, v(0.45, pt / 2.0, 1.1), 0.15, mp), 0.12);
    f.add(Cone(top - a * 0.1 + nl * 0.1, top + a * 0.05 + nl * 0.1, 0.22, 0.22), 0.05); // nut
    for j in 0..3 {
        let q = top + pb * (0.45 + 0.55 * j as f64) - nl * 0.2;
        for sg in [-1.0, 1.0] {
            let e = q + w * sg * 0.95;
            f.add(Cone(q, e, cfg.r_feature(0.17), cfg.r_feature(0.15)), 0.04);
            f.add(Ellipsoid(e + w * sg * 0.12, v(0.18, cfg.pick(0.34, 0.5), 0.34), mp), 0.04); // peg head
        }
    }
    // sound hole and rosette, bridge
    let hole = ll.p(0.0, 0.0, 0.9);
    f.sub(Cone(hole + nl * 0.5, hole - nl * cfg.pick(0.45, 0.25), 0.72, 0.72), 0.05);
    f.add(Ring(hole + nl * 0.02, nl.unit(), 0.98, cfg.pick(0.09, 0.14)), 0.03);
    if !cfg.fdm {
        for k in 0..10 {
            // rosette beads
            let th = 2.0 * PI * k as f64 / 10.0;
            f.add(Sphere(hole + (w * th.cos() + a * th.sin()) * 1.16, 0.08), 0.02);
        }
    }
    let br = ll.p(0.0, 0.15, -1.8);
    f.add(Cuboid(br, v(0.85, 0.16, 0.18), 0.08, ll.m), 0.04);
    f.add(Cuboid(ll.p(0.0, 0.06, -1.9), v(0.95, 0.07, 0.4), 0.05, ll.m), 0.03); // bridge plate
    // strings: four 0.3 mm ridges from the bridge to the nut
    let rs = cfg.pick(0.15, 0.3);
    let sink = cfg.pick(0.0, 0.18);
    for x in [-0.33, -0.11, 0.11, 0.33] {
        let p0 = br + w * x + nl * (0.2 - sink);
        let p1 = ll.neck(-0.2, Lute::BOARD + 0.12 - sink, x * 0.75);
        let p2 = ll.neck(Lute::NECK - 0.05, Lute::BOARD + 0.12 - sink, x * 0.65);
        f.add(Cone(p0, p1, rs, rs), 0.02);
        f.add(Cone(p1, p2, rs, rs), 0.02);
        f.add(Cone(p2, top + pb * 0.4 - nl * 0.05 + w * x * 0.6, rs, rs), 0.02);
    }
}

/// Left hand round the neck at t: palm behind the neck, thumb up its back, fingers curling over the
/// lower edge onto the strings.
fn fret_hand(cfg: &Cfg, f: &mut Field, ll: &Lute, t: f64, s: f64) {
    let (w, nl, a) = (ll.w, ll.nl, ll.a);
    let dn = if (-w)[2] < 0.0 { -w } else { w }; // the edge of the neck that faces the ground
    let c = ll.neck(t, -0.55, 0.0) + dn * 0.55;
    let mm = M3([a, nl, dn]);
    f.add(Ellipsoid(c - nl * 0.15 + dn * 0.25, v(0.75, 0.42, 0.62) * s / 0.68 * 0.68, mm), 0.15);
    let mut tips = Vec::new();
    for i in 0..4 {
        let along = -0.62 + 0.42 * i as f64;
        let b0 = c + a * along * 0.9 + dn * 0.35;
        let b1 = ll.neck(t + along, Lute::BOARD * 0.5, 0.0) + dn * 0.78;
        let b2 = ll.neck(t + along + 0.05, Lute::BOARD + 0.28, 0.0) + dn * (0.32 - 0.04 * i as f64);
        biped::tube(f, &[b0, b1, b2], &[cfg.r_feature(0.24), cfg.r_feature(0.22), cfg.r_feature(0.2)], 0.08, false);
        f.add(Sphere(b2, cfg.r_feature(0.2)), 0.04);
        tips.push(b2);
    }
    let th = vec![c - a * 0.55 - dn * 0.2, ll.neck(t - 0.35, -0.75, 0.0) - dn * 0.35, ll.neck(t + 0.2, -0.65, 0.0) - dn * 0.55];
    // thumb up the back of the neck
    biped::tube(f, &th, &[cfg.r_feature(0.3), cfg.r_feature(0.26), cfg.r_feature(0.23)], 0.1, false);
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 28;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.075, 0.085));
    let (mut p, g) = pose(hh);
    let jt = p.solve();
    let (s, hs) = (jt.s, jt.hs);
    let (rp, rc, rh) = (jt.rp, jt.rc, jt.rh);
    let pel = jt.pelvis;
    let _rng = Rng::new(seed);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| pel + rp * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // the lute: body at the right hip in front of the belly, neck rising to the left
    let a_l = (rc * v(0.92, -0.12, 0.62)).unit();
    let n_l = (rc * v(0.12, -1.0, 0.1)).unit();
    let ll = Lute::new(pp(v(-1.8, -4.5, 1.9)), a_l, n_l);
    let t_fret = 2.45;
    let lhand_c = ll.neck(t_fret, -0.55, 0.0) + (if (-ll.w)[2] < 0.0 { -ll.w } else { ll.w }) * 0.55;
    let hole = ll.p(0.0, 0.0, 0.9);
    let r_c = hole + ll.nl * 0.6 - ll.a * 0.15 + ll.w * 0.0;
    p.hand = Sides(r_c, lhand_c - ll.nl * 0.35);
    let jt = p.solve();
    let mut ops: Vec<Op> = Vec::new();
    ops.extend(pose::torso(&jt, 0.5, 1.02));
    ops.extend(bandit::torso_extra_ops(&jt));
    let sf = s * 1.15;
    let mut shoes = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(bandit::arm_ops(&jt, sx, 0.95, false));
        ops.extend(bandit::leg_ops(&jt, sx, 0.9));
        let pitch = if sx == 1.0 { RAISE.atan2(1.9 * sf) } else { 0.0 };
        let (b, d, _tip) = shoe_ops(cfg, jt.ankle[sx], jt.toe[sx], g, sf, pitch);
        ops.extend(b);
        shoes.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 1.05, 0.0, false);
    let ppp = |q: V3| jt.on_head(q);
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, rh);
    // big round nose
    let mut face =
        vec![add(Sphere(ppp(v(0.0, -2.62, -0.62)), 0.62 * hs), 0.2), add(ee(v(0.0, -2.3, -0.1), v(0.36, 0.4, 0.5)), 0.2)];
    for sx in [-1.0, 1.0] {
        face.push(add(Sphere(ppp(v(sx * 0.38, -2.5, -0.92)), 0.3 * hs), 0.1)); // nostril wings
        face.push(add(ee(v(sx * 1.1, -1.78, -0.68), v(0.7, 0.55, 0.6)), 0.25)); // round rosy cheeks
        // raised, arched brows
        face.push(add(
            Cone(
                ppp(v(sx * 0.25, -2.2, 0.62)),
                ppp(v(sx * 0.65, -2.17, 0.9)),
                cfg.r_feature(0.13 * hs),
                cfg.r_feature(0.12 * hs),
            ),
            0.06,
        ));
        face.push(add(
            Cone(
                ppp(v(sx * 0.65, -2.17, 0.9)),
                ppp(v(sx * 1.08, -1.95, 0.72)),
                cfg.r_feature(0.12 * hs),
                cfg.r_feature(0.1 * hs),
            ),
            0.06,
        ));
        // laugh lines at the eyes
        face.push(sub(Cone(ppp(v(sx * 0.98, -2.0, -0.12)), ppp(v(sx * 1.25, -1.8, 0.05)), 0.06 * hs, 0.06 * hs), 0.03));
        let root = ppp(v(sx * 1.95, 0.2, -0.3)); // small pointed ears
        let tip = root + rh * v(sx * 0.95, 0.55, 0.55) * hs;
        let nr = (rh * v(sx * 0.4, -1.0, 0.1)).unit();
        face.push(add(
            Ellipsoid(root + (tip - root) * 0.4, v(0.5 * hs, cfg.pick(0.34, 0.5), 0.72 * hs), basis(tip - root, nr)),
            0.12,
        ));
        face.push(add(Cone(root + (tip - root) * 0.5, tip, cfg.r_feature(0.3), cfg.r_feature(0.2)), 0.1));
    }
    let mut beard =
        vec![add(ee(v(0.0, -1.25, -1.85), v(1.6, 0.95, 1.0)), 0.35), add(ee(v(0.0, -1.75, -2.35), v(0.95, 0.6, 0.62)), 0.3)];
    for sx in [-1.0, 1.0] {
        // curled moustache, ends turned up
        beard.push(add(
            Cone(
                ppp(v(sx * 0.15, -2.55, -1.2)),
                ppp(v(sx * 0.85, -2.3, -1.35)),
                cfg.r_feature(0.24 * hs),
                cfg.r_feature(0.18 * hs),
            ),
            0.08,
        ));
        beard.push(add(
            Cone(
                ppp(v(sx * 0.85, -2.3, -1.35)),
                ppp(v(sx * 1.15, -2.05, -1.0)),
                cfg.r_feature(0.18 * hs),
                cfg.r_feature(0.13 * hs),
            ),
            0.06,
        ));
    }
    let smile = linspace(-0.8, 0.8, 9)
        .map(|x| ppp(v(x, -2.3 - 0.18 * (1.0 - (x / 0.8).powi(2)), -1.72 + 0.32 * (x / 0.8).powi(2))))
        .collect::<Vec<_>>();
    // doublet skirt, cape
    let waist = pp(v(0.0, 0.0, 1.6));
    let skirt = Skirt {
        flare: 0.45,
        open: (0.12, 0.3),
        folds: (0.12, 10.0),
        hem_amp: 0.1,
        vent: cfg.pick(0.12, 0.0),
        yaw: -8.0,
        ..Skirt::new(v(pel[0], pel[1] - 0.1, 0.0), 3.2 * s, 2.7 * s, waist[2] + 0.15, pel[2] - 1.6 * s, cfg.pick(0.7, 1.3))
    };
    let z_sh = jt.chest[2] + 2.05 * s;
    let cape = Skirt {
        flare: 0.35,
        open: (1.25, 1.5),
        folds: (0.16, 11.0),
        hem_amp: 0.15,
        vent: 0.0,
        yaw: -12.0,
        ..Skirt::new(v(jt.chest[0], jt.chest[1] + 0.4, 0.0), 4.3 * s, 2.9 * s, z_sh, jt.chest[2] - 1.6 * s, cfg.pick(0.75, 1.3))
    };
    let (mut lo, mut hi) = {
        let (lo, hi) = bounds([
            ops_bounds(&ops),
            ops_bounds(&hb),
            ops_bounds(&hd),
            ops_bounds(&face),
            ops_bounds(&beard),
            skirt.bbox(),
            cape.bbox(),
            ll.body().bbox(),
        ]);
        {
            let (lo, hi) = (lo - V3::splat(1.6), hi + V3::splat(1.6));
            (lo.min(v(-r_top, -r_top, f64::MAX)), hi.max(v(r_top, r_top, f64::MIN)))
        }
    };
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(jt.crown[2] + 4.5);
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.apply_each(&shoes);
    f.add(skirt, 0.2);
    // puffed, slashed upper sleeves; fitted forearms with turned cuffs
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx]);
        let ua = (el - sh).unit();
        let mu = basis(ua, up_c);
        let c = sh + (el - sh) * 0.45;
        f.add(Ellipsoid(c, v(1.32, 1.32, 1.65) * s, M3([mu.0[0], mu.0[1], ua])), 0.25);
        // band gathering the puff above the elbow
        f.add(Ring(sh + (el - sh) * 0.86, ua.unit(), 0.95 * s, cfg.r_feature(0.16)), 0.08);
        for j in 0..6 {
            let th = 2.0 * PI * j as f64 / 6.0 + 0.3;
            let rad = mu.0[0] * th.cos() + mu.0[1] * th.sin();
            let q0 = f.surface_point(c - ua * 0.9 * s, rad, 3.0);
            let q1 = f.surface_point(c + ua * 0.9 * s, rad, 3.0);
            let (Some(q0), Some(q1)) = (q0, q1) else { continue };
            if !cfg.fdm {
                f.sub(Cone(q0, q1, 0.12, 0.12), 0.05); // slash
            }
            // shirt puffing through the slash
            f.add(
                Ellipsoid(
                    q0 + (q1 - q0) * 0.5 - rad * 0.05,
                    v(0.28, 0.28, 0.75).zip(v(1.0, 1.0, s / 0.68), |a, b| a * b),
                    basis(q1 - q0, rad),
                ),
                0.06,
            );
        }
        let af = (wr - el).unit();
        f.add(Cone(wr - af * 0.75 * s, wr - af * 0.05, 0.72 * s, 0.86 * s), 0.05); // turned cuff
        f.add(Ring(wr - af * 0.05, af.unit(), 0.84 * s, cfg.r_feature(0.14)), 0.04);
    }
    garb::cloth_noise(&mut f, seed, 0.03, 1.0, &[(jt.head, 3.2 * hs), (ll.c, 4.0)]);
    // detail pass: the doublet. A raised placket down the front (the buttons sit on it), quilted
    // panes either side of it (seams running down the chest and belly, resin), a padded roll ("wing")
    // round each armhole, and a peascod point dipping over the belt at the front
    let pl = linspace(-1.9, 2.1, 11).map(|zz| f.surface_point(pc(v(0.0, 0.0, zz)), fwd_c, 6.0)).collect::<Vec<_>>();
    let pl = pl.into_iter().flatten().collect::<Vec<_>>();
    for (aa, bb) in pl.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(aa, bb, cfg.pick(0.34, 0.5), cfg.pick(0.34, 0.5)), 0.12); // placket
    }
    if !cfg.fdm {
        for xx in [-2.0, -1.1, 1.1, 2.0] {
            let d0 = (fwd_c + rc * v(xx * 0.22, 0.0, 0.0)).unit();
            let sm = linspace(-1.7, 1.9, 9).map(|zz| f.surface_point(pc(v(xx * 0.45, 0.0, zz)), d0, 6.0)).collect::<Vec<_>>();
            let sm = sm.into_iter().flatten().collect::<Vec<_>>();
            for (aa, bb) in sm.windows(2).map(|w| (w[0], w[1])) {
                f.sub(Cone(aa, bb, 0.11, 0.11), 0.06); // quilting seam
            }
        }
    }
    for sx in [-1.0, 1.0] {
        let (shh, ell) = (jt.sh[sx], jt.elbow[sx]);
        f.add(Ring(shh + (ell - shh) * 0.08 + up_c * 0.15 * s, (ell - shh).unit(), 1.2 * s, cfg.pick(0.32, 0.5)), 0.15); // wing
    }
    if let Some(qp) = f.surface_point(pp(v(0.0, 0.0, 1.3)), rp * v(0.0, -1.0, 0.0), 6.0) {
        f.add(Ellipsoid(qp - fwd_c * 0.1 - up_c * 0.2, v(0.9, 0.45, 0.8) * s, rc), 0.3); // peascod point
    }
    // buttons down the doublet front, belt with buckle
    for zz in linspace(-1.4, 1.6, 5) {
        if let Some(q) = f.surface_point(pc(v(0.0, 0.0, zz)), fwd_c, 6.0) {
            f.add(Sphere(q + f.normal(q) * 0.06, cfg.r_feature(0.3)), 0.03);
        }
    }
    let belt = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 40, 0.05, 12.0, None);
    pose::add_strap(&mut f, &belt, waist, cfg.pick(0.62, 1.05), cfg.fdm_min(0.3, 1.0), true, 0.08, 2.5);
    let fp = rp * v(0.0, -1.0, 0.0);
    if let Some(front) = belt.iter().copied().max_by(|a, b| a.dot(fp).total_cmp(&b.dot(fp))) {
        let mb = reorder(basis(fp, rp * UP), [0, 2, 1]);
        f.add(Cuboid(front + fp * 0.2, v(0.42, cfg.fdm_min(0.18, 0.5), 0.42), 0.1, mb), 0.05);
        if !cfg.fdm {
            f.sub(Cuboid(front + fp * 0.36, v(0.24, 0.15, 0.22), 0.05, mb), 0.03);
        }
    }
    // cape and clasps
    f.add(cape, 0.25);
    let col =
        linspace(-1.9, 1.9, 17).map(|a| pc(v(a.sin() * 4.1, 0.45 + a.cos() * 2.3, 2.35 - 0.12 * a.abs()))).collect::<Vec<_>>();
    for (aa, bb) in col.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(aa, bb, 0.72 * s, 0.72 * s), 0.3);
    }
    for e in [col[0], col[col.len() - 1]] {
        if let Some(q) = f.surface_point(e - fwd_c * 1.2, fwd_c + up_c * 0.6, 3.0) {
            let nq = f.normal(q);
            f.add(Sphere(q + nq * 0.15, cfg.r_feature(0.32)), 0.04);
        }
    }
    // head, face, beard
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&beard);
    for (aa, bb) in smile.windows(2).map(|w| (w[0], w[1])) {
        f.sub(Cone(aa, bb, 0.08 * hs, 0.08 * hs), 0.04);
    }
    if !cfg.fdm {
        // beard strands
        for i in 0..9 {
            let x = -1.2 + 0.3 * i as f64;
            let o = ppp(v(x, -1.0, -1.7));
            let d0 = (rh * v(x * 0.25, -1.0, -0.6)).unit();
            let q0 = f.surface_point(o, d0, 3.0);
            let q1 = f.surface_point(ppp(v(x * 0.75, -1.2, -2.6)), d0, 3.0);
            if let (Some(q0), Some(q1)) = (q0, q1) {
                f.sub(Cone(q0, q1, 0.06, 0.06), 0.03);
            }
        }
    }
    // floppy cap: band round the brow, crown slumped to the right, feather on the left
    let band_c = ppp(v(0.0, 0.15, 0.95));
    let band_n = (rh * v(0.05, 0.12, 1.0)).unit();
    let band_pts = pose::surface_ring(&f, band_c, band_n, rh * v(0.0, -1.0, 0.0), 36, 0.0, 12.0, None);
    pose::add_strap(&mut f, &band_pts, band_c, 0.85 * hs, cfg.fdm_min(0.45, 1.0), true, 0.12, 2.5);
    f.add(
        Ellipsoid(
            ppp(v(-0.35, 0.35, 1.75)),
            v(2.3, 2.35, 1.2) * hs,
            rh * M3([v(0.25_f64.cos(), 0.0, -0.25_f64.sin()), v(0.0, 1.0, 0.0), v(0.25_f64.sin(), 0.0, 0.25_f64.cos())]),
        ),
        0.25,
    );
    f.add(Ellipsoid(ppp(v(-1.7, 0.6, 1.55)), v(1.1, 1.3, 0.75) * hs, rh), 0.35); // slumped side
    // feather: quill from the band on the left, rising back, the tip curling down
    let fq = ppp(v(1.95, 0.4, 1.15));
    let (mut fpts, mut fw) = (Vec::new(), Vec::new());
    for t in linspace(0.0, 1.0, 12) {
        let ang = (25.0 + 150.0 * t.powf(1.4)).to_radians();
        let rr = 2.6 + 1.2 * t;
        fpts.push(fq + rh * (v(0.35 * t, -0.5 + rr * (1.0 - ang.cos()) * 0.75, rr * ang.sin() * 0.9) * hs * 0.8));
        fw.push((0.92 * (PI * (0.12 + t * 0.95).min(1.0)).sin()).max(0.2));
    }
    let side_h = rh * v(1.0, 0.0, 0.0);
    let ft = cfg.pick(0.74, 1.3);
    for j in 0..fpts.len() - 1 {
        let (aa, bb) = (fpts[j], fpts[j + 1]);
        let tg = (bb - aa).unit();
        let nrm = (side_h - tg * side_h.dot(tg)).unit();
        let mm = basis(tg, nrm); // columns: width (in the vane plane), thickness (normal), length
        let lg = (bb - aa).len();
        if cfg.fdm {
            // flat vane of constant thickness out to its rounded edge
            f.add(Cuboid(aa + (bb - aa) * 0.5, v((fw[j] * hs * 0.75).max(0.62), ft / 2.0, lg / 2.0 + 0.15), 0.45 * ft, mm), 0.15);
        } else {
            f.add(Ellipsoid(aa + (bb - aa) * 0.5, v(fw[j] * hs * 0.85, ft / 2.0, lg * 0.75 + 0.15), mm), 0.15);
        }
        if !cfg.fdm && (1 <= j && j <= fpts.len() - 3) {
            for sg in [-1.0, 1.0] {
                // barbs grooved on both faces
                for kk in 0..2 {
                    let m = aa + (bb - aa) * (0.25 + 0.5 * kk as f64);
                    let e = m + mm.0[0] * sg * fw[j] * hs * 0.75 + tg * 0.3 * -1.0;
                    for fs in [-1.0, 1.0] {
                        f.sub(Cone(m + nrm * fs * ft * 0.5, e + nrm * fs * ft * 0.45, 0.05, 0.05), 0.02);
                    }
                }
            }
        }
    }
    // quill
    biped::tube(
        &mut f,
        &[&[fq - (fpts[1] - fq) * 0.3][..], &fpts[..fpts.len() - 3]].concat(),
        &vec![cfg.r_feature(0.2); fpts.len() - 2],
        0.06,
        false,
    );
    // the lute, then the hands on it
    f.add(Ellipsoid(ll.c - ll.nl * 1.25 - ll.a * 0.2, v(1.9, 1.05, 2.3), ll.m), 0.45); // bowl pressed against the belly
    build_lute(cfg, &mut f, &ll);
    fret_hand(cfg, &mut f, &ll, t_fret, s);
    // right hand strumming: palm toward the soundboard, fingers down across the strings over the hole
    let rax = (-ll.a * 0.55 - (if ll.w[2] > 0.0 { ll.w } else { -ll.w }) * 0.8).unit();
    f.apply_each(&pose::open_hand(cfg, r_c, rax, -ll.nl, cfg.pick(0.82, 1.1), 0.7));
    f.apply_each(&vec![add(Cone(jt.wrist[-1.0], r_c, 0.55 * s, 0.5 * s), 0.15)]);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Cobblestone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
