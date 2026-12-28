//! Iron Golem, Large, 50 mm base: a towering armoured giant of riveted iron plate advancing through a
//! smoking forge-hall, a long greatsword held point-down across its front in the right fist, the left fist
//! clenched, poison vapour billowing from the grille in its chest and pouring to the floor.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::bones;
use crate::kits::common::grain;
use crate::kits::limbs::FlatCone;
use crate::kits::parts::Band;
use crate::kits::pose::{Pose, Sides};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Displace, Ellipsoid, Field, Func, Prim, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;
use std::sync::Arc;

/// Rounded box whose half extents in local x and y taper along local z: scaled by 1 + t * z / half length, so t > 0 widens
/// the +z end. An approximate distance, fine for tapers of a few tenths.
struct TaperedBox {
    b: Cuboid,
    t: f64,
}

impl Prim for TaperedBox {
    fn bbox(&self) -> (V3, V3) {
        let Cuboid(c, e, _, m) = &self.b;
        let g = 1.0 + self.t.abs();
        let e = m.extent(v(e[0] * g, e[1] * g, e[2]));
        (*c - e, *c + e)
    }
    fn at(&self, p: V3) -> f64 {
        let Cuboid(c, e, r, m) = &self.b;
        let q = m.inv(p - *c);
        let g = 1.0 + self.t * (q[2] / e[2]).clamp(-1.0, 1.0);
        let d = v(q[0].abs() - e[0] * g, q[1].abs() - e[1] * g, q[2].abs() - e[2]) + V3::splat(*r);
        d.max(V3::default()).len() + d[0].max(d[1]).max(d[2]).min(0.0) - r
    }
}

fn frame_part(a: V3, b: V3, up: V3) -> [V3; 3] {
    let ax = (b - a).unit();
    let u = up.perp(ax);
    let u = if u.len() < 1e-6 { v(0.0, 1.0, 0.0).perp(ax) } else { u };
    let u = u.unit();
    [ax, u, u.cross(ax)]
}

/// Bevelled block from a to b, half-width w (across), half-depth d (along `up` projected), tapering by
/// t towards b (t < 0 narrows it).
fn sb(a: V3, b: V3, w: f64, d: f64, up: V3, r: f64, pad: f64, t: f64) -> TaperedBox {
    let [ax, u, s] = frame_part(a, b, up);
    let half = 0.5 * (b - a).len() + pad;
    TaperedBox { b: Cuboid((a + b) * 0.5, v(w, d, half), r, M3([s, u, ax])), t }
}

/// Rotation whose local Z axis is ax (local X kept near perpendicular to ref).
fn frame_z(ax: V3, ref_: V3) -> M3 {
    let z = ax.unit();
    let mut r = ref_;
    if z.dot(r.unit()).abs() > 0.95 {
        r = v(1.0, 0.0, 0.0);
    }
    let x = r.cross(z).unit();
    M3([x, z.cross(x), z])
}

