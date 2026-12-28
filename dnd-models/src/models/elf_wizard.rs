//! Elf Wizard (#21), Medium, 25 mm base: a slender elven wizard standing tall, a carved staff planted
//! beside the right foot in the right hand, the left hand held out, palm up and fingers spread, a glowing
//! orb floating above it on spiralling wisps of energy, the head turned to look at it.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::UP;
use crate::geom::{M3, V3, basis, interp, linspace, v};
use crate::kits::outfit::Tufts;
use crate::kits::place::Union;
use crate::kits::pose::{Joints, Pose, Sides};
use crate::kits::prims::{Diff, Inter, Plane};
use crate::kits::wizard::{self, Crystal, Robe};
use crate::kits::{bandit, biped, garb, outfit, pose};
use crate::kits::{dwarf, fur};
use crate::rng::Rng;
use crate::sdf::bounds;
use crate::sdf::smin;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const CROWN: f64 = 32.0;
const STAFF_B: [f64; 2] = [-5.7, -2.6];
fn pose(hh: f64) -> (Pose, f64) {
    let s = 1.06;
    let g = hh - 0.15;
    let za = g + 1.35 * s;
    let mut p = Pose {
        scale: s,
        head_scale: 1.08,
        pelvis: v(0.0, 0.4, 0.0),
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(-3.0, 0.0, -6.0),
        head_rot: v(1.0, 0.0, 16.0),
        ankle: Sides(v(-1.6, 0.9, za), v(1.5, -1.6, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        hand: Sides(v(-4.7, -3.0, hh + 17.6), v(3.3, -5.3, hh + 20.6)),
        elbow_pole: Sides(v(-0.6, 0.8, -0.6), v(1.0, 0.4, -1.0)),
        ..Pose::default()
    };
    let j0 = p.solve();
    p.pelvis = v(0.0, 0.4, hh + CROWN - (j0.crown[2] - j0.pelvis[2]));
    (p, g)
}

/// Fine elven features over the naturalistic head: high cheekbones over hollow cheeks, a narrow pointed
/// chin, a slim nose bridge, arched brows; and long leaf ears. Returns (face ops, ear ops).
fn face_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, Vec<Op>) {
    let pp = |q: V3| jt.on_head(q);
    let (s, rr) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * s, rr);
    // narrow pointed chin slim, straight bridge
    let mut ops = vec![
        add(Sphere(pp(v(0.0, -1.95, -2.08)), 0.36 * s), 0.3),
        add(Cone(pp(v(0.0, -2.2, 0.25)), pp(v(0.0, -2.5, -0.55)), 0.17 * s, 0.2 * s), 0.1),
    ];
    for sx in [-1.0, 1.0] {
        ops.push(add(ee(v(sx * 1.02, -1.62, -0.32), v(0.5, 0.42, 0.26)), 0.22)); // high cheekbones
        ops.push(sub(ee(v(sx * 1.0, -2.0, -1.0), v(0.3, 0.18, 0.32)), 0.25)); // soft hollow under the cheekbone
        if !cfg.fdm {
            // finely arched brows
            let br = linspace(0.2, 1.15, 5)
                .map(|x| pp(v(sx * x, -2.17 + 0.12 * x * x, 0.47 + 0.2 * (PI * (x / 1.15).min(1.0)).sin())))
                .collect::<Vec<_>>();
            for (a, b) in br.windows(2).map(|w| (w[0], w[1])) {
                ops.push(add(Cone(a, b, 0.085 * s, 0.085 * s), 0.04));
            }
        }
    }
    let mut ears = Vec::new();
    for sx in [-1.0, 1.0] {
        let base = pp(v(sx * 1.9, 0.2, -0.35));
        let tip = pp(v(sx * 2.95, 1.05, 0.3));
        let mid = base + (tip - base) * 0.45 + jt.rh * v(sx * 0.15, 0.0, 0.0) * s;
        let nrm = (jt.rh * v(sx * 1.0, -0.25, 0.1)).unit();
        let mm = basis(nrm, tip - base); // columns: across, along, normal
        ears.push(add(Ellipsoid(base + (tip - base) * 0.42, v(0.62 * s, 1.15 * s, cfg.pick(0.34, 0.5)), mm), 0.15));
        ears.push(add(Cone(base, mid, 0.5 * s, 0.42 * s), 0.12));
        ears.push(add(Cone(mid, tip, 0.48 * s, cfg.r_feature(0.16)), 0.15));
        if !cfg.fdm {
            // inner fold
            ears.push(sub(Ellipsoid(base + (mid - base) * 0.55 + nrm * 0.36, v(0.28, 0.5, 0.1) * s, mm), 0.08));
        }
    }
    (ops, ears)
}

