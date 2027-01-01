//! Nuribotoke, Medium, 25 mm base: the lacquered buddha of Japanese folklore (Sawaki Suushi), a yokai that bursts out
//! of a family's neglected household Buddhist altar at night: a pot-bellied figure the colour of black lacquer, with a
//! catfish-like tail, whose eyeballs dangle out of their sockets on long stalks, swinging as it moves. It leans far out
//! of the open doors of a butsudan altar cabinet, arms spread (its left hand gripping a pillar), eyes dangling to its
//! belly, a scaled catfish tail spilling out over the stand onto the floor, the altar's offerings knocked askew.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, Pair, UP, V3, frame, linspace, modulo, rot, v};
use crate::kits::common::{arclen, gradient, nearest, over};
use crate::kits::undead::spline;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Prim, Ring, Sphere, Tube};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

fn densify(pp: &[V3], step: f64) -> Vec<V3> {
    let mut out = vec![pp[0]];
    for (a, b) in pp.windows(2).map(|w| (w[0], w[1])) {
        let n = (((b - a).len() / step).ceil() as usize).max(1);
        out.extend(linspace(0.0, 1.0, n + 1).skip(1).map(|t| a + (b - a) * t));
    }
    out
}

/// Tapering tube along a line covered in overlapping scales: rows of scallops around the tube, staggered row to row, each
/// rising towards its free edge on the tip side. amp = 0: plain tube.
struct ScaledTail {
    q: Vec<V3>,
    s: Vec<f64>,
    frames: Vec<(V3, V3, V3)>,
    r: Vec<f64>,
    amp: f64,
    fade: f64,
}

impl ScaledTail {
    fn new(pts: &[V3], r0: f64, r1: f64, amp: f64, fade: f64) -> ScaledTail {
        let q = densify(pts, 0.08);
        let frames = gradient(&q).into_iter().map(|t| {
            let t = t.unit();
            let u = t.cross(UP);
            let u = u / u.len().max(1e-6);
            (t, u, t.cross(u))
        });
        ScaledTail { s: arclen(&q), frames: frames.collect(), r: linspace(r0, r1, q.len()).collect(), q, amp, fade }
    }
}

impl Prim for ScaledTail {
    fn bbox(&self) -> (V3, V3) {
        let pad = V3::splat(self.r[0] + self.amp + 0.2);
        let of = |f: fn(f64, f64) -> f64| self.q.iter().fold(self.q[0], |a, &b| a.zip(b, f));
        (of(f64::min) - pad, of(f64::max) + pad)
    }
    fn at(&self, p: V3) -> f64 {
        const PITCH: f64 = 0.55;
        const ROWS: f64 = 11.0;
        let (i, _) = nearest(&self.q, p);
        let (t, u, side) = self.frames[i];
        let q = p - self.q[i];
        let a = q.dot(t);
        let rad = q - t * a;
        let end = i == 0 && a < 0.0 || i == self.q.len() - 1 && a > 0.0;
        let d = if end { rad.len().hypot(a) } else { rad.len() } - self.r[i];
        if self.amp <= 0.0 || d.abs() >= 0.6 {
            return d;
        }
        let s = self.s[i] + a;
        let g = rad.dot(side).atan2(rad.dot(u)) / (2.0 * PI) * ROWS;
        let row = g.floor();
        let across = g - row - 0.5;
        let along = s / PITCH + 0.5 * modulo(row, 2.0) + 1.4 * across * across;
        let fade = (s / self.fade).clamp(0.0, 1.0) * ((self.s[self.s.len() - 1] - s) / 0.6).clamp(0.0, 1.0);
        d - self.amp * (along - along.floor()) * fade
    }
}

