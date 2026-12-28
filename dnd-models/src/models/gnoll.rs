//! Gnoll, Medium, 25 mm base: a hyena-headed raider stalking forward on digitigrade legs, head thrown
//! back in a cackle, a crude barbed spear gripped upright in the right fist and the clawed left hand raised
//! and spread beside the head.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::rot;
use crate::geom::{M3, Pair, UP, V3, basis, frame, linspace, v};
use crate::kits::common::arange;
use crate::kits::common::{capsule_weight, smoothstep};
use crate::kits::fur::Cap;
use crate::kits::fur::fur_pass;
use crate::kits::garb::Drape;
use crate::kits::gnoll::{grip_hand, lean_arm_ops, raised_claw_hand};
use crate::kits::monster::arms::Plate;
use crate::kits::monster::bugbear::{self as bug};
use crate::kits::monster::canine;
use crate::kits::parts::polyline;
use crate::kits::{biped, bones, fur, parts};
use crate::models::gnoll::fur::LockFur;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Ellipsoid, Field, Op, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};

const S_HEAD: f64 = 1.02;
/// Large, rounded, upright hyena ear from its root b0 toward tip, the bowl opening toward n_hint:
/// a thin cupped blade with a round top (broadest above the middle), a rolled rim, a thickened base
/// folding into the skull, an inner ridge (antihelix) and a tragus at the root of the bowl. Added
/// after the fur pass so the rim stays crisp.
fn hyena_ear_ops(cfg: &Cfg, b0: V3, tip: V3, n_hint: V3, s: f64) -> Vec<Op> {
    let e = (tip - b0).unit();
    let ll = (tip - b0).len();
    let n = n_hint.perp(e);
    let sd = n.cross(e);
    let mm = M3([sd, n, e]);
    let t = cfg.pick(0.68, 1.15);
    let c = b0 + e * 0.52 * ll;
    let (wo, ho) = (0.44 * ll * s, 0.52 * ll);
    let dp = 0.3 * wo;
    let cup = EarCup { c, m: mm, wo, ho, dp, t };
    // base
    let mut ops = vec![
        add(Ellipsoid(b0 + e * 0.08 * ll - n * (dp + 0.1), v(0.62 * s, 0.38 * s, 0.3 * ll), mm), 0.3),
        add(cup.clone(), 0.25),
    ];
    let loc = |x: f64, z: f64, off: f64| c + mm * v(x, cup.mid(x, z) + off, z);
    if !cfg.fdm {
        // hair lines fanning up the back of the ear from its root
        for a in [-48.0_f64, -24.0, 0.0, 24.0, 48.0].into_iter().map(f64::to_radians).collect::<Vec<_>>() {
            let (q0, q1) = ([-0.15 * a.sin() * wo, -0.55 * ho], [0.78 * a.sin() * wo, -0.55 * ho + 1.3 * ho * a.cos() * 0.95]);
            let pts = linspace(0.0, 1.0, 5)
                .map(|k| loc(q0[0] + (q1[0] - q0[0]) * k, q0[1] + (q1[1] - q0[1]) * k, -t / 2.0))
                .collect::<Vec<_>>();
            for (p0, p1) in pts.windows(2).map(|w| (w[0], w[1])) {
                ops.push(sub(Cone(p0, p1, 0.07, 0.07), 0.03));
            }
        }
    }
    // inner ridge
    ops.push(add(
        Ellipsoid(b0 + e * 0.38 * ll - n * dp * 0.55 - sd * 0.12 * ll, v(0.24, 0.22, 0.3 * ll) * s, basis(e + sd * 0.25, n)),
        0.1,
    ));
    ops.push(add(Sphere(b0 + e * 0.2 * ll - n * dp * 0.4 + sd * 0.25 * ll, 0.3 * s), 0.1)); // tragus
    ops
}

/// One tapered tuft of bristles: from root (sunk under the surface) standing out along `out`, then
/// bending to sweep back along `sweep`, tapering to a blunt point (the printable minimum).
fn bristle(cfg: &Cfg, f: &mut Field, root: V3, out: V3, sweep: V3, ln: f64, r0: f64, rng: &mut Rng, k: f64) {
    let r_tip = cfg.pick(0.3, 0.5);
    let bend = root + out * ln * 0.55 + sweep * ln * 0.15;
    let tip = bend + out * ln * 0.2 + sweep * ln * 0.45 + rng.normal3(0.0, 0.06);
    let rm = r_tip + (r0 - r_tip) * 0.4;
    f.add(Cone(root, bend, r0, rm), k);
    f.add(Cone(bend, tip, rm, r_tip), 0.05);
}

/// Point on the inner spine curve (inside the neck and back), backward tangent and the dorsal
/// direction (perpendicular to the spine in the sagittal plane, up and back) at u.
fn mane_frame(spine: impl Fn(f64) -> V3, u: f64) -> [V3; 3] {
    let p = spine(u);
    let tang = (spine((u + 0.03).min(1.0)) - spine((u - 0.03).max(0.0))).unit();
    let tang = tang.zip(v(0.0, 1.0, 1.0), |a, b| a * b).unit();
    [p, tang, v(0.0, -tang[2], tang[1])]
}

