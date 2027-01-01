//! Dragon and sea serpent parts, from `detailed/young_dragon.py`: the head, its eyes and the scaly hide.
use crate::geom::{basis, interp, rot, v, M3, UP, V3};
use crate::kits::bones::bezier_tube;
use crate::kits::common::{capsule_weight, nearest, smoothstep};
use crate::kits::limbs::FlatCone;
use crate::kits::place::Local;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Ellipsoid, Field, Op};
use crate::Cfg;

/// Where to find things on a dragon's head: eyes (a point inside, the direction out), a point under the crown, and the
/// inside of the mouth from back to front.
pub struct Marks {
    pub eyes: [(V3, V3); 2],
    pub top: V3,
    pub mouth: (V3, V3),
}

/// A head: the parts under the scales, the crisp parts added after them, and where to find things on it.
pub struct Skull {
    pub body: Vec<Op>,
    pub det: Vec<Op>,
    pub marks: Marks,
}

/// Skull, jaws, teeth and forked tongue that all dragon heads share, without horns and frills. c: cranium center;
/// r0: local-to-world rotation (local -Y forward, +Z up). shape: stretch along the head's own axes, 1 for a dragon.
pub fn skull(cfg: &Cfg, c: V3, r0: M3, jaw_open: f64, shape: V3) -> Skull {
    let wide = |q: V3| q.zip(shape, |a, b| a * b);
    let p = |q: V3| c + r0 * wide(q);
    let e = |q: V3, rad: V3, rr: M3| Ellipsoid(p(q), wide(rad), r0 * rr);
    let hinge = v(0.0, 1.0, -1.15);
    let rj = rot(jaw_open, 0.0, 0.0);
    let jj = |q: V3| p(hinge + rj * (q - hinge));
    let ej = |q: V3, rad: V3| Ellipsoid(jj(q), wide(rad), r0 * rj);
    let rf = |r: f64| cfg.r_feature(r);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(e(v(0.0, 0.6, 0.25), v(2.25, 2.55, 1.95), M3::ID), 0.0)); // cranium
    body.push(add(e(v(0.0, -2.9, -0.05), v(1.65, 2.9, 1.25), M3::ID), 0.9)); // muzzle
    body.push(add(e(v(0.0, -5.7, -0.15), v(1.28, 1.25, 1.0), M3::ID), 0.6)); // snout tip
    body.push(add(Cone(p(v(0.0, -6.1, 0.7)), p(v(0.0, -1.4, 1.6)), 0.42, 0.55), 0.45)); // nasal ridge
    for sx in [-1.0, 1.0] {
        body.push(add(e(v(sx * 1.3, -1.25, 1.1), v(0.75, 1.75, 0.55), rot(0.0, sx * 10.0, sx * 8.0)), 0.45)); // brow ridge
        body.push(add(e(v(sx * 1.55, -0.9, -0.65), v(0.95, 1.7, 1.05), M3::ID), 0.55)); // cheek / jaw muscle

        // nostril flare
        body.push(add(e(v(sx * 0.62, -6.35, 0.5), v(0.42, 0.55, 0.36), M3::ID), 0.3));
    }
    body.push(sub(e(v(0.0, -3.6, -1.35), v(1.2, 3.4, 0.42), rot(jaw_open * 0.45, 0.0, 0.0)), 0.15)); // gape
    body.push(add(ej(v(0.0, -2.4, -1.75), v(1.4, 3.6, 0.62)), 0.35)); // lower jaw
    body.push(add(ej(v(0.0, -5.5, -1.75), v(0.95, 0.9, 0.55)), 0.3)); // chin
    body.push(add(ej(v(0.0, -1.6, -1.35), v(0.75, 2.2, 0.25)), 0.12)); // tongue root
    body.push(add(e(v(0.0, 1.6, -1.6), v(1.4, 1.6, 1.0), M3::ID), 0.7)); // throat

    // crisp details (after the scale pass)
    for sx in [-1.0, 1.0] {
        // nostrils
        det.push(sub(Ellipsoid(p(v(sx * 0.62, -6.72, 0.55)), v(0.2, 0.26, 0.17), r0 * rot(25.0, 0.0, sx * 25.0)), 0.06));
    }
    // forked tongue
    for sx in [-1.0, 1.0] {
        det.extend(bezier_tube(
            jj(v(0.0, -3.4, -1.25)),
            jj(v(sx * 0.15, -4.8, -1.0)),
            jj(v(sx * 0.45, -5.9, -0.7)),
            rf(0.32),
            cfg.tip(0.12),
            6,
            0.06,
        ));
    }
    // teeth: upper row pointing down, lower row pointing up, longer fangs at the front
    let n_t = cfg.pick(7.0, 5.0);
    for sx in [-1.0, 1.0] {
        for i in (0..n_t as usize).map(|i| i as f64) {
            let u = i / (n_t - 1.0);
            let y = -6.3 + 4.9 * u;
            let x = sx * (0.95 + 0.45 * u);
            let l = if i == 1.0 { 0.95 } else { 0.6 - 0.15 * u };
            det.push(add(Cone(p(v(x, y, -0.95)), p(v(x * 0.97, y - 0.08, -0.95 - l)), rf(0.24), cfg.tip(0.08)), 0.04));
            let yl = -5.9 + 4.6 * u;
            let xl = sx * (0.82 + 0.4 * u);
            let ll = if i == 1.0 { 0.85 } else { 0.5 - 0.12 * u };
            det.push(add(Cone(jj(v(xl, yl, -1.3)), jj(v(xl * 0.97, yl - 0.06, -1.3 + ll)), rf(0.22), cfg.tip(0.08)), 0.04));
        }
    }
    let marks = Marks {
        eyes: [-1.0, 1.0].map(|sx| (p(v(sx * 0.4, -1.4, 0.6)), r0 * v(sx * 0.85, -0.45, 0.25).unit())),
        top: p(v(0.0, -0.6, 0.6)),
        mouth: (p(v(0.0, -0.8, -1.2)), p(v(0.0, -5.4, -1.3))),
    };
    Skull { body, det, marks }
}

