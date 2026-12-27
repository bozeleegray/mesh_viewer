//! Ice Devil (Gelugon), Large, 50 mm base: a towering, insect-like devil of the frozen Hells, striding
//! over cracked ice with a long spear of jagged ice levelled in both claws, its bulbous, mandibled head
//! thrust forward, carapace plates down its back, a long spiked tail curling behind it and ice crystals
//! jutting from the floor.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{claws, fiend, pose};
use crate::noise::Noise2;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Op, Prim, Sphere, add};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Hexagonal ice prism from `base` along d, with a point where `pointed` gives it one.
struct HexCrystal {
    base: V3,
    m: M3,
    ln: f64,
    r: f64,
    tip: f64,
    r_tip: f64,
}

impl HexCrystal {
    fn new(base: V3, d: V3, ln: f64, r: f64, spin: f64) -> HexCrystal {
        let d = d.unit();
        let u = d.cross(if d[2].abs() < 0.9 { v(0.3, 0.2, 1.0) } else { v(1.0, 0.0, 0.0) }).unit();
        let w = d.cross(u);
        let (s, c) = spin.sin_cos();
        HexCrystal { base, m: M3([u * c + w * s, w * c - u * s, d]), ln, r, tip: 0.0, r_tip: 0.0 }
    }
    /// Tapering over the last `tip` of its length to a point of radius r_tip.
    fn pointed(self, tip: f64, r_tip: f64) -> HexCrystal {
        HexCrystal { tip, r_tip, ..self }
    }
}

impl Prim for HexCrystal {
    fn bbox(&self) -> (V3, V3) {
        let (e, b) = (V3::splat(self.r * 1.2), self.base + self.m.0[2] * self.ln);
        (self.base.min(b) - e, self.base.max(b) + e)
    }
    fn at(&self, p: V3) -> f64 {
        let V3([x, y, z]) = self.m.inv(p - self.base);
        let hex = x.abs().max((0.5 * x + 0.866 * y).abs()).max((0.5 * x - 0.866 * y).abs());
        let side = if self.tip > 0.0 {
            let z0 = self.ln * (1.0 - self.tip);
            (hex - (self.r + (self.r_tip - self.r) * ((z - z0) / (self.ln - z0)).clamp(0.0, 1.0))) * 0.85
        } else {
            hex - self.r
        };
        side.max(-z).max(z - self.ln)
    }
}

/// Ice crystal: a hexagonal prism ending in a faceted point.
fn crystal(cfg: &Cfg, ops: &mut Vec<Op>, base: V3, d: V3, ln: f64, r: f64, k: f64, rng: Option<&mut Rng>) {
    let spin = rng.map_or(0.0, |rng| rng.uniform(0.0, PI));
    ops.push(add(HexCrystal::new(base, d, ln, r, spin).pointed(0.35, cfg.r_feature(0.3)), k));
}

/// Radius of a limb at the middle of segment a-b, from the field.
fn limb_r(f: &mut Field, a: V3, b: V3) -> f64 {
    let mid = (a + b) / 2.0;
    let d = (b - a).unit();
    let perp = d.cross(v(0.3, 0.7, 0.2)).unit();
    let mut rs = Vec::new();
    for vv in [perp, -perp, d.cross(perp), -d.cross(perp)] {
        if let Some(tp) = f.surface_point(mid, vv, 6.0) {
            rs.push((tp - mid).len());
        }
    }
    rs.sort_by(f64::total_cmp);
    if rs.is_empty() { 1.0 } else { (rs[(rs.len() - 1) / 2] + rs[rs.len() / 2]) / 2.0 }
}