/// Rayed fin fan: a sector of a disc in the plane spanned by t (along the fin) and b, half-thickness th, with radial rays
/// raised by ray, a scalloped rim and a slight notch at its middle (a catfish caudal fan).
fn fin_fan(o: V3, t: V3, b: V3, rf: f64, th: f64, ray: f64) -> impl Prim {
    let t = t.unit();
    let b = (b - t * b.dot(t)).unit();
    let c = t.cross(b);
    let ha = 70.0_f64.to_radians();
    let k = PI / ha * 4.0;
    let shape = move |p: V3| {
        let q = p - o;
        let (x, y) = (q.dot(t), q.dot(b));
        let rho = (x * x + y * y).sqrt() + 1e-6;
        let a = y.atan2(x);
        let rim = rf * (1.0 - 0.12 * (-(a / 0.25).powi(2)).exp() + 0.05 * (2.0 * k * a).cos());
        let thick = th * (1.0 - 0.25 * (rho / rf).clamp(0.0, 1.0)) + ray * (k * a).cos().max(0.0).powi(4);
        (rho - rim).max((a.abs() - ha) * rho).max(q.dot(c).abs() - thick)
    };
    Func(shape, o - V3::splat(rf + 0.6), o + V3::splat(rf + 0.6))
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 10707;
    let (_, hh, r_top) = base_dims(25.0);
    let resin = !cfg.fdm;
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 18.0), cfg.vox(0.07));
    let gg = hh + 0.2;
    let up = v(0.0, 0.0, 1.0);
    // butsudan cabinet on a moulded stand
    let bc = vec![0.0, 3.5];
    let s0 = gg + 1.2;
    // stand (deep, so it reaches the front)
    f.add(Cuboid(v(bc[0], bc[1] - 0.6, gg + 0.6), v(4.6, 3.6, 0.6), 0.1, M3::ID), 0.03);
    f.add(Cuboid(v(bc[0], bc[1] - 0.6, s0 - 0.3), v(4.8, 3.8, 0.32), 0.15, M3::ID), 0.01); // stand top moulding
    for sx in [-1.0, 0.0, 1.0] {
        // raised panels on the stand front
        f.add(Cuboid(v(bc[0] + sx * 2.9, bc[1] - 4.2, gg + 0.45), v(1.2, 0.25, 0.3), 0.15, M3::ID), 0.03);
    }
    let yf = bc[1] + 0.5 - 2.4; // cabinet front face (y = 1.6)
    let yb = bc[1] + 0.5 + 2.4; // back face
    f.add(Cuboid(v(bc[0], bc[1] + 0.5, s0 + 6.0), v(4.0, 2.4, 6.0), 0.1, M3::ID), 0.03); // cabinet
    f.sub(Cuboid(v(bc[0], bc[1] - 0.4, s0 + 6.3), v(3.3, 2.0, 5.3), 0.1, M3::ID), 0.05); // open interior (y 1.1..5.1)
    let yi = bc[1] - 0.4 + 2.0; // interior back wall
    // fielded lacquer panels on the sides and the back: raised fields with bevelled edges (proud of the wall,
    // since the 0.7 mm side walls cannot take a recess)
    for [z0, hz] in [[s0 + 3.2, 2.3], [s0 + 8.4, 2.4]] {
        for sx in [-1.0, 1.0] {
            let c = v(sx * 4.0, bc[1] + 0.5, z0);
            f.add(Cuboid(c, v(0.25, 1.75, hz), 0.18, M3::ID), 0.04);
            f.add(Cuboid(c, v(0.32, 1.35, hz - 0.45), 0.2, M3::ID), 0.04); // the field's raised centre
            let c = v(sx * 1.95, yb, z0);
            f.add(Cuboid(c, v(1.55, 0.25, hz), 0.18, M3::ID), 0.04);
            f.add(Cuboid(c, v(1.15, 0.32, hz - 0.45), 0.2, M3::ID), 0.04);
        }
    }
    // round front pillars with gilt ring mouldings
    for sx in [-1.0, 1.0] {
        let px = v(sx * 3.65, yf - 0.25, 0.0);
        f.add(Tube::new(&[px + v(0.0, 0.0, s0 + 0.1), px + v(0.0, 0.0, s0 + 11.4)], &[0.5, 0.5], false), 0.03);
        for zr in [s0 + 0.5, s0 + 4.0, s0 + 7.5, s0 + 10.9] {
            f.add(Ring(px + v(0.0, 0.0, zr), UP, 0.5, 0.17), 0.03);
        }
        f.add(Cuboid(px + v(-sx * 0.3, 0.0, s0 + 11.2), v(0.8, 0.55, 0.4), 0.15, M3::ID), 0.05); // capital bracket
    }
    // carved transom (ranma) over the opening: cloud scrolls round a flaming jewel
    let tz = s0 + 10.9;
    f.add(Cuboid(v(bc[0], yf - 0.05, tz), v(3.4, 0.4, 0.75), 0.08, M3::ID), 0.03);
    let yr = yf - 0.45;
    for sx in [-1.0, 1.0] {
        for V3([xx, zz, rr]) in [v(0.95, 0.15, 0.36), v(1.85, -0.15, 0.32), v(2.7, 0.12, 0.3)] {
            let c = v(sx * xx, yr, tz + zz);
            f.add(Ring(c, v(0.0, 1.0, 0.0).unit(), rr, 0.14), 0.03);
            f.add(Sphere(c + v(0.0, 0.05, 0.0), 0.16), 0.03);
            let tail = vec![c + v(sx * rr, 0.0, -0.05), c + v(sx * (rr + 0.3), 0.0, -0.3), c + v(sx * (rr + 0.55), 0.03, -0.15)];
            f.add(Tube::new(&spline(&tail, 3), &vec![0.13; 7], false), 0.03);
        }
    }
    f.add(Ellipsoid(v(0.0, yr, tz - 0.05), v(0.38, 0.22, 0.5), M3::ID), 0.04); // jewel
    for a in [-35.0_f64, 0.0, 35.0] {
        // flame tongues
        let d = v(a.to_radians().sin(), 0.0, a.to_radians().cos());
        f.add(Cone(v(0.0, yr, tz + 0.1) + d * 0.3, v(0.0, yr, tz + 0.1) + d * 0.75, 0.16, 0.08), 0.04);
    }
    // arched roof with a projecting eave and a ridge
    let rrr = 12.0;
    let rz = s0 + 13.5;
    let (yc0, ye) = (bc[1] + 0.3, 3.0);
    let roof = |p: V3, rz: f64, e: f64, yh: f64| {
        let cyl = (p[0].powi(2) + (p[2] - (rz - rrr)).powi(2)).sqrt() - rrr;
        let box_ = (p[0].abs() - e).max((p[1] - yc0).abs() - yh).max(s0 + 12.0 - p[2]);
        cyl.max(box_)
    };
    f.add(Func(|p: V3| roof(p, rz, 4.9, ye), v(-5.0, yc0 - 3.1, s0 + 11.9), v(5.0, yc0 + 3.1, rz + 0.1)), 0.03);
    f.add(Cuboid(v(bc[0], yc0, s0 + 12.0), v(4.4, 2.7, 0.2), 0.06, M3::ID), 0.02); // cornice band under the eave
    // ridge
    f.add(Func(|p: V3| roof(p, rz + 0.35, 2.2, 0.35), v(-2.4, yc0 - 0.5, rz - 0.5), v(2.4, yc0 + 0.5, rz + 0.5)), 0.03);
    let head_top = rz + 0.35 - hh;
    // stepped altar tiers inside (rising to the back), each with a lipped front
    for [z_top, y0] in [[s0 + 1.6, 1.15], [s0 + 3.6, 2.6], [s0 + 6.0, 3.7]] {
        f.add(
            Cuboid(
                v(0.0, (y0 + yi) / 2.0, (s0 + 1.0 + z_top) / 2.0),
                v(3.3, (yi - y0) / 2.0 + 0.05, (z_top - s0 - 1.0) / 2.0 + 0.05),
                0.05,
                M3::ID,
            ),
            0.02,
        );
        f.add(Cuboid(v(0.0, y0 - 0.05, z_top - 0.2), v(3.3, 0.2, 0.3), 0.1, M3::ID), 0.02);
    }
    // a small seated Buddha on a lotus pedestal on the top tier, before a mandorla and halo
    let bp = v(2.1, 4.35, s0 + 6.0);
    f.add(Cone(bp, bp + v(0.0, 0.0, 0.35), 0.85, 0.75), 0.03); // pedestal base
    f.add(Tube::new(&[bp + v(0.0, 0.0, 0.3), bp + v(0.0, 0.0, 0.65)], &[0.45, 0.45], false), 0.05);
    f.add(Ellipsoid(bp + v(0.0, 0.0, 0.85), v(0.65, 0.5, 0.3), M3::ID), 0.05);
    for j in 0..9 {
        // lotus petals, tilted outward
        let a = 2.0 * PI * j as f64 / 9.0 + 0.2;
        let d = v(a.cos(), a.sin() * 0.75, 0.0);
        f.add(
            Ellipsoid(bp + v(0.0, 0.0, 1.0) + d * 0.55, v(0.32, 0.32, 0.38), rot(0.0, 0.0, a.to_degrees()) * rot(0.0, 35.0, 0.0)),
            0.04,
        );
    }
    let bz = bp[2] + 1.25;
    f.add(Ellipsoid(v(bp[0], bp[1] + 0.05, bz + 0.15), v(0.7, 0.5, 0.3), M3::ID), 0.08); // crossed legs
    f.add(Ellipsoid(v(bp[0], bp[1] + 0.1, bz + 0.75), v(0.48, 0.36, 0.62), M3::ID), 0.12); // torso
    f.add(Sphere(v(bp[0], bp[1] - 0.3, bz + 0.35), 0.24), 0.08); // hands in the lap
    let hb = v(bp[0], bp[1] + 0.05, bz + 1.6);
    f.add(Tube::new(&[hb - v(0.0, 0.0, 0.5), hb - v(0.0, 0.0, 0.2)], &[0.2, 0.22], false), 0.06);
    f.add(Sphere(hb, 0.34), 0.06); // head
    f.add(Sphere(hb + v(0.0, 0.03, 0.32), 0.18), 0.05); // ushnisha
    f.add(Ellipsoid(v(bp[0], yi - 0.1, bz + 1.0), v(0.95, 0.3, 1.45), M3::ID), 0.05); // mandorla on the back wall
    f.add(Ring(v(bp[0], yi - 0.35, hb[2]), v(0.0, 1.0, 0.0).unit(), 0.62, 0.17), 0.03); // halo ring
    for j in 0..7 {
        // flame points round the mandorla
        let a = (-60.0 + 20.0 * j as f64).to_radians();
        let c = v(bp[0], yi - 0.25, bz + 1.0) + v(0.95 * a.sin(), 0.0, 1.45 * a.cos());
        f.add(Cone(c, c + v(0.3 * a.sin(), 0.0, 0.3 * a.cos()), 0.26, 0.17), 0.05);
    }
    // open doors (swung back 150 degrees), fielded panels on both faces, a carved lotus in the upper panel, gilt fittings
    let th = if resin { 0.5 } else { 0.55 };
    for sx in [-1.0, 1.0] {
        let hinge = v(sx * 4.0, yf - 0.1, s0 + 6.0);
        let ang = 150.0_f64.to_radians();
        let dr = v(-sx * ang.cos(), -ang.sin(), 0.0);
        let nn = up.cross(dr);
        let rd = M3([dr, nn, up]);
        let dc = hinge + dr * 1.75;
        f.add(Cuboid(dc, v(1.75, th, 5.4), 0.08, rd), 0.02);
        for side in [-1.0, 1.0] {
            let face = dc + nn * side * th;
            for [zz, hz] in [[2.2, 2.7], [-2.85, 2.0]] {
                // fielded panels: a bevelled field raised in two steps
                let pc = face + v(0.0, 0.0, zz);
                f.add(Cuboid(pc, v(1.4, 0.15, hz + 0.1), 0.12, rd), 0.03);
                f.add(Cuboid(pc, v(1.0, 0.22, hz - 0.3), 0.15, rd), 0.03);
            }
            // carved lotus on the upper field: petals fanning from a base
            let lc = face + v(0.0, 0.0, 1.6) + nn * side * 0.06;
            for j in 0..5 {
                let a = (-60.0 + 30.0 * j as f64).to_radians();
                let pd = dr * a.sin() + up * a.cos();
                f.add(Ellipsoid(lc + pd * 0.55, v(0.22, 0.16, 0.42), M3([nn.cross(pd), nn, pd])), 0.03);
            }
            f.add(Ellipsoid(lc - v(0.0, 0.0, 0.1), v(0.5, 0.16, 0.18), rd), 0.03);
            f.add(Tube::new(&[lc - v(0.0, 0.0, 0.2), lc - v(0.0, 0.0, 1.6)], &[0.13, 0.13], false), 0.03); // stem
            for zz in [4.8, -4.8] {
                // gilt corner fittings at the hinge edge
                f.add(Cuboid(hinge + dr * 0.55 + v(0.0, 0.0, zz) + nn * side * th, v(0.5, 0.12, 0.45), 0.08, rd), 0.02);
            }
        }
        f.add(Tube::new(&[hinge + v(0.0, 0.0, -5.3), hinge + v(0.0, 0.0, 5.3)], &[0.32, 0.32], false), 0.03); // hinge stile
    }
    // the nuribotoke, leaning far out of the altar
    let tc = v(-0.4, -1.6, s0 + 3.6);
    f.add(Ellipsoid(tc, v(2.5, 2.1, 2.5), rot(-22.0, 0.0, 0.0)), 0.6); // pot belly
    f.add(Ellipsoid(tc + v(0.0, -0.9, -0.9), v(2.05, 1.5, 1.7), M3::ID), 0.5); // sagging belly front
    f.add(Ellipsoid(tc + v(0.0, 1.6, -2.2), v(2.1, 1.9, 1.3), M3::ID), 0.6); // haunches on the stand
    f.add(Ellipsoid(tc + v(0.0, 3.0, 0.3), v(1.8, 1.6, 2.0), M3::ID), 0.6); // back, still in the cabinet
    f.sub(Sphere(tc + v(0.0, -2.75, -0.7), 0.28), 0.08); // navel
    f.sub(Ring(tc + v(0.0, -0.6, 1.25), v(0.0, -0.5, 1.0).unit(), 2.0, 0.14), 0.12); // fat crease under the chest
    for sx in [-1.0, 1.0] {
        // short arms spread, stubby fingers; the left hand grips the altar's pillar
        let sh = tc + v(sx * 2.0, -0.6, 1.4);
        let hd = if sx > 0.0 { v(3.45, yf - 1.0, s0 + 5.4) } else { sh + v(-2.0, -1.9, 1.3) };
        f.add(Tube::new(&[sh, sh + (hd - sh) * 0.5 + v(0.0, 0.0, -0.35), hd], &[0.85, 0.65, 0.55], false), 0.3);
        f.add(Sphere(hd, 0.6), 0.12);
        for k in 0..3 {
            let d = if sx < 0.0 {
                v(sx * 0.6, -1.0, 0.35 * (k as f64 - 1.0)).unit()
            } else {
                v(0.2, 1.0, 0.45 * (k as f64 - 1.0)).unit()
            };
            f.add(Cone(hd, hd + d * 0.8, 0.3, cfg.r_feature(0.22)), 0.04);
        }
    }
    let hc = tc + v(0.0, -1.8, 3.3);
    f.add(Tube::new(&[tc + v(0.0, -0.5, 2.0), hc + v(0.0, 0.3, -0.8)], &[1.1, 1.0], false), 0.4);
    f.add(Sphere(hc, 1.5), 0.3); // bald round head
    f.add(Ellipsoid(hc + v(0.0, -1.0, 0.55), v(1.05, 0.45, 0.25), M3::ID), 0.2); // heavy brow
    f.add(Ellipsoid(hc + v(0.0, -1.45, -0.05), v(0.25, 0.2, 0.3), M3::ID), 0.1); // nose
    let stalk_r = cfg.r_feature(0.34) + (if resin { 0.0 } else { 0.05 });
    let eyes = Pair([v(-2.45, -4.95, s0 + 3.0), v(0.95, -5.0, s0 + 2.3)]); // right eye swung out
    let sways = Pair([v(-0.9, -0.2, 0.0), v(0.35, -0.25, 0.0)]);
    for sx in [-1.0, 1.0] {
        let so = hc + v(sx * 0.6, -1.25, 0.3);
        f.sub(Sphere(so, 0.42), 0.05); // empty sockets
        let eye = eyes[sx];
        let out = so + v(sx * 0.2, -0.95, -0.05);
        let mid = (out + eye) / 2.0 + v(0.0, -0.35, 0.5) + sways[sx];
        let low = eye + v(0.0, 0.05, 0.5) + (out - eye) * 0.25 - sways[sx] * 0.35; // sway: an S along the stalk
        let ss = spline(&[so, out, mid, low, eye + v(0.0, 0.05, 0.5)], 4);
        let mut rs = linspace(0.42, stalk_r, ss.len()).collect::<Vec<_>>();
        let end = rs.len() - 3;
        rs[end..].copy_from_slice(&[1.1, 1.2, 1.3].map(|q| q * stalk_r));
        f.add(Tube::new(&ss, &rs, false), 0.05); // sagging optic stalk
        f.add(Sphere(eye, 0.62), 0.06); // dangling eyeball
        let look = v(sx * 0.3, -1.0, -0.15).unit();
        f.sub(Sphere(eye + look * 0.62, 0.27), 0.04); // iris
        f.sub(Sphere(eye + look * 0.6, 0.12), 0.01); // pupil
        if resin {
            // veins: one spiralling down each stalk, a few branching over the eyeball
            let ss = ss;
            let mut pts = Vec::new();
            for i in 1..ss.len() - 1 {
                let t = (ss[i + 1] - ss[i - 1]).unit();
                let (u, vv, _) = frame(t, UP);
                let a = 1.3 * i as f64 + sx;
                pts.push(ss[i] + (u * a.cos() + vv * a.sin()) * (rs[i] - 0.03));
            }
            f.add(Tube::new(&pts, &vec![0.09; pts.len()], false), 0.03);
            for j in 0..4 {
                let a = 2.0 * PI * j as f64 / 4.0 + 0.4;
                let p0 = eye + v(0.25 * a.cos(), 0.25 * a.sin(), 0.56);
                let p1 = eye + v(0.8 * a.cos(), 0.8 * a.sin(), 0.2).unit() * 0.6;
                let p2 = eye + v((a + 0.4).cos(), (a + 0.4).sin(), -0.35).unit() * 0.6;
                f.add(Tube::new(&spline(&[p0, p1, p2], 3), &vec![0.08; 7], false), 0.03);
            }
        }
    }
    let gr =
        linspace(-1.1, 1.1, 7).map(|t| hc + v(1.0 * t.sin(), -1.35 * t.cos(), -0.6 + 0.25 * t.sin().abs())).collect::<Vec<_>>();
    f.sub(Tube::new(&gr, &vec![if cfg.r_feature(0.16) == 0.16 { 0.16 } else { 0.18 }; 7], false), 0.02); // wide grin
    // scaled catfish tail: out of the lower back, over the stand's edge and curling over the floor
    let (r0, r1) = (1.2, 0.55);
    let tt = spline(
        &[
            tc + v(1.3, 1.6, -2.4),
            v(2.9, -2.2, s0 - 0.2),
            v(4.0, -4.0, gg + 0.95),
            v(6.2, -4.9, gg + 0.85),
            v(7.6, -3.6, gg + 1.5),
        ],
        5,
    );
    f.add(ScaledTail::new(&tt, r0, r1, if resin { 0.11 } else { 0.0 }, 1.6), 0.3);
    let tn = tt;
    let td = (tn[tn.len() - 1] - tn[tn.len() - 3]).unit();
    // caudal fan
    f.add(
        fin_fan(tn[tn.len() - 1] - td * 0.2, td, up, 2.3, if resin { 0.33 } else { 0.42 }, if resin { 0.12 } else { 0.0 }),
        0.12,
    );
    let n_t = tn.len();
    for i in ((n_t as f64 * 0.45) as usize..(n_t as f64 * 0.62) as usize).step_by(2) {
        // dorsal fin: overlapping lobes along the top
        let t = (tn[i + 1] - tn[i - 1]).unit();
        let r = r0 + (r1 - r0) * i as f64 / (n_t as f64 - 1.0);
        f.add(
            Ellipsoid(tn[i] + v(0.0, 0.0, r + 0.15), v(0.55, if resin { 0.33 } else { 0.42 }, 0.45), M3([t, up.cross(t), up])),
            0.12,
        );
    }
    for i in ((n_t as f64 * 0.68) as usize..(n_t as f64 * 0.88) as usize).step_by(2) {
        // anal fin: a fringe along the outer flank
        let t = (tn[i + 1] - tn[i - 1]).unit();
        let side = -t.cross(up).unit();
        let r = r0 + (r1 - r0) * i as f64 / (n_t as f64 - 1.0);
        f.add(Ellipsoid(tn[i] + side * (r + 0.15) + v(0.0, 0.0, -0.15), v(0.42, 0.35, 0.28), M3([t, side, t.cross(side)])), 0.12);
    }
    // knocked-over offerings
    let cs = v(-6.5, -2.5, gg);
    f.add(Cone(cs, cs + v(0.0, 0.0, 0.5), 0.9, 0.6), 0.03);
    f.add(Tube::new(&[cs + v(0.0, 0.0, 0.4), cs + v(0.0, 0.0, 2.6)], &[cfg.pick(0.32, 0.5); 2], false), 0.02); // candle stand
    f.add(Cone(cs + v(0.0, 0.0, 2.5), cs + v(0.0, 0.0, 2.75), 0.45, 0.6), 0.02); // drip pan
    f.add(Tube::new(&[cs + v(0.0, 0.0, 2.7), cs + v(0.0, 0.0, 3.6)], &[cfg.pick(0.42, 0.5); 2], false), 0.02);
    let ib = v(-4.0, -6.5, gg);
    // incense burner
    f.add(
        Func(
            move |p: V3| {
                (((p[0] - ib[0]).powi(2) + (p[1] - ib[1]).powi(2) + (p[2] - ib[2] - 0.7).powi(2)).sqrt() - 1.0)
                    .max(p[2] - (ib[2] + 1.2))
            },
            ib - V3::splat(1.4),
            ib + V3::splat(1.6),
        ),
        0.05,
    );
    f.add(Ring(ib + v(0.0, 0.0, 1.15), UP, 0.85, 0.3), 0.03); // rim
    for k in 0..3 {
        // incense sticks
        f.add(
            Tube::new(
                &[ib + v(-0.3 + 0.3 * k as f64, 0.0, 1.0), ib + v(-0.45 + 0.4 * k as f64, 0.1, 2.8)],
                &vec![cfg.r_feature(0.32); 2],
                false,
            ),
            0.02,
        );
    }
    let rb = v(2.6, -8.2, gg + 0.6);
    f.add(Ellipsoid(rb, v(1.0, 1.0, 0.6), rot(0.0, 60.0, 20.0)), 0.05); // toppled rice bowl
    f.add(Ellipsoid(rb + v(0.8, -0.6, -0.4), v(0.9, 0.7, 0.25), M3::ID), 0.1); // spilt rice
    let bl = v(-1.6, -8.4, gg + 0.7);
    f.add(Ellipsoid(bl, v(0.9, 0.9, 0.7), M3::ID), 0.05); // rin bell
    f.add(Ring(bl + v(0.0, 0.0, 0.4), UP, 0.7, if cfg.r_feature(0.18) == 0.18 { 0.18 } else { 0.22 }), 0.02);
    if cfg.fdm {
        f.map(|_, d| d - 0.2);
    }
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    f.map(|_, d| if d == 0.0 { 0.0001 } else { d });
    let m = over(f.to_solid()?, 1.0);
    let base = textured_base(25.0, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m), &[("head_top", head_top)])
}
