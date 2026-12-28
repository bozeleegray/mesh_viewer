//! Weretiger, Medium, 25 mm base: a lycanthrope in its hybrid form, a powerful tiger-headed hunter
//! crouched to spring in a jungle ruin, both clawed hands spread low, the tail lashing, the jaws snarling,
//! the tatters of its human clothes still hanging from the waist.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::fur::{FurRegion, LockFur, fur_pass, limb_regions};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::FieldExt;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, lion, pose};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn ss(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Distance from a point to the polyline, the arc length of the nearest point, the unit radial vector from the polyline
/// to the point, and the length of the polyline.
fn chain(p: V3, pts: &[V3]) -> (f64, f64, V3, f64) {
    let (mut best, mut along, mut radial, mut total) = (f64::INFINITY, 0.0, V3::default(), 0.0);
    for s in pts.windows(2) {
        let ba = s[1] - s[0];
        let len = ba.len();
        let t = ((p - s[0]).dot(ba) / (len * len)).clamp(0.0, 1.0);
        let r = p - (s[0] + ba * t);
        if r.len() < best {
            (best, along, radial) = (r.len(), total + t * len, r);
        }
        total += len;
    }
    (best, along, radial / radial.len().max(1e-9), total)
}

/// Stripes of a limb or of the body.
struct Striped {
    line: Vec<V3>,
    period: f64,
    /// The pale side, where they narrow to nothing, by `fade`.
    front: V3,
    /// They are bowed by `chevron` towards it.
    side: V3,
    fade: f64,
    /// The striped stretch of the line.
    span: (f64, f64),
    chevron: f64,
}

/// Tiger stripes as a soft-edged displacement of the surface (no cut primitives, so no spiky artifacts): each runs round its
/// limb or the body at a phase along the line, warped by noise. head: center, frame and scale of the cat head, whose brow
/// and cheeks get their own markings.
fn stripes(f: &mut Field, chains: &[Striped], (hc, rh, sh): (V3, M3, f64), seed: u64, depth: f64) {
    let (warp, brk) = (Noise3::new(0.9, seed + 7), Noise3::new(1.6, seed + 9));
    f.ripple(0.5, |p| {
        let (nw, nb) = (warp.at(p), brk.at(p));
        let found = chains.iter().map(|c| {
            let (d, along, r, total) = chain(p, &c.line);
            let phase = 2.0 * PI * along / c.period + 1.5 * nw + c.chevron * r.dot(c.side).abs();
            let threshold = 0.38 + c.fade * ss((r.dot(c.front) + 0.2) / 0.8) + 0.35 * nb;
            let on = ss((along - c.span.0) / 0.6) * ss((c.span.1.min(total) - along) / 0.6);
            (d, ss((phase.sin() - threshold) / 0.45) * on)
        });
        let found = found.collect::<Vec<_>>();
        let nearest = found.iter().map(|&(d, _)| d).fold(f64::INFINITY, f64::min);
        let (mut st, mut sum) = (0.0, 0.0);
        for (d, value) in found {
            let w = (-(d - nearest) / 0.35).exp();
            st += w * value;
            sum += w;
        }
        let q = rh.inv(p - hc) / sh; // head-local coordinates, -Y forward
        st = st / sum * ss((q.len() - 2.05) / 0.35); // no body stripes on the head
        let brow = ss((q[2] - 0.45) / 0.3) * ss((q[1] + 1.15) / 0.3) * ss((0.7 - q[1]) / 0.4);
        let ph_b = 4.6 * q[0] * (1.0 + 0.3 * (q[1] + 1.0)) + 0.5 * nw;
        let cheek = ss((q[0].abs() - 1.0) / 0.25) * ss((q[1] + 0.9) / 0.3) * ss((0.45 - q[2]) / 0.3);
        let ph_c = 7.5 * (0.75 * q[2] - 0.65 * q[1]) + 0.8 * nw;
        let near = ss((2.3 - q.len()) / 0.3);
        st += near * (brow * ss((ph_b.sin().abs() - 0.62) / 0.3) + cheek * ss((ph_c.sin() - 0.35) / 0.45));
        depth * st.min(1.0)
    });
}

