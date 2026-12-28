//! Giant Bat (#70), Medium, 25 mm base: a big carnivorous bat (spectral-bat / flying-fox build) swoops
//! onto a stalagmite, wings raised in a V, mouth open in a screech.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{basis, interp, linspace, rot, v, M3, V3};
use crate::kits::bones;
use crate::kits::fur::{fur_pass, Cap, LockFur};
use crate::kits::limbs::FlatCone;
use crate::kits::monster::num::{arclen, interp3};
use crate::kits::parts::{polyline, Slab};
use crate::noise::Noise3;
use crate::sdf::{add, ops_bounds, sub, Cone, Displace, Ellipsoid, Field, Op, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

fn lerp(a: V3, b: V3, t: f64) -> V3 {
    a + (b - a) * t
}

/// Tapered tube through pts: one primitive (undead.Tube, exact round cones), so the bone or line is
/// smooth through its joints. Blending each short cone on its own left a bead at every joint, and the
/// finger bones, rims and stretch lines read as strings of pearls.
fn chain_ops(pts: &[V3], radii: &[f64], k: f64) -> Vec<Op> {
    vec![add(Tube::new(pts, radii, true), k)]
}

/// Membrane between two edge curves that start together. Its free edge is scalloped inward by `scallop` (fraction of u) at
/// mid v; the sheet billows by `sag` along its normal toward `hint`. closed: the edges also end together.
struct Panel<F> {
    edges: [F; 2],
    t: f64,
    scallop: f64,
    sag: f64,
    n: V3,
    closed: bool,
}

impl<F: Fn(f64) -> V3> Panel<F> {
    fn new(a: F, b: F, t: f64, scallop: f64, sag: f64, hint: V3) -> Self {
        let n = (a(0.6) - a(0.0)).cross(b(0.6) - a(0.0)).unit();
        Panel { edges: [a, b], t, scallop, sag, n: if n.dot(hint) < 0.0 { -n } else { n }, closed: false }
    }
    /// The point at s (0..1, to the free edge) and w (0..1, from edge to edge).
    fn at(&self, s: f64, w: f64) -> V3 {
        let u = s * (1.0 - self.scallop * (PI * w).sin());
        let billow = if self.closed { (PI * u).sin() } else { (0.5 * PI * (u * 1.25).min(1.0)).sin() };
        self.edges[0](u) * (1.0 - w) + self.edges[1](u) * w + self.n * self.sag * (PI * w).sin() * billow
    }
    /// The sheet as nu x nv cells of two slabs.
    fn sheet(&self, nu: usize, nv: usize) -> Vec<Op> {
        let q = |i: usize, j: usize| self.at(i as f64 / nu as f64, j as f64 / nv as f64);
        let cells = (0..nu).flat_map(|i| (0..nv).map(move |j| (i, j)));
        let slabs = cells.flat_map(|(i, j)| [[q(i, j), q(i + 1, j), q(i + 1, j + 1)], [q(i, j), q(i + 1, j + 1), q(i, j + 1)]]);
        let real = slabs.filter(|t| (t[1] - t[0]).cross(t[2] - t[0]).len() > 1e-4);
        real.map(|t| add(Slab(t, self.t), 0.05)).collect()
    }
    /// Raised line of n points on the sheet through the points sv = (s, w), proud on both faces: veins, stretch lines, the rim.
    fn line(&self, sv: &[[f64; 2]], r0: f64, r1: f64, n: usize) -> Op {
        let way = sv.iter().map(|q| v(q[0], q[1], 0.0)).collect::<Vec<_>>();
        let l = arclen(&way);
        let q = linspace(0.0, 1.0, n).map(|t| interp3(t * l[l.len() - 1], &l, &way));
        let pts = q.map(|q| self.at(q[0], q[1])).collect::<Vec<_>>();
        add(Tube::new(&pts, &linspace(r0, r1, n).collect::<Vec<_>>(), true), 0.03)
    }
}

/// What the rest of the bat needs of its head.
struct Marks {
    eyes: [(V3, V3); 2],
    skull: V3,
    muzzle: [V3; 2],
    jaw: [V3; 2],
}

/// Bat head. c: cranium centre; R: local-to-world rotation (local -Y forward).
/// Returns (body ops, detail ops, info).
fn head_ops(cfg: &Cfg, c: V3, rrr: M3, jaw_open: f64) -> (Vec<Op>, Vec<Op>, Marks) {
    let cc = c;
    let pp = |q: V3| cc + rrr * q;
    let ee = |q: V3, rad: V3, rr: M3| Ellipsoid(pp(q), rad, rrr * rr);
    let hinge = v(0.0, -0.2, -0.85);
    let rj = rot(jaw_open, 0.0, 0.0);
    let jt = |q: V3| pp(hinge + rj * (q - hinge));
    let ej = |q: V3, rad: V3| Ellipsoid(jt(q), rad, rrr * rj);
    let (mut body, mut det) = (Vec::new(), Vec::new());
    body.push(add(ee(v(0.0, 0.35, 0.25), v(1.6, 1.65, 1.45), M3::ID), 0.0)); // domed braincase
    body.push(add(ee(v(0.0, -0.9, -0.1), v(1.2, 1.1, 1.0), M3::ID), 0.6)); // forehead falling to the muzzle
    body.push(add(ee(v(0.0, -1.85, -0.35), v(0.85, 1.25, 0.72), rot(-6.0, 0.0, 0.0)), 0.45)); // long muzzle
    body.push(add(ee(v(0.0, -2.85, -0.38), v(0.55, 0.55, 0.5), M3::ID), 0.3)); // snout tip
    for sx in [-1.0, 1.0] {
        body.push(add(ee(v(sx * 1.05, -0.35, -0.5), v(0.72, 0.95, 0.75), M3::ID), 0.45)); // masseter / cheek
        body.push(add(ee(v(sx * 0.55, -2.25, -0.72), v(0.34, 1.0, 0.3), rot(-8.0, 0.0, sx * 6.0)), 0.2));
        // upper lip
    }
    body.push(sub(ee(v(0.0, -2.1, -1.0), v(0.62, 1.55, 0.28), rot(jaw_open * 0.45, 0.0, 0.0)), 0.1)); // gape
    body.push(add(ej(v(0.0, -1.4, -1.38), v(0.72, 1.45, 0.36)), 0.3)); // lower jaw
    body.push(add(ej(v(0.0, -2.55, -1.32), v(0.45, 0.45, 0.3)), 0.2)); // chin
    body.push(add(ej(v(0.0, -1.6, -1.12), v(0.4, 1.0, 0.18)), 0.08)); // tongue
                                                                      // crisp details (after the fur pass)
    det.push(add(ee(v(0.0, -3.28, -0.3), v(0.5, 0.2, 0.32), M3::ID), 0.1)); // nose pad
    det.push(add(ee(v(0.0, -3.22, -0.55), v(0.55, 0.22, 0.12), M3::ID), 0.08)); // horseshoe below the nostrils
    for sx in [-1.0, 1.0] {
        det.push(add(ee(v(sx * 0.46, -3.15, -0.3), v(0.12, 0.2, 0.3), M3::ID), 0.06)); // horseshoe sides
                                                                                       // nostrils
        det.push(sub(Ellipsoid(pp(v(sx * 0.2, -3.5, -0.32)), v(0.11, 0.2, 0.13), rrr * rot(0.0, 0.0, -sx * 25.0)), 0.03));
    }
    let lt = cfg.pick(0.65, 1.1);
    let side = rrr * v(1.0, 0.0, 0.0);
    // lancet
    det.push(add(
        FlatCone::new(pp(v(0.0, -3.32, -0.1)), pp(v(0.0, -3.24, 0.7)), 0.4, cfg.tip(0.08), lt, side).rounded(0.25 * lt),
        0.1,
    ));
    // its midrib
    det.push(add(Cone(pp(v(0.0, -3.38, -0.05)), pp(v(0.0, -3.32, 0.45)), cfg.r_feature(0.14), cfg.r_feature(0.1)), 0.05));
    for sx in [-1.0, 1.0] {
        // long upper canines, lower canines, small incisors between, cheek teeth behind
        det.push(add(
            Cone(pp(v(sx * 0.46, -2.75, -0.8)), pp(v(sx * 0.42, -2.85, -1.75)), cfg.r_feature(0.25), cfg.tip(0.1)),
            0.04,
        ));
        det.push(add(
            Cone(jt(v(sx * 0.38, -2.45, -1.15)), jt(v(sx * 0.36, -2.55, -0.4)), cfg.r_feature(0.22), cfg.tip(0.1)),
            0.04,
        ));
        det.push(add(
            Cone(pp(v(sx * 0.16, -2.92, -0.82)), pp(v(sx * 0.16, -2.95, -1.12)), cfg.r_feature(0.15), cfg.r_feature(0.12)),
            0.03,
        ));
        for kk in 0..3 {
            let y = -2.25 + 0.45 * kk as f64;
            det.push(add(
                Cone(pp(v(sx * 0.6, y, -0.82)), pp(v(sx * 0.6, y, -1.12)), cfg.r_feature(0.19), cfg.r_feature(0.14)),
                0.03,
            ));
            det.push(add(
                Cone(
                    jt(v(sx * 0.52, y + 0.15, -1.2)),
                    jt(v(sx * 0.52, y + 0.15, -0.92)),
                    cfg.r_feature(0.18),
                    cfg.r_feature(0.14),
                ),
                0.03,
            ));
        }
        // ears: large, rounded, cupped forward and out, with transverse ribs inside, a thick rim and a
        // pointed tragus in front of the opening
        let b0 = pp(v(sx * 1.05, 0.45, 1.0));
        let mid = pp(v(sx * 1.85, 0.35, 2.85));
        let tip = pp(v(sx * 2.35, 0.95, 4.35));
        let opening = rrr * v(sx * 0.45, -1.0, 0.05).unit();
        let sd = opening.cross(tip - b0);
        let t = cfg.pick(0.85, 1.2);
        det.push(add(FlatCone::new(b0, mid, 1.45, 1.2, t, sd).rounded(0.35 * t), 0.35));
        det.push(add(FlatCone::new(mid, tip, 1.2, cfg.r_feature(0.42), t, sd).rounded(0.35 * t), 0.35));
        let cut = opening * (t * 0.5 + 0.18);
        det.push(sub(FlatCone::new(b0 + (mid - b0) * 0.1 + cut, mid + cut, 1.0, 0.86, 0.7, sd), 0.25));
        det.push(sub(FlatCone::new(mid + cut, mid + (tip - mid) * 0.78 + cut, 0.86, 0.3, 0.7, sd), 0.25));
        let ax = (tip - b0).unit();
        let wv = (sd - ax * sd.dot(ax)).unit();
        let ll = (tip - b0).len();
        for kk in 0..cfg.choose(5, 3) {
            // transverse ribs, arched toward the tip
            let f = 0.24 + kk as f64 * cfg.pick(0.12, 0.2);
            let q = b0 + ax * ll * f + opening * 0.3;
            let hw = (1.0 - 0.8 * f) * 0.85;
            det.extend(bones::bezier_tube(
                q - wv * hw * 0.8 - ax * 0.08,
                q + ax * 0.32,
                q + wv * hw * 0.8 - ax * 0.08,
                cfg.r_feature(0.14),
                cfg.r_feature(0.14),
                6,
                0.05,
            ));
        }
        let trag0 = b0 + opening * 0.45 - ax * 0.15 + wv * 0.6;
        // tragus
        det.push(add(
            FlatCone::new(trag0, trag0 + ax * 0.8 + wv * 0.1 + opening * 0.2, 0.36, cfg.tip(0.06), cfg.pick(0.6, 1.0), sd),
            0.12,
        ));
    }
    let eyes = [-1.0, 1.0].map(|sx| (pp(v(sx * 0.62, -1.05, 0.3)), rrr * v(sx * 0.75, -0.7, 0.25).unit()));
    let marks = Marks {
        eyes,
        skull: pp(v(0.0, 0.4, 0.3)),
        muzzle: [pp(v(0.0, -1.2, -0.3)), pp(v(0.0, -3.0, -0.4))],
        jaw: [jt(v(0.0, -1.0, -1.4)), jt(v(0.0, -2.6, -1.35))],
    };
    (body, det, marks)
}

fn eye_details(f: &mut Field, marks: &Marks) {
    for (o, d) in marks.eyes {
        let Some(p) = f.surface_point(o, d, 40.0) else { continue };
        let n = d.unit();
        let re = basis(n, v(0.0, 0.0, 1.0));
        f.sub(Ellipsoid(p + n * 0.05, v(0.36, 0.3, 0.3), re), 0.08); // socket
        f.add(Sphere(p - n * 0.16, 0.26), 0.03); // small beady eye, set in the fur
    }
}

/// One wing (sx = +1 left, -1 right). Returns (bone ops, membrane ops, leg joints).
fn wing(cfg: &Cfg, sx: f64, hh: f64) -> (Vec<Op>, Vec<Op>, [V3; 3]) {
    let z = |x: f64, y: f64, zz: f64| v(sx * x, y, hh + zz);
    let (sh, el, wr) = (z(1.55, -0.3, 25.3), z(4.3, 1.7, 26.6), z(7.5, -0.9, 30.6));
    let (hip, knee, ank) = (z(1.1, 1.9, 20.5), z(2.3, 3.4, 19.7), z(0.85, 2.4, 17.95));
    // digits 2-5: wrist, metacarpal-phalangeal knuckle, interphalangeal knuckle, tip; bowed a little
    // toward the underside (-Y) so the sheet between them cups
    // short, along the leading edge
    let diam = [
        [wr, z(8.7, -1.95, 33.1), z(9.35, -2.05, 34.3), z(9.7, -1.95, 34.95)],
        [wr, z(9.55, -1.75, 33.9), z(10.75, -1.8, 36.1), z(11.4, -1.1, 37.7)],
        [wr, z(10.1, -0.3, 32.3), z(11.2, 0.5, 31.9), z(11.55, 1.6, 30.9)],
        [wr, z(9.35, 1.35, 29.2), z(10.15, 2.8, 27.6), z(10.4, 4.1, 26.2)],
    ];
    let t_mem = cfg.pick(0.85, 1.1);
    let hint = v(0.0, 1.0, -0.2);
    let (mut bones, mut mem) = (Vec::new(), Vec::new());
    // humerus (thick, with the deltoid crest), elbow, long forearm swelling near the elbow, wrist
    bones.extend(chain_ops(&[sh, lerp(sh, el, 0.45) + v(0.0, 0.0, 0.15), el], &[0.82, 0.62, 0.5], 0.3));
    bones.push(add(Ellipsoid(el, v(0.55, 0.5, 0.5), M3::ID), 0.2));
    bones.extend(chain_ops(&[el, lerp(el, wr, 0.3), wr], &[cfg.r_haft(0.55), cfg.r_haft(0.45), cfg.r_haft(0.42)], 0.15));
    bones.push(add(Ellipsoid(lerp(el, wr, 0.22), v(0.6, 0.6, 0.6), M3::ID), 0.35)); // forearm muscles
                                                                                    // wrist, drawn out along the forearm
    bones.push(add(Ellipsoid(wr, v(0.5, 0.5, 0.62), basis(wr - el, v(0.0, 1.0, 0.0))), 0.15));
    // thumb: short metacarpal and phalanx forward of the wrist, ending in a hooked claw
    let th0 = wr + v(sx * 0.15, -0.55, 0.35);
    let th1 = wr + v(sx * 0.3, -1.25, 0.8);
    bones.extend(chain_ops(&[wr, th0, th1], &[0.42, cfg.r_feature(0.36), cfg.r_feature(0.32)], 0.08));
    bones.push(add(Sphere(th0, cfg.r_feature(0.4)), 0.06));
    bones.extend(bones::bezier_tube(
        th1,
        th1 + v(sx * 0.05, -0.55, 0.15),
        th1 + v(0.0, -0.65, -0.45),
        cfg.r_feature(0.3),
        cfg.tip(0.12),
        6,
        0.04,
    ));
    // fingers: tapered bones with knuckle swellings
    // (the bones stand proud of the membrane on both faces: radius over half its thickness)
    let rb = t_mem / 2.0;
    for (i, dg) in diam.iter().enumerate() {
        let r0 = rb + (if i > 0 { 0.22 } else { 0.18 });
        let rs = [r0, rb + 0.13, rb + 0.1, rb + 0.04];
        bones.extend(chain_ops(dg, &rs, 0.06));
        for (j, [dr, k]) in [(1, [0.13, 0.12]), (2, [0.09, 0.1])] {
            // knuckles: low swellings drawn out along the bone
            let ax = (dg[j + 1] - dg[j - 1]).unit();
            bones.push(add(Ellipsoid(dg[j], v(rs[j] + dr, rs[j] + dr, rs[j] + 0.32), basis(ax, v(0.0, 1.0, 0.0))), k));
        }
    }
    // membranes
    let dpl = diam.iter().map(|dg| polyline(dg)).collect::<Vec<_>>();
    let mut panels = Vec::new();
    let front = lerp(sh, wr, 0.5) + v(0.0, -0.35, 0.65);
    let mut pro = Panel::new(polyline(&[sh, front, wr]), polyline(&[sh, el, wr]), t_mem, 0.0, 0.2, hint);
    pro.closed = true;
    mem.extend(pro.sheet(8, 3));
    mem.push(pro.line(&[[0.08, 0.0], [0.5, 0.0], [0.92, 0.0]], t_mem / 2.0 + 0.12, t_mem / 2.0 + 0.12, 8)); // leading-edge rim
    let dmin = Panel::new(dpl[0].clone(), polyline(&diam[1][..3]), t_mem, 0.05, 0.1, hint);
    mem.extend(dmin.sheet(8, 2));
    for i in [1, 2] {
        panels.push(Panel::new(dpl[i].clone(), dpl[i + 1].clone(), t_mem, 0.32, 0.55, hint));
    }
    for p in &panels {
        mem.extend(p.sheet(16, 8));
    }
    let plag = Panel::new(
        polyline(&[&[sh, el, wr], &diam[3][1..]].concat()),
        polyline(&[sh, z(1.65, 0.6, 23.0), hip, knee, ank]),
        t_mem,
        0.26,
        1.0,
        hint,
    );
    mem.extend(plag.sheet(20, 9));
    panels.push(plag);
    let plag = &panels[2];
    // trailing-edge rim, elastin stretch lines across the sheet, veins
    let rim = t_mem / 2.0 + 0.1;
    let line = t_mem / 2.0 + 0.08;
    for p in &panels {
        mem.push(p.line(&linspace(0.04, 0.96, 9).map(|vv| [1.0, vv]).collect::<Vec<_>>(), rim, rim, 14));
    }
    for p in &panels[..2] {
        for s in [0.42, 0.56, 0.7, 0.84] {
            mem.push(p.line(&[[s, 0.08], [s + 0.03, 0.5], [s, 0.92]], line, line, 9));
        }
        mem.push(p.line(&[[0.12, 0.5], [0.45, 0.42], [0.75, 0.55]], line + 0.03, line, 8));
        // vein
    }
    for s in [0.5, 0.62, 0.74, 0.86] {
        // plagiopatagium: stretch lines along the span
        mem.push(plag.line(&[[s, 0.1], [s + 0.02, 0.5], [s, 0.9]], line, line, 12));
    }
    for [v0, v1] in [[0.75, 0.35], [0.85, 0.6]] {
        // veins running out from the flank, branching
        mem.push(plag.line(&[[0.3, 0.95], [0.42, (v0 + 0.95) / 2.0], [0.55, v0]], line + 0.04, line, 9));
        mem.push(plag.line(&[[0.55, v0], [0.7, v1], [0.82, v1 - 0.12]], line, line, 8));
        mem.push(plag.line(&[[0.55, v0], [0.72, v0 + 0.08]], line, line, 5));
    }
    (bones, mem, [hip, knee, ank])
}

/// Hind foot gripping the stalagmite tip: short sole, five equal toes curled over the rim, each
/// with a knuckle and a strongly hooked, laterally flattened claw.
fn foot_ops(cfg: &Cfg, sx: f64, ank: V3, top: V3) -> Vec<Op> {
    let mut ops = vec![add(Ellipsoid(ank + v(sx * 0.25, 0.0, -0.3), v(0.55, 0.7, 0.42), M3::ID), 0.2)];
    for yk in [-0.6, -0.3, 0.0, 0.3, 0.6] {
        let b = ank + v(sx * 0.3, yk * 0.75, -0.4);
        let e = v(sx * 1.3, top[1] + yk * 1.2, top[2] - 0.7);
        let kn = (b + e) / 2.0 + v(sx * 0.1, 0.0, 0.35);
        ops.extend(chain_ops(&[b, kn, e], &[cfg.r_feature(0.3), cfg.r_feature(0.29), cfg.r_feature(0.27)], 0.06));
        ops.push(add(Sphere(kn, cfg.r_feature(0.32)), 0.04));
        let c1 = e + v(sx * 0.28, yk * 0.1, -0.4);
        let c2 = e + v(sx * -0.1, yk * 0.1, -0.95);
        ops.extend(bones::bezier_tube(e, c1, c2, cfg.r_feature(0.27), cfg.tip(0.11), 7, 0.04));
    }
    ops
}

/// Stalagmite rising from the base to the bat's feet: a leaning, slightly sinuous dripstone with
/// flowstone growth tiers, vertical drip flutes and a draped skirt, satellite stalagmites at its foot.
fn stalagmite_ops(hh: f64, seed: u64) -> Vec<Op> {
    let (n1, n2, n3) = (Noise3::new(1.4, seed), Noise3::new(0.5, seed + 1), Noise3::new(3.0, seed + 2));
    let axis = [
        (v(0.0, 0.5, hh - 0.6), 3.7),
        (v(0.3, 0.9, hh + 3.5), 2.55),
        (v(-0.1, 1.5, hh + 8.0), 2.0),
        (v(0.15, 2.05, hh + 12.5), 1.6),
        (v(0.0, 2.3, hh + 16.0), 1.35),
    ];
    let za = axis.iter().map(|(a, _)| a[2]).collect::<Vec<_>>();
    let xa = axis.iter().map(|(a, _)| a[0]).collect::<Vec<_>>();
    let ya = axis.iter().map(|(a, _)| a[1]).collect::<Vec<_>>();
    let disp = Arc::new(move |p: V3| {
        let (cx, cy) = (interp(p[2], &za, &xa), interp(p[2], &za, &ya));
        let th = (p[1] - cy).atan2(p[0] - cx);
        let w = n3.at(v(p[0], p[1], p[2] * 0.4));
        // irregular flowstone growth tiers: soft lips that come and go round the column
        let lip = (n2.at(v(p[0] * 0.6, p[1] * 0.6, p[2] * 0.3)) + 0.3).clamp(0.0, 1.0);
        let tiers = -0.2 * lip * (p[2] * 1.25 + 2.4 * w).sin().powi(4);
        let flutes = 0.1 * (3.5 * th + 1.6 * n1.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 0.12))).sin().abs(); // drip flutes
        tiers + flutes - 0.22 * n3.at(v(p[0] * 0.5, p[1] * 0.5, p[2] * 0.35)) + 0.08 * n1.at(p)
    });
    let disp = move |p: V3| disp(p);
    let mut ops = Vec::new();
    for ((a, ra), (b, rb)) in axis.windows(2).map(|w| (w[0], w[1])) {
        ops.push(add(Displace(Cone(a, b, ra, rb), disp.clone(), 0.45), 0.7));
    }
    ops.push(add(Displace(Sphere(axis[axis.len() - 1].0, 1.38), disp.clone(), 0.45), 0.4)); // rounded tip
    for [th, rr] in [[0.3_f64, 1.3_f64], [1.9, 1.1], [3.4, 1.4], [4.8, 1.0]] {
        // flowstone skirt lobes
        let c = v(th.cos() * 3.0, 0.5 + th.sin() * 3.0, hh + 0.1);
        ops.push(add(Displace(Ellipsoid(c, v(rr, rr, 0.75), rot(0.0, 0.0, th.to_degrees())), disp.clone(), 0.45), 0.9));
    }
    for [x, y, h, r] in [[4.0, -2.6, 3.4, 1.15], [-3.8, 2.9, 5.0, 1.3], [1.6, 5.3, 2.4, 0.95], [-5.0, -1.4, 1.8, 0.85]] {
        let (a, m, b) = (v(x, y, hh - 0.3), v(x * 1.01, y * 1.01, hh + h * 0.4), v(x * 1.03, y * 1.03, hh + h));
        ops.push(add(Displace(Cone(a, m, r, r * 0.62), disp.clone(), 0.45), 0.5));
        ops.push(add(Displace(Cone(m, b, r * 0.62, (r * 0.3).max(0.32)), disp.clone(), 0.45), 0.35));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 7;
    let diam = 25.0;
    let (_, hh, _) = base_dims(diam);
    let h = cfg.vox(0.09);
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    // torso: compact, deep flight chest with big pectorals, short abdomen tucked toward the hips
    // chest pectorals abdomen neck
    ops.push(add(Ellipsoid(v(0.0, -0.15, hh + 23.9), v(2.05, 1.8, 2.3), rot(22.0, 0.0, 0.0)), 0.0));
    ops.push(add(Ellipsoid(v(0.0, -0.7, hh + 24.2), v(2.15, 1.35, 1.7), M3::ID), 0.7));
    ops.push(add(Ellipsoid(v(0.0, 1.2, hh + 21.5), v(1.45, 1.35, 1.9), rot(28.0, 0.0, 0.0)), 0.8));
    ops.push(add(Ellipsoid(v(0.0, -1.05, hh + 26.2), v(1.45, 1.35, 1.3), M3::ID), 0.7));
    for sx in [-1.0, 1.0] {
        ops.push(add(Sphere(v(sx * 1.5, -0.3, hh + 25.3), 0.95), 0.6)); // shoulder joints
    }
    let head_c = v(0.0, -2.0, hh + 28.4);
    let head_r = rot(-12.0, 0.0, 0.0);
    let (hb, hd, info) = head_ops(cfg, head_c, head_r, 32.0);
    ops.extend(hb);
    det.extend(hd);
    let mut legs = Vec::new();
    for sx in [-1.0, 1.0] {
        let (bones, mem, [hip, knee, ank]) = wing(cfg, sx, hh);
        legs.push([hip, knee, ank]);
        ops.push(add(Cone(hip, knee, 0.6, 0.45), 0.3)); // thigh, in the plagiopatagium
        det.push(add(Cone(knee, ank, cfg.r_haft(0.45), cfg.r_haft(0.45)), 0.15));
        det.push(add(Ellipsoid(knee, v(0.5, 0.5, 0.5), M3::ID), 0.15));
        det.extend(bones);
        det.extend(mem);
        det.extend(foot_ops(cfg, sx, ank, v(0.0, 2.3, hh + 17.35)));
    }
    // uropatagium between the legs, the calcar spurs along its edge and a short tail down its middle
    let ([hl, kl, al], [hr, kr, ar]) = (legs[0], legs[1]);
    let t_mem = cfg.pick(0.85, 1.1);
    let uro = Panel::new(polyline(&[hl, kl, al]), polyline(&[hr, kr, ar]), t_mem, 0.22, 0.4, v(0.0, 1.0, 0.0));
    det.extend(uro.sheet(10, 10));
    det.push(uro.line(
        &linspace(0.04, 0.96, 9).map(|vv| [1.0, vv]).collect::<Vec<_>>(),
        t_mem / 2.0 + 0.1,
        t_mem / 2.0 + 0.1,
        12,
    ));
    for s in [0.45, 0.65] {
        det.push(uro.line(&[[s, 0.1], [s - 0.08, 0.5], [s, 0.9]], t_mem / 2.0 + 0.08, t_mem / 2.0 + 0.08, 9));
    }
    for (w0, w1) in [(0.0, 0.18), (1.0, 0.82)] {
        // calcar
        det.push(uro.line(&[[1.0, w0], [0.97, w1]], cfg.r_feature(0.3), cfg.r_feature(0.22), 4));
    }
    det.extend(bones::bezier_tube(
        v(0.0, 2.6, hh + 20.2),
        v(0.0, 3.4, hh + 19.4),
        v(0.0, 3.25, hh + 18.4),
        0.48,
        cfg.r_haft(0.45),
        6,
        0.15,
    ));
    let spire = stalagmite_ops(hh, seed);
    // field
    let boxes = [&ops, &det, &spire].map(|ops| ops_bounds(ops));
    let lo = boxes.iter().fold(boxes[0].0, |m, b| m.min(b.0)) - V3::splat(1.0);
    let hi = boxes.iter().fold(boxes[0].1, |m, b| m.max(b.1)) + V3::splat(1.0);
    let mut f = Field::new(lo, hi, h);
    f.apply_ops(&ops); // windows sized to the largest later blend radius (#99)
                       // directional lock fur on the body and head (membranes, ears and feet are added afterward, bare)
    let h_r = head_r;
    let neck = [
        vec![(v(0.0, -1.3, hh + 26.6), v(0.0, 0.2, hh + 25.2), 2.2)],
        [-1.0, 1.0].into_iter().map(|sx| (v(sx * 1.5, -0.3, hh + 25.3), v(sx * 0.4, 0.6, hh + 25.6), 1.5)).collect::<Vec<_>>(),
    ]
    .concat();
    // face: very short crown: back mantle and ruff: longer, back and down chest: down
    let fur = |caps: Vec<Cap>, flow: V3, w: f64, l: f64, amp: f64, seed: u64| LockFur::plain(&caps, flow, w, l, amp, seed);
    let regions = vec![
        fur(vec![(info.muzzle[0], info.muzzle[1], 1.2)], h_r * v(0.0, 1.0, 0.25), 0.22, 0.38, 0.04, seed),
        fur(vec![(info.muzzle[0], info.skull, 1.9)], h_r * v(0.0, 1.0, 0.4), 0.3, 0.6, 0.08, seed + 1),
        fur(neck, v(0.0, 0.55, -0.83), 0.42, 0.95, 0.15, seed + 2),
        fur(vec![(v(0.0, -1.5, hh + 25.0), v(0.0, -0.9, hh + 21.8), 1.9)], v(0.0, 0.2, -1.0), 0.28, 0.55, 0.07, seed + 3),
    ];
    let body_fur = fur(Vec::new(), v(0.0, 0.45, -0.9), 0.26, 0.48, 0.07, seed + 4);
    let quiet = vec![(info.muzzle[0] + h_r * v(0.0, -0.9, 0.0), info.muzzle[1], 0.7), (info.jaw[0], info.jaw[1], 0.55)];
    fur_pass(&mut f, &regions, &body_fur, &quiet, 0.8);
    f.apply_each(&spire);
    f.apply_each(&det);
    eye_details(&mut f, &info);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let head_top = f.surface_point(head_c, v(0.0, 0.0, 1.0), 40.0).ok_or("no surface at the head")?[2] - hh;
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&m_body), &[("head_top", head_top)])
}
