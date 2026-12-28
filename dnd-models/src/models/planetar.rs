//! Planetar, Large, 50 mm base: a towering celestial warrior in plate, standing guard on a broken marble
//! stair with a huge greatsword planted point-down before it, both gauntleted hands resting on the grip,
//! its grand feathered wings spread wide and half-raised behind it, a stern, ageless face under a radiant
//! crown, lifted in judgment.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, V3, linspace, rot, v};
use crate::kits::common::soft_rest;
use crate::kits::fur::first_hit;
use crate::kits::monster::vrock::scaled;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, pose};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A grand feathered wing built round the origin (its root), spread wide and half-raised: a jointed arm
/// (shoulder, elbow, wrist) with seven primaries fanning from the hand and separating at their tips, eight
/// secondaries along the forearm, tertials, and two rows of coverts layered over the bones. Each feather is a
/// flat vane of even thickness. Place it with `scaled`.
fn grand_wing_ops(sx: f64, t_f: f64) -> Vec<Op> {
    let root = V3::default();
    let elbow = root + v(sx * 3.0, 1.4, 2.0);
    let wrist = elbow + v(sx * 3.0, 0.8, 3.0);
    let wtip = wrist + v(sx * 1.3, 0.3, 2.8);
    let mut ops = Vec::new();
    for (aa, b, ra, rb) in [(root, elbow, 0.75, 0.55), (elbow, wrist, 0.55, 0.45), (wrist, wtip, 0.45, 0.32)] {
        let ob = bones::bezier_tube(aa, (aa + b) / 2.0 + v(sx * 0.3, 0.3, 0.2), b, ra, rb, 8, 0.2);
        ops.extend(soft_rest(ob, 0.03));
    }
    let mut nrm = ((elbow - root).cross(wrist - elbow) * sx).unit();
    if nrm[1] < 0.0 {
        nrm = -nrm;
    }
    let feather = |a: V3, d: V3, ll: f64, w: f64, kk: f64| {
        let d = (d - nrm * d.dot(nrm)).unit();
        let x = nrm.cross(d).unit();
        add(Cuboid(a + d * ll * 0.5, v(w, t_f, ll * 0.5), t_f * 0.95, M3([x, nrm, d])), kk)
    };
    let out_dn = v(sx * 0.75, 0.2, -1.0).unit();
    let hdir = (wtip - wrist).unit();
    for j in 0..7 {
        // primaries fanning from the hand, separate at their tips
        let t = 0.1 + 0.9 * j as f64 / 6.0;
        let a = wrist + (wtip - wrist) * t;
        let d = (out_dn * (1.0 - j as f64 / 6.0) * 1.1 + hdir * (j as f64 / 6.0) + v(sx * 0.6, 0.0, 0.0)).unit();
        ops.push(feather(a, d, 4.6 + 0.4 * j as f64, 0.55, 0.1));
    }
    for j in 0..8 {
        // secondaries along the forearm
        let t = j as f64 / 7.0;
        let a = elbow + (wrist - elbow) * t;
        let d = (out_dn + v(0.0, 0.0, -0.2 * (1.0 - t)) - v(sx * 0.3 * (1.0 - t), 0.0, 0.0)).unit();
        ops.push(feather(a, d, 4.0 + 0.4 * t, 0.6, 0.1));
    }
    for j in 0..3 {
        // tertials (scapulars) over the shoulder
        let a = root + (elbow - root) * (0.3 + 0.3 * j as f64);
        ops.push(feather(a, v(sx * 0.3, 0.35, -1.0).unit(), 3.0 + 0.3 * j as f64, 0.6, 0.1));
    }
    for [off, ll] in [[0.2, 2.2], [0.85, 1.5]] {
        // two rows of coverts layered over the bones
        for seg in [[root, elbow], [elbow, wrist], [wrist, wtip]] {
            for t in linspace(0.15, 0.85, 3) {
                let a = seg[0] + (seg[1] - seg[0]) * t;
                ops.push(feather(a - out_dn * off, out_dn, ll, 0.55, 0.12));
            }
        }
    }
    ops
}