/// Telescoping chitin sections from a to b: each section flares toward its far end, so a lipped
/// joint shows where the next, narrower one starts; an optional ridge keel along side `keel`.
fn carapace(cfg: &Cfg, f: &mut Field, a: V3, b: V3, n: usize, keel: Option<V3>) {
    let r = limb_r(f, a, b);
    for i in 0..n {
        let p0 = a + (b - a) * (i as f64 / n as f64 + 0.02);
        let p1 = a + (b - a) * ((i as f64 + 1.0) / n as f64 - 0.03);
        f.add(Cone(p0, p1, r * 0.98, r * 1.2), 0.05);
        if let Some(keel) = keel {
            let (q0, q1) = (p0 + keel * r * 1.0, p1 + keel * r * 1.15);
            f.add(Cone(q0, q1, cfg.r_feature(0.3), cfg.r_feature(0.38)), 0.08);
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1180;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    // the spear: levelled forward and slightly down, held low at the hip and forward
    let butt = v(9.0, 12.0, zz(22.0));
    let sp_tip = v(-4.5, -13.0, zz(18.5));
    let ax = (sp_tip - butt).unit();
    let (g0, g1) = (butt + (sp_tip - butt) * 0.3, butt + (sp_tip - butt) * 0.56);
    let pose = Pose {
        scale: 1.62,
        pelvis: v(0.0, 3.0, zz(20.0)),
        pelvis_rot: v(10.0, 0.0, 12.0),
        chest_rot: v(20.0, 0.0, 14.0),
        head_rot: v(-26.0, 0.0, -14.0),
        span_mul: 0.95,
        head_scale: 0.95,
        leg_mul: 1.05,
        torso_mul: 1.05,
        ankle: Sides(v(-4.4, -5.0, zz(2.8)), v(5.0, 10.0, zz(2.8))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(g1, g0),
        elbow_pole: Sides(v(-1.0, 0.0, -0.8), v(1.0, 0.6, -0.6)),
        ..Pose::default()
    };
    let jtt = pose.solve();
    let s = jtt.s;
    let (rc, rp) = (jtt.rc, jtt.rp);
    let pc = |q: V3| jtt.chest + rc * (q * s);
    let pp = |q: V3| jtt.pelvis + rp * (q * s);
    let mut ops = pose::torso(&jtt, -0.9, 1.0);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jtt, sx, 0.85, true));
        ops.extend(pose::leg(&jtt, sx, 0.88));
        let (an, tf) = (jtt.ankle[sx], jtt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let ball = v(an[0], an[1], zz(1.0)) + tf * 2.6;
        // heel spur
        ops.push(add(Cone(an, ball, 1.1, 0.95), 0.3));
        ops.push(add(Cone(an, an - tf * 2.0 + v(0.0, 0.0, -1.6), 0.9, 0.55), 0.2));
        for a in [-1.0, 1.0] {
            // two taloned toes
            let d = (tf + sd * a * 0.35).unit();
            ops.push(add(Cone(ball, ball + d * 2.2 + v(0.0, 0.0, -0.2), 0.8, 0.6), 0.15));
            ops.push(add(
                Cone(ball + d * 2.2 + v(0.0, 0.0, -0.2), ball + d * 3.6 + v(0.0, 0.0, -0.9), 0.55, cfg.r_feature(0.32)),
                0.06,
            ));
        }
    }
    // segmented, pinched abdomen
    for j in 0..4 {
        let q = pp(v(0.0, 0.1, 2.6 - 0.9 * j as f64));
        ops.push(add(Ellipsoid(q, v(2.4 - 0.15 * j as f64, 1.9, 0.6) * s, rp), 0.25));
    }
    let mut hops = Vec::new();
    for sx in [-1.0, 1.0] {
        let wr = jtt.wrist[sx];
        claws::hand(
            cfg,
            &mut hops,
            wr,
            (jtt.hand[sx] - jtt.elbow[sx]).unit(),
            v(sx * -0.6, 0.0, 0.8),
            s * 1.0,
            20.0,
            60.0,
            1.0,
            18.0,
        );
    }
    // spear of ice
    let rsp = cfg.r_haft(0.75);
    let lsp = (sp_tip - butt).len();
    ops.push(add(HexCrystal::new(butt, ax, lsp, rsp * 1.05, 0.4), 0.0)); // faceted ice shaft
    let side = ax.cross(v(0.0, 0.0, 1.0)).unit();
    let up = side.cross(ax);
    for t in [0.12, 0.2, 0.43, 0.68, 0.8] {
        // frost-spike growths jutting from the shaft, clear of the grips
        let q = butt + (sp_tip - butt) * t;
        for _ in 0..rng.integers(2, 4) as usize as usize {
            let a = rng.uniform(0.0, 2.0 * PI);
            let dv = (side * a.cos() + up * a.sin() + ax * rng.uniform(0.3, 0.8)).unit();
            crystal(cfg, &mut ops, q - dv * 0.3, dv, rng.uniform(1.6, 2.6), cfg.pick(0.42, 0.55), 0.1, Some(&mut rng));
        }
    }
    crystal(cfg, &mut ops, sp_tip - ax * 0.6, ax, 7.5, 1.5, 0.2, Some(&mut rng)); // main head
    for (d, ln) in [(ax + side * 0.6, 4.0), (ax - side * 0.6, 3.6), (ax + up * 0.6, 3.2), (ax - up * 0.5, 2.8)] {
        crystal(cfg, &mut ops, sp_tip, d, ln, 1.0, 0.15, None);
    }
    for d in [-ax + side * 0.5, -ax - side * 0.4 + up * 0.4, -ax - up * 0.5] {
        crystal(cfg, &mut ops, butt, d, 1.8, 0.7, 0.15, None);
    }
    // the tail: long, banded, curling behind, ringed with spikes
    let tc = vec![pp(v(0.0, 2.4, -1.0)), v(3.0, 16.0, zz(10.0)), v(16.0, 14.0, zz(3.0)), v(18.0, 0.0, zz(6.0))];
    let tpts = linspace(0.0, 1.0, 32).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    fiend::tube(&mut ops, &tpts, 2.0, 0.8, 0.3, 0.3);
    for i in (2..30).step_by(2) {
        let tg = (tpts[i + 1] - tpts[i - 1]).unit();
        let r = 2.0 - 1.2 * i as f64 / 31.0;
        let nxt = tpts[(i + 2).min(31)];
        // telescoping tail plate, lipped at each joint
        ops.push(add(Cone(tpts[i] - tg * 0.2, nxt - tg * 0.15, r * 1.12, r * 1.32), 0.05));
        if i % 4 == 0 {
            for d in [v(0.0, 0.0, 1.0), tg.cross(v(0.0, 0.0, 1.0)).unit(), -tg.cross(v(0.0, 0.0, 1.0)).unit()] {
                let q = tpts[i] + d * r * 1.2;
                ops.push(add(Cone(q, q + (d - tg * 0.7).unit() * (1.2 + 0.9 * r), 0.5 + 0.15 * r, cfg.r_feature(0.3)), 0.06));
            }
        }
    }
    let (end, td) = (tpts[tpts.len() - 1], (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit());
    ops.push(add(Ellipsoid(end + td * 0.4, v(1.15, 1.15, 1.4), fiend::frame_z(td)), 0.2)); // venom bulb
    crystal(cfg, &mut ops, end + td * 0.6, td + v(0.0, 0.0, 0.25), 5.2, 0.95, 0.15, None); // the crystal stinger
    let sd_t = td.cross(v(0.0, 0.0, 1.0)).unit();
    for sg in [-1.0, 1.0] {
        // barbs at its root
        let q = end + td * 1.6 + sd_t * sg * 0.7;
        ops.push(add(Cone(q, q + (sd_t * sg - td * 0.7).unit() * 1.6, 0.45, cfg.r_feature(0.3)), 0.06));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(50.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&hops);
    // the insect head: bulbous ridged skull, compound eyes, two pairs of mandibles, spines
    let rh = jtt.rh;
    let hc = jtt.head;
    let ppp = |q: V3| hc + rh * (q * s);
    f.add(Ellipsoid(ppp(v(0.0, 0.4, 0.4)), v(1.9, 2.4, 2.0) * s, rh), 0.3); // bulbous skull
    f.add(Ellipsoid(ppp(v(0.0, -1.5, -0.6)), v(1.25, 1.3, 1.1) * s, rh), 0.5); // face
    f.add(Cone(ppp(v(0.0, -0.4, -1.4)), jtt.neck, 1.0 * s, 1.2 * s), 0.4);
    for j in 0..4 {
        // ridges over the skull
        f.add(Ellipsoid(ppp(v(0.0, -0.9 + 0.9 * j as f64, 2.15 - 0.15 * j as f64 * j as f64)), v(0.3, 0.5, 0.3) * s, rh), 0.15);
    }
    for sx in [-1.0, 1.0] {
        let ec = ppp(v(sx * 1.15, -1.55, 0.1));
        f.add(Ellipsoid(ec, v(0.7, 0.6, 0.75) * s, rh), 0.15); // compound eye
        let fr = cfg.pick(0.3, 0.42);
        for (ring, nn) in [(0.0, 1), (0.45, 6), (0.85, 10)] {
            // domed facets over the eye
            for a in 0..nn {
                let th = 2.0 * PI * (a as f64 + (if ring > 0.5 { 0.5 } else { 0.0 })) / nn as f64;
                let dv = (rh * v(sx * ring * th.cos() * 0.9, -1.0, ring * th.sin())).unit();
                if let Some(tp) = f.surface_point(ec, dv, 3.0) {
                    f.add(Sphere(tp - dv * 0.12, fr), 0.05);
                }
            }
        }
        for [lvl, z0] in [[0.0, -1.1], [1.0, -1.75]] {
            // mandibles: long, jointed and hooked, curving inward
            let a = ppp(v(sx * 0.75, -2.0, z0));
            let b = ppp(v(sx * 1.35, -3.6 - 0.2 * lvl, z0 - 0.35));
            let c = ppp(v(sx * 1.05, -4.5 - 0.3 * lvl, z0 - 0.55));
            let d = ppp(v(sx * 0.3, -4.75 - 0.3 * lvl, z0 - 0.45)); // the hook, turning in
            f.add(Cone(a, b, 0.62, 0.5), 0.12);
            f.add(Sphere(b, 0.55), 0.08); // joint
            f.add(Cone(b, c, 0.5, 0.38), 0.08);
            f.add(Cone(c, d, 0.38, cfg.r_feature(0.3)), 0.06);
            // inner tooth
            f.add(Cone((b + c) / 2.0, (b + c) / 2.0 + rh * v(-sx * 0.6, -0.1, 0.0) * s, 0.3, cfg.r_feature(0.3)), 0.04);
        }
        let sp = vec![
            ppp(v(sx * 0.5, -0.9, 1.6)),
            ppp(v(sx * 0.9, -0.2, 3.3)),
            ppp(v(sx * 1.3, 1.6, 3.9)),
            ppp(v(sx * 1.5, 3.0, 3.2)),
        ];
        for (q, (r0, r1)) in sp.windows(2).zip([(0.5, 0.42), (0.42, 0.36), (0.36, 0.3)]) {
            // spines sweeping back
            f.add(Cone(q[0], q[1], cfg.r_feature(r0), cfg.r_feature(r1)), 0.08);
        }
    }
    f.sub(Ellipsoid(ppp(v(0.0, -2.6, -1.5)), v(0.6, 0.4, 0.35) * s, rh), 0.1); // mouth
    for j in 0..5 {
        let x = -0.4 + 0.2 * j as f64;
        f.add(Cone(ppp(v(x, -2.45, -1.2)), ppp(v(x, -2.55, -1.55)), cfg.r_feature(0.3), cfg.r_feature(0.27)), 0.03);
    }
    // carapace plates: thorax ridge, back, shoulders, banded limbs, spiked elbows and knees
    for j in 0..6 {
        let q = jtt.chest + rc * (v(0.0, 0.3, 3.0 - 1.1 * j as f64) * s);
        if let Some(tp) = f.surface_point(q, (rc * v(0.0, 1.0, 0.2)).unit(), 10.0) {
            f.add(Ellipsoid(tp, v(3.2 - 0.25 * j as f64, 0.9, 1.0) * s * 0.75, rc), 0.25);
        }
    }
    for j in 0..3 {
        // thorax ridges
        f.add(Ellipsoid(pc(v(0.0, -1.6, 1.8 - 1.2 * j as f64)), v(2.8 - 0.3 * j as f64, 0.9, 0.5) * s, rc), 0.2);
    }
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            // layered, angular chitin plates cascading over the shoulder
            let ang = (sx * (18.0 + 16.0 * j as f64)).to_radians();
            let rt = rc * M3([v(ang.cos(), 0.0, -ang.sin()), v(0.0, 1.0, 0.0), v(ang.sin(), 0.0, ang.cos())]);
            let q = jtt.sh[sx] + rc * v(sx * (0.15 + 0.45 * j as f64), 0.15, 0.85 - 0.6 * j as f64) * s;
            f.add(Cuboid(q, v(1.25 - 0.12 * j as f64, 1.3 - 0.1 * j as f64, 0.24) * s, 0.2, rt), 0.12);
            // keel
            f.add(
                Cone(q + rt * v(0.0, -1.0, 0.3) * s, q + rt * v(0.0, 1.1, 0.3) * s, cfg.r_feature(0.32), cfg.r_feature(0.32)),
                0.08,
            );
            let tip = q + rt * v(sx * 1.15, 0.7, 0.1) * s;
            // its pointed rear corner
            f.add(
                Cone(tip - rt * v(sx * 0.6, 0.0, 0.0) * s, tip + rt * v(sx * 0.5, 0.5, -0.1) * s, 0.45, cfg.r_feature(0.3)),
                0.06,
            );
        }
        let el_out = (jtt.elbow[sx] - (jtt.sh[sx] + jtt.wrist[sx]) / 2.0).unit();
        carapace(cfg, &mut f, jtt.sh[sx] + (jtt.elbow[sx] - jtt.sh[sx]) * 0.15, jtt.elbow[sx], 2, None);
        carapace(cfg, &mut f, jtt.elbow[sx], jtt.wrist[sx], 3, Some(el_out));
        carapace(cfg, &mut f, jtt.hip[sx] + (jtt.knee[sx] - jtt.hip[sx]) * 0.12, jtt.knee[sx], 3, Some(v(0.0, -1.0, 0.0)));
        carapace(cfg, &mut f, jtt.knee[sx], jtt.ankle[sx], 4, Some(v(0.0, -1.0, 0.0)));
        // knee cap plate
        f.add(Ellipsoid(jtt.knee[sx] + v(0.0, -0.6, 0.2) * s, v(1.0, 0.6, 1.1) * s, fiend::frame_z(v(0.0, -1.0, 0.4))), 0.15);
        for [jt, out] in
            [[jtt.elbow[sx], (jtt.elbow[sx] - (jtt.sh[sx] + jtt.wrist[sx]) / 2.0).unit()], [jtt.knee[sx], v(0.0, -1.0, 0.3)]]
        {
            if let Some(tp) = f.surface_point(jt, out, 5.0) {
                f.add(Cone(tp - out * 0.2, tp + out * 1.6, 0.6, cfg.r_feature(0.3)), 0.1);
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(jtt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    // sheet ice: frosted, cracked from impact points, with big crystal clusters and frost lumps
    let mut gops = Vec::new();
    for c in [[-15.0, -6.0], [14.0, -12.0], [-12.0, 14.0], [-2.0, -18.0], [17.0, 8.0]] {
        let cc = v(c[0], c[1], zz(0.0));
        let n_c = cfg.choose(6, 4);
        for kk in 0..n_c {
            let d = v(rng.normal(0.0, 1.0) * 0.45, rng.normal(0.0, 1.0) * 0.45, 1.0).unit();
            let big = kk == 0;
            crystal(
                cfg,
                &mut gops,
                cc + rng.normal3(0.0, 1.0).zip(v(0.9, 0.9, 0.0), |a, b| a * b),
                d,
                if big { rng.uniform(5.5, 7.5) } else { rng.uniform(2.5, 5.0) },
                if big { rng.uniform(1.2, 1.5) } else { rng.uniform(0.6, 1.0) },
                0.12,
                Some(&mut rng),
            );
        }
    }
    for _ in 0..6 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(10.0, 20.0));
        gops.push(add(
            Ellipsoid(v(r * a.cos(), r * a.sin(), zz(0.3)), v(rng.uniform(1.0, 1.8), rng.uniform(0.8, 1.4), 0.6), M3::ID),
            0.3,
        ));
    }
    let mut ground = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(9.0)), cfg.vox(0.12));
    let nz = Noise2::new(0.9, seed + 3); // frost texture
    ground.map(|p, _| (p[2] - zz(0.45) - 0.06 * nz.at(p[0], p[1])).max(p[0].hypot(p[1]) - (r_top - 1.2)));
    ground.apply_ops(&gops);
    let cw = cfg.pick(0.28, 0.45);
    for o in [[-6.0, -14.0], [10.0, 2.0], [-9.0, 6.0]] {
        // cracks radiating from impact points, jagged
        for _ in 0..5 {
            let mut a = rng.uniform(0.0, 2.0 * PI);
            let mut p0 = v(o[0], o[1], zz(0.4));
            for j in 0..5 {
                a += rng.uniform(-0.45, 0.45);
                let p1 = p0 + v(a.cos(), a.sin(), 0.0) * rng.uniform(1.3, 2.4);
                ground.sub(Cone(p0, p1, cw * (1.0 - 0.12 * j as f64), cw * (1.0 - 0.12 * (j as f64 + 1.0)) + 0.05), 0.03);
                p0 = p1;
            }
        }
    }
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
