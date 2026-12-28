//! Human Fighter (#20), Medium, 25 mm base: a sword-and-board fighter in an alert guard, turned a little
//! behind a round shield held forward on the left forearm, the arming sword raised upright beside the right
//! shoulder, the weight sunk on the back (right) foot, the left foot forward.
use crate::Built;
use crate::Cfg;
use crate::Manifold;
use crate::Result;
use crate::bases::Style;
use crate::bases::base_dims;
use crate::bases::textured_base;
use crate::figure;
use crate::geom::M3;
use crate::geom::V3;
use crate::geom::basis;
use crate::geom::linspace;
use crate::geom::modulo;
use crate::geom::v;
use crate::kits::arms;
use crate::kits::bandit;
use crate::kits::biped;
use crate::kits::common;
use crate::kits::garb;
use crate::kits::garb::Dress;
use crate::kits::garb::Gown;
use crate::kits::human;
use crate::kits::place::Union;
use crate::kits::pose;
use crate::kits::pose::Joints;
use crate::kits::pose::Pose;
use crate::kits::pose::Sides;
use crate::kits::prims::Diff;
use crate::kits::prims::Disc;
use crate::kits::prims::Inter;
use crate::kits::prims::Plane;
use crate::kits::prims::Plate;
use crate::kits::prims::Skirt;
use crate::kits::townsfolk;
use crate::rng::Rng;
use crate::sdf::Cone;
use crate::sdf::Cuboid;
use crate::sdf::Ellipsoid;
use crate::sdf::Field;
use crate::sdf::Op;
use crate::sdf::Prim;
use crate::sdf::Ring;
use crate::sdf::Sphere;
use crate::sdf::add;
use crate::sdf::sub;
use std::f64::consts::PI;