/// Rotation whose local Z axis is ax.
fn basis_z(ax: V3) -> M3 {
    let z = ax.unit();
    let x = (if z[2].abs() < 0.9 { v(0.0, 0.0, 1.0) } else { v(1.0, 0.0, 0.0) }).cross(z).unit();
    M3([x, z.cross(x), z])
}

/// Rotation whose local X axis is ax (Z kept near world up).
fn basis_x(ax: V3) -> M3 {
    let x = ax.unit();
    let y = v(0.0, 0.0, 1.0).cross(x).unit();
    M3([x, y, x.cross(y)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1202;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.085, 0.092)); // coarser on FDM: its 1 mm floor hides nothing finer
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 2.0, zz(10.0)),
        pelvis_rot: v(22.0, 0.0, 4.0),
        chest_rot: v(24.0, 0.0, 6.0),
        head_rot: v(-36.0, 0.0, -6.0),
        span_mul: 1.05,
        head_scale: 1.0,
        leg_mul: 0.95,
        ankle: Sides(v(-3.0, 4.6, zz(3.3)), v(2.8, -0.5, zz(3.1))),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.5, -1.0, 0.0), v(0.5, -1.0, 0.0)),
        hand: Sides(v(-6.0, -6.0, zz(5.0)), v(5.6, -7.0, zz(6.5))),
        elbow_pole: Sides(v(-1.0, 0.4, 0.2), v(1.0, 0.4, 0.2)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rp, rc) = (jt.rp, jt.rc);
    let round_deltoids = [7, 10]; // left out
    let torso = pose::torso(&jt, -0.9, 1.18).into_iter().enumerate();
    let mut ops = torso.filter(|(i, _)| !round_deltoids.contains(i)).map(|(_, op)| op).collect::<Vec<_>>();
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let pc = |q: V3| jt.chest + rc * (q * s);
    // a tiger's shoulders: a high trapezius hump into the neck, heavy deltoids, lats tapering to the waist
    ops.push(add(Ellipsoid(pc(v(0.0, 0.75, 2.55)), v(2.7, 1.45, 1.05) * s, rc), 0.8));
    for sx in [-1.0, 1.0] {
        let sh_p = jt.sh[sx];
        // deltoid down the arm
        ops.push(add(Ellipsoid(sh_p + (jt.elbow[sx] - sh_p) * 0.12, v(1.3, 1.3, 1.75) * s, basis_z(jt.elbow[sx] - sh_p)), 0.8));
        // latissimus
        ops.push(add(Ellipsoid(pc(v(sx * 2.35, 0.95, 0.1)), v(1.1, 1.25, 2.3) * s, rc * rot(0.0, -sx * 14.0, 0.0)), 0.8));
        // serratus
        ops.push(add(Ellipsoid(pc(v(sx * 2.1, -1.0, -0.6)), v(0.8, 0.7, 1.4) * s, rc * rot(0.0, sx * 18.0, 0.0)), 0.6));
    }
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, false));
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let ax = (wr - el).unit();
        // heavy cat forearm
        ops.push(add(
            Ellipsoid(el + (wr - el) * 0.32 + ax.cross(v(0.0, 0.0, 1.0)).unit() * sx * 0.15, v(1.0, 0.95, 1.55) * s, basis_z(ax)),
            0.4,
        ));
        ops.extend(pose::leg(&jt, sx, 1.1));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0)).unit();
        let ball = v(an[0], an[1], zz(0.75)) + tf * 1.75;
        // digitigrade foot: the heel raised high as a hock, a long sloping instep, the weight on padded toes
        // hock point
        ops.push(add(Ellipsoid(an - tf * 0.45 + v(0.0, 0.0, 0.1), v(0.55, 0.6, 0.75) * s, M3::ID), 0.3));
        ops.push(add(Cone(an, ball, 0.82, 0.82), 0.3));
        ops.push(add(Ellipsoid(ball, v(1.15, 1.05, 0.68), M3::ID), 0.3));
        for a in [-1.5, -0.5, 0.5, 1.5] {
            let d = (tf + sd * a * 0.3).unit();
            let mut t0 = ball + d * 0.8 + sd * a * 0.25;
            t0[2] = zz(0.45);
            ops.push(add(Ellipsoid(t0, v(0.45, 0.5, 0.4), M3::ID), 0.15));
            ops.push(add(Cone(t0 + d * 0.3, t0 + d * 0.75 + v(0.0, 0.0, -0.35), 0.26, cfg.r_feature(0.25)), 0.04));
        }
    }
    // the striped tail, lashing up behind
    let tc = vec![pp(v(0.0, 1.6, -0.6)), pp(v(0.0, 5.0, -1.5)), v(-6.0, 9.5, zz(6.0)), v(-7.6, 6.0, zz(10.0))];
    let tpts = linspace(0.0, 1.0, 26).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    for i in 0..25 {
        ops.push(add(
            Cone(tpts[i], tpts[i + 1], 0.8 - 0.32 * i as f64 / 25.0, 0.8 - 0.32 * (i as f64 + 1.0) / 25.0),
            if i > 0 { 0.2 } else { 0.5 },
        ));
    }
    // the cat head with a swept cheek ruff
    let rh = jt.rh;
    let sh = 1.7;
    let hc = jt.head + rh * v(0.0, -0.3, -0.6);
    let (hb, hd, _) = lion::head_ops(cfg, hc, rh, sh, 32.0);
    ops.extend(hb);
    let ppp = |q: V3| hc + rh * (q * sh);
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(ppp(v(sx * 0.95, 0.05, -0.45)), v(0.6, 0.75, 0.75) * sh, rh), 0.5));
        for (j, dz) in [0.2, -0.15, -0.5].into_iter().enumerate() {
            // ruff tufts swept back and out from the cheeks
            let a0 = ppp(v(sx * 1.05, 0.0, -0.4 + dz));
            let a1 = ppp(v(sx * (1.62 - 0.05 * j as f64), 0.85 + 0.1 * j as f64, -0.62 + dz * 1.25));
            ops.push(add(Cone(a0, a1, 0.42 * sh, cfg.r_feature(0.32)), 0.35));
        }
    }
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jt.wrist[sx];
        claws::hand(cfg, &mut hops, wr, (jt.hand[sx] - jt.elbow[sx]).unit(), v(0.0, 0.0, -1.0), 1.25, 26.0, 40.0, 0.75, 18.0);
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(22.0)), h);
    f.apply_ops(&ops);
    let bare = f.d.clone(); // the bare body, for the breeches fitted over it
    // fur: longer locks on the cheek ruff, chest and forearms, short directional fur elsewhere
    let (neck, pel, ch) = (jt.neck, jt.pelvis, jt.chest);
    let mut regs = Vec::new();
    for sx in [-1.0, 1.0] {
        regs.push(LockFur::new(
            cfg,
            vec![(ppp(v(sx * 0.9, -0.1, -0.4)), ppp(v(sx * 1.5, 0.8, -0.75)), 1.0)],
            rh * v(sx * 0.45, 1.0, -0.45).unit(),
            0.3,
            0.5,
            0.08,
            (seed as f64 + 10.0 + sx) as u64,
        ));
    }
    regs.push(LockFur::new(
        cfg,
        vec![(pc(v(0.0, -1.7, 1.8)), pc(v(0.0, -2.0, -1.1)), 1.7)],
        rc * v(0.0, -0.2, -1.0).unit(),
        0.34,
        0.6,
        0.075,
        seed + 20,
    ));
    regs.push(LockFur::new(
        cfg,
        vec![(neck, pel, 3.0)],
        (pel - neck + rc * v(0.0, 0.6, 0.0)).unit(),
        0.28,
        0.4,
        0.035,
        seed + 21,
    ));
    let (mut segs_long, mut segs_short) = (Vec::new(), Vec::new());
    for sx in [-1.0, 1.0] {
        segs_long.push((jt.elbow[sx], jt.wrist[sx], 1.15));
        segs_short.push((jt.sh[sx], jt.elbow[sx], 1.3));
        segs_short.push((jt.hip[sx], jt.knee[sx], 1.8));
        segs_short.push((jt.knee[sx], jt.ankle[sx], 1.2));
    }
    regs.extend(limb_regions(cfg, &segs_long, seed + 30, 0.3, 0.55, 0.055));
    regs.extend(limb_regions(cfg, &segs_short, seed + 40, 0.27, 0.38, 0.035));
    regs.extend(
        (0..20)
            .step_by(5)
            .map(|i| {
                LockFur::new(
                    cfg,
                    vec![(tpts[i], tpts[i + 5], 0.9)],
                    (tpts[i + 5] - tpts[i]).unit(),
                    0.26,
                    0.35,
                    0.03,
                    seed + 50 + i as u64,
                )
            })
            .collect::<Vec<_>>(),
    );
    let short = FurRegion::new(&[], v(0.0, 0.0, -1.0), 0.25, 3.0, cfg.pick(0.025, 0.02), seed + 60);
    let quiet = vec![(ppp(v(0.0, -1.9, -0.35)), ppp(v(0.0, -2.45, -0.2)), 0.75 * sh)]; // muzzle and nose stay smooth
    fur_pass(&mut f, &regs, &short, &quiet, 0.9);
    // tiger stripes: soft bands round the body, limbs and tail, fading out on the pale belly and inner limbs
    if !cfg.fdm {
        let (px, py) = (rc * v(1.0, 0.0, 0.0), rc * v(0.0, -1.0, 0.0));
        let mut chains = vec![Striped {
            line: vec![pp(v(0.0, 0.0, -0.6)), pel, ch, neck],
            period: 1.35,
            front: py,
            side: px,
            fade: 0.75,
            span: (0.3, 8.6),
            chevron: 2.4,
        }];
        for sx in [-1.0, 1.0] {
            let out = rc * v(-sx * 1.0, 0.0, 0.0);
            let arm = vec![jt.sh[sx], jt.elbow[sx], jt.wrist[sx]];
            chains.push(Striped {
                line: arm,
                period: 1.2,
                front: out,
                side: v(0.0, 0.0, 1.0),
                fade: 0.55,
                span: (0.9, 8.5),
                chevron: 1.2,
            });
            let leg = vec![jt.hip[sx], jt.knee[sx], jt.ankle[sx]];
            chains.push(Striped {
                line: leg,
                period: 1.3,
                front: out,
                side: rp * v(0.0, 1.0, 0.0),
                fade: 0.55,
                span: (0.0, 12.4),
                chevron: 1.6,
            });
        }
        chains.push(Striped {
            line: tpts.clone(),
            period: 1.15,
            front: v(0.0, 0.0, -1.0),
            side: v(1.0, 0.0, 0.0),
            fade: 0.25,
            span: (1.2, 40.0),
            chevron: 0.6,
        });
        stripes(&mut f, &chains, (hc, rh, sh), seed, 0.075);
    }
    f.apply_each(&hd);
    f.apply_each(&hops);
    for sx in [-1.0, 1.0] {
        // solid rounded ears (the Lion's thin ear shells do not survive the scale-up)
        let e0 = ppp(v(sx * 0.75, 0.25, 0.85));
        let re = rh * rot(0.0, sx * 25.0, 0.0);
        // rounded ear flap
        f.add(Ellipsoid(e0 + re * v(0.0, 0.0, 0.55) * sh, v(0.55, cfg.pick(0.3, 0.42), 0.7) * sh, re), 0.25);
        if !cfg.fdm {
            // its hollow (on FDM the flap would be left under the 1 mm floor)
            f.sub(Ellipsoid(e0 + re * v(0.0, -0.25, 0.6) * sh, v(0.32, 0.12, 0.45) * sh, re), 0.06); // its hollow
        }
    }
    // the face: eyes opened into a glare under a furrowed brow, the snarl, whiskers along the cheeks
    for sx in [-1.0, 1.0] {
        let sl = rh * rot(0.0, -sx * 22.0, 0.0);
        let ql = lion::eye(sx);
        let ec = ppp(ql);
        f.sub(Ellipsoid(ppp(v(ql[0], ql[1] - 0.22, ql[2] + 0.02)), v(0.38, 0.2, 0.2) * sh, sl), 0.05); // open the lids
        f.add(Sphere(ec + rh * v(0.0, -0.04, 0.0) * sh, 0.3 * sh), 0.02); // the eyeball
        // glaring lid
        f.add(Ellipsoid(ppp(v(ql[0] - sx * 0.05, ql[1] - 0.12, ql[2] + 0.33)), v(0.46, 0.2, 0.1) * sh, sl), 0.06);
        f.add(Ellipsoid(ppp(v(ql[0] - sx * 0.08, ql[1] - 0.05, ql[2] + 0.5)), v(0.42, 0.2, 0.1) * sh, sl), 0.18); // brow
        if !cfg.fdm {
            // slit pupil
            f.sub(
                Cone(
                    ppp(v(ql[0], ql[1] - 0.33, ql[2] - 0.16)),
                    ppp(v(ql[0], ql[1] - 0.33, ql[2] + 0.16)),
                    0.045 * sh,
                    0.045 * sh,
                ),
                0.02,
            );
        }
    }
    if !cfg.fdm {
        for sx in [-0.13, 0.13] {
            // frown furrows between the brows
            f.sub(Cone(ppp(v(sx, -1.42, 0.45)), ppp(v(sx * 1.6, -1.05, 0.85)), 0.05 * sh, 0.05 * sh), 0.03);
        }
        for sx in [-1.0, 1.0] {
            // whiskers: raised strands lying back along the cheek and over the ruff
            for [dz, rise] in [[0.08, 0.1], [-0.08, 0.0], [-0.24, -0.12]] {
                let o = ppp(v(sx * 0.35, -1.9, -0.45));
                let mut pts = Vec::new();
                for t in linspace(0.0, 1.0, 7) {
                    let q = ppp(v(sx * (0.75 + 0.95 * t), -2.15 + 1.25 * t, -0.42 + dz + rise * t));
                    if let Some(sp) = f.surface_point(o, q - o, 6.0) {
                        pts.push(sp);
                    }
                }
                for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                    f.add(Cone(a, b, 0.09, 0.08), 0.02);
                }
            }
        }
    }
    // breeches fitted over the hips and thighs (an offset of the bare body), torn into a ragged hem
    let (n_crease, n_hem) = (Noise3::new(0.9, seed + 70), Noise3::new(1.2, seed + 71));
    let legs = [-1.0, 1.0].map(|sx| {
        let (hp, kn) = (jt.hip[sx], jt.knee[sx]);
        let len = (kn - hp).len();
        let axn = (kn - hp) / len;
        let u = axn.cross(UP).unit();
        (sx, hp, len, axn, u, axn.cross(u))
    });
    let bare_of = Field { d: bare, ..f.like() };
    let cloth = |p: V3, d0: f64| {
        let ql = rp.inv(p - pel) / s;
        let mut e = ql[2] - (1.15 - 0.2 * ql[1]); // > 0 above the waistline
        let band_w = ss((e + 0.4) / 0.1) * ss(-e / 0.05); // rolled waistband just under the line
        for (sx, hp, len, axn, u, vv) in legs {
            let t = (p - hp).dot(axn) / len;
            let rv = p - hp - axn * (t * len);
            if rv.len() < 2.6 && t > 0.05 {
                let ang = rv.dot(vv).atan2(rv.dot(u));
                let x = 9.0 * ang / (2.0 * PI) + 0.35 * n_hem.at(p) + (if sx > 0.0 { 0.3 } else { 0.0 });
                let teeth = (x - x.floor() - 0.5).abs() * 2.0; // 0 at the tips of the tatters, 1 in the tears
                let t_hem = 0.56 + 0.05 * (ang * 2.0 + sx).sin() - 0.16 * teeth;
                e = e.max((t - t_hem) * len);
            }
        }
        e = e.max(1.45 - chain(p, &tpts).0); // the tail comes out through a hole in the seat
        for sx in [-1.0, 1.0] {
            // no cloth on the arms, shins or feet where they pass below the waistline
            let da = chain(p, &[jt.elbow[sx], jt.wrist[sx], jt.hand[sx]]).0;
            let an = jt.ankle[sx];
            let dl = chain(p, &[jt.knee[sx], an, v(an[0], an[1], zz(0.75)) + jt.toe[sx] * 1.75]).0;
            e = e.max((1.7 - da).max(2.0 - dl));
        }
        let creased = cfg.pick(0.1 * (0.3 - n_crease.at(p).abs()), 0.0); // crumpled
        let off = cfg.pick(0.2, 0.25) + 0.08 * band_w + creased;
        d0 - off + (e / 0.25).clamp(0.0, 1.0) // a beveled cloth edge
    };
    f.zip(&bare_of, |p, d, d0| if d0.abs() < 0.9 { d.min(cloth(p, d0)) } else { d });
    for (sx, hp, len, ax, u, vv) in legs {
        let hm = hp + ax * len * 0.5;
        for j in 0..cfg.choose(2, 0) {
            // torn strips hanging below the hem, flat against the thigh (resin)
            let a = 2.0 * PI * (0.1 + 0.45 * j as f64 + (if sx > 0.0 { 0.2 } else { 0.0 }));
            let rd = u * a.cos() + vv * a.sin();
            let p0 = f.surface_point(hm - ax * 0.4, rd, 4.0);
            let p1 = f.surface_point(hm + ax * (1.1 + 0.4 * j as f64), rd, 4.0);
            if let (Some(p0), Some(p1)) = (p0, p1) {
                let tang = ax.cross(rd);
                f.add(
                    FlatCone::new(p0 + rd * 0.05, p1 + rd * 0.08, 0.42, 0.14, cfg.pick(0.6, 1.0), Some(tang).unwrap())
                        .rounded(0.2),
                    0.08,
                );
            }
        }
    }
    let q = pp(v(1.6, -2.1, 1.0));
    f.add(Ellipsoid(q + v(0.0, -0.1, 0.25), v(0.55, 0.4, 0.45), M3::ID), 0.15); // sash knot
    // sash end
    f.apply_ops(&bones::bezier_tube(
        q,
        q + v(0.4, -0.6, -1.8),
        q + v(0.2, -0.2, -3.6),
        cfg.r_feature(0.5),
        cfg.r_feature(0.4),
        6,
        0.15,
    ));
    let q2 = q + v(0.2, -0.2, -3.6);
    for dx in [-0.25, 0.25] {
        // frayed into two points
        f.add(Cone(q2, q2 + v(dx, -0.15, -0.5), cfg.r_feature(0.36), cfg.r_feature(0.3)), 0.06);
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map(|tp| tp[2] - hh).ok_or("no surface at the head")?;
    let m_fig = f.to_solid()?;
    // jungle ruin: a fallen carved block, a fluted column drum, ferns with leaflets, a broken bow
    let bc = v(-7.6, -5.4, zz(1.0));
    let rb = rot(0.0, 6.0, 30.0);
    let mut gops = vec![add(Cuboid(bc, v(2.2, 1.4, 1.1), 0.2, rb), 0.0)];
    for j in 0..3 {
        // carved glyphs
        gops.push(sub(Cuboid(bc + rb * v(-1.4 + 1.4 * j as f64, -1.42, 0.2), v(0.45, 0.1, 0.45), 0.0, rb), 0.03));
        gops.push(sub(Sphere(bc + rb * v(-1.4 + 1.4 * j as f64, -1.5, 0.2), 0.22), 0.03)); // glyph eye
    }
    for (cc, r) in [(v(2.2, -1.4, 1.1), 0.5), (v(-2.2, 1.4, 1.1), 0.45), (v(2.2, 1.4, -0.2), 0.4)] {
        // chipped corners
        gops.push(sub(Sphere(bc + rb * cc, r), 0.1));
    }
    gops.push(sub(Cone(bc + rb * v(0.6, -1.5, 1.15), bc + rb * v(0.2, 0.4, 1.15), 0.08, 0.08), 0.03)); // crack
    let dc = v(8.4, -1.4, zz(0.0));
    // column drum
    gops.push(add(
        Func(
            move |p: V3| (((p[0] - dc[0]).powi(2) + (p[1] - dc[1]).powi(2)).sqrt() - 1.25).max((p[2] - dc[2] - 0.7).abs() - 0.7),
            dc - V3::splat(1.4),
            dc + V3::splat(1.6),
        ),
        0.0,
    ));
    for j in 0..10 {
        let a = 2.0 * PI * j as f64 / 10.0;
        let e = v(a.cos(), a.sin(), 0.0) * 1.32;
        gops.push(sub(Cone(dc + e + v(0.0, 0.0, 0.15), dc + e + v(0.0, 0.0, 1.6), 0.2, 0.2), 0.04)); // flutes
    }
    gops.push(sub(Sphere(dc + v(0.7, 0.5, 1.6), 0.7), 0.15)); // broken top edge
    for c in [[7.6, 4.6], [6.6, -6.8], [-6.0, 7.8]] {
        for j in 0..6 {
            let a = 2.0 * PI * j as f64 / 6.0 + rng.uniform(-0.2, 0.2);
            let d = v(a.cos(), a.sin(), 0.0);
            let b0 = v(c[0], c[1], zz(0.1));
            let (p1, p2) = (b0 + d * 1.4 + v(0.0, 0.0, 2.0), b0 + d * 3.1 + v(0.0, 0.0, 0.5));
            gops.extend(bones::bezier_tube(b0, p1, p2, cfg.r_feature(0.33), cfg.r_feature(0.27), 6, 0.06)); // fern frond
            let sdv = d.cross(v(0.0, 0.0, 1.0)).unit();
            // paired leaflets along the frond, smaller towards the tip
            for t in cfg.choose(&[0.34_f64, 0.52, 0.69, 0.85][..], &[][..]).iter().copied() {
                let pt = b0 * (1.0 - t).powi(2) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
                let tg = ((p1 - b0) * (2.0 * (1.0 - t)) + (p2 - p1) * (2.0 * t)).unit();
                let ln = 0.62 * (1.2 - t);
                for sgn in [-1.0, 1.0] {
                    let dirl = (sdv * sgn + tg * 0.6 + v(0.0, 0.0, -0.25)).unit();
                    gops.push(add(
                        Ellipsoid(pt + dirl * ln * 0.95, v(ln, cfg.r_feature(0.34), cfg.r_feature(0.34)), basis_x(dirl)),
                        0.08,
                    ));
                }
            }
        }
    }
    let bw = v(3.4, -8.6, zz(0.35));
    // broken bow
    gops.extend(bones::bezier_tube(
        bw,
        bw + v(1.8, 0.6, 0.0),
        bw + v(3.6, 0.0, 0.0),
        cfg.r_feature(0.36),
        cfg.r_feature(0.3),
        6,
        0.04,
    ));
    gops.extend(bones::bezier_tube(
        bw + v(-0.6, -0.4, 0.0),
        bw + v(-1.8, -1.2, 0.0),
        bw + v(-3.0, -1.0, 0.0),
        cfg.r_feature(0.36),
        cfg.r_feature(0.3),
        6,
        0.04,
    ));
    for ee in [bw + v(-0.25, -0.18, 0.05), bw + v(-0.35, -0.2, 0.05)] {
        // splintered ends
        gops.push(add(Cone(ee, ee + v(0.5, 0.1, 0.0), cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.03));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.095), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