/// Height of the mane (mm) along the spine curve: low behind the skull, tallest over the nape and
/// withers, dying out down the back.
fn mane_height(u: f64) -> f64 {
    (0.4 + 0.9 * (-((u - 0.35) / 0.2).powi(2)).exp()) * smoothstep(0.06, 0.2, u) * (1.0 - smoothstep(0.62, 0.9, u)) + 0.1
}

/// Hyena mane, solid part: a low band of hair along the spine from the back of the skull to the
/// middle of the back, raised most over the nape and withers. Returns its hair-fur regions
/// [(capsules, flow)], the hair lying up and back.
fn mane_ridge(f: &mut Field, path: impl Fn(f64) -> V3) -> Vec<(Vec<Cap>, V3)> {
    let mut regs = Vec::new();
    for u in linspace(0.1, 0.85, 28) {
        let [p, tang, up] = mane_frame(&path, u);
        let Some(sp) = fur::first_hit(f, p, up, 5.0) else { continue };
        let hgt = mane_height(u);
        let ax = (up + tang * 0.45).unit();
        f.add(Ellipsoid(sp + ax * hgt * 0.05, v(0.8, 0.9, 0.3 + hgt * 0.3), basis(ax, tang)), 0.4); // hair band
    }
    for (u0, u1) in [(0.0, 0.3), (0.3, 0.6), (0.6, 0.95)] {
        let [_, tang, up] = mane_frame(&path, (u0 + u1) / 2.0);
        regs.push((vec![(path(u0) + up * 2.2, path(u1) + up * 2.2, 1.5)], (up + tang * 0.9).unit()));
    }
    regs
}

/// Bristling hyena mane down the nape and withers: rows of tapered locks rooted on the hair band
/// along the spine, two or three to a row with a little splay, each rising off the skin and sweeping
/// back in a curve, longest over the nape and withers (the Orc Warrior's crest locks, laid along the
/// neck).
fn mane_crest(cfg: &Cfg, f: &mut Field, spine: impl Fn(f64) -> V3, rng: &mut Rng) {
    let side0 = v(1.0, 0.0, 0.0);
    let r0 = cfg.pick(0.5, 0.6);
    for (i, u) in arange(0.1, 0.64, 0.036).enumerate() {
        let [p, tang, up] = mane_frame(&spine, u);
        let hgt = mane_height(u);
        let ll = (0.55 + 0.85 * hgt) * rng.uniform(0.85, 1.12);
        let xs = if i % 2 == 0 { &[-0.32, 0.32][..] } else { &[-0.45, 0.0, 0.45] };
        for x in xs.iter().copied() {
            let d0 = (up + side0 * x * 0.7).unit();
            let Some(sp) = fur::first_hit(f, p + side0 * x * 0.6, d0, 5.0) else { continue };
            let lk = ll * rng.uniform(0.8, 1.0) * (1.0 - 0.3 * x.abs());
            let spl = side0 * (x * 0.5 + rng.uniform(-0.12, 0.12));
            let p0 = sp - d0 * 0.3;
            let p1 = sp + d0 * lk * 0.6 + tang * lk * 0.1 + spl * 0.4;
            let p2 = sp + d0 * lk * (0.85 - 0.35 * u) + tang * lk * (0.6 + 0.4 * u) + spl;
            f.apply_each(&bones::bezier_tube(p0, p1, p2, r0, cfg.r_feature(0.31), 7, 0.12));
        }
    }
}