/// Wide soft brim, tall crown that bends back and to the side, creases, band, crescent pin.
pub fn hat_ops(cfg: &Cfg, jt: &Joints) -> (Vec<Op>, V3) {
    let pp = |q: V3| jt.on_head(q);
    let (s, rrr) = (jt.hs, jt.rh);
    let up = rrr * v(0.0, 0.0, 1.0);
    let base = pp(v(0.0, 0.3, 1.4));
    let mut ops = Vec::new();
    let (rbb, tb) = (3.6 * s, cfg.pick(0.66, 1.0)); // thinner sheet, a rolled edge carries the rim
    let rb = cfg.pick(0.34, 0.55);
    let (u, vv) = (rrr * v(1.0, 0.0, 0.0), rrr * v(0.0, 1.0, 0.0));
    let brim = move |p: V3| {
        let (dx, dy, dz) = (p[0] - base[0], p[1] - base[1], p[2] - base[2]);
        let lu = dx * u[0] + dy * u[1] + dz * u[2];
        let lv = dx * vv[0] + dy * vv[1] + dz * vv[2];
        let lz = dx * up[0] + dy * up[1] + dz * up[2];
        let r = (lu * lu + lv * lv).sqrt();
        let th = lu.atan2(-lv);
        let rr = (r - 1.8 * s).max(0.0);
        let droop = (0.17 + 0.07 * (2.0 * th).cos() + 0.05 * (3.0 * th + 0.9).sin() - 0.07 * th.cos()) * rr.powf(1.5);
        let hz = -droop + 0.06 * (5.0 * th + 0.4).sin() * rr;
        let rim = rbb * (1.0 + 0.03 * (4.0 * th + 0.5).sin() + 0.015 * (7.0 * th).sin());
        let d_sheet = (lz - hz).abs() / 1.3 - tb / 2.0;
        let d_r = r - rim;
        let q = 0.3 * tb;
        let (q0, q1) = (d_sheet + q, d_r + q);
        let d = (q0.max(0.0).powi(2) + q1.max(0.0).powi(2)).sqrt() + q0.max(q1).min(0.0) - q;
        let bead = ((r - rim + rb * 0.9).powi(2) + ((lz - hz) / 1.2).powi(2)).sqrt() - rb; // rolled edge
        d.min(bead)
    };
    let e = rbb + 2.5;
    ops.push(add(Func(brim, base - V3::splat(e), base + V3::splat(e)), 0.15));
    let (mut pts, mut rs) = (Vec::new(), Vec::new());
    let ll = 11.0;
    for t in [0.0, 0.3, 0.5].into_iter().chain(linspace(0.58, 1.0, 8)) {
        let kink = (t - 0.5).max(0.0) / 0.5;
        let bend = rrr * v(-1.8 * kink.powf(1.5), 3.6 * kink.powf(1.3), 0.0);
        let sag = -up * 3.6 * kink.powf(2.4);
        pts.push(base + up * (ll * t) + bend + sag);
        rs.push((2.15 * s * (1.0 - t).powf(1.05)).max(cfg.r_feature(0.32)));
    }
    for i in 0..pts.len() - 1 {
        ops.push(add(Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05));
    }
    ops.push(add(Sphere(pts[pts.len() - 1], cfg.r_feature(0.36)), 0.15));
    for (i, j) in [(3, 0.2), (5, 0.9), (7, 0.4)] {
        let ax = (pts[i + 1] - pts[i - 1]).unit();
        let mm = basis(ax, rrr * v(0.0, -1.0, 0.0));
        let mut ring = Vec::new();
        for a in linspace(-1.0, 1.0, 7) {
            let dirv = -mm.0[1] * a.cos() + mm.0[0] * a.sin();
            ring.push(pts[i] + ax * 0.12 * (2.0 * a + j).cos() + dirv * rs[i] * 0.97);
        }
        for (aa, b) in ring.windows(2).map(|w| (w[0], w[1])) {
            ops.push(sub(Cone(aa, b, 0.11 + 0.03 * j, 0.11 + 0.03 * j), 0.12));
        }
    }
    ops.push(add(Cone(base + up * 0.4, base + up * 1.05, rs[0] * 0.98 + 0.22, rs[0] * 0.95 + 0.22), 0.08)); // band
    // crescent pin on the band, front left
    let fwd = rrr * v(0.0, -1.0, 0.0);
    let side = rrr * v(1.0, 0.0, 0.0);
    let pc = base + up * 0.72 + (fwd + side * 0.6).unit() * (rs[0] + 0.3);
    let nrm = (fwd + side * 0.6).unit();
    let mm = basis(nrm, up);
    let cres = linspace(0.6, 2.0 * PI - 0.6, 9).map(|a| pc + (mm.0[0] * a.cos() + mm.0[1] * a.sin()) * 0.55).collect::<Vec<_>>();
    for i in 0..cres.len() - 1 {
        let w = 0.16 + 0.12 * (PI * (i as f64 + 0.5) / (cres.len() as f64 - 1.0)).sin();
        ops.push(add(Cone(cres[i], cres[i + 1], cfg.r_feature(w), cfg.r_feature(w)), 0.05));
    }
    (ops, pts[pts.len() - 1])
}