fn cyl(c: V3, r: f64, h: f64) -> impl Prim {
    let c = c;
    Func(
        move |p: V3| (((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt() - r).max((p[2] - c[2] - h / 2.0).abs() - h / 2.0),
        c - v(r, r, 0.1),
        c + v(r, r, h + 0.1),
    )
}

/// Rivets (spheres) where rays from interior origins along dirs leave the surface.
fn row(f: &mut Field, origins: &[V3], dirs: &[V3], r: f64, k: f64, out: f64) {
    for (o, d) in origins.iter().copied().zip(dirs.iter().copied()) {
        if let Some(tp) = f.surface_point(o, d, 8.0) {
            f.add(Sphere(tp + d.unit() * out, r), k);
        }
    }
}

/// A raised ridge through the surface points of rays from interior origins.
fn ridge(f: &mut Field, origins: &[V3], dirs: &[V3], r: f64, k: f64, lift: f64) -> Vec<V3> {
    let mut pts = Vec::new();
    for (o, d) in origins.iter().copied().zip(dirs.iter().copied()) {
        if let Some(tp) = f.surface_point(o, d, 8.0) {
            pts.push(tp + d.unit() * lift);
        }
    }
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a, b, r, r), k);
    }
    pts
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2100;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    let tip = v(-9.2, -7.4, zz(0.25)); // the greatsword's point rests on the floor
    let dsw = v(0.25, 0.12, 0.96).unit(); // from the point towards the pommel
    let blade = 19.0;
    let guard = tip + dsw * blade;
    let h_r = guard + dsw * 2.4;
    let pose = Pose {
        scale: 1.75,
        pelvis: v(0.0, 1.5, zz(22.0)),
        pelvis_rot: v(4.0, 0.0, 8.0),
        chest_rot: v(8.0, 0.0, 10.0),
        head_rot: v(-4.0, 0.0, -6.0),
        span_mul: 1.12,
        head_scale: 0.8,
        ankle: Sides(v(-4.4, 8.6, zz(2.4)), v(4.0, -6.4, zz(2.4))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.1, -1.0, 0.0)),
        knee_pole: Sides(v(-0.2, -1.0, 0.0), v(0.2, -1.0, 0.0)),
        hand: Sides(h_r, v(8.8, -3.2, zz(19.5))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(0.8, 0.6, -0.8)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rp, rc) = (jt.rp, jt.rc);
    let pp = |q: V3| jt.pelvis + rp * (q * s);
    let pc = |q: V3| jt.chest + rc * (q * s);
    // cuirass: a curved breastplate over a broad back, a plackart over the belly, the hips
    // waist
    let mut ops = vec![
        add(Ellipsoid(pc(v(0.0, 0.15, 0.7)), v(3.55, 2.45, 2.95) * s, rc), 0.0),
        add(Ellipsoid(pc(v(0.0, 0.55, 1.6)), v(3.95, 2.0, 1.6) * s, rc), 0.8),
        add(Ellipsoid(pc(v(0.0, -0.1, -1.7)), v(2.85, 2.15, 1.9) * s, rc), 0.9),
        add(Ellipsoid(pp(v(0.0, 0.1, 0.4)), v(3.0, 2.2, 1.6) * s, rp), 0.7),
        add(Cone(pc(v(0.0, 0.1, -2.2)), pp(v(0.0, 0.1, 1.0)), 2.5 * s, 2.7 * s), 0.8),
    ];
    let ux = rc * v(1.0, 0.0, 0.0);
    for sx in [-1.0, 1.0] {
        let (sh, el, wr, hd) = (jt.sh[sx], jt.elbow[sx], jt.wrist[sx], jt.hand[sx]);
        let out = (ux * sx).unit();
        // rerebrace couter vambrace flared cuff gauntlet fist
        ops.push(add(Cone(sh, el, 1.45 * s, 1.15 * s), 0.3));
        ops.push(add(Sphere(el, 1.2 * s), 0.25));
        ops.push(add(Cone(el, wr, 1.22 * s, 0.98 * s), 0.25));
        ops.push(add(Cone(wr - (wr - el).unit() * 1.1, wr + (wr - el).unit() * 0.3, 1.0 * s, 1.22 * s), 0.15));
        ops.push(add(sb(wr, hd + (hd - wr) * 0.55, 1.15 * s, 1.0 * s, v(0.0, -1.0, 0.0), 0.6, 0.0, 0.0), 0.2));
        let ax = (el - sh).unit();
        // couter wing
        ops.push(add(
            Ellipsoid(
                el + (out - ax * out.dot(ax)).unit() * 0.95 * s,
                v(1.15, 1.15, 0.3) * s,
                frame_z((out - ax * out.dot(ax)).unit(), v(0.0, 0.0, 1.0)),
            ),
            0.2,
        ));
        let (hp, kn, an) = (jt.hip[sx], jt.knee[sx], jt.ankle[sx]);
        let tf = jt.toe[sx];
        // cuisse poleyn greave calf of the greave
        ops.push(add(Cone(hp, kn, 2.15 * s, 1.55 * s), 0.4));
        ops.push(add(Sphere(kn, 1.35 * s), 0.3));
        ops.push(add(Cone(kn, an, 1.55 * s, 1.12 * s), 0.3));
        ops.push(add(
            Ellipsoid(kn + (an - kn) * 0.3 + v(0.0, 0.5, 0.0) * s, v(1.35, 1.25, 2.1) * s, frame_z(an - kn, v(0.0, 0.0, 1.0))),
            0.5,
        ));
        let lax = (an - hp).unit();
        let lo = (out - lax * out.dot(lax)).unit();
        ops.push(add(Ellipsoid(kn + lo * 1.15 * s, v(1.3, 1.3, 0.32) * s, frame_z(lo, v(0.0, 0.0, 1.0))), 0.2)); // poleyn wing
        // sabaton: lames stepping forward from the ankle to a pointed toe cap
        let basee = v(an[0], an[1], zz(0.9));
        for j in 0..4 {
            let cc = basee + tf * (0.2 + 1.05 * j as f64);
            ops.push(add(
                Ellipsoid(
                    cc + v(0.0, 0.0, 0.35 - 0.12 * j as f64),
                    v(1.9 - 0.15 * j as f64, 1.25, 1.1 - 0.15 * j as f64),
                    rot(0.0, 0.0, tf[0].atan2(-tf[1]).to_degrees()),
                ),
                0.12,
            ));
        }
        ops.push(add(Cone(basee + tf * 3.6 + v(0.0, 0.0, -0.2), basee + tf * 4.6 + v(0.0, 0.0, -0.45), 0.75, 0.35), 0.2));
        ops.push(add(Cone(an, basee + v(0.0, 0.0, 0.4), 1.12 * s, 1.15 * s), 0.3));
    }
    // neck and the horned great helm
    let hc = jt.head + rc * v(0.0, 0.2, -1.2);
    let rh = jt.rh;
    let hs = s * 0.82;
    let ph = |q: V3| hc + rh * (q * hs);
    // helm bowl flat-faced visor plate
    ops.push(add(Cone(pc(v(0.0, 0.3, 3.0)), ph(v(0.0, 0.1, -1.6)), 1.45 * s, 1.25 * s), 0.4));
    ops.push(add(Ellipsoid(ph(v(0.0, 0.1, 0.1)), v(1.65, 1.8, 2.0) * hs, rh), 0.4));
    ops.push(add(Ellipsoid(ph(v(0.0, -0.75, -0.1)), v(1.5, 1.2, 1.75) * hs, rh), 0.4));
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(56.0)), h);
    f.apply_ops(&ops);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    // the breastplate's medial ridge, the plackart's pointed top edge, the gorget
    ridge(
        &mut f,
        &linspace(2.7, -2.9, 12).map(|z| pc(v(0.0, 0.0, z))).collect::<Vec<_>>(),
        &vec![fwd_c; 12],
        0.3 * s * 0.6,
        0.35,
        0.0,
    );
    let mut vpts = Vec::new();
    for t in linspace(-1.0, 1.0, 13) {
        let a = (70.0 * t).to_radians();
        vpts.push((pc(v(0.0, 0.0, -0.55 - 0.9 * t.abs())), rc * v(a.sin(), -a.cos(), 0.0)));
    }
    // plackart edge
    ridge(
        &mut f,
        &vpts.iter().copied().map(|(o, _)| o).collect::<Vec<_>>(),
        &vpts.iter().copied().map(|(_, d)| d).collect::<Vec<_>>(),
        0.26,
        0.15,
        0.05,
    );
    // rivets under it
    row(
        &mut f,
        &vpts[1..vpts.len() - 1].iter().copied().map(|(o, _)| o + rc * v(0.0, 0.0, -0.45)).collect::<Vec<_>>(),
        &vpts[1..vpts.len() - 1].iter().copied().map(|(_, d)| d).collect::<Vec<_>>(),
        cfg.r_feature(0.32),
        0.03,
        0.0,
    );
    for j in 0..3 {
        // gorget lames
        f.add(
            Ring(pc(v(0.0, 0.25, 3.05 + 0.42 * j as f64)), (rc * v(0.0, 0.0, 1.0)).unit(), (1.75 - 0.12 * j as f64) * s, 0.3 * s),
            0.12,
        );
    }
    for sx in [-1.0, 1.0] {
        // rivets beside the medial ridge
        row(
            &mut f,
            &linspace(2.2, 0.0, 5).map(|z| pc(v(sx * 0.7, 0.0, z))).collect::<Vec<_>>(),
            &vec![(fwd_c + ux * sx * 0.25).unit(); 5],
            cfg.r_feature(0.32),
            0.03,
            0.0,
        );
    }
    // pauldrons of overlapping lames, rivets on their rims
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for j in 0..4 {
            let cc = sh + rc * v(sx * (0.25 + 0.28 * j as f64), 0.1, 0.55 - 0.6 * j as f64) * s;
            let rl = rc * rot(0.0, sx * (16.0 + 9.0 * j as f64), 0.0);
            f.add(Ellipsoid(cc, v(2.0 - 0.12 * j as f64, 1.95 - 0.1 * j as f64, 1.2 - 0.08 * j as f64) * s, rl), 0.12);
        }
        let c3 = sh + rc * v(sx * 1.1, 0.1, -1.25) * s;
        row(
            &mut f,
            &vec![c3; 5],
            &(0..5).map(|i| rc * v(sx * 1.0, -0.9 + 0.45 * i as f64, -0.35).unit()).collect::<Vec<_>>(),
            cfg.r_feature(0.32),
            0.03,
            0.0,
        );
    }
    // fauld lames round the hips and tassets over the thighs
    for j in 0..3 {
        f.add(
            Ellipsoid(pp(v(0.0, -0.1, 1.25 - 0.62 * j as f64)), v(3.15 + 0.14 * j as f64, 2.35 + 0.12 * j as f64, 0.42) * s, rp),
            0.08,
        );
    }
    for j in 0..2 {
        // culet lames over the seat
        f.add(
            Ellipsoid(
                pp(v(0.0, 1.7 + 0.1 * j as f64, -0.6 - 0.75 * j as f64)),
                v(2.7 - 0.2 * j as f64, 0.45, 0.95) * s,
                rp * rot(-15.0, 0.0, 0.0),
            ),
            0.12,
        );
    }
    for sx in [-1.0, 1.0] {
        f.add(Ellipsoid(pp(v(sx * 1.6, -1.65, -1.0)), v(1.55, 0.35, 1.5) * s, rp * rot(14.0, sx * 10.0, 0.0)), 0.15); // tasset
        // its lower lame
        f.add(Ellipsoid(pp(v(sx * 1.65, -1.85, -1.9)), v(1.4, 0.32, 0.9) * s, rp * rot(14.0, sx * 10.0, 0.0)), 0.1);
    }
    // greave ridges and rim rivets, cuff rivets
    for sx in [-1.0, 1.0] {
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        let mut fwdl = (an - kn).cross(v(1.0, 0.0, 0.0)).unit();
        if fwdl[1] > 0.0 {
            fwdl = -fwdl;
        }
        ridge(&mut f, &linspace(0.22, 0.92, 7).map(|t| kn + (an - kn) * t).collect::<Vec<_>>(), &vec![fwdl; 7], 0.28, 0.2, 0.0);
        let top = kn + (an - kn) * 0.18;
        row(
            &mut f,
            &vec![top; 5],
            &(0..5).map(|i| (fwdl + (an - kn).cross(fwdl) * 0.12 * (i as f64 - 2.0)).unit()).collect::<Vec<_>>(),
            cfg.r_feature(0.32),
            0.03,
            0.0,
        );
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let cuf = wr - (wr - el).unit() * 0.5;
        let sdc = (wr - el).cross(v(0.0, 0.0, 1.0)).unit();
        row(
            &mut f,
            &vec![cuf; 4],
            &linspace(-1.2, 1.2, 4).map(|a| ((wr - el).cross(sdc) * a.cos() + sdc * a.sin()).unit()).collect::<Vec<_>>(),
            cfg.r_feature(0.32),
            0.03,
            0.0,
        );
    }
    // helm: visor slit with a glowing bar sunk in it, breaths, a face ridge, horns, a low comb
    f.sub(Cuboid(ph(v(0.0, -1.95, 0.25)), v(1.25, 0.5, 0.17) * hs, 0.04, rh), 0.03); // visor slit
    f.add(Ellipsoid(ph(v(0.0, -1.62, 0.25)), v(1.05, 0.25, 0.1) * hs, rh), 0.02); // the glow behind it
    ridge(
        &mut f,
        &linspace(1.6, -1.5, 8).map(|z| ph(v(0.0, 0.0, z))).collect::<Vec<_>>(),
        &vec![rh * v(0.0, -1.0, 0.0); 8],
        0.24,
        0.12,
        0.0,
    );
    for i in 0..3 {
        for j in 0..2 {
            let o = ph(v(0.45 + 0.28 * i as f64, -0.3, -0.55 - 0.35 * j as f64));
            if let Some(tp) = f.surface_point(o, rh * v(0.25, -1.0, 0.0), 4.0) {
                f.sub(Sphere(tp, 0.2), 0.02); // breaths
            }
        }
    }
    for sx in [-1.0, 1.0] {
        // horns sweeping out and forward
        let hb = vec![ph(v(sx * 1.3, 0.25, 0.9)), ph(v(sx * 2.6, -0.1, 1.5)), ph(v(sx * 2.9, -1.2, 2.9))];
        f.apply_ops(&bones::bezier_tube(hb[0], hb[1], hb[2], 0.62 * hs, cfg.r_feature(0.3), 9, 0.15));
        for t in [0.2_f64, 0.38, 0.56] {
            let q = hb[0] * (1.0 - t).powi(2) + hb[1] * (2.0 * (1.0 - t) * t) + hb[2] * (t * t);
            let tg = (hb[1] - hb[0]) * (2.0 * (1.0 - t)) + (hb[2] - hb[1]) * (2.0 * t);
            f.sub(Ring(q, tg.unit(), (0.62 - 0.4 * t) * hs, 0.07), 0.03); // growth rings
        }
    }
    // comb
    f.add(
        Band::new(ph(v(0.0, 0.35, 1.95)), rh * v(1.0, 0.0, 0.0), 1.2 * hs, 0.45 * hs, 0.22 * hs, Some(rh * v(0.0, 1.0, 0.0))),
        0.2,
    );
    // vent grille in the breastplate and poison vapour billowing out, rolling down and spreading on the floor
    for j in 0..5 {
        let o = pc(v(0.0, 0.0, 1.25 - 0.42 * j as f64));
        if let Some(tp) = f.surface_point(o, fwd_c, 8.0) {
            f.sub(Cuboid(tp, v(1.3, 0.3, 0.1) * s, 0.04, rc), 0.03);
        }
    }
    let gv = f.surface_point(pc(v(0.0, 0.0, 0.4)), fwd_c, 8.0).ok_or("no skin where gv belongs")?;
    let fh = v(fwd_c[0], fwd_c[1], 0.0).unit();
    let land = v(gv[0], gv[1], zz(0.6)) + fh * 10.5 + v(6.5, 0.0, 0.0);
    let (c1, c2) = (gv + fh * 6.5 + v(2.0, 0.0, 1.5), gv + fh * 10.5 + v(6.0, 0.0, -5.0));
    let nb = Arc::new(Noise3::new(1.3, seed + 3));
    let puffs = nb.clone();
    let puff = |c: V3, r: f64| {
        Displace(
            Ellipsoid(c, v(r * 1.15, r, r * 0.9), M3::ID),
            {
                let nb = nb.clone();
                move |p: V3| 0.22 * r * nb.at(p)
            },
            0.22 * r,
        )
    };
    let path = linspace(0.0, 1.0, 18)
        .map(|t| gv * (1.0 - t).powi(3) + c1 * (3.0 * (1.0 - t).powi(2) * t) + c2 * (3.0 * (1.0 - t) * t * t) + land * t.powi(3))
        .collect::<Vec<_>>();
    for (i, q) in path.iter().copied().enumerate() {
        // a jet billowing out of the grille, rolling over and pouring down: cauliflower lobes
        let r = 0.9 + 2.5 * (i as f64 / 17.0).powf(0.8);
        f.add(puff(q, r), 0.5);
        for _ in 0..5 {
            let d = (rng.normal3(0.0, 1.0).zip(v(1.0, 1.0, 0.7), |a, b| a * b) + v(0.0, 0.0, 0.3)).unit();
            f.add(puff(q + d * r * 0.85, r * rng.uniform(0.5, 0.75)), 0.4);
        }
    }
    for _ in 0..14 {
        // the pool of vapour spreading over the flagstones
        let (a, rr) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(0.5, 6.0));
        let cc = land + v(rr * a.cos() * 1.4, rr * a.sin() * 0.9, -0.2);
        f.add(Displace(Ellipsoid(cc, v(1.5, 1.4, 0.75) * rng.uniform(1.0, 1.5), M3::ID), grain([(0.25, &puffs)]), 0.25), 0.6);
    }
    for j in 0..6 {
        // wisps curling off the cloud
        let q = path[3 + 2 * j];
        let d = (rng.normal3(0.0, 1.0) + v(0.0, -0.4, 0.6)).unit();
        f.apply_ops(&bones::bezier_tube(
            q,
            q + d * 2.2 + v(0.0, 0.0, 0.6),
            q + d * 3.4 + d.cross(v(0.0, 0.0, 1.0)) * 1.2,
            cfg.r_feature(0.5),
            cfg.r_feature(0.32),
            7,
            0.2,
        ));
    }
    // the greatsword: a long fullered blade, a broad crossguard with flared quillons, a wrapped grip, a pommel
    let sd = dsw.cross(fwd_c).unit();
    let nbb = dsw.cross(sd);
    let rs = M3([sd, nbb, dsw]);
    let bt = cfg.pick(0.42, 0.55);
    f.add(Cuboid(guard - dsw * (blade * 0.5 - 1.0), v(1.25, bt, blade * 0.5 - 1.0), 0.2, rs), 0.05); // blade
    f.add(FlatCone::new(tip + dsw * 2.2, tip, 1.22, cfg.r_feature(0.3), bt * 2.0, sd).rounded(0.15), 0.15); // point
    if !cfg.fdm {
        for sg in [-1.0, 1.0] {
            f.sub(Cuboid(guard - dsw * (blade * 0.42) + nbb * sg * bt, v(0.3, 0.12, blade * 0.38), 0.1, rs), 0.05); // fuller
        }
    }
    f.add(Cuboid(guard - dsw * 0.6, v(1.45, bt + 0.15, 0.6), 0.2, rs), 0.1); // ricasso
    f.add(Cuboid(guard, v(4.6, 0.65, 0.55), 0.3, rs), 0.1); // crossguard
    for sg in [-1.0, 1.0] {
        // flared, down-swept quillon ends
        f.add(Cone(guard + sd * sg * 4.4, guard + sd * sg * 5.4 - dsw * 0.6, 0.7, 0.55), 0.15);
        f.add(Sphere(guard + sd * sg * 5.5 - dsw * 0.7, 0.75), 0.1);
    }
    f.add(Cone(guard + dsw * 0.4, h_r + dsw * 3.4, 0.7, 0.65), 0.1); // grip
    for j in 0..5 {
        f.add(Ring(h_r + dsw * (2.0 + 0.32 * j as f64), dsw.unit(), 0.68, 0.14), 0.03); // wraps above the fist
    }
    f.add(Ellipsoid(h_r + dsw * 4.3, v(1.0, 1.0, 0.75), rs), 0.2); // pommel
    let n1 = Noise3::new(0.5, seed);
    f.ripple(0.5, |p| cfg.pick(0.03, 0.02) * n1.at(p)); // hammered texture
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hc, v(0.0, 0.0, 1.0), 8.0).ok_or("no skin where tp belongs")?;
    let head_top = tp[2] - hh;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // drop specks the hammered texture can leave off the comb's edge
    // forge-hall floor: a forge hearth heaped with coals, a big anvil on its block, a quench barrel, slag
    let mut gops = Vec::new();
    let fc = v(-13.5, 11.0, zz(0.0));
    let rff = rot(0.0, 0.0, 35.0);
    // the hearth its fire-pit
    gops.push(add(Cuboid(fc + v(0.0, 0.0, 1.7), v(4.2, 2.8, 1.7), 0.35, rff), 0.0));
    gops.push(sub(Cuboid(fc + v(0.0, 0.0, 3.4), v(3.3, 2.0, 0.9), 0.3, rff), 0.15));
    for j in 0..10 {
        for i in 0..2 {
            let q = fc + rff * v(-3.4 + 0.75 * j as f64, -2.85, 0.6 + 1.1 * i as f64);
            // brick joints
            gops.push(sub(Cuboid(q, if (j + i) % 2 == 1 { v(0.05, 0.1, 0.48) } else { v(0.36, 0.1, 0.05) }, 0.0, rff), 0.02));
        }
    }
    for _ in 0..26 {
        // coals heaped in the pit
        let q = fc + rff * v(rng.uniform(-2.7, 2.7), rng.uniform(-1.5, 1.5), 2.55 + rng.uniform(0.0, 0.55));
        gops.push(add(Ellipsoid(q, v(0.55, 0.5, 0.42) * rng.uniform(0.8, 1.3), rot(0.0, 0.0, rng.uniform(0.0, 180.0))), 0.12));
    }
    let ac = v(13.2, 6.5, zz(0.0));
    let ra = rot(0.0, 0.0, -30.0);
    // the anvil block, a sawn stump waist foot face horn hardy hole
    gops.push(add(cyl(ac, 2.4, 2.6), 0.0));
    gops.push(add(Cuboid(ac + v(0.0, 0.0, 3.3), v(1.0, 0.75, 0.75), 0.15, ra), 0.3));
    gops.push(add(Cuboid(ac + v(0.0, 0.0, 2.85), v(1.7, 1.2, 0.3), 0.12, ra), 0.2));
    gops.push(add(Cuboid(ac + v(0.0, 0.0, 4.55), v(3.0, 1.25, 0.6), 0.2, ra), 0.3));
    gops.push(add(Cone(ac + ra * v(2.8, 0.0, 4.65), ac + ra * v(5.6, 0.0, 4.85), 1.0, cfg.r_feature(0.4)), 0.2));
    gops.push(sub(Cuboid(ac + ra * v(-2.2, 0.0, 5.15), v(0.25, 0.25, 0.4), 0.0, ra), 0.03));
    for j in 0..8 {
        let a = 2.0 * PI * j as f64 / 8.0;
        // bark
        gops.push(sub(
            Cone(ac + v(2.45 * a.cos(), 2.45 * a.sin(), 0.2), ac + v(2.45 * a.cos(), 2.45 * a.sin(), 2.4), 0.12, 0.12),
            0.04,
        ));
    }
    let qb = v(15.0, -8.5, zz(0.0));
    // bellied barrel its water, below the rim
    gops.push(add(
        Displace(cyl(qb, 2.5, 4.4), move |p: V3| -0.12 * (PI * ((p[2] - qb[2]) / 4.4).clamp(0.0, 1.0)).sin(), 0.13),
        0.0,
    ));
    gops.push(sub(cyl(qb + v(0.0, 0.0, 3.7), 2.05, 1.0), 0.1));
    for z in [0.7, 2.2, 3.7] {
        gops.push(add(Ring(qb + v(0.0, 0.0, z), UP, if z != 2.2 { 2.52 } else { 2.64 }, 0.22), 0.05)); // hoops
    }
    for j in 0..14 {
        let a = 2.0 * PI * j as f64 / 14.0;
        let e = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(Cone(qb + e * 2.6 + v(0.0, 0.0, 0.1), qb + e * 2.6 + v(0.0, 0.0, 4.3), 0.07, 0.07), 0.02)); // staves
    }
    gops.push(add(Ring(qb + v(0.0, 0.0, 3.72), UP, 1.0, 0.1), 0.05)); // a ripple on the water
    // tongs
    gops.extend(bones::bezier_tube(
        qb + v(-1.6, 0.6, 4.2),
        qb + v(-2.8, 1.4, 2.8),
        qb + v(-3.4, 2.0, 0.3),
        cfg.r_feature(0.4),
        cfg.r_feature(0.36),
        6,
        0.05,
    ));
    gops.extend(bones::bezier_tube(
        qb + v(-1.3, 0.9, 4.2),
        qb + v(-2.5, 1.8, 2.7),
        qb + v(-3.0, 2.5, 0.3),
        cfg.r_feature(0.4),
        cfg.r_feature(0.36),
        6,
        0.05,
    ));
    for _ in 0..14 {
        let (a, r) = (rng.uniform(0.0, 2.0 * PI), rng.uniform(16.0, 21.0));
        gops.push(add(Ellipsoid(v(r * a.cos(), r * a.sin(), zz(0.2)), v(0.9, 0.7, 0.45) * rng.uniform(0.6, 1.3), M3::ID), 0.2));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