/// Crude spear from the butt B along ax: knobbly haft, rope binding, jagged barbed head. Returns the tip.
fn barbed_spear(cfg: &Cfg, f: &mut Field, bb: V3, ax: V3, flat: V3, length: f64, rs: f64) -> V3 {
    let ax = ax.unit();
    let nn = (flat - ax * flat.dot(ax)).unit();
    let wd = nn.cross(ax);
    let tt = bb + ax * length;
    biped::tube_even(f, &linspace(0.0, length, 8).map(|t| bb + ax * t).collect::<Vec<_>>(), rs, 0.0, false);
    for (t, a) in [(0.18_f64, 0.4_f64), (0.41, 2.1), (0.63, 4.0), (0.79, 1.2)] {
        // knots in the wood
        f.add(Sphere(bb + ax * length * t + (nn * a.cos() + wd * a.sin()) * rs * 0.75, rs * 0.55), 0.12);
    }
    f.add(Cone(bb - ax * 0.05, bb + ax * 0.8, rs * 0.8, rs * 1.0), 0.08); // worn butt
    f.apply_each(&biped::rope_ops(&[tt - ax * 2.6, tt + ax * 0.2], cfg.pick(0.46, 0.64), 3.0)); // binding
    f.add(Cone(tt - ax * 0.4, tt + ax * 0.6, rs * 1.15, rs * 0.7), 0.06); // tang collar
    let ll = 6.0;
    let hw = cfg.pick(1.05, 1.2);
    // jagged blade: two pairs of backward barbs below a long point, ragged notches along the edges
    let (b1, b2) = (cfg.pick(1.45, 1.25), cfg.pick(1.35, 1.2)); // barb reach (blunter in FDM)
    let pts = vec![
        [0.0, -0.4],
        [0.5, -hw * b1],
        [0.9, -hw * 0.75],
        [1.9, -hw * 1.05],
        [2.6, -hw * b2],
        [2.9, -hw * 0.7],
        [4.0, -hw * 0.62],
        [4.3, -hw * 0.5],
        [ll, 0.0],
        [4.4, hw * 0.48],
        [4.0, hw * 0.65],
        [2.9, hw * 0.72],
        [2.6, hw * b2],
        [1.9, hw * 1.0],
        [0.9, hw * 0.78],
        [0.5, hw * b1],
        [0.0, 0.4],
    ];
    let t = cfg.pick(0.95, 1.15);
    f.add(
        Plate::new(
            tt + ax * 0.2,
            ax,
            wd,
            &pts,
            t,
            Some(cfg.pick(0.58, 0.95)),
            0.6,
            Some(&[vec![true; pts.len() - 1], vec![false]].concat()),
            0.04,
        ),
        0.05,
    );
    for sg in [-1.0, 1.0] {
        // hammered midrib
        f.add(Cone(tt + ax * 0.2 + nn * sg * t * 0.3, tt + ax * (ll - 0.8) + nn * sg * t * 0.2, cfg.r_feature(0.26), 0.1), 0.05);
    }
    if !cfg.fdm {
        for a in [1.2, 3.4] {
            // pitting on the blade faces
            for sg in [-1.0, 1.0] {
                f.sub(
                    Sphere(
                        tt + ax * (0.2 + a) + wd * 0.45 * (if a > 2.0 { 1.0 } else { -1.0 }) + nn * sg * (t * 0.5 + 0.05),
                        0.14,
                    ),
                    0.03,
                );
            }
        }
    }
    tt + ax * (ll + 0.2)
}

/// Cranial sutures on parts.skull_ops' cranium (centre c, rotation R, scale s), so the skull reads
/// as a skull from behind and above too: the sagittal suture over the crown, the coronal suture across
/// the top behind the brow, the lambdoid suture across the back, and a nuchal ridge low on the
/// occiput. Grooves are cut on the cranium ellipsoid's surface; FDM keeps only the ridge.
fn skull_sutures(cfg: &Cfg, f: &mut Field, c: V3, rr: M3, s: f64) {
    let (cen, rad) = (v(0.0, 0.2, 0.0), v(1.95, 2.3, 2.0));
    let ww = |q: V3| c + rr * q * s;
    let on = |d: V3| cen + d / d.zip(rad, |a, b| a / b).len(); // cranium surface along d
    f.add(Ellipsoid(ww(on(v(0.0, 1.0, -0.45)) - rr * v(0.0, 0.15, 0.0) * s), v(1.1, 0.22, 0.2) * s, rr), 0.1); // nuchal ridge
    if cfg.fdm {
        return;
    }
    let r = 0.09;
    // sagittal coronal lambdoid
    let lines = vec![
        linspace(0.0, 1.0, 7).map(|t| v(0.0, -0.55 + 1.6 * t, 1.0 - 0.4 * t * t)).collect::<Vec<_>>(),
        linspace(-80.0, 80.0, 9).map(f64::to_radians).map(|a| v(a.sin(), -0.3, a.cos())).collect::<Vec<_>>(),
        linspace(-85.0, 85.0, 9).map(f64::to_radians).map(|a| v(0.95 * a.sin(), 1.0, 0.5 * a.cos() + 0.1)).collect::<Vec<_>>(),
    ];
    for ln in lines.iter() {
        let pts = ln.iter().copied().map(|d| ww(on(d))).collect::<Vec<_>>();
        let mut jitter = Rng::new(pts.len() as u64);
        let pts = pts.into_iter().map(|p| p + jitter.normal3(0.0, 0.04)).collect::<Vec<_>>();
        for w in pts.windows(2) {
            f.sub(Cone(w[0], w[1], r, r), 0.03);
        }
    }
}

/// Shallow recessed hyena spots: blobs where a cellular-ish noise exceeds a threshold, in the band
/// |d| < band, fading out inside the `avoid` capsules (face, hands) and below z_min.
fn spot_pass(f: &mut Field, seed: u64, avoid: &[Cap], z_min: f64, depth: f64) {
    let n1 = Noise3::with_size(1.15, seed, 96);
    f.ripple(1.0, |p| {
        depth * smoothstep(0.28, 0.42, n1.at(p)) * (1.0 - capsule_weight(p, avoid)) * smoothstep(z_min - 0.5, z_min + 0.5, p[2])
    });
}

/// Thin cupped ear blade of thickness t in an elliptical outline (half width wo, half height ho): a flat middle whose side
/// edges curl forward. Concave toward the frame's second column; c: center of the outline; m: columns (across, bowl opening, up
/// the ear); dp: depth of the bowl.
#[derive(Clone)]
struct EarCup {
    c: V3,
    m: M3,
    wo: f64,
    ho: f64,
    dp: f64,
    t: f64,
}

impl EarCup {
    /// Local y of the middle of the blade.
    fn mid(&self, x: f64, z: f64) -> f64 {
        -self.dp * (1.0 - (x / self.wo).powi(4)) * (1.0 - 0.3 * (z / self.ho).powi(2))
    }
}