/// The curve of each main horn: root, control point, tip. shape: as for the `skull`.
pub fn horns(c: V3, r0: M3, shape: V3) -> [[V3; 3]; 2] {
    [-1.0, 1.0].map(|sx| [v(sx * 1.15, 1.3, 1.45), v(sx * 1.8, 4.1, 2.4), v(sx * 2.2, 7.0, 1.4)].map(|q| c + r0 * q.zip(shape, |a, b| a * b)))
}

/// What a head may do without.
pub struct Trim {
    /// The webs of the fan frill and the crest of the skull.
    pub fins: bool,
    pub chin: bool,
    /// Growth rings cut across the horns.
    pub rings: bool,
    /// The rays of the fan frill.
    pub rays: bool,
    /// Stretch of the head along its own axes (x across, y along, z up).
    pub shape: V3,
}

/// Head of the green dragon: swept horns, cheek horns, fan frills, chin frill and a crest of spikes.
pub fn head(cfg: &Cfg, c: V3, r0: M3, jaw_open: f64) -> Skull {
    head_with(cfg, c, r0, jaw_open, Trim { fins: true, chin: true, rings: true, rays: true, shape: V3::splat(1.0) })
}

pub fn head_with(cfg: &Cfg, c: V3, r0: M3, jaw_open: f64, trim: Trim) -> Skull {
    let mut s = skull(cfg, c, r0, jaw_open, trim.shape);
    let det = &mut s.det;
    let p = |q: V3| c + r0 * q.zip(trim.shape, |a, b| a * b);
    let hinge = v(0.0, 1.0, -1.15);
    let rj = rot(jaw_open, 0.0, 0.0);
    let jj = |q: V3| p(hinge + rj * (q - hinge));
    let rf = |r: f64| cfg.r_feature(r);
    let t_fin = cfg.pick(0.7, 1.1);
    // main horns: swept back from the top of the skull, with growth rings
    for (sx, [b0, b1, b2]) in [-1.0, 1.0].into_iter().zip(horns(c, r0, trim.shape)) {
        let at = |t: f64| b0 * (1.0 - t).powi(2) + b1 * (2.0 * (1.0 - t) * t) + b2 * (t * t);
        det.extend(bezier_tube(b0, b1, b2, 0.82, cfg.tip(0.14), 14, 0.3));
        for t in [0.18, 0.32, 0.46, 0.6].into_iter().filter(|_| trim.rings) {
            let q = at(t);
            let r = 0.82 + (cfg.tip(0.14) - 0.82) * t;
            let dq = (at(t + 0.01) - q).unit();
            det.push(sub(Ellipsoid(q, v(r + 0.25, r + 0.25, 0.08), basis(dq, UP)), 0.05));
        }
        // cheek horns: three short spikes along the back of the jaw, pointing back and out
        for (j, (y, z, l)) in [(0.3, -1.0, 1.2), (1.3, -0.75, 1.5), (2.3, -0.45, 1.25)].into_iter().enumerate() {
            let a = p(v(sx * 1.95, y, z));
            det.push(add(Cone(a, a + r0 * v(sx * 0.55, l, -0.15 * j as f64), rf(0.42), cfg.tip(0.1)), 0.15));
        }
        // fan frill behind the jaw: three webbed fins
        for (j, (dy, dz)) in [(3.0, -1.6), (3.2, -0.6), (2.8, 0.5)].into_iter().enumerate() {
            let a = p(v(sx * 1.85, 1.4, -0.9 + 0.35 * j as f64));
            let b = a + r0 * v(sx * 0.9, dy, dz);
            if trim.fins {
                det.push(add(FlatCone::new(a, b, 0.75, rf(0.22), t_fin, r0 * v(0.0, -dz, dy)).rounded(0.3 * t_fin), 0.2));
            }
            // fin ray
            if trim.rays {
                det.push(add(Cone(a, b, rf(0.3), cfg.tip(0.12)), 0.08));
            }
        }
    }
    // chin frill: a keel of short fins under the lower jaw
    for j in (0..3).map(f64::from).filter(|_| trim.chin) {
        let a = jj(v(0.0, -4.6 + 1.3 * j, -2.1));
        let b = a + r0 * rj * v(0.0, 0.9, -1.0 + 0.15 * j);
        det.push(add(FlatCone::new(a, b, 0.6, rf(0.2), t_fin, r0 * v(0.0, 1.0, 0.0)).rounded(0.3 * t_fin), 0.15));
    }
    // skull crest: small spikes along the midline behind the brow
    for j in (0..4).map(f64::from).filter(|_| trim.fins) {
        let a = p(v(0.0, 1.0 + 1.0 * j, 1.75 - 0.25 * j));
        det.push(add(
            FlatCone::new(a, a + r0 * v(0.0, 0.75, 0.75 - 0.1 * j), 0.5, rf(0.15), t_fin, r0 * v(0.0, 1.0, 0.0))
                .rounded(0.3 * t_fin),
            0.12,
        ));
    }
    s
}