const DIAM: f64 = 25.0;
const CROWN: f64 = 31.0;
const SWORD_UP: V3 = v(0.1, 0.32, 1.0);
const BLADE: f64 = 10.6;
const GRIP: f64 = 2.0;
fn pose(h: f64) -> (Pose, f64) {
    let s: f64 = 1.04;
    let g = h - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        pelvis: v(-0.55, 0.75, 0.0),
        pelvis_rot: v(-2.0, -3.0, -16.0),
        chest_rot: v(6.0, 0.0, -6.0),
        head_rot: v(-2.0, 2.0, 20.0),
        ankle: Sides(v(-2.5, 2.7, za), v(2.1, -2.3, za)),
        toe: Sides(v(-0.75, -0.65, 0.0), v(0.15, -1.0, 0.0)),
        knee_pole: Sides(v(-0.6, -0.8, 0.0), v(0.25, -1.0, 0.0)),
        hand: Sides(v(-3.9, -3.3, h + 17.2), v(2.4, -5.3, h + 15.2)),
        elbow_pole: Sides(v(-1.0, 0.5, -0.6), v(1.0, 0.1, -0.7)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(-0.55, 0.75, h + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Stern, square-jawed set over the naturalistic head: a brow drawn down and in, vertical frown lines,
/// a firm mouth with pressed corners, squared jaw angles and a cleft chin. Returns ops.
fn face_ops(cfg: &Cfg, j: &Joints, p: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let mut ops = vec![add(e(v(0.0, -1.98, 0.5), v(1.15, 0.3, 0.2)), 0.15)]; // heavy, lowered brow ridge
    for sx in [-1.0, 1.0] {
        ops.push(add(e(v(sx * 0.55, -2.06, 0.43), v(0.42, 0.14, 0.1)), 0.06)); // brows drawn in and down
        ops.push(add(e(v(sx * 1.12, -0.7, -1.82), v(0.4, 0.55, 0.42)), 0.25)); // squared jaw angle
        ops.push(add(e(v(sx * 0.92, -1.62, -0.72), v(0.32, 0.3, 0.26)), 0.25)); // lean cheek plane
        if !cfg.fdm {
            ops.push(sub(Cone(p(v(sx * 0.1, -2.3, 0.62)), p(v(sx * 0.16, -2.27, 0.34)), 0.045 * s, 0.045 * s), 0.02)); // frown line
            ops.push(sub(Sphere(p(v(sx * 0.52, -2.25, -1.47)), 0.06 * s), 0.03)); // pressed mouth corner
        }
    }
    ops.push(add(e(v(0.0, -1.9, -1.98), v(0.62, 0.4, 0.4)), 0.25)); // square chin
    if !cfg.fdm {
        ops.push(sub(
            Cone(p(v(0.0, -2.3, -1.85)), p(v(0.0, -2.28, -2.15)), cfg.r_feature(0.05 * s), cfg.r_feature(0.05 * s)),
            0.03,
        )); // cleft chin
    }
    ops
}

/// Mail coif: a hood round the head and neck with an oval face opening, flaring into a short cape
/// over the shoulders. Returns (coif prim, face-opening prim).
fn coif_prims(j: &Joints, p: &dyn Fn(V3) -> V3) -> (impl Prim, Ellipsoid) {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(p(q), r * s, rr);
    let sj = j.s;
    let rc = j.rc;
    // round the jaw and throat
    // cape
    let hood = Union(
        vec![
            Box::new(e(v(0.0, 0.3, 0.05), v(2.32, 2.5, 2.55))),
            Box::new(e(v(0.0, 0.25, -1.9), v(2.05, 2.15, 1.8))),
            Box::new(Cone(j.neck + rc * v(0.0, 0.1, 0.9) * sj, j.neck - rc * v(0.0, -0.25, 1.15) * sj, 1.9 * sj, 3.0 * sj)),
            Box::new(Ellipsoid(j.neck - rc * v(0.0, -0.3, 1.25) * sj, v(3.55, 2.45, 0.75) * sj, rc)),
        ],
        0.7 * s,
    );
    let opening = e(v(0.0, -2.15, -0.75), v(1.2, 1.3, 1.6));
    (Diff(hood, opening, 0.12 * s), opening)
}

/// Nasal helm: peaked skull in riveted strips, brow band, nasal. Returns ops.
fn helm_ops(cfg: &Cfg, j: &Joints, pp: &dyn Fn(V3) -> V3) -> Vec<Op> {
    let (s, rr) = (j.hs, j.rh);
    let e = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    let skull = Union(
        vec![
            Box::new(e(v(0.0, 0.25, 0.55), v(2.5, 2.7, 2.45))),
            Box::new(Cone(pp(v(0.0, 0.25, 1.6)), pp(v(0.0, 0.35, 3.35)), 1.85 * s, 0.35 * s)),
        ],
        1.0 * s,
    ); // gentle peak
    let cut = Plane(pp(v(0.0, 0.0, 0.5)), (rr * -v(0.0, 0.15, 1.0).unit()).unit());
    let mut ops = vec![add(Inter(skull, cut, cfg.pick(0.06, 0.25) * s), 0.08)];
    let band = linspace(-PI, PI, 33)
        .map(|a| pp(v(2.55 * a.sin(), 0.25 - 2.75 * a.cos(), 0.5 + 0.15 * (2.75 * a.cos() - 0.25) / 2.75 * 0.0)))
        .collect::<Vec<_>>();
    let band = band.iter().copied().map(|p| p + rr * v(0.0, 0.0, 0.12) * s).collect::<Vec<_>>();
    ops.extend(
        band[..band.len() - 1]
            .iter()
            .copied()
            .zip(band[1..].iter().copied())
            .map(|(a, b)| add(Cone(a, b, cfg.r_feature(0.32 * s), cfg.r_feature(0.32 * s)), 0.08)),
    );
    for i in (0..32).step_by(4) {
        let q = band[i];
        ops.push(add(Sphere(q + (q - pp(v(0.0, 0.25, 0.62))).unit() * 0.3 * s, cfg.r_feature(0.22 * s)), 0.04));
    }
    // four raised strips from the band to the peak, riveted
    for a in [0.0_f64, PI / 2.0, PI, -PI / 2.0] {
        let mut pts: Vec<V3> = Vec::new();
        for t in linspace(0.0, 1.0, 8) {
            let el = t * 1.45;
            let r = el.cos();
            pts.push(pp(v(2.62 * r * a.sin(), 0.25 - 2.82 * r * a.cos(), 0.62 + 2.6 * el.sin() + 0.25 * t * t)));
        }
        ops.extend(
            pts[..pts.len() - 1]
                .iter()
                .copied()
                .zip(pts[1..].iter().copied())
                .map(|(aa, b)| add(Cone(aa, b, cfg.r_feature(0.3 * s), cfg.r_feature(0.26 * s)), 0.1)),
        );
        for i in [1, 3, 5] {
            ops.push(add(Sphere(pts[i] + (pts[i] - pp(v(0.0, 0.25, 0.6))).unit() * 0.22 * s, cfg.r_feature(0.2 * s)), 0.04));
        }
    }
    // nasal: a bar from the band down over the nose bridge, flaring a little at the end
    let side = rr * v(1.0, 0.0, 0.0);
    let n0 = pp(v(0.0, -2.6, 0.62));
    let n1 = pp(v(0.0, -2.95, -0.55));
    let vv = (n0 - n1).unit();
    let nn = side.cross(vv).unit();
    let poly = vec![(-0.32 * s, 0.0), (0.32 * s, 0.0), (0.38 * s, -(n0 - n1).len()), (-0.38 * s, -(n0 - n1).len())];
    ops.push(add(Plate::new(n0, side, vv, &poly, cfg.pick(0.6, 1.05)).rounded(0.15), 0.1));
    ops.push(add(Sphere(n0 - vv * 0.35 * s + nn * 0.1, cfg.r_feature(0.2 * s)), 0.04));
    ops
}

/// Mail rings laid out in rows of latitude round the centre c (frame R, column 2 = up): rows follow the
/// meridian arc, so the coif keeps an even ring pitch over the crown, round the face and out across the
/// mail cape, where rings laid round a vertical axis smeared into noise on the near-flat cape.
fn sphere_mail(f: &mut Field, part: impl Fn(V3) -> bool + Sync, c: V3, rr: M3, pitch: f64, amp: f64, band: f64) {
    f.ripple(band, |p| {
        if !part(p) {
            return 0.0;
        }
        let q = rr.inv(p - c);
        let r = q.len();
        let rh = q[0].hypot(q[1]);
        let phi = q[2].atan2(rh);
        let th = q[0].atan2(q[1]); // seam at the front (face opening), where there is no mail
        let rowh = 0.82 * pitch;
        let vv = (PI / 2.0 - phi) * r.max(1.0); // arc length down from the crown
        let row = (vv / rowh).floor();
        let circ = rh.max(0.6);
        let du = modulo(th * circ / pitch + 0.5 * modulo(row, 2.0), 1.0) - 0.5;
        let dv = modulo(vv / rowh, 1.0) - 0.5;
        let rho = ((du * pitch).powi(2) + (dv * rowh).powi(2)).sqrt();
        let bump = (-((rho - 0.3 * pitch) / (0.13 * pitch)).powi(2)).exp();
        -amp * bump + 0.5 * amp
    });
}

/// Planked round shield: iron rim with nails, two notches, domed boss on a riveted flange.
/// Returns (frame, radius, thickness).
fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3, up_hint: V3, seed: u64) -> (M3, f64, f64) {
    let (c, nrm) = (c, nrm.unit());
    let m = basis(nrm, up_hint);
    let (aa, b) = (m.0[0], m.0[1]);
    let (rs, t) = (4.7, cfg.pick(0.85, 1.2));
    f.add(Disc(c, nrm.unit(), rs, t / 2.0, 0.2), 0.0);
    let front = c + nrm * t / 2.0;
    let w = |x: f64, y: f64, z: f64| front + aa * x + b * y + nrm * z;
    let mut rng = Rng::new(seed);
    if !cfg.fdm {
        for x in common::arange(-3.6, 3.7, 0.9) {
            // plank seams, with a little grain between them
            let hl = (rs * rs - x * x).max(0.0).sqrt() - 0.35;
            f.sub(Cone(w(x, -hl, 0.03), w(x, hl, 0.03), 0.07, 0.07), 0.03);
            for j in 0..2 {
                let xx = x + 0.3 + 0.3 * j as f64;
                let hg = (rs * rs - xx * xx).max(0.0).sqrt() - 0.6;
                let y0 = rng.uniform(-hg, 0.0);
                f.sub(Cone(w(xx, y0, 0.02), w(xx, y0 + rng.uniform(1.0, 2.2), 0.02), 0.04, 0.04), 0.02);
            }
        }
    }
    let ring = common::arange(0.0, 361.0, 8.0)
        .map(|a| a.to_radians())
        .map(|a| c + aa * rs * a.cos() + b * rs * a.sin())
        .collect::<Vec<_>>();
    biped::tube(f, &ring, &[(t * 0.62).max(cfg.r_feature(0.4))], 0.05, false); // iron rim, clenched round the edge
    for a in common::arange(5.0, 360.0, 24.0).map(|a| a.to_radians()) {
        f.add(Sphere(w((rs - 0.45) * a.cos(), (rs - 0.45) * a.sin(), 0.05), cfg.r_feature(0.19)), 0.03);
    }
    // boss: a flange ring with rivets and a dome
    f.add(Disc(w(0.0, 0.0, 0.05), nrm.unit(), 1.75, (cfg.pick(0.3, 0.6)) / 2.0, 0.1), 0.04);
    for a in [45.0_f64, 135.0, 225.0, 315.0].map(f64::to_radians) {
        f.add(Sphere(w(1.4 * a.cos(), 1.4 * a.sin(), 0.2), cfg.r_feature(0.2)), 0.03);
    }
    f.add(Inter(Sphere(w(0.0, 0.0, -0.55), 1.55), Plane(w(0.0, 0.0, 0.1), (-nrm).unit()), 0.05), 0.08);
    f.add(Ring(w(0.0, 0.0, 0.12), nrm.unit(), 1.38, cfg.r_feature(0.14)), 0.04);
    // notches hacked into the rim
    for a in [62.0_f64.to_radians(), 200.0_f64.to_radians()] {
        let p0 = c + (aa * a.cos() + b * a.sin()) * (rs + 0.15);
        f.sub(
            Cuboid(
                p0,
                v(0.3, 0.42, t),
                0.05,
                M3([nrm.cross(aa * a.cos() + b * a.sin()).unit(), aa * a.cos() + b * a.sin(), nrm]),
            ),
            0.03,
        );
    }
    (m, rs, t)
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 20;
    let dd = DIAM;
    let (_, hh, r_top) = base_dims(dd);
    let h = cfg.vox(0.125);
    let (p2, g) = pose(hh);
    let jj = p2.solve();
    let s = jj.s;
    let (hs, rhrh, rc, rp) = (jj.hs, jj.rh, jj.rc, jj.rp);
    let pel = jj.pelvis;
    let pcpc = |q: V3| jj.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let (mut ops, mut det) = (vec![], vec![]);
    ops.extend(pose::torso(&jj, 0.0, 1.1));
    // padded gambeson under the mail: one barrel chest, the valley between the pectorals filled
    ops.push(add(Ellipsoid(jj.chest + rc * (v(0.0, -1.45, 0.45) * s), v(2.1, 1.12, 1.5) * s, rc), 0.9));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jj, sx, 1.14, false));
        ops.extend(pose::leg(&jj, sx, 1.06));
        let (b, d) = pose::boot_ops(&jj, sx, true, 0.5, g);
        ops.extend(b);
        det.extend(d);
    }
    let (hb, hd) = bandit::head_ops(cfg, &jj, false, false, 1.1, 0.4, false);
    let p = |q: V3| jj.on_head(q);
    let face = face_ops(cfg, &jj, &p);
    let (coif, _) = coif_prims(&jj, &p);
    let helm = helm_ops(cfg, &jj, &p);
    let zt = pel[2] + 1.0 * s;
    let hauberk_zb = jj.knee[1.0][2] + 2.0;
    let hauberk = Gown::new(
        Dress {
            c: v(pel[0], pel[1] + 0.05, 0.0),
            rx: 3.2 * s,
            ry: 2.55 * s,
            z_top: zt,
            z_bot: hauberk_zb,
            flare: 0.26,
            folds: (0.12, 12.0),
            hem_amp: 0.12,
            bead: cfg.pick(0.3, 0.55),
            back_bulge: 0.0,
        },
        0.0,
        seed,
        0.0,
        (0.0, 0.0),
    );
    let z_sh = jj.chest[2] + 2.6 * s;
    let cloak = Skirt {
        c: v(pel[0] - 0.2, pel[1] + 1.2, 0.0),
        rx: 4.0 * s,
        ry: 2.9 * s,
        z_top: z_sh - 1.0,
        z_bot: g + 1.9,
        t: cfg.pick(0.95, 1.5),
        flare: 0.1,
        open: (1.35, 1.5),
        folds: (0.3, 15.0),
        hem_amp: 0.35,
        vent: 0.0,
        yaw: -12.0,
    };
    // hands
    let (rh, lh) = (jj.hand[-1.0], jj.hand[1.0]);
    let sax_up = SWORD_UP.unit();
    let (fb_r, fd_r) = pose::fist(cfg, rh, sax_up, v(-0.75, 0.0, -0.3), s * 1.05);
    let sh_n = v(0.35, -1.0, 0.08).unit();
    let (fb_l, fd_l) = pose::fist(cfg, lh, v(0.05, 0.1, 1.0), sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0, s * 1.05);
    let (los, his) = townsfolk::bounds(&[&ops, &det, &hb, &hd, &face, &helm, &fb_r, &fb_l], &[&coif, &hauberk, &cloak]);
    let (mut lo, mut hi) = ((los) - V3::splat(1.4), (his) + V3::splat(1.4));
    lo[0] = lo[0].min(-r_top);
    lo[1] = lo[1].min(-r_top);
    hi[0] = hi[0].max(r_top);
    hi[1] = hi[1].max(r_top);
    lo[2] = lo[2].max(hh - 1.0);
    hi[2] = hi[2].max(rh[2] + BLADE + 4.5);
    let mut f = Field::new(lo, hi, h);
    townsfolk::apply_padded(&mut f, &ops, 2.5);
    f.apply_each(&det);
    let (pitch, amp) = (cfg.pick(0.82, 1.3), cfg.pick(0.075, 0.11));
    // mail sleeves (upper arm below the pauldron, forearm above the gauntlet cuff)
    for sx in [-1.0, 1.0] {
        let (sh, el, wr) = (jj.sh[sx], jj.elbow[sx], jj.wrist[sx]);
        for (a, b) in [(sh, el), (el, wr)] {
            let ax = (b - a).unit();
            let part = move |x: V3| {
                let q = x - a;
                let tt = q.dot(ax) / (b - a).len();
                let perp = (q - ax * q.dot(ax)).len();
                (tt > (if a == sh { 0.5 } else { 0.05 }) && tt < 1.1) && perp < 1.6 * s
            };
            garb::mail(&mut f, part, a, ax, if sx < 0.0 { -up_c } else { up_c }, pitch, amp);
        }
    }
    // hauberk skirt with mail, then the surcoat skirt split at the front over it
    f.add(&hauberk, 0.3);
    let skirt_mail = move |x: V3| x[2] < zt - 0.2 && x[2] > hauberk_zb - 0.6 && (x[0] - pel[0]).hypot(x[1] - pel[1]) < 5.2;
    garb::mail(&mut f, skirt_mail, v(pel[0], pel[1], 0.0), v(0.0, 0.0, 1.0), v(0.0, 1.0, 0.0), pitch, amp);
    let sc_skirt = Skirt {
        c: v(pel[0], pel[1] + 0.05, 0.0),
        rx: 3.35 * s,
        ry: 2.7 * s,
        z_top: zt + 1.2,
        z_bot: jj.knee[1.0][2] + 0.4,
        t: cfg.pick(0.7, 1.2),
        flare: 0.3,
        open: (0.12, 0.42),
        folds: (0.18, 11.0),
        hem_amp: 0.2,
        vent: 0.25,
        yaw: -14.0,
    };
    f.add(sc_skirt, 0.2);
    // surcoat body: grown over the torso, sleeveless (feathered armholes), a raised chevron
    let arms = [-1.0, 1.0].into_iter().map(|sx| (jj.sh[sx], jj.elbow[sx])).collect::<Vec<_>>();
    let neck_c = jj.neck;
    let sc_region = move |w: V3| {
        let d = zt + 0.4 - w[2];
        d.max(1.35 * s - ((w[0] - neck_c[0]).powi(2) + (w[1] - neck_c[1]).powi(2)).sqrt())
    };
    let taper = move |pt: V3| {
        let mut w: f64 = 1.0;
        for (c, e) in arms.iter().copied() {
            let ab = e - c;
            let tt = (((pt[0] - c[0]) * ab[0] + (pt[1] - c[1]) * ab[1] + (pt[2] - c[2]) * ab[2]) / ab.dot(ab)).clamp(-0.3, 1.0);
            let dd2 =
                ((pt[0] - c[0] - ab[0] * tt).powi(2) + (pt[1] - c[1] - ab[1] * tt).powi(2) + (pt[2] - c[2] - ab[2] * tt).powi(2))
                    .sqrt();
            w = w.min(((dd2 - 1.85 * s) / 0.8).clamp(0.0, 1.0));
        }
        w
    };
    let slo = v(pel[0] - 7.0, pel[1] - 7.0, zt - 0.5);
    let shi = v(pel[0] + 7.0, pel[1] + 7.0, jj.neck[2] + 1.0);
    townsfolk::shell_panel(&mut f, cfg.pick(0.45, 0.6), sc_region, slo, shi, 0.06, taper);
    garb::cloth_noise(&mut f, seed, 0.03, 1.3, &[(jj.head, 3.4 * hs), (rh, 2.0), (lh, 2.0)]);
    // chevron on the chest: a raised band in the chest frame
    let cc = pcpc(v(0.0, 0.0, -0.6));
    let (ux, uz) = (rc * v(1.0, 0.0, 0.0), up_c);
    let chev = move |w: V3| {
        let q = v(w[0] - cc[0], w[1] - cc[1], w[2] - cc[2]);
        let x = q.dot(ux);
        let z = q.dot(uz);
        let dist = (x.abs() - 0.42).min((z - 0.75).abs() - 0.4); // a plain cross
        let dist = dist.max(z - 2.6);
        let front = -q.dot(fwd_c);
        dist.max(x.abs() - 2.3).max(front).max(-2.9 - z)
    };
    townsfolk::shell_panel(&mut f, cfg.pick(0.18, 0.45), chev, cc - V3::splat(5.0), cc + V3::splat(5.0), 0.03, |_| 1.0);
    // belt, buckle, pouch, scabbard
    let wc = v(pel[0], pel[1], pel[2] + 1.55 * s);
    let belt = pose::surface_ring(&f, wc, rp * v(0.0, 0.12, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.1, 7.0, None);
    pose::add_strap(&mut f, &belt, wc, cfg.fdm_min(0.72 * s, 1.3), cfg.fdm_min(0.42, 1.0), true, 0.1, 2.5);
    if !belt.is_empty() {
        let front = belt
            .iter()
            .copied()
            .min_by(|&a, &b| a.dot(rp * v(0.0, 1.0, 0.0)).total_cmp(&b.dot(rp * v(0.0, 1.0, 0.0))))
            .expect("a point");
        let nq = human::grad(&f, front);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mb = M3([uu, nq.cross(uu), nq]);
        f.add(Cuboid(front + nq * 0.22, v(0.6, 0.55, cfg.fdm_min(0.2, 0.5)), 0.12, mb), 0.05);
        f.sub(Cuboid(front + nq * 0.44, v(0.36, 0.3, 0.2), 0.06, mb), 0.03);
        let rside = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot((rp * v(-1.0, 0.5, 0.0)).unit()).total_cmp(&b.dot((rp * v(-1.0, 0.5, 0.0)).unit())))
            .expect("a point"); // pouch on the right hip
        let nq = human::grad(&f, rside);
        let uu = v(0.0, 0.0, 1.0).cross(nq).unit();
        let mp = M3([uu, nq.cross(uu), nq]);
        let pc = rside + nq * 0.65 - v(0.0, 0.0, 0.9);
        f.add(Cuboid(pc, v(0.85, 0.95, 0.5), 0.35, mp), 0.12);
        f.add(Cuboid(pc + nq * 0.42 + v(0.0, 0.0, 0.45), v(0.88, 0.55, cfg.fdm_min(0.14, 0.5)), 0.18, mp), 0.05); // flap
        f.add(Sphere(pc + nq * 0.62 + v(0.0, 0.0, 0.05), cfg.r_feature(0.2)), 0.03);
        let lside = belt
            .iter()
            .copied()
            .max_by(|&a, &b| a.dot((rp * v(1.0, 0.1, 0.0)).unit()).total_cmp(&b.dot((rp * v(1.0, 0.1, 0.0)).unit())))
            .expect("a point"); // scabbard on the left hip
        let nq = human::grad(&f, lside);
        let dd2 = (rp * v(0.15, 0.55, -1.0)).unit();
        let top = lside + nq * 0.65;
        let mut bot = top + dd2 * 9.0;
        if bot[2] < hh + 2.0 {
            bot = top + dd2 * ((top[2] - hh - 2.0) / -dd2[2]);
        }
        biped::tube(&mut f, &[top, top.lerp(bot, 0.5), bot], &[0.62, 0.56, 0.48], 0.06, false);
        f.add(Cone(top - dd2 * 0.15, top + dd2 * 0.85, 0.72, 0.68), 0.04); // locket
        f.add(Cone(bot - dd2 * 0.9, bot + dd2 * 0.1, 0.56, 0.4), 0.04); // chape
        f.add(Sphere(bot + dd2 * 0.15, 0.42), 0.04);
        biped::tube(&mut f, &[lside + nq * 0.2, top + dd2 * 0.4], &[cfg.r_feature(0.28)], 0.06, false); // hanger
    }
    // cloak behind, from the shoulders; clasps on both shoulders
    f.add(&cloak, 0.3);
    // the cloak's top drapes over the shoulders and closes round the back of the neck: a sloping yoke from
    // the skirt's top edge up to the coif (the skirt alone ended in a flat rim with a gap round the neck),
    // a soft rolled collar at the neck, and folds fanning down from the collar over the shoulder blades
    let yc = v(pel[0] - 0.2, pel[1] + 1.2, z_sh - 1.0);
    let nk = jj.neck;
    let yoke = Union(
        vec![
            Box::new(Ellipsoid(yc, v(4.0 * s + 0.8, 2.9 * s + 0.8, 1.9 * s), basis(v(0.0, 0.0, 1.0), v(0.0, -1.0, 0.0)))),
            Box::new(Ellipsoid(nk - up_c * 0.9 * s - fwd_c * 0.25 * s, v(3.3, 2.75, 2.2) * s, rc)),
        ],
        1.2 * s,
    ); // slope up to the neck
    let behind = Plane(nk + fwd_c * 0.35 * s, fwd_c.unit());
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(v(0.0, 0.0, z_sh - 1.3), v(0.0, 0.0, -1.0).unit()), 0.3), 1.1);
    let mut col: Vec<V3> = Vec::new();
    for a in linspace(-1.5, 1.5, 13) {
        let d = (-fwd_c * a.cos() + rc * v(1.0, 0.0, 0.0) * a.sin()).unit();
        if let Some(q) = f.surface_point(nk + up_c * (0.35 * s - 0.3 * a.abs()), d, 6.0) {
            col.push(q);
        }
    }
    let cr = cfg.pick(0.48, 0.6) * s;
    for (i, (aa, bb)) in col[..col.len() - 1].iter().copied().zip(col[1..].iter().copied()).enumerate() {
        if (bb - aa).len() < 2.0 {
            // the collar thins out where it tucks under the pauldrons
            let ra = cr * 1.0_f64.min(0.45 + 0.55 * (i as f64).min(col.len() as f64 - 1.0 - i as f64) / 2.0);
            let rb = cr * 1.0_f64.min(0.45 + 0.55 * (i as f64 + 1.0).min(col.len() as f64 - 2.0 - i as f64) / 2.0);
            f.add(Cone(aa, bb, ra, rb), 0.3);
        }
    }
    if !cfg.fdm {
        for a in linspace(-1.5, 1.5, 7) {
            // folds fanning from the collar down over the yoke
            let d = (-fwd_c * a.cos() + rc * v(1.0, 0.0, 0.0) * a.sin()).unit();
            let pts = (0..4)
                .filter_map(|j| {
                    f.surface_point(nk - up_c * (0.6 + 0.8 * j as f64) * s + d * (0.4 * j as f64) * s, d - up_c * 0.2, 7.0)
                })
                .collect::<Vec<_>>();
            if pts.len() > 2 {
                biped::tube(&mut f, &pts, &vec![0.12, 0.2, 0.24, 0.24][..pts.len()], 0.15, true);
            }
        }
    }
    let mut hem: Vec<V3> = Vec::new();
    for a in common::arange(-180.0, 181.0, 10.0).map(|t| t.to_radians()) {
        if (a - (-12.0_f64).to_radians()).abs() < cloak.open.1 + 0.03 && a.abs() < PI - 0.2 {
            continue;
        }
        let d = v(a.sin(), -a.cos(), 0.0);
        let q = f.surface_point(
            v(
                pel[0] - 0.2,
                pel[1] + 1.1,
                cloak.z_bot + 0.35 + 0.3 * ((13.0_f64 / 2.0).round_ties_even() * (a - (-12.0_f64).to_radians()) + 1.3).sin(),
            ),
            d,
            10.0,
        );
        if let Some(q) = q {
            hem.push(q);
        }
    }
    for (aa, bb) in hem[..hem.len() - 1].iter().copied().zip(hem[1..].iter().copied()) {
        if (bb - aa).len() < 2.5 {
            f.add(Cone(aa, bb, cfg.pick(0.55, 0.8), cfg.pick(0.55, 0.8)), 0.25);
        }
    }
    // pauldrons: a domed cap and four lames, each plate covering the top and the outside of the arm,
    // each lame flaring a little to a proud lower edge that overlaps the next one down (no full rings)
    let pt = cfg.pick(0.02, 0.06); // near-hard unions keep the plate steps crisp
    for sx in [-1.0, 1.0] {
        let (sh, el) = (jj.sh[sx], jj.elbow[sx]);
        let ax = (el - sh).unit();
        let out = (rc * v(sx * 1.0, 0.0, 0.45)).unit();
        let outp = (out - ax * out.dot(ax)).unit();
        let dc = sh + out * 0.3 * s + up_c * 0.25;
        let cap = Ellipsoid(dc, v(2.1, 2.15, 1.12) * s, basis(out, fwd_c));
        f.add(Inter(cap, Plane(sh + ax * 1.05 * s, ax.unit()), 0.05), 0.12); // cap, its lower edge cut square
        if !cfg.fdm {
            // rolled edge along the cap's lower rim, over the outside of the arm only
            let mut rim: Vec<V3> = Vec::new();
            for aa in linspace(-1.35, 1.35, 11) {
                let d = (outp * aa.cos() + ax.cross(outp) * aa.sin()).unit();
                if let Some(q) = f.surface_point(sh + ax * 0.92 * s, d, 4.0) {
                    rim.push(q);
                }
            }
            let rim = rim.iter().copied().filter(|&q| ((q - sh).dot(ax) - 0.92 * s).abs() < 0.5).collect::<Vec<_>>();
            for (q0, q1) in rim[..rim.len() - 1].iter().copied().zip(rim[1..].iter().copied()) {
                if (q1 - q0).len() < 1.2 {
                    f.add(Cone(q0, q1, 0.13, 0.13), 0.04);
                }
            }
        }
        for kk in 0..4 {
            let t0 = (0.95 + 0.56 * kk as f64) * s;
            let (c0, c1) = (sh + ax * t0 + outp * 0.12, sh + ax * (t0 + 0.72 * s) + outp * 0.12);
            let (r0, r1) = ((1.5 - 0.09 * kk as f64) * s, (1.7 - 0.09 * kk as f64) * s);
            let lame = Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.55 * s, (-outp).unit()), 0.04);
            f.add(lame, pt);
            for aa in [-1.15_f64, 1.15] {
                // rivets near the front and back ends of each lame
                let d = (outp * aa.cos() + ax.cross(outp) * aa.sin()).unit();
                if let Some(q) = f.surface_point(c0.lerp(c1, 0.5), d, 3.0) {
                    f.add(Sphere(q, cfg.r_feature(0.12)), 0.02);
                }
            }
        }
        // poleyn on the knee
        let kn = jj.knee[sx];
        let kfw = v(jj.toe[sx][0], jj.toe[sx][1], 0.0).unit();
        f.add(
            Ellipsoid(
                kn + kfw * 0.62 * s,
                v(1.15, 0.65, 1.15) * s,
                M3([0, 1, 2].map(|i| basis(kfw, v(0.0, 0.0, 1.0)).0[[0, 2, 1][i]])),
            ),
            0.15,
        );
        f.add(Ring(kn + kfw * 0.75 * s, kfw.unit(), 0.95 * s, cfg.r_feature(0.16)), 0.04);
        let side_k = kfw.cross(v(0.0, 0.0, 1.0));
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s, v(0.45, 0.8, 0.8) * s, M3::ID), 0.2); // side wing
    }
    // gauntlets: flared cuffs
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jj.elbow[sx], jj.wrist[sx]);
        let axf = (wr - el).unit();
        f.add(Cone(wr - axf * 1.15, wr + axf * 0.2, 1.22 * s, 0.82 * s), 0.08);
        f.add(Ring(wr - axf * 1.1, axf.unit(), 1.18 * s, cfg.r_feature(0.16)), 0.03);
    }
    // coif with mail, then the head, face and helm
    f.add(&coif, 0.2);
    let ch = jj.head;
    let coif_zone = |x: V3| {
        let ql = rhrh.inv(x - ch) / hs;
        let near = (x - jj.neck).len() < 6.5;
        let face_hole = (ql[0] / 1.45).powi(2) + ((ql[1] + 2.15) / 1.6).powi(2) + ((ql[2] + 0.75) / 1.85).powi(2) < 1.0;
        let on_coif = coif.at(v(x[0], x[1], x[2])) < 0.15;
        ((near && on_coif) && !face_hole) && ql[2] < 0.6
    };
    sphere_mail(&mut f, coif_zone, ch + rhrh * v(0.0, 0.2, -0.3) * hs, rhrh, pitch * 1.08, amp * 1.15, 0.3);
    townsfolk::apply_padded(&mut f, &hb, 0.5);
    townsfolk::apply_padded(&mut f, &hd, 0.5);
    f.apply_each(&face);
    f.apply_each(&helm);
    // sword, raised upright beside the right shoulder
    let tip = rh + sax_up * (BLADE + 0.9 + GRIP / 2.0);
    arms::longsword(cfg, &mut f, tip, -sax_up, v(0.3, -1.0, 0.0), BLADE, GRIP, None, None);
    let sword_tip = tip[2] - hh;
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    // shield on the left forearm, enarmes round the forearm
    let (el, wr) = (jj.elbow[1.0], jj.wrist[1.0]);
    let fa = el.lerp(wr, 0.6);
    let sc_c = fa + sh_n * (1.05 * s + cfg.pick(0.85, 1.2) / 2.0 + 0.25);
    let (ms, _, ts) = shield(cfg, &mut f, sc_c, sh_n, v(0.0, 0.0, 1.0), seed + 5);
    // an arrow caught in the shield: the head buried in the planks, the shaft standing out at a slant,
    // a nock and three vanes at its end (FDM: a thicker shaft, two thick vanes)
    let (a_s, b_s) = (ms.0[0], ms.0[1]);
    let entry = sc_c + sh_n * ts / 2.0 + a_s * 2.3 - b_s * 1.6;
    let adir = (sh_n * 1.0 - a_s * 0.25 + b_s * 0.35).unit();
    let tail = entry + adir * 4.0;
    let shr = cfg.pick(0.34, 0.55);
    f.add(Cone(entry - adir * 0.3, tail, shr, shr), 0.1);
    f.add(Cone(entry - adir * 0.05, entry + adir * 0.35, shr * 1.7, shr), 0.12); // splintered planks round the shaft
    f.add(Sphere(tail + adir * 0.1, shr * 1.15), 0.05); // nock
    let vt = cfg.pick(0.32, 0.6);
    for ang in [0.0_f64, 2.09, 4.19].into_iter().take(cfg.choose(3, 2)) {
        let side = adir.cross(a_s).unit() * ang.cos() + a_s * ang.sin();
        let side = (side - adir * side.dot(adir)).unit();
        let vb = M3([adir.cross(side), adir, side]);
        f.add(Cuboid(tail - adir * 1.0 + side * (shr + 0.3), v(vt / 2.0, 0.85, 0.42), 0.12, vb), 0.06);
    }
    let axf = (wr - el).unit();
    for t in [0.3, 0.85] {
        let q = el.lerp(wr, t);
        f.add(Ring(q, axf.unit(), 1.05 * s, cfg.r_feature(0.3)), 0.06);
    }
    f.apply_each(&fb_l);
    f.apply_each(&fd_l);
    // gauntlet lames over the backs of the hands
    for (hand, bk) in [(rh, v(-0.75, 0.0, -0.3)), (lh, sh_n.cross(v(0.0, 0.0, 1.0)).unit() * -1.0)] {
        let bkn = bk.unit();
        for j in 0..3 {
            let Some(q) = f.surface_point(hand - bkn * 0.3 + v(0.0, 0.0, 0.0), bkn, 3.0) else { continue };
            let ax2 = (jj.wrist[if hand == lh { 1.0 } else { -1.0 }] - hand).unit();
            f.add(
                Ellipsoid(
                    q + ax2 * (0.35 + 0.42 * j as f64) * s + bkn * 0.05,
                    v(0.75, 0.24, 0.3) * s,
                    M3([0, 1, 2].map(|i| basis(bkn, ax2).0[[0, 2, 1][i]])),
                ),
                0.06,
            );
        }
    }
    f.map(|w, dist| dist.max(hh - 0.6 - w[2]));
    let m_body = f.to_solid()?;
    let crown = jj.crown[2] - hh;
    let base = textured_base(dd, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body).union(&base_props(cfg, hh)?), &[("crown", crown), ("sword_tip", sword_tip)])
}