/// Shoulder mantle, open at the throat in a narrow V, longer at the back (no hood: the hair falls over it).
pub fn mantle(jt: &Joints) -> (impl Prim, impl Fn(V3) -> V3, V3, V3) {
    let (s, rc) = (jt.s, jt.rc);
    let chest = jt.chest;
    let pc = move |q: V3| chest + rc * (q * s);
    let ee = |q: V3, r: V3| Ellipsoid(pc(q), r * s, rc);
    let up = rc * v(0.0, 0.0, 1.0);
    let fwd = rc * v(0.0, -1.0, 0.0);
    let outer = Union(
        vec![Box::new(ee(v(0.0, 0.2, 1.55), v(5.2, 3.1, 2.4))), Box::new(ee(v(0.0, 1.3, 0.1), v(4.2, 2.5, 2.85)))],
        0.8 * s,
    );
    let m = Inter(outer, Plane(pc(v(0.0, 0.0, 0.1)), (-(up - fwd * 0.42).unit()).unit()), 0.12);
    let vv = Cone(pc(v(0.0, -3.6, -1.2)), pc(v(0.0, -2.7, 2.6)), 0.15 * s, 0.75 * s);
    (Diff(m, vv, 0.2 * s), pc, up, fwd)
}

/// Flap pouch hung on the sash at surface point q (normal n).
pub fn pouch(cfg: &Cfg, f: &mut Field, q: V3, n: V3, s: f64) {
    let up = UP;
    let mm = basis(n, up); // columns: side, up, out
    let c = q + n * 0.55 - up * 1.3;
    f.add(Ellipsoid(c, v(0.95, 1.1, 0.6) * s, mm), 0.2);
    // flap
    f.add(Cuboid(c + n * 0.35 + up * 0.45, v(1.0 * s, 0.55 * s, cfg.pick(0.3, 0.5)), 0.25, mm), 0.12);
    // toggle
    f.add(
        Cone(
            c + n * 0.7 - up * 0.05 - mm.0[0] * 0.35,
            c + n * 0.7 - up * 0.05 + mm.0[0] * 0.35,
            cfg.r_feature(0.2),
            cfg.r_feature(0.2),
        ),
        0.04,
    );
    f.add(Cone(q + n * 0.15, c + up * 0.8 + n * 0.25, cfg.pick(0.3, 0.45), cfg.pick(0.3, 0.45)), 0.1); // loop over the sash
}