/// Eye sockets, almond eyes and slit pupils on the finished hide.
pub fn eyes(f: &mut Field, marks: &Marks) {
    for (o, d) in marks.eyes {
        let Some(p) = f.surface_point(o, d, 40.0) else { continue };
        let n = d.unit();
        let m = basis(n, UP);
        f.sub(Ellipsoid(p + n * 0.05, v(0.62, 0.42, 0.42), m), 0.1); // socket under the brow
        f.add(Ellipsoid(p - n * 0.2, v(0.5, 0.36, 0.36), m), 0.04); // almond eye
        f.sub(Ellipsoid(p + n * 0.12, v(0.12, 0.34, 0.12), m), 0.03); // slit pupil
    }
}

/// Cells round the jittered points of a grid with spacing sp: a groove between them and a lip raised toward the tail.
struct Scales {
    lo: V3,
    n: [usize; 3],
    pts: Vec<V3>,
    sp: f64,
    amp: f64,
    tilt: f64,
}

impl Scales {
    fn new((lo, hi): (V3, V3), sp: f64, amp: f64, tilt: f64, salt: u64) -> Scales {
        let (lo, hi) = (lo - V3::splat(sp), hi + V3::splat(sp));
        let n: [usize; 3] = std::array::from_fn(|k| ((hi[k] - lo[k]) / sp).ceil() as usize);
        let mut rng = Rng::new(salt);
        let mut pts = Vec::with_capacity(n.iter().product());
        for x in 0..n[0] {
            for y in 0..n[1] {
                for z in 0..n[2] {
                    let j = V3(std::array::from_fn(|_| rng.uniform(-0.4, 0.4)));
                    pts.push(lo + v(x as f64, y as f64, z as f64) * sp + j * sp);
                }
            }
        }
        Scales { lo, n, pts, sp, amp, tilt }
    }
    fn at(&self, p: V3, flow: V3) -> f64 {
        // the two nearest points are at most two steps away: a point strays 0.4 of a step at most
        let c: [usize; 3] = std::array::from_fn(|k| ((p[k] - self.lo[k]) / self.sp).round().max(0.0) as usize);
        let near = |k: usize| c[k].saturating_sub(2)..(c[k] + 3).min(self.n[k]);
        let (mut a, mut b, mut q) = (f64::INFINITY, f64::INFINITY, p);
        for x in near(0) {
            for y in near(1) {
                for z in near(2) {
                    let g = self.pts[(x * self.n[1] + y) * self.n[2] + z];
                    let d = (p - g).dot(p - g);
                    if d < a {
                        (a, b, q) = (d, a, g);
                    } else if d < b {
                        b = d;
                    }
                }
            }
        }
        let edge = 1.0 - smoothstep(0.0, 0.22 * self.sp, b.sqrt() - a.sqrt());
        self.amp * edge - self.tilt * (p - q).dot(flow) / self.sp
    }
}