/// A spent arrow snapped in two on the flagstones in front of the right foot (resting in the
/// joints, sunk 0.25 mm into the base so it fuses with it).
fn base_props(cfg: &Cfg, h: f64) -> Result<Manifold> {
    let mut f = Field::new(v(-11.0, -11.0, h - 1.0), v(0.0, 0.0, h + 2.0), cfg.vox(0.1));
    let r = cfg.pick(0.36, 0.55);
    let z = h + r - 0.25;
    let (a0, a1) = (v(-8.6, -3.0, z), v(-5.6, -5.8, z)); // front half with the head
    f.add(Cone(a0, a1, r, r), 0.0);
    let d = (a1 - a0).unit();
    let sd = v(-d[1], d[0], 0.0);
    let head = vec![a1 + sd * 0.55 - d * 0.1, a1 + d * 1.4, a1 - sd * 0.55 - d * 0.1];
    for (pp, qq) in [(head[0], head[1]), (head[2], head[1]), (head[0], head[2])] {
        f.add(Cone(pp, qq, cfg.pick(0.22, 0.4), cfg.pick(0.22, 0.4)), 0.15); // leaf-shaped iron head
    }
    if !cfg.fdm {
        f.sub(Cone(a0 - d * 0.4, a0 + d * 0.25 + sd * 0.15, 0.2, 0.2), 0.05); // splintered break
    }
    let (b0, b1) = (v(-4.3, -7.6, z), v(-7.0, -8.6, z)); // rear half with the fletching
    f.add(Cone(b0, b1, r, r), 0.0);
    let e = (b1 - b0).unit();
    let se = v(-e[1], e[0], 0.0);
    let vt = cfg.pick(0.35, 0.6);
    f.add(
        Cuboid((b1 + b0) / 2.0 + e * 0.6 + v(0.0, 0.0, r + 0.1), v(0.42, 0.9, vt / 2.0), 0.12, M3([se, e, v(0.0, 0.0, 1.0)])),
        0.08,
    ); // vane lying flat on top
    for sv in [-1.0, 1.0] {
        f.add(
            Cuboid((b1 + b0) / 2.0 + e * 0.6 + se * sv * (r + 0.2), v(vt / 2.0, 0.9, 0.42), 0.12, M3([se, e, v(0.0, 0.0, 1.0)])),
            0.08,
        );
    }
    Ok(f.to_solid()?)
}