/// Three quartz crystals in a cluster and two fallen leaves.
pub fn base_props(cfg: &Cfg, f: &mut Field, hh: f64) {
    let up = UP;
    let cc = v(6.6, 5.6, hh - 0.15);
    f.add(Ellipsoid(cc + up * 0.1, v(1.5, 1.2, 0.5), M3::ID), 0.2); // rock they grow from
    for (d, ln, r) in
        [(v(0.1_f64, 0.0_f64, 1.0_f64), 2.4_f64, 0.62_f64), (v(0.6, 0.35, 0.75), 1.6, 0.48), (v(-0.55, -0.2, 0.8), 1.3, 0.45)]
    {
        let dd = d.unit();
        f.add(Crystal::new(cc + up * 0.3 + dd * 0.25, dd, cfg.pick(r, r.max(0.6)), (ln * 0.75, ln), 30.0, 12.0), 0.03);
    }
    for [x, y, yaw, sz] in [[5.2_f64, -8.0_f64, 30.0_f64, 1.0_f64], [7.4, -6.2, -50.0, 0.8]] {
        let fw = v(yaw.to_radians().cos(), yaw.to_radians().sin(), 0.0);
        let c = v(x, y, hh + 0.05);
        let lt = cfg.pick(0.7, 0.9);
        f.add(Ellipsoid(c + up * (lt * 0.4), v(0.85 * sz, 1.7 * sz, lt / 2.0), M3([fw.cross(up), fw, up])), 0.1);
        // stalk
        f.add(Cone(c - fw * 1.6 * sz + up * 0.2, c - fw * 2.3 * sz + up * 0.25, cfg.r_feature(0.15), cfg.r_feature(0.15)), 0.03);
        if !cfg.fdm {
            f.sub(Cone(c - fw * 1.5 * sz + up * lt * 0.85, c + fw * 1.5 * sz + up * lt * 0.85, 0.06, 0.06), 0.02); // midrib
            for t in [-0.8, -0.2, 0.4] {
                for sg in [-1.0, 1.0] {
                    let q0 = c + fw * t * sz + up * lt * 0.85;
                    f.sub(Cone(q0, q0 + (fw * 0.45 + fw.cross(up) * sg * 0.6) * sz, 0.045, 0.045), 0.02);
                }
            }
        }
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 21;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.11);
    let (p, g) = pose(hh);
    let jt = p.solve();
    let s = jt.s;
    let (hs, rhh, rc, rp) = (jt.hs, jt.rh, jt.rc, jt.rp);
    let (pel, up) = (jt.pelvis, UP);
    let mut rng = Rng::new(seed);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // torso without the ball deltoids (the mantle and sleeve caps shape the shoulders)
    let mut ops = wizard::torso(&jt, 0.0, 0.88);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 0.78, false));
    }
    let (hb, hd) = bandit::head_ops(cfg, &jt, false, false, 0.84, 0.0, false);
    let pp = |q: V3| jt.on_head(q);
    let (face, ears) = face_ops(cfg, &jt);
    let (hat, hat_tip) = hat_ops(cfg, &jt);
    let mut hair =
        Tufts { n: 36, whorl: v(0.0, 0.5, 2.4), fringe: false, length: (2.0, 3.0), r: 0.36, lift: 0.1, ..Tufts::default() }
            .ops(cfg, pp, hs, &mut rng);
    hair.push(add(Ellipsoid(pp(v(0.0, 1.0, -1.3)), v(1.95, 1.35, 2.0) * hs, rhh), 0.5)); // down the nape
    for sx in [-1.0, 1.0] {
        hair.push(add(Ellipsoid(pp(v(sx * 1.45, 0.75, -1.6)), v(0.62, 0.9, 1.8) * hs, rhh), 0.45)); // behind the ears
    }
    let waist = pel + rp * (v(0.0, 0.0, 1.35) * s);
    let mut folds = Vec::new();
    for i in 0..14 {
        let th = -PI + 2.0 * PI * (i as f64 + rng.uniform(-0.3, 0.3)) / 14.0;
        if i % 2 == 1 {
            folds.push([th, rng.uniform(0.1, 0.16), -rng.uniform(0.45, 0.7), rng.uniform(0.0, 4.0)]);
        } else {
            folds.push([th, rng.uniform(0.17, 0.28), rng.uniform(0.45, 0.8), rng.uniform(0.0, 5.0)]);
        }
    }
    folds.extend([-150.0_f64, 160.0, 100.0, -100.0].into_iter().map(|a| [a.to_radians(), 0.13, -0.7, 1.0]).collect::<Vec<_>>());
    let robe = Robe {
        c: v(pel[0], pel[1] - 0.05, 0.0),
        r: (2.9 * s, 2.4 * s),
        z_top: waist[2] + 0.6,
        ground: g,
        flare: 0.17,
        folds,
        pool: 0.6,
        lift: cfg.pick(0.9, 1.05),
        back: 0.55,
        gather: 0.1,
    };
    let (man, pm, up_m, fwd_m) = mantle(&jt);
    // staff and hands
    let (rh, lh) = (jt.hand[-1.0], jt.hand[1.0]);
    let bb = v(STAFF_B[0], STAFF_B[1], hh - 0.2);
    let sd = (rh - bb).unit();
    let rs = cfg.r_haft(0.56);
    let tt = bb + sd * ((jt.crown[2] + 2.5 - bb[2]) / sd[2]);
    let (fb_r, fd_r) = pose::fist(cfg, rh, sd, v(-0.8, 0.45, 0.2), s * 0.92);
    let fin = v(0.2, -1.0, 0.0).unit();
    let hand_c = lh + v(0.0, 0.0, -0.15);
    let oh = pose::open_hand(cfg, hand_c, fin, v(0.0, 0.0, 1.0), s * 0.95, 1.8);
    let orb_c = hand_c + v(0.0, 0.0, 2.9) + fin * 0.3;
    let lo = v(-r_top - 0.4, -r_top - 0.4, hh - 1.0);
    let hi = v(r_top + 0.4, r_top + 0.4, (tt[2] + 4.0).max(hat_tip[2] + 1.0).max(orb_c[2] + 2.0));
    let mut f = Field::new(lo, hi, h);
    f.apply_each(&ops);
    f.add(robe, 0.8);
    let kn = jt.knee[1.0];
    f.add(Ellipsoid(kn + v(0.0, -0.8, 0.2), v(1.4, 1.1, 2.4) * s, M3::ID), 1.4); // cloth over the forward knee
    // the robe's bodice: eased over the chest and into the sash, soft folds down the front
    f.add(Ellipsoid(pc(v(0.0, 0.1, -2.0)), v(2.85, 2.15, 2.6) * s, rc), 0.9);
    if !cfg.fdm {
        for x in [-1.5_f64, -0.6, 0.5, 1.4] {
            let fp = outfit::surface_path(
                &f,
                &linspace(-0.6, -3.6, 6)
                    .map(|z| (pc(v(x * 0.4, 0.1, z)), rc * v(x * 0.35, -1.0, 0.0).unit()))
                    .collect::<Vec<_>>(),
                6.0,
                0.0,
            );
            outfit::groove_line(&mut f, &fp, 0.11, 0.08, 0.04, 1.6);
        }
    }
    garb::cloth_noise(&mut f, seed, 0.05, 1.4, &[(jt.head, 3.2 * hs), (lh, 2.0), (rh, 2.0)]);
    if !cfg.fdm {
        // gathers under the sash
        for x in linspace(-2.6, 2.6, 13) {
            for side in [-1.0, 1.0] {
                if let Some(q) = f.surface_point(waist - up * 0.9 + rp * v(x, 0.0, 0.0), rp * v(0.0, side * 1.0, 0.0), 6.0) {
                    f.sub(Cone(q + up * 0.45, q - up * (0.9 + 0.3 * (x * 3.0).sin().abs()), 0.08, 0.04), 0.04);
                }
            }
        }
    }
    // embroidered band above the hem: two raised borders, lozenges and dots between them
    let (z0, z1) = (g + 2.1, g + 3.4);
    let o = [pel[0], pel[1] - 0.05];
    for z in [z0, z1] {
        let ring = linspace(0.0, 2.0 * PI, 96 + 1)
            .take(96)
            .map(|th| f.surface_point(v(o[0], o[1], z), v(th.sin(), -th.cos(), 0.0), 9.0))
            .collect::<Vec<_>>();
        for (aa, b) in ring.iter().copied().zip(ring.iter().copied().cycle().skip(1)) {
            let (Some(aa), Some(b)) = (aa, b) else { continue };
            if (b - aa).len() < 0.9 {
                f.add(Cone(aa, b, cfg.r_feature(cfg.pick(0.2, 0.42)), cfg.r_feature(cfg.pick(0.2, 0.42))), 0.08);
            }
        }
    }
    if !cfg.fdm {
        let zm = (z0 + z1) / 2.0;
        for (i, th) in linspace(0.0, 2.0 * PI, 40 + 1).take(40).enumerate() {
            let d = v(th.sin(), -th.cos(), 0.0);
            let Some(q) = f.surface_point(v(o[0], o[1], zm), d, 9.0) else { continue };
            let nq = f.normal(q);
            if nq[2].abs() > 0.6 {
                continue;
            }
            let tg = up.cross(nq).unit();
            if i % 2 == 0 {
                let lz = vec![q + up * 0.4, q + tg * 0.36, q - up * 0.4, q - tg * 0.36, q + up * 0.4];
                outfit::groove_line(&mut f, &lz, 0.06, 0.03, 0.02, 1.6);
            } else {
                f.sub(Sphere(q, 0.13), 0.02);
            }
        }
    }
    // sash knotted at the left hip with two fringed tails; pouch and spell book
    let belt = pose::surface_ring(&f, waist, rp * v(0.0, 0.0, 1.0), rp * v(0.0, -1.0, 0.0), 44, 0.05, 12.0, None);
    pose::add_strap(&mut f, &belt, waist, 1.25 * s, cfg.fdm_min(0.5, 1.0), true, 0.14, 2.5);
    let kd = rp * v(0.65, -1.0, 0.0).unit();
    if let Some(kq) = f.surface_point(waist, kd, 8.0) {
        f.add(Ellipsoid(kq + kd * 0.3, v(0.6, 0.45, 0.55), basis(kd, v(0.0, 0.0, 1.0))), 0.12);
        for [ox, ln] in [[-0.3, 5.6], [0.35, 4.6]] {
            let o0 = waist + rp * v(ox, 0.0, 0.0);
            let pts = [
                vec![kq + kd * 0.25],
                outfit::surface_path(
                    &f,
                    &linspace(0.8, ln, 7)
                        .map(|dz| (o0 - v(0.0, 0.0, dz), (kd + rp * v(ox * 0.4, 0.0, 0.0)).unit()))
                        .collect::<Vec<_>>(),
                    10.0,
                    0.0,
                ),
            ]
            .concat();
            if pts.len() > 2 {
                outfit::band_panel(&mut f, &pts, 1.15, cfg.pick(0.62, 0.8), 0.05, true);
                let e = pts[pts.len() - 1];
                let nq = f.normal(e);
                let tg = nq.cross(up).unit();
                if !cfg.fdm {
                    // short fringe cut into the end
                    for ttt in linspace(-0.4, 0.4, 5) {
                        f.sub(Cuboid(e + tg * ttt + nq * 0.4 - up * 0.05, v(0.045, 0.6, 0.25), 0.02, basis(up, tg)), 0.01);
                    }
                }
            }
        }
    }
    let pd = rp * v(-0.8, -0.6, 0.0).unit();
    if let Some(pq) = f.surface_point(waist, pd, 8.0) {
        let n = f.normal(pq);
        pouch(cfg, &mut f, pq, n, s);
    }
    let bd = rp * v(-0.75, 0.66, 0.0).unit();
    if let Some(bq) = f.surface_point(waist - up * 3.2, bd, 9.0) {
        let nb = f.normal(bq).zip(v(1.0, 1.0, 0.3), |a, b| a * b).unit();
        let mut b_r = M3([up.cross(nb).unit(), nb, up]); // fore-edge sideways, boards against the robe
        b_r.0[0] = b_r.0[1].cross(b_r.0[2]);
        let bc = bq + nb * (0.55 + cfg.pick(0.4, 0.64) - 0.15); // inner board sunk into the robe, no crevice
        if cfg.fdm {
            // a closed block: the boards, ribbons and corner caps fall under the FDM minimum
            f.add(Cuboid(bc + b_r.0[0] * 0.1, v(2.05, 1.05, 1.62), 0.2, b_r), 0.05);
            f.add(Cone(bc - b_r.0[0] * 1.9 - b_r.0[2] * 1.6, bc - b_r.0[0] * 1.9 + b_r.0[2] * 1.6, 1.0, 1.0), 0.15);
            for z in [-0.9, 0.0, 0.9] {
                f.add(
                    Cone(bc - b_r.0[0] * 1.9 + b_r.0[2] * (z - 0.15), bc - b_r.0[0] * 1.9 + b_r.0[2] * (z + 0.15), 1.12, 1.12),
                    0.05,
                );
            }
        } else {
            wizard::book(cfg, &mut f, bc, b_r);
        }
        if let Some(tq) = f.surface_point(waist, bd.unit(), 8.0) {
            // strap from the sash to the spine
            let q0 = tq + f.normal(tq) * 0.1;
            pose::add_strap(
                &mut f,
                &[q0, tq + (bc + up * 1.7 - tq) * 0.5 + nb * 0.5, bc + up * 1.75 - b_r.0[0] * 1.4],
                bc,
                cfg.fdm_min(0.6, 1.0),
                cfg.pick(0.62, 0.75),
                false,
                0.08,
                2.5,
            );
        }
    }
    // bell sleeves and shoulder mantle
    let cuffs = wizard::sleeves(cfg, &mut f, &jt);
    f.add(&man, 0.3);
    wizard::mantle_details(cfg, &mut f, &jt, pm, up_m, fwd_m);
    // the robe's high neckline filling the mantle's opening at the throat
    f.add(Cone(jt.neck - up_c * 1.6 * s + fwd_c * 0.2, jt.neck + up_c * 0.35 * s, 1.25 * s, 0.85 * s), 0.5);
    let nl = pose::surface_ring(&f, jt.neck + up_c * 0.25 * s, up_c, fwd_c, 28, 0.0, 5.0, None);
    for (aa, b) in nl.iter().copied().zip(nl.iter().copied().cycle().skip(1)) {
        if (b - aa).len() < 1.2 {
            f.add(Cone(aa, b, cfg.r_feature(cfg.pick(0.22, 0.4)), cfg.r_feature(cfg.pick(0.22, 0.4))), 0.08); // rolled edge
        }
    }
    // head, face, ears, hair
    f.apply_each(&hb);
    f.apply_each(&hd);
    f.apply_each(&face);
    f.apply_each(&hair);
    if !cfg.fdm {
        // strand grooves round the back and sides of the head
        for a in linspace(-2.3, 2.3, 15) {
            let mut pts = Vec::new();
            for z in linspace(-0.2, -2.8, 6) {
                let d = rhh * v(a.sin(), a.cos(), 0.0).unit();
                if let Some(q) = f.surface_point(pp(v(0.0, 0.4, z)), d, 5.0) {
                    pts.push(q);
                }
            }
            for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                if (b - aa).len() < 1.2 {
                    f.sub(Cone(aa, b, 0.07, 0.07), 0.04);
                }
            }
        }
    }
    let lt = cfg.pick(0.7, 0.9);
    // back: one curtain of hair from under the brim, over the nape and the mantle, to the middle of the back,
    // parted at the bottom into five locks that end in points at different heights
    let c00 = jt.chest;
    let nll = 5;
    let hw = 2.25; // half width (chest units) over the back
    let zend = (0..nll)
        .map(|j| 0.75 - 0.75 * ((j as f64 - 2.0) / 2.0 * PI / 2.0).cos().powi(2) - 0.3 * (j % 2) as f64)
        .collect::<Vec<_>>();
    let cxs = (0..nll).map(|j| hw * ((2 * j + 1) as f64 / nll as f64 - 1.0)).collect::<Vec<_>>();
    let lw = hw / nll as f64; // lock half width
    let curtain = |p: V3| {
        let V3([lx, ly, lz]) = rc.inv(p - c00) / s;
        let wid = interp(lz, &[-6.0, 1.5, 3.4, 4.3, 5.2, 6.8], &[hw, hw, 2.05, 1.6, 1.85, 1.7]);
        let j = ((lx + hw) / (2.0 * lw)).floor().clamp(0.0, nll as f64 - 1.0) as usize;
        let fr = (lx - cxs[j]) / lw;
        let hem = zend[j] + fr * 1.1 * fr;
        let yreq = interp(lz, &[1.0, 2.6], &[2.5, 0.5]); // on the mantle's back face, not in the slot under its hem
        (lx.abs() - wid).max(hem - lz).max(lz - 6.1).max(yreq - ly) * s
    };
    let (blo, bhi) = bounds(
        [-3.0, 3.0]
            .into_iter()
            .flat_map(|x| [-1.0, 5.0].map(|y| (pc(v(x, y, -5.0)), pc(v(x, y, 8.0)))))
            .flat_map(|(a, b)| [(a, a), (b, b)]),
    );
    // restore the plain mantle under the hair: its drape grooves would otherwise be roofed over as tunnels
    f.map_box(blo, bhi, |p, d| smin(d, man.at(p).max(curtain(p) - 0.4), 0.05));
    outfit::feathered_panel(&mut f, |p: V3| lt * (-curtain(p) / 0.6).clamp(0.8, 1.0), &curtain, blo, bhi, 0.18);
    if !cfg.fdm {
        // strand grooves converging on each lock tip, the partings deeper
        for j in 0..nll {
            for o in [-1.0_f64, 0.0] {
                let mut pts = Vec::new();
                for lz in linspace(5.9, zend[j] + 0.5, 16) {
                    let taper = ((lz - zend[j]) / 3.0).clamp(0.15, 1.0);
                    let x = cxs[j] + o * lw * (if o > -0.9 { taper } else { 1.0 }) + 0.1 * (lz * 1.1 + j as f64 * 1.7).sin();
                    let org = pc(v(x, -0.5, lz));
                    if let Some(q) = f.surface_point(org, rc * v(0.0, 1.0, 0.0), 5.0) {
                        pts.push(q);
                    }
                }
                outfit::groove_line(&mut f, &pts, if o > -0.9 { 0.11 } else { 0.13 }, 0.08, 0.05, 1.3);
            }
        }
    }
    // front: two locks over each shoulder, lying on the mantle down the chest
    // a single fine braid from behind the left ear, over the front of the shoulder onto the mantle
    let rb = cfg.pick(0.42, 0.55);
    let guide = vec![pc(v(2.05, -0.2, 3.3)), pc(v(2.0, -1.5, 2.5)), pc(v(1.75, -2.2, 1.3)), pc(v(1.55, -2.45, 0.2))];
    let mut bp = vec![pp(v(1.6, 0.75, -1.1)), pp(v(1.75, 0.55, -2.0))];
    for gp in guide.iter().copied() {
        let o = jt.chest + up_c * (gp - jt.chest).dot(up_c);
        let q = fur::first_hit(&f, o, gp - o, 12.0);
        if let Some(q) = q {
            bp.push(q + f.normal(q) * rb * 0.7);
        }
    }
    if bp.len() > 3 {
        dwarf::braid(cfg, &mut f, &bp, rb, fwd_c, &[0.93]);
        let (e, d) = (bp[bp.len() - 1], (bp[bp.len() - 1] - bp[bp.len() - 2]).unit());
        let dd = (d * 0.3 - up_c).unit();
        let tq = f.surface_point(e - f.normal(e) * 1.5 + dd * 1.0, f.normal(e), 3.0);
        let tq = tq.map_or(e + dd * 1.0, |tq| tq + f.normal(tq) * rb * 0.6);
        f.add(Cone(e + dd * 0.2, tq, rb * 0.95, cfg.r_feature(0.32)), 0.15); // tuft below the tie, lying on the mantle
    }
    f.apply_each(&ears);
    f.apply_each(&hat);
    // orb above the open left palm, spiralling wisps between them
    f.apply_each(&oh);
    f.add(Cone(jt.wrist[1.0] - cuffs[1][1] * 0.9, hand_c, 0.5 * s, 0.6 * s), 0.2); // wrist out of the sleeve
    let r_o = 1.55;
    f.add(Sphere(orb_c, r_o), 0.0);
    if !cfg.fdm {
        for j in 0..3 {
            // swirl grooves round the orb
            let mut pts = Vec::new();
            for t in linspace(0.0, 1.0, 16) {
                let a = 2.0 * PI * (t * 1.2 + j as f64 / 3.0);
                let z = -0.85 + 1.7 * t;
                let rr = (r_o * r_o - z * z).max(0.05).sqrt();
                pts.push(orb_c + v(rr * a.cos(), rr * a.sin(), z));
            }
            outfit::groove_line(&mut f, &pts, 0.07, 0.03, 0.01, 1.2);
        }
    }
    let p0 = hand_c + v(0.0, 0.0, 0.25);
    let p1 = orb_c - v(0.0, 0.0, r_o * 0.6);
    for j in 0..3 {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 12) {
            let a = 2.0 * PI * (1.1 * t + j as f64 / 3.0);
            let rr = 0.55 * (PI * t).sin() + 0.15;
            pts.push(p0 + (p1 - p0) * t + v(rr * a.cos(), rr * a.sin(), 0.0));
        }
        biped::tube(&mut f, &pts, &vec![cfg.pick(0.32, 0.52); pts.len()], 0.08, false);
    }
    // staff: knotted shaft, bark grooves, carved band, leather binding, five roots cradling a crystal
    let ll = (tt - bb).len();
    let pts =
        linspace(0.0, ll, 15).map(|t| bb + sd * t + v(0.14 * (t * 0.55).sin(), 0.1 * (t * 0.41).cos(), 0.0)).collect::<Vec<_>>();
    biped::tube(&mut f, &pts, &[[vec![rs * 1.15], vec![rs; 13]].concat(), vec![rs * 1.1]].concat(), 0.05, false);
    let side0 = sd.cross(v(1.0, 0.0, 0.0)).unit();
    let mb = basis(sd, side0);
    for [ttt, a] in [[0.15_f64, 0.3_f64], [0.36, 2.2], [0.56, 4.0], [0.88, 1.1]] {
        let q = bb + (tt - bb) * ttt;
        let dvec = mb * v(a.cos(), a.sin(), 0.0);
        f.add(Ellipsoid(q + dvec * rs * 0.55, v(rs * 0.85, rs * 0.85, rs * 1.25), basis(sd, dvec)), 0.15); // knot
        f.add(Ring(q + dvec * (rs * 1.35), dvec.unit(), 0.3, cfg.r_feature(0.12)), 0.04); // ringed scar
        if !cfg.fdm {
            f.sub(Sphere(q + dvec * (rs * 1.42), 0.17), 0.04);
        }
    }
    if !cfg.fdm {
        let c0 = bb + (tt - bb) * 0.42; // carved spiral band below the hand
        let sp = linspace(0.0, 1.0, 20)
            .map(|t| c0 + sd * (1.6 * t) + (mb.0[0] * (10.0 * t).cos() + mb.0[1] * (10.0 * t).sin()) * (rs + 0.02))
            .collect::<Vec<_>>();
        outfit::groove_line(&mut f, &sp, 0.08, 0.03, 0.03, 0.8);
        for z in [0.0, 1.6] {
            f.add(Ring(c0 + sd * z, sd.unit(), rs + 0.02, cfg.r_feature(0.11)), 0.03);
        }
        for j in 0..3 {
            // bark grooves twisting along the upper shaft, clear of the band and the hand
            for [t0, t1] in [[0.62, 0.95]] {
                let gp = linspace(t0, t1, 12)
                    .map(|t| {
                        bb + (tt - bb) * t
                            + (mb.0[0] * (j as f64 * 2.1 + t * 6.0).cos() + mb.0[1] * (j as f64 * 2.1 + t * 6.0).sin()) * rs
                    })
                    .collect::<Vec<_>>();
                outfit::groove_line(&mut f, &gp, 0.06, 0.03, 0.02, 2.5);
            }
        }
    }
    if !cfg.fdm {
        outfit::streaks(&mut f, bb, tt, rs * 1.6, 0.04, seed + 3, (0.25, 0.15), (0.05, 0.95));
    }
    let out = v(-1.0, -0.3, 0.15).unit();
    for kk in 0..4 {
        // leather binding below the hand
        f.add(
            Ring(
                rh - sd * (1.3 + 0.4 * kk as f64),
                (sd + out * 0.12 * (if kk % 2 == 0 { 1.0 } else { -1.0 })).unit(),
                rs - 0.05,
                cfg.r_feature(0.17),
            ),
            0.04,
        );
    }
    let cr = tt + sd * 2.1;
    f.add(Crystal::new(cr, sd, 0.8, (1.3, 1.75), 58.0, 15.0), 0.03);
    let u = sd.cross(v(0.3, 0.6, 0.1)).unit();
    let vv = sd.cross(u);
    for kk in 0..5 {
        let a = kk as f64 * 2.0 * PI / 5.0 + 0.3;
        let dr = u * a.cos() + vv * a.sin();
        let dt = u * (a + 0.6).cos() + vv * (a + 0.6).sin(); // twist
        let claw = vec![
            tt - sd * 0.6,
            tt + dr * 0.8 + sd * 0.5,
            cr + dt * 1.05 - sd * 0.4,
            cr + dt * 0.85 + sd * 0.9,
            cr + (u * (a + 1.1).cos() + vv * (a + 1.1).sin()) * 0.55 + sd * 1.55,
        ];
        biped::tube(
            &mut f,
            &claw,
            &[rs * 0.8, rs * 0.68, cfg.r_feature(0.36), cfg.r_feature(0.32), cfg.r_feature(0.3)],
            0.15,
            false,
        );
    }
    f.add(Ellipsoid(tt, v(rs * 1.55, rs * 1.55, rs * 1.3), basis(sd, v(1.0, 0.0, 0.0))), 0.2);
    // wrist
    f.add(Cone(jt.wrist[-1.0] - cuffs[0][1] * 1.0, rh + out * 0.7 + cuffs[0][1] * 0.1, 0.54 * s, 0.5 * s), 0.2);
    f.apply_each(&fb_r);
    f.apply_each(&fd_r);
    // pointed slippers under the lifted hem
    for (x, y, yaw) in [(1.6_f64, -4.6_f64, 12.0_f64), (-1.7, -4.0, -16.0)] {
        let fw = v(yaw.to_radians().sin(), -yaw.to_radians().cos(), 0.0);
        let c0 = v(x, y, hh + 0.5);
        f.add(Ellipsoid(c0, v(0.8, 1.25, 0.58), basis(v(0.0, 0.0, 1.0), fw)), 0.3);
        biped::tube(
            &mut f,
            &[c0 + fw * 0.8, c0 + fw * 1.7 + v(0.0, 0.0, 0.1), c0 + fw * 2.2 + v(0.0, 0.0, 0.5)],
            &[0.58, 0.42, cfg.r_feature(0.3)],
            0.2,
            false,
        );
    }
    base_props(cfg, &mut f, hh);
    f.floor(hh - 0.6);
    let m_body = f.to_solid()?;
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&m_body), &[("crown", jt.crown[2] - hh)])
}