/// A dragon's trunk: its line, the radii, arc lengths, tangents and the directions of its back.
pub struct Trunk<'a> {
    pub p: &'a [V3],
    pub r: &'a [f64],
    pub s: &'a [f64],
    pub t: &'a [V3],
    pub back: &'a [V3],
}

/// Overlapping scales over the hide, finer on the head, neck and limbs, and transverse belly plates on the underside of
/// the throat, chest and belly. The scales fade out inside the `quiet` capsules.
pub fn scale_pass(f: &mut Field, body: &Trunk, quiet: &[(V3, V3, f64)], band: f64, seed: u64) {
    let hide = |d: f64| (d as f32).abs() < band as f32;
    let (mut lo, mut hi) = (V3::splat(f64::INFINITY), V3::splat(f64::NEG_INFINITY));
    let [_, ny, nz] = f.n;
    for (i, d) in f.d.iter().enumerate() {
        if hide(f64::from(*d)) {
            let q = f.lo + v((i / (ny * nz)) as f64, (i / nz % ny) as f64, (i % nz) as f64) * f.h;
            (lo, hi) = (lo.min(q), hi.max(q));
        }
    }
    let (fine, coarse) = (Scales::new((lo, hi), 0.5, 0.075, 0.05, seed + 1), Scales::new((lo, hi), 0.8, 0.1, 0.07, seed + 2));
    f.map(|x, d| {
        if !hide(d) {
            return d;
        }
        let (j, _) = nearest(body.p, x);
        let rel = x - body.p[j];
        let nr = rel.len() + 1e-9;
        let on_body = smoothstep(1.6, 1.15, nr / body.r[j]); // 1 on the trunk, 0 on limbs, wings and head
        let scales = on_body * coarse.at(x, body.t[j]) + (1.0 - on_body) * fine.at(x, body.t[j]);
        // belly plates (arc length 1 to 23 mm): scutes shingled toward the tail, their edges bowed into a shallow chevron
        // toward the flanks, each a little uneven, the seams fading out where they run up into the side scales
        let vent = -(rel / nr).dot(body.back[j]);
        let sj = body.s[j];
        let w = smoothstep(0.35, 0.7, vent) * on_body * smoothstep(0.5, 2.0, sj) * smoothstep(24.0, 21.0, sj);
        let side = (1.0 - vent).clamp(0.0, 1.0);
        let pitch = interp(sj, &[0.0, 8.0, 14.0, 24.0], &[0.75, 0.95, 1.25, 1.1]);
        let u = (sj + 0.9 * pitch * side.powf(1.3)) / pitch;
        let jit = 0.75 + 0.5 * ((u.floor() * 12.9898).sin() * 43758.5453).abs().fract();
        let ph = u - u.floor();
        // each scute swells toward its tail-side edge, then rolls under into the seam
        let hgt = smoothstep(0.0, 0.8, ph) * (1.0 - smoothstep(0.8, 1.0, ph));
        let disp = scales * (1.0 - w) + jit * 0.14 * (0.5 - hgt) * w;
        d + disp * (1.0 - capsule_weight(x, quiet))
    });
}

/// Head of a dragon just hatched, in the frame h: about 2.7 wide, the snout 2.3 along -y, big eyes, stubs of horns, the mouth a
/// little open at z = -0.76 (Field Forge, Beacon Tower).
pub fn whelp_head(cfg: &Cfg, h: &Local) -> Vec<Op> {
    let mut o = vec![
        add(h.sphere([0.0, 0.0, 0.0], 1.35), 0.2),
        add(h.ell([0.0, -1.25, -0.2], [0.85, 1.05, 0.52]), 0.2),
        add(h.cone([0.0, -0.4, -0.85], [0.0, -1.6, -1.2], 0.55, 0.38), 0.12),
        sub(h.ell([0.0, -1.75, -0.76], [0.62, 0.8, cfg.pick(0.17, 0.2)]), 0.04),
    ];
    for s in [-1.0, 1.0] {
        o.push(add(h.sphere([0.36 * s, -2.0, 0.08], 0.28), 0.1));
        o.push(add(h.sphere([0.8 * s, -0.85, 0.3], 0.46), 0.03));
        if !cfg.fdm {
            o.push(sub(h.sphere([0.4 * s, -2.28, 0.14], 0.12), 0.03));
            o.push(sub(h.sphere([0.84 * s, -1.31, 0.42], 0.17), 0.02));
        }
        o.push(add(h.cone([1.1 * s, 0.3, 0.0], [2.2 * s, 0.75, 0.5], 0.48, cfg.pick(0.32, 0.5)), 0.1));
    }
    o
}