impl Prim for EarCup {
    fn bbox(&self) -> (V3, V3) {
        let r = V3::splat(self.wo.max(self.ho) + self.t + self.dp);
        (self.c - r, self.c + r)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.m.inv(p - self.c);
        let (u, w) = (x / self.wo, z / self.ho);
        let (cu, cw) = (1.0 - u.powi(4), 1.0 - 0.3 * w * w);
        let (gx, gz) = (4.0 * self.dp * u.powi(3) * cw / self.wo, 0.6 * self.dp * cu * w / self.ho);
        let face = (y - self.mid(x, z)).abs() / (1.0 + gx * gx + gz * gz).sqrt();
        let rim = (u.hypot(w) - 1.0) * self.wo.min(self.ho) + self.t / 2.0;
        face.max(0.0).hypot(rim.max(0.0)) + face.max(rim).min(0.0) - self.t / 2.0
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 211;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(cfg.pick(0.11, 0.115));
    let z_at = |z: f64| hh + z;
    let g = hh + 0.05;
    let mut rng = Rng::new(seed);
    let (mut ops, mut det, mut ears) = (Vec::new(), Vec::new(), Vec::new());
    let hunch = rot(30.0, 0.0, 0.0);
    // hunched torso: narrow waist, deep chest, sloping hyena back (high shoulders, low hips)
    // pelvis, narrow hyena hips waist chest hunched upper back high withers long thick neck, thrust forward trapezius hump: high, heavy forequarters
    ops.push(add(Ellipsoid(v(0.0, 1.4, z_at(14.4)), v(2.7, 2.3, 2.3), M3::ID), 0.0));
    ops.push(add(Ellipsoid(v(0.0, 0.2, z_at(18.0)), v(2.8, 2.2, 2.6), rot(18.0, 0.0, 0.0)), 1.4));
    ops.push(add(Ellipsoid(v(0.0, -1.5, z_at(21.6)), v(3.7, 2.9, 3.2), hunch), 1.5));
    ops.push(add(Ellipsoid(v(0.0, 0.9, z_at(23.4)), v(3.8, 2.6, 2.6), hunch), 1.5));
    ops.push(add(Ellipsoid(v(0.0, 0.4, z_at(25.0)), v(2.2, 2.0, 1.6), hunch), 1.0));
    ops.push(add(Cone(v(0.0, -1.4, z_at(23.6)), v(0.0, -4.9, z_at(26.4)), 2.25, 1.65), 0.9));
    ops.push(add(Ellipsoid(v(0.0, -1.2, z_at(25.2)), v(2.6, 2.2, 1.5), rot(-25.0, 0.0, 0.0)), 1.0));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(v(sx * 4.0, -1.2, z_at(23.6)), 1.6), 1.0)); // shoulders
        ops.push(add(Ellipsoid(v(sx * 1.6, -3.2, z_at(22.0)), v(1.6, 0.8, 1.3), rot(20.0, 0.0, sx * 12.0)), 0.8)); // pectorals
        // ribcage under the arm
        ops.push(add(Ellipsoid(v(sx * 2.2, -1.9, z_at(18.6)), v(1.0, 0.9, 2.0), rot(14.0, 0.0, sx * 8.0)), 0.8));
        ops.push(add(Ellipsoid(v(sx * 1.9, 1.8, z_at(22.4)), v(1.4, 1.0, 2.4), rot(-20.0, 0.0, sx * 14.0)), 0.8)); // lats
    }
    // head: canine kit (heavy jaw, nose tipped up in a cackle, turned a little to its left)
    let hc = v(0.25, -6.4, z_at(27.7));
    let h_r = rot(-16.0, 0.0, 9.0);
    let (hb, hd, info) = canine::head_ops(cfg, hc, h_r, S_HEAD, 1.04, 32.0, 1.2);
    ops.extend(hb);
    let hp = |q: V3| hc + h_r * q * S_HEAD;
    ops.push(add(Ellipsoid(hp(v(0.0, 0.9, 1.35)), v(0.45, 1.3, 0.5) * S_HEAD, h_r), 0.45)); // sagittal crest
    for sx in [-1.0, 1.0] {
        // masseters
        ops.push(add(Ellipsoid(hp(v(sx * 1.3, -0.3, -0.6)), v(0.55, 1.1, 0.85) * S_HEAD, h_r * rot(30.0, 0.0, 0.0)), 0.5));
        ears.extend(hyena_ear_ops(
            cfg,
            hp(v(sx * 1.2, 0.5, 1.05)),
            hp(v(sx * 1.95, 0.95, 3.35)),
            h_r * v(sx * 0.85, -1.0, 0.1),
            S_HEAD,
        ));
    }
    det.extend(hd);
    det.extend(ears);
    // robust, blunt bone-crusher teeth over the kit's slender ones (same roots), and a thick tongue
    let jo = 32.0;
    let jp = |q: V3| hp(v(0.0, -1.0, -0.9) + rot(jo, 0.0, 0.0) * (q - v(0.0, -1.0, -0.9)));
    let mh = 1.2;
    for sx in [-1.0, 1.0] {
        det.push(add(
            Cone(hp(v(sx * 0.56 * mh, -4.15, -0.9)), hp(v(sx * 0.5 * mh, -4.28, -1.7)), cfg.r_feature(0.42), cfg.r_feature(0.3)),
            0.05,
        ));
        det.push(add(
            Cone(jp(v(sx * 0.44 * mh, -4.0, -1.05)), jp(v(sx * 0.42 * mh, -3.85, -0.4)), cfg.r_feature(0.41), cfg.r_feature(0.3)),
            0.05,
        ));
        for k in 0..3 {
            let yk = -3.55 + 0.45 * k as f64;
            det.push(add(
                Cone(
                    hp(v(sx * 0.72 * mh, yk, -0.92)),
                    hp(v(sx * 0.72 * mh, yk + 0.05, -1.3)),
                    cfg.r_feature(0.4),
                    cfg.r_feature(0.36),
                ),
                0.05,
            ));
            det.push(add(
                Cone(
                    jp(v(sx * 0.58 * mh, yk + 0.1, -1.05)),
                    jp(v(sx * 0.58 * mh, yk + 0.1, -0.72)),
                    cfg.r_feature(0.4),
                    cfg.r_feature(0.36),
                ),
                0.05,
            ));
        }
    }
    for k in 0..6 {
        // incisors
        let x = (-0.45 + 0.18 * k as f64) * mh;
        det.push(add(Sphere(hp(v(x, -4.82 + 0.06 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.36)), 0.05));
        det.push(add(Sphere(jp(v(x * 0.85, -4.55 + 0.05 * (k as f64 - 2.5).abs(), -0.98)), cfg.r_feature(0.35)), 0.05));
    }
    // tongue, low in the jaw
    det.push(add(Ellipsoid(jp(v(0.0, -2.9, -1.38)), v(0.44 * mh, 1.3, 0.24) * S_HEAD, h_r * rot(jo, 0.0, 0.0)), 0.12));
    det.push(sub(Cone(jp(v(0.0, -3.9, -1.08)), jp(v(0.0, -2.4, -1.05)), 0.1, 0.1), 0.05)); // its median groove
    // mane path: crown to the middle of the back
    let mane_path = vec![
        hp(v(0.0, 1.4, 1.5)),
        v(0.0, -2.6, z_at(27.2)),
        v(0.0, 0.6, z_at(26.0)),
        v(0.0, 2.6, z_at(22.4)),
        v(0.0, 3.2, z_at(18.2)),
    ];
    let mane = polyline(&mane_path);
    // digitigrade legs: thigh, knee forward, hock high and back, compact four-toed feet; left foot leading
    let mut legs = Pair([
        [v(-2.4, 1.6, z_at(14.0)), v(-3.1, -0.6, z_at(8.6)), v(-3.3, 3.9, z_at(3.9)), v(-3.3, 3.1, g + 1.15)],
        [v(2.4, 0.9, z_at(14.0)), v(3.1, -3.4, z_at(9.0)), v(3.3, -0.8, z_at(3.9)), v(3.3, -1.6, g + 1.15)],
    ]);
    for sx in [1.0, -1.0] {
        let jt = legs[sx];
        ops.extend(biped::limb_ops(&jt, &[2.0, 1.35, 0.95, 0.85], 0.6, 1.04));
        // thigh
        ops.push(add(Ellipsoid(jt[0] + (jt[1] - jt[0]) * 0.45, v(1.95, 2.1, 2.9), basis(jt[1] - jt[0], v(0.0, -1.0, 0.0))), 0.8));
        // hamstrings
        ops.push(add(
            Ellipsoid(
                jt[0] + (jt[1] - jt[0]) * 0.55 + v(sx * 0.2, 0.9, 0.0),
                v(1.5, 1.4, 2.4),
                basis(jt[1] - jt[0], v(0.0, 1.0, 0.0)),
            ),
            0.6,
        ));
        // calf
        ops.push(add(
            Ellipsoid(
                jt[1] + (jt[2] - jt[1]) * 0.3 + v(0.0, 0.4, 0.2),
                v(1.2, 1.35, 2.0),
                basis(jt[2] - jt[1], v(0.0, 0.0, 1.0)),
            ),
            0.6,
        ));
        // hock tendon
        ops.push(add(Cone(jt[1] + (jt[2] - jt[1]) * 0.55 + v(0.0, 0.5, 0.0), jt[2] + v(0.0, 0.75, 0.1), 0.55, 0.42), 0.3));
        legs[sx] = jt;
        let (fo, fd) = bug::foot_ops(cfg, jt[3], v(0.1 * sx, -1.0, 0.0), cfg.pick(0.78, 1.0), g);
        ops.extend(fo);
        det.extend(fd);
    }
    // short bushy tail, hanging and kinked, rooted above the belt
    let tail = vec![
        v(0.0, 3.3, z_at(16.2)),
        v(0.5, 5.6, z_at(15.0)),
        v(1.2, 6.3, z_at(11.8)),
        v(1.6, 6.5, z_at(9.8)),
        v(1.5, 6.0, z_at(8.4)),
    ];
    ops.extend(bones::bezier_tube(tail[0], tail[1], tail[2], 1.0, 1.3, 9, 0.5));
    ops.extend(bones::bezier_tube(tail[2], tail[3], tail[4], 1.3, cfg.r_haft(0.6), 6, 0.4));
    let [t2, t3, t4] = [tail[2], tail[3], tail[4]];
    ops.push(add(Ellipsoid(t2 + (t3 - t2) * 0.7, v(1.45, 1.45, 1.9), basis(t3 - t2, v(0.0, 1.0, 0.0))), 0.5)); // bushy brush
    ops.push(add(Cone(t3, t4 + v(0.0, -0.1, -0.9), 1.25, cfg.pick(0.45, 0.6)), 0.5)); // brush tapering to a point
    // arms: right fist round the spear, left hand raised and clawing
    let r_grip = v(-5.6, -4.4, z_at(17.2));
    let ax_s = v(0.08, -0.28, 1.0).unit();
    let rs = cfg.r_haft(0.55);
    let o_r = (v(-1.0, 0.2, 0.0) - ax_s * v(-1.0, 0.2, 0.0).dot(ax_s)).unit();
    let mut arms = Pair([
        [v(-4.0, -1.2, z_at(23.6)), v(-6.3, -1.4, z_at(19.0)), V3::default()],
        [v(4.0, -1.2, z_at(23.6)), v(6.4, -3.2, z_at(21.6)), v(6.0, -5.6, z_at(26.0))],
    ]);
    arms[-1.0][2] = r_grip + o_r * (rs + 0.8) + (arms[-1.0][1] - r_grip).unit() * 0.9;
    for sx in [-1.0, 1.0] {
        let jt = arms[sx];
        ops.extend(lean_arm_ops(&jt, 0.82));
        arms[sx] = jt;
    }
    let (el, wr) = (arms[1.0][1], arms[1.0][2]);
    let fa = (wr - el).unit();
    let (hbb, claws) = raised_claw_hand(cfg, wr + fa * 0.95, fa, v(-0.3, -1.0, -0.1), cfg.pick(1.12, 1.25), 1.25, 1.0);
    det.extend(hbb);
    // field
    let mut f = Field::from_ops(&ops, h, 2.4);
    let spine = polyline(&[
        v(0.0, -4.3, z_at(26.5)),
        v(0.0, -2.6, z_at(25.1)),
        v(0.0, -0.6, z_at(24.1)),
        v(0.0, 1.2, z_at(22.0)),
        v(0.0, 2.0, z_at(19.0)),
    ]);
    let mane_regs = mane_ridge(&mut f, &spine);
    // fur: directional locks; short and coarse on the face and limbs, long in the mane and tail
    let sp_tail = (tail[0], tail[4], 1.9);
    // tier: height of the tufts
    let hair = |caps: Vec<Cap>, flow: V3, size: (f64, f64), amp: f64, seed: u64, (spacing, depth): (f64, f64), tier: f64| {
        LockFur::plain(&caps, flow, size.0, size.1, amp * cfg.pick(tier / 0.5, 1.0), seed).hair(cfg, seed, spacing, depth)
    };
    // end of the mane chest
    let mut regions = vec![
        hair(vec![(info.muzzle0, info.muzzle1, 1.4)], h_r * v(0.0, 1.0, 0.3), (0.3, 0.6), 0.03, seed, (0.22, 0.04), 0.5),
        hair(
            vec![(hc, info.skull, 2.5), (info.brow, info.muzzle0, 1.6)],
            h_r * v(0.0, 1.0, 0.15),
            (0.35, 0.8),
            0.05,
            seed + 1,
            (0.25, 0.05),
            0.5,
        ),
        hair(vec![(mane(0.7), mane(1.0), 1.9)], v(0.0, 0.75, -0.65), (0.45, 1.2), 0.12, seed + 2, (0.3, 0.09), 0.5),
        hair(vec![sp_tail], (tail[4] - tail[0]).unit(), (0.45, 1.5), 0.2, seed + 3, (0.32, 0.13), 0.6),
        hair(
            vec![(v(0.0, -2.8, z_at(23.0)), v(0.0, -2.4, z_at(18.5)), 2.4)],
            v(0.0, -0.15, -1.0),
            (0.45, 1.1),
            0.1,
            seed + 4,
            (0.32, 0.08),
            0.5,
        ),
    ];
    for (i, (caps, flow)) in mane_regs.into_iter().enumerate() {
        // hair standing up the crest
        regions.push(hair(caps, flow, (0.4, 1.3), 0.14, seed + 30 + i as u64, (0.3, 0.11), 0.6));
    }
    for sx in [-1.0, 1.0] {
        let [ss, ee, ww] = arms[sx];
        // cheek ruff
        regions.push(hair(
            vec![(hp(v(sx * 1.6, 0.2, -1.0)), v(sx * 1.4, -3.0, z_at(24.2)), 1.5)],
            v(sx * 0.35, 0.8, -0.6),
            (0.4, 1.0),
            0.1,
            (seed as f64 + 5.0 + sx) as u64,
            (0.32, 0.08),
            0.5,
        ));
        // shoulder
        regions.push(hair(
            vec![(ss, ss + (ee - ss) * 0.5, 2.0)],
            v(sx * 0.4, 0.2, -1.0),
            (0.4, 0.9),
            0.07,
            (seed as f64 + 8.0 + sx) as u64,
            (0.32, 0.1),
            0.5,
        ));
        // upper arm
        regions.push(hair(
            vec![(ss + (ee - ss) * 0.4, ee, 1.5)],
            ee - ss,
            (0.35, 0.8),
            0.05,
            (seed as f64 + 11.0 + sx) as u64,
            (0.26, 0.1),
            0.5,
        ));
        // forearm
        regions.push(hair(
            vec![(ee, ee + (ww - ee) * 0.85, 1.5)],
            (ee - ww).unit() + v(0.0, 0.0, -0.7),
            (0.35, 0.8),
            0.05,
            (seed as f64 + 14.0 + sx) as u64,
            (0.26, 0.1),
            0.5,
        ));
        let [hpp, kk, aa, ft] = legs[sx];
        // thigh
        regions.push(hair(
            vec![(hpp, hpp + (kk - hpp) * 0.9, 2.3)],
            v(0.0, 0.2, -1.0),
            (0.4, 0.9),
            0.06,
            (seed as f64 + 17.0 + sx) as u64,
            (0.32, 0.1),
            0.5,
        ));
        // shank
        regions.push(hair(
            vec![(kk, aa, 1.6)],
            v(0.0, 0.35, -1.0),
            (0.32, 0.7),
            0.05,
            (seed as f64 + 20.0 + sx) as u64,
            (0.26, 0.1),
            0.5,
        ));
        // metatarsus
        regions.push(hair(
            vec![(aa, ft, 1.3)],
            (ft - aa).unit(),
            (0.28, 0.5),
            0.03,
            (seed as f64 + 23.0 + sx) as u64,
            (0.22, 0.05),
            0.5,
        ));
    }
    let body_fur = hair(Vec::new(), v(0.0, 0.5, -1.0), (0.4, 0.9), 0.07, seed + 26, (0.32, 0.1), 0.5);
    let quiet = vec![(info.muzzle1, info.nose, 1.2), (info.jaw0, info.jaw1, 1.1)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.9);
    spot_pass(
        &mut f,
        seed + 6,
        &[
            (hc, info.nose, 3.6),
            (arms[1.0][1], arms[1.0][2] + fa * 3.0, 2.2),
            (arms[-1.0][1], arms[-1.0][2], 2.0),
            (mane(0.0), mane(1.0), 1.6),
        ],
        z_at(5.0),
        cfg.pick(0.07, 0.1),
    );
    f.apply_each(&det);
    f.apply_each(&claws);
    canine::surface_details(&mut f, &info);
    // erect mane crest, tail brush
    mane_crest(cfg, &mut f, spine, &mut rng);
    let tp = polyline(&tail);
    for u in [0.9_f64] {
        // a few short tufts at the tip of the brush
        let c0 = tp(u);
        let tg = (tp((u + 0.05).min(1.0)) - tp(u - 0.05)).unit();
        let (uu, vv, _) = frame(tg, UP);
        for a in linspace(0.0, 360.0, 4 + 1).take(4).map(|tt| tt + 20.0).map(f64::to_radians).collect::<Vec<_>>() {
            let rd = uu * a.cos() + vv * a.sin();
            if let Some(sp) = fur::first_hit(&f, c0, rd, 3.0) {
                bristle(
                    cfg,
                    &mut f,
                    sp - rd * 0.35,
                    (rd * 0.35 + tg).unit(),
                    tg,
                    rng.uniform(0.7, 0.95),
                    cfg.pick(0.5, 0.6),
                    &mut rng,
                    0.12,
                );
            }
        }
    }
    // hide loincloth front and back (folded, ragged hem) under a rope belt
    let th = cfg.pick(1.0, 1.45);
    for args in [
        (0.3, 2.0, 2.6, -1.6, -4.4, z_at(16.0), z_at(9.4), th, seed + 40, 2.4, 0.38, 0.6),
        (-0.1, 2.3, 2.8, 3.5, 4.8, z_at(15.8), z_at(10.2), th, seed + 41, 2.6, 0.38, 2.0),
    ] {
        let (x0, h0, h1, y0, y1, z0, z1, th, seed, lam, fold, phase) = args;
        let mut dr = Drape::new(x0, (h0, h1), (y0, y1), (z0, z1), th, seed, (lam, fold, phase));
        if cfg.fdm {
            // broader, shallower tongues on the hem
            dr.rag = (0.6 * dr.rag.0, 0.6 * dr.rag.1);
        }
        f.add(dr, 0.1);
    }
    let belt_c = v(0.0, 1.2, z_at(15.6));
    let belt = biped::rays_points(
        &f,
        &arange(0.0, 360.0, 12.0).map(f64::to_radians).map(|a| (belt_c, v(a.cos(), a.sin() * 1.0, 0.0))).collect::<Vec<_>>(),
        -0.05,
        7.0,
    );
    let loop_ = [belt.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), vec![belt[0].0]].concat();
    f.apply_each(&biped::rope_ops(&loop_, cfg.pick(0.44, 0.64), 3.2));
    if let Some(kn) = f.surface_point(belt_c, v(0.55, -1.0, 0.0), 40.0) {
        // knot and two hanging ends at the left hip
        f.add(Sphere(kn + v(0.55, -1.0, 0.0).unit() * 0.3, 0.75), 0.15);
        for dx in [-0.35, 0.4] {
            f.apply_each(&biped::rope_ops(&[kn + v(dx, -0.3, -0.3), kn + v(dx * 1.6, -0.55, -3.0)], cfg.pick(0.4, 0.62), 3.2));
            f.add(Sphere(kn + v(dx * 1.6, -0.55, -3.1), cfg.r_feature(0.42)), 0.1); // frayed knot at the end
        }
    }
    // chest strap (right shoulder to left hip), necklace of fangs
    let (a0, a1) = (v(-3.8, -1.4, z_at(24.2)), v(2.8, -0.6, z_at(16.2)));
    let rays = linspace(0.0, 1.0, 10).map(|t| (a0 + (a1 - a0) * t, v(0.0, -1.0, 0.35).unit())).collect::<Vec<_>>();
    let band = biped::rays_points(&f, &rays, 0.0, 6.0);
    biped::strap(cfg, &mut f, &band, 1.0, 0.45, 0.08, false, 0, 0.28);
    let (b0, b1) = (v(-3.4, 0.6, z_at(24.6)), v(2.6, 2.2, z_at(16.0)));
    let rays_b = linspace(0.0, 1.0, 10).map(|t| (b0 + (b1 - b0) * t, v(0.0, 1.0, 0.25).unit())).collect::<Vec<_>>();
    let band = biped::rays_points(&f, &rays_b, 0.0, 6.0);
    biped::strap(cfg, &mut f, &band, 1.0, 0.45, 0.08, false, 0, 0.28);
    let neck_c = v(0.0, -3.0, z_at(24.6));
    let nl = biped::rays_points(
        &f,
        &arange(200.0, 341.0, 14.0)
            .map(f64::to_radians)
            .map(|a| (neck_c, v(a.cos() * 1.0, -0.15 + a.sin() * 0.95, -0.55 + 0.2 * a.sin()).unit()))
            .collect::<Vec<_>>(),
        0.1,
        6.0,
    );
    if nl.len() > 2 {
        f.apply_each(&biped::rope_ops(&nl.iter().copied().map(|(p, _)| p).collect::<Vec<_>>(), cfg.pick(0.34, 0.62), 3.0));
        for (i, (p, n)) in nl[1..nl.len() - 1].iter().copied().enumerate() {
            // fangs hanging from the cord
            let down = (v(0.0, 0.0, -1.0) + n * 1.1).unit(); // tipped out off the chest
            f.add(
                Cone(p + down * 0.1, p + down * (0.75 + 0.15 * (i % 2) as f64), cfg.r_feature(0.45), cfg.r_feature(0.28)),
                0.05,
            );
        }
    }
    // spear in the right fist
    let bb = r_grip - ax_s * ((r_grip[2] - g) / ax_s[2]);
    barbed_spear(cfg, &mut f, bb, ax_s, v(1.0, 0.25, 0.0), 23.6, rs);
    let (hops, hclaws) = grip_hand(cfg, r_grip, ax_s, o_r, rs, 1.0);
    f.apply_each(&hops);
    f.apply_each(&hclaws);
    f.floor(hh - 0.6);
    let top = f.surface_point(hc + v(0.0, 0.6, 0.0), v(0.0, 0.0, 1.0), 40.0).ok_or("no skin where top belongs")?;
    let head_top = top[2] - hh;
    let m_body = f.to_solid()?;
    // ground: gnawed long bone and pebbles
    let mut gops = bones::bone(cfg, v(5.2, 6.8, hh + 0.45), v(9.4, 1.2, hh + 0.5), 0.55, 0.95);
    let (sk_c, sk_s, sk_r) = (v(-9.0, -1.9, hh + 0.9), cfg.pick(0.72, 0.8), rot(-12.0, -8.0, -22.0));
    // trophy skull, face turned to the front and 3/4 views
    gops.extend(parts::small_skull(cfg, sk_c, -22.0, -12.0, -8.0, sk_s, false, None));
    for (x, y, r) in [(-8.6, -6.0, 0.9), (-9.6, -4.6, 0.6), (8.4, -7.2, 0.75), (-6.0, 8.4, 0.8), (1.6, 9.6, 0.6)] {
        gops.push(add(Ellipsoid(v(x, y, hh - 0.1), v(r, r * 0.85, r * 0.6), rot(0.0, 0.0, x * 13.0)), 0.2));
    }
    let mut gf = Field::from_ops(&gops, cfg.vox(0.11), 0.8);
    skull_sutures(cfg, &mut gf, sk_c, sk_r, sk_s);
    for (x, y) in [(6.6, 4.9), (8.0, 3.0)] {
        // tooth marks
        gf.sub(Sphere(v(x, y, hh + 1.0), 0.22), 0.05);
    }
    gf.floor(hh - 0.6);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&gf.to_solid()?).union(&m_body), &[("head_top", head_top)])
}