/// A broad greatsword blade standing point-down: flat faces, a long point, and a fuller down both faces.
fn blade_ops(cfg: &Cfg, tip: V3, up: V3, flat: V3, ll: f64, w0: f64, th: f64) -> Vec<Op> {
    let (tip, up, flat) = (tip, up.unit(), flat.unit());
    let side = flat.cross(up).unit();
    let mm = M3([side, flat, up]);
    let fn_ = move |p: V3| {
        let [x, y, z] = mm.inv(p - tip).0;
        let (x, y) = (x.abs(), y.abs());
        let hw = w0 * (0.78 + 0.22 * (z / ll).clamp(0.0, 1.0)) * ((z / 3.2).clamp(0.0, 1.0).sqrt() * 0.92 + 0.08).min(1.0);
        let thz = th * (0.45 + 0.55 * (z / 3.2).clamp(0.0, 1.0)).min(1.0);
        let bev = (x - hw) * 0.9 + (y - 0.35 * thz) * 0.45; // bevelled edges
        (x - hw).max(y - thz).max(bev).max((-z).max(z - ll))
    };
    let e = w0.max(th) + 1.0;
    let lo = tip.min(tip + up * ll) - V3::splat(e);
    let hi = tip.max(tip + up * ll) + V3::splat(e);
    let mut ops = vec![add(Func(fn_, lo, hi), 0.0)];
    let fd = cfg.pick(0.18, 0.18);
    for sg in [-1.0, 1.0] {
        // fuller down both faces
        ops.push(sub(Cuboid(tip + up * ll * 0.62 + flat * sg * (th + 0.02), v(w0 * 0.22, fd * 1.4, ll * 0.3), 0.1, mm), 0.05));
    }
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1200;
    let diam = 50.0;
    let (_, hhh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let at_z = |z: f64| hhh + z;
    let step = at_z(2.0); // it stands on the upper step
    let ss = 1.75;
    let sw_c = v(0.0, -7.2, step + 19.0); // cross-guard centre
    let pose = Pose {
        scale: ss,
        pelvis: v(0.0, 1.0, step + 25.6),
        pelvis_rot: v(-2.0, 0.0, 0.0),
        chest_rot: v(-4.0, 0.0, 0.0),
        head_rot: v(-8.0, 0.0, 0.0),
        span_mul: 1.1,
        head_scale: 0.95,
        ankle: Sides(v(-4.4, 1.0, step + 3.0), v(4.4, 1.6, step + 3.0)),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(sw_c + v(-1.3, 0.3, 1.6), sw_c + v(1.3, 0.3, 1.6)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.5), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pc = |q: V3| jt.chest + rc * (q * s);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let mut ops = pose::torso(&jt, -0.2, 1.15);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.1, false));
        ops.extend(pose::leg(&jt, sx, 1.05));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let fc = v(an[0], an[1], step + 0.9) + tf * 1.4;
        // sabaton
        ops.push(add(Ellipsoid(fc, v(1.3, 2.6, 1.0), M3([tf.cross(v(0.0, 0.0, 1.0)), tf, v(0.0, 0.0, 1.0)])), 0.5));
        ops.push(add(Cone(an, fc, 1.3, 1.2), 0.4));
        let (fb, fd) = pose::fist(cfg, jt.hand[sx], v(0.0, 0.0, 1.0), v(sx * 0.3, -1.0, 0.2).unit(), s * 0.9);
        ops.extend(fb);
        det.extend(fd);
    }
    let (hb, hd) = pose::head(cfg, &jt, true, false, 1.05, false);
    let ppp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // greatsword planted point-down
    let blade = 19.0;
    let upp = v(0.0, 0.0, 1.0);
    let flat = v(0.0, 1.0, 0.0);
    let mut sword = blade_ops(cfg, sw_c - upp * blade, upp, flat, blade - 0.4, 1.75, cfg.pick(0.55, 0.7));
    // guard block boss
    sword.push(add(Cuboid(sw_c, v(1.9, 0.75, 0.55), 0.25, M3::ID), 0.15));
    sword.push(add(Ellipsoid(sw_c + v(0.0, -0.65, 0.0), v(0.55, 0.3, 0.55), M3::ID), 0.1));
    for sx in [-1.0, 1.0] {
        // the cross-guard swept up into a pair of feathered wings
        let g0 = sw_c + v(sx * 1.6, 0.0, 0.0);
        let g2 = g0 + v(sx * 3.6, 0.0, 1.8);
        let ob = bones::bezier_tube(g0, g0 + v(sx * 2.0, 0.0, -0.4), g2, 0.55, cfg.r_feature(0.34), 8, 0.15);
        sword.extend(soft_rest(ob, 0.03));
        for j in 0..4 {
            // feathers along each wing of the guard, hanging down and out
            let u = 0.25 + 0.22 * j as f64;
            let q = g0 * (1.0 - u).powi(2) + (g0 + v(sx * 2.0, 0.0, -0.4)) * (2.0 * (1.0 - u) * u) + g2 * (u * u);
            let dv = v(sx * 0.35, 0.0, -1.0).unit();
            let tff = cfg.pick(0.32, 0.5);
            sword.push(add(Cuboid(q + dv * 0.7, v(0.38, tff, 0.8), tff * 0.9, M3([flat.cross(dv), flat, dv])), 0.08));
        }
    }
    sword.push(add(Cone(sw_c + upp * 0.4, sw_c + upp * 5.6, 1.0, 0.95), 0.1)); // grip, filling both fists
    for t in linspace(0.6, 5.0, 7) {
        sword.push(add(Ring(sw_c + upp * t, upp.unit(), 1.0, 0.22), 0.04)); // wire binding
    }
    let pm = sw_c + upp * 6.5;
    // pommel ring setting the gem
    sword.push(add(Ring(pm, flat.unit(), 0.95, 0.3), 0.08));
    sword.push(add(Ellipsoid(pm, v(0.8, 0.75, 0.95), M3::ID), 0.06));
    sword.push(add(Cone(pm + upp * 0.9, pm + upp * 1.5, 0.35, cfg.r_feature(0.3)), 0.05));
    // wings half-raised
    let mut wings = Vec::new();
    let t_f = cfg.pick(0.36, 0.6);
    for sx in [-1.0, 1.0] {
        // grand wings spread wide and half-raised
        let root = pc(v(sx * 1.2, 1.9, 1.9));
        wings.extend(scaled(grand_wing_ops(sx, t_f), root, 1.75));
    }
    let mut f = Field::new(v(-r_top, -r_top, hhh - 0.7), v(r_top, r_top, at_z(58.0)), h);
    ops.extend(sword);
    ops.extend(wings);
    f.apply_ops(&ops);
    f.apply_each(&det);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(ppp(q), r * hs, rh);
    f.add(ee(v(0.0, -1.95, 0.5), v(1.3, 0.32, 0.24)), 0.2); // firm, level brow
    f.add(ee(v(0.0, -1.5, -1.9), v(1.15, 0.8, 0.55)), 0.3); // strong jaw
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.05, -1.7, -0.75), v(0.6, 0.55, 0.65)), 0.35); // full, smooth cheeks: ageless, not gaunt
        // stern brows, drawn down
        f.add(Cone(ppp(v(sx * 0.25, -2.25, 0.4)), ppp(v(sx * 1.0, -2.1, 0.62)), 0.22 * hs, 0.2 * hs), 0.08);
    }
    // radiant crown: a circlet round the brow with rays standing out from it like a sunburst
    let cz = rh * v(0.0, 0.0, 1.0);
    let mut ring = Vec::new();
    for j in 0..20 {
        let a = 2.0 * PI * j as f64 / 20.0;
        let dv = rh * v(a.sin(), -a.cos(), 0.0);
        if let Some(tp) = f.surface_point(ppp(v(0.0, 0.0, 1.05)), dv, 4.0) {
            ring.push(tp + dv * 0.1);
        }
    }
    for (aa, b) in ring.iter().copied().zip([&ring[1..], &ring[..1]].concat().iter().copied()) {
        if (b - aa).len() < 2.0 {
            f.add(Cone(aa, b, 0.42, 0.42), 0.1);
        }
    }
    for (j, q) in ring.iter().copied().enumerate() {
        if j % 2 == 0 {
            let dv = (q - ppp(v(0.0, 0.0, 1.05)) + cz * 0.9).unit();
            let ln = if j % 4 == 0 { 2.2 } else { 1.4 };
            f.add(Cone(q, q + dv * ln, 0.5, cfg.r_feature(0.34)), 0.06); // ray
        }
    }
    // armour: muscled breastplate, neck guard, pauldrons, vambraces, tassets, robe, greaves
    f.add(Ellipsoid(pc(v(0.0, -0.3, 0.3)), v(3.4, 2.4, 3.0) * s, rc), 0.4);
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pc(v(sx * 1.3, -2.2, 1.2)), v(1.4, 0.5, 1.1) * s, rc), 0.4); // pectoral swells
    }
    f.add(Cone(pc(v(0.0, -2.55, 2.0)), pc(v(0.0, -2.4, -1.8)), 0.4, 0.4), 0.3); // centre ridge
    f.add(Ring(pc(v(0.0, 0.1, 3.0)), (rc * v(0.0, 0.0, 1.0)).unit(), 1.6 * s, 0.5), 0.2); // neck guard
    for sx in [-1.0, 1.0] {
        let shp = jt.sh[sx];
        for j in 0..3 {
            let q = shp + rc * v(sx * 0.3 * j as f64, 0.0, 0.8 - 0.6 * j as f64) * s;
            f.add(Ellipsoid(q, v(1.7 - 0.1 * j as f64, 1.6, 0.5) * s, rc * rot(0.0, sx * 24.0, 0.0)), 0.15);
        }
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        f.add(Cone(el + (wr - el) * 0.25, wr, 0.9 * s, 0.75 * s), 0.15);
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        f.add(Cone(kn + (an - kn) * 0.1, an + (kn - an) * 0.2, 1.0 * s, 0.8 * s), 0.15);
        f.add(Sphere(kn + v(0.0, -0.6, 0.2), 0.95 * s), 0.15);
    }
    let up = rp * v(0.0, 0.0, 1.0);
    let belt = pp(v(0.0, 0.0, -0.3));
    for j in 0..10 {
        // a full armoured skirt of tassets all round, two overlapping lames each
        let a = -PI + (j as f64 + 0.5) * 2.0 * PI / 10.0;
        let d = rp * v(a.sin(), -a.cos(), 0.0);
        let tp = first_hit(&f, belt, d, 8.0);
        let Some(tp) = tp else { continue };
        let xx = up.cross(d).unit();
        for lame in 0..2 {
            let q = tp + d * (0.55 + 0.35 * lame as f64) - up * (2.0 + 2.5 * lame as f64);
            let dn = (-up + d * 0.22).unit();
            let rt = M3([xx, dn.cross(xx).unit(), dn]);
            f.add(Cuboid(q, v(1.25, 0.42, 1.7), 0.3, rt), 0.12);
            f.add(Cone(q - dn * 1.4 + rt.0[1] * 0.4, q + dn * 1.4 + rt.0[1] * 0.4, 0.22, 0.22), 0.05); // embossed rib
        }
    }
    f.add(Ring(belt, up.unit(), 2.95 * s, 0.6), 0.15); // sword belt over the waist
    for sx in [-1.0, 1.0] {
        // greaves: a raised ridge down the shin, a fanned poleyn at the knee, banded sabatons
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        f.add(
            Cone(kn + (an - kn) * 0.15 + v(0.0, -1.0 * s, 0.0), an + (kn - an) * 0.2 + v(0.0, -0.85 * s, 0.0), 0.35, 0.3),
            0.12,
        );
        for j in 0..3 {
            // poleyn fan
            f.add(
                Ellipsoid(
                    kn + v(sx * (j as f64 - 1.0) * 0.6, -0.95 * s, 0.3 + 0.25 * (j as f64 - 1.0).abs()),
                    v(0.6, 0.35, 0.8),
                    rot(0.0, sx * (j as f64 - 1.0) * 25.0, 0.0),
                ),
                0.12,
            );
        }
        let tf = jt.toe[sx];
        for j in 0..4 {
            let ccc = v(an[0], an[1], step + 1.6 - 0.15 * j as f64) + tf * (0.6 + 0.85 * j as f64);
            // sabaton lames
            f.add(
                Ellipsoid(
                    ccc,
                    v(1.35 - 0.08 * j as f64, 0.42, 0.95 - 0.1 * j as f64),
                    M3([tf.cross(v(0.0, 0.0, 1.0)), tf, v(0.0, 0.0, 1.0)]),
                ),
                0.1,
            );
        }
    }
    for j in 0..12 {
        // flowing under-robe beneath the tassets
        let a = 2.0 * PI * j as f64 / 12.0;
        let d = v(a.sin(), -a.cos(), 0.0);
        let top = pp(v(0.0, 0.0, -1.2)) + d * 2.4 * s;
        let bot = v(jt.pelvis[0], jt.pelvis[1], step + 8.5) + d * 4.8;
        f.add(Cone(top, bot, 1.0, if j % 2 == 1 { 1.3 } else { 1.0 }), 0.5);
    }
    f.floor(hhh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 6.0);
    let head_top = tp.map_or(jt.crown[2] - hhh, |tp| tp[2] - hhh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // broken marble stair and fluted column stumps
    // broken corner of the upper step
    let mut gops = vec![
        add(Cuboid(v(0.0, 4.0, at_z(0.9)), v(16.0, 12.0, 1.1), 0.3, M3::ID), 0.0),
        add(Cuboid(v(0.0, -11.0, at_z(0.3)), v(14.0, 4.0, 0.5), 0.3, M3::ID), 0.0),
        sub(Ellipsoid(v(13.5, -3.5, at_z(2.6)), v(3.2, 3.0, 1.8), M3::ID), 0.3),
    ];
    let mut crng = Rng::new(seed + 3);
    for (x, zt, yf) in [
        (-12.0, at_z(2.0), -8.0),
        (-6.0, at_z(2.0), -8.0),
        (4.5, at_z(2.0), -8.0),
        (9.0, at_z(2.0), -8.0),
        (-9.0, at_z(0.8), -15.0),
        (6.5, at_z(0.8), -15.0),
    ] {
        // chipped and broken step edges: angular wedges knocked off the nosing
        let w = crng.uniform(0.9, 2.0);
        gops.push(sub(
            Cuboid(
                v(x + crng.uniform(-0.8, 0.8), yf, zt),
                v(w, 0.65, 0.65) * crng.uniform(0.8, 1.2),
                0.08,
                rot(crng.uniform(35.0, 55.0), crng.uniform(-12.0, 12.0), crng.uniform(-15.0, 15.0)),
            ),
            0.06,
        ));
    }
    if !cfg.fdm {
        // marble veining: fine meandering cracks across the treads and risers
        for _ in 0..9 {
            let p0 = v(crng.uniform(-14.0, 14.0), crng.uniform(-14.0, 14.0), 0.0);
            let mut ang = crng.uniform(0.0, PI);
            let mut pts = vec![p0];
            for _ in 0..5 {
                ang += crng.uniform(-0.6, 0.6);
                pts.push(pts[pts.len() - 1] + v(ang.cos(), ang.sin(), 0.0) * 1.6);
            }
            for (aa, b) in pts.windows(2).map(|w| (w[0], w[1])) {
                for (zz, ylim) in [(at_z(2.0), [-8.0, 16.0]), (at_z(0.8), [-15.0, -7.0])] {
                    if ((ylim[0] + 0.5) < aa[1] && aa[1] < ylim[1] - 0.5) && aa[0].abs() < 13.5 {
                        gops.push(sub(Cone(v(aa[0], aa[1], zz), v(b[0], b[1], zz), 0.13, 0.13), 0.02));
                    }
                }
            }
        }
    }
    // a fallen Ionic capital lying in the broken corner: abacus slab, rounded echinus, scrolled volutes
    let cpc = v(13.0, -4.6, at_z(2.2));
    let rcp = rot(0.0, 78.0, 25.0);
    let cp = |q: V3| cpc + rcp * q;
    // a stub of the shaft
    gops.push(add(Cuboid(cp(v(0.0, 0.0, 1.0)), v(3.0, 2.6, 0.5), 0.2, rcp), 0.1));
    gops.push(add(Ellipsoid(cp(v(0.0, 0.0, 0.1)), v(2.2, 2.0, 0.8), rcp), 0.3));
    gops.push(add(Cone(cp(v(0.0, 0.0, -0.4)), cp(v(0.0, 0.0, -1.6)), 2.0, 1.9), 0.2));
    for sx in [-1.0, 1.0] {
        gops.push(add(Ring(cp(v(sx * 2.4, 0.0, 0.3)), (rcp * v(0.0, 1.0, 0.0)).unit(), 0.75, 0.45), 0.1)); // volute scroll
        gops.push(add(Sphere(cp(v(sx * 2.4, 0.0, 0.3)), 0.4), 0.08)); // its eye
    }
    for (c, hh) in [([-15.0, 9.0], 6.0), ([15.0, 10.0], 3.4)] {
        let cc = v(c[0], c[1], at_z(0.0));
        gops.push(add(Cone(cc, cc + v(0.0, 0.0, hh + 2.4), 2.4, 2.3), 0.2));
        gops.push(sub(Cone(cc + v(0.0, 0.0, hh + 3.9), cc + v(0.0, 0.0, hh + 9.0), 3.9, 3.9), 0.1));
        for j in 0..10 {
            let a = 2.0 * PI * j as f64 / 10.0;
            let q = cc + v(2.4 * a.cos(), 2.4 * a.sin(), 0.0);
            gops.push(sub(Cone(q, q + v(0.0, 0.0, hh + 1.0), 0.32, 0.32), 0.05));
        }
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hhh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
