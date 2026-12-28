//! Valkyrie, Medium, 25 mm base: a chooser of the slain from Norse mythology, as the Eddic poems describe her: helmeted, in a coat of mail, with shield and a spear whose head shines, and a cloak of swan feathers. She stands on a battlefield among broken weapons, her spear raised, her round shield on her arm, looking down for the fallen she will choose.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, basis, frame, interp, linspace, rot, v};
use crate::kits::common::{arange, arclen};
use crate::kits::garb::{Dress, Gown, mail};
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::{Blade, Disc, Inter, Plane};
use crate::kits::{bones, pose};
use crate::mesh::largest;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Manifold, Result, figure};
use std::f64::consts::PI;

const SC: f64 = 0.78;
const CROWN: f64 = 23.4;
fn stance(hh: f64) -> (Pose, f64) {
    let g = hh - 0.1;
    let za = g + 1.35 * SC;
    let mut p = Pose {
        scale: SC,
        head_scale: 1.16,
        pelvis: v(0.0, 0.0, 0.0),
        span_mul: 0.9,
        pelvis_rot: v(0.0, 0.0, 6.0),
        chest_rot: v(3.0, 0.0, -4.0),
        head_rot: v(11.0, 0.0, -8.0),
        ankle: Sides(v(-1.6, 1.2, za), v(1.5, -2.2, za)),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.15, -1.0, 0.0)),
        hand: Sides(v(-5.0, -2.0, 0.0), v(4.8, -2.8, 0.0)),
        elbow_pole: Sides(v(-0.7, 0.6, -0.8), v(0.9, 0.6, -0.5)),
        ..Pose::default()
    };
    let jt = p.solve();
    p.pelvis = v(0.0, 0.0, hh + CROWN - (jt.crown[2] - jt.pelvis[2]));
    let jt = p.solve();
    p.hand = Sides(v(-5.1, -2.0, jt.chest[2] + 0.6), v(4.6, -2.9, jt.pelvis[2] + 1.2));
    (p, g)
}

/// Outer mid-surface of the cloak: falls away behind her with depth and wraps forward at the sides.
fn cloak_y(x: f64, z: f64, zt: f64, y0: f64) -> f64 {
    let d = (zt - z).max(0.0);
    y0 + 0.17 * d - 0.085 * x * x + 0.22 * (1.9 * x).sin() * (d / 8.0).clamp(0.0, 1.0)
}

fn cloak_hw(z: f64, zt: f64) -> f64 {
    let d = (zt - z).max(0.0);
    3.3 + 1.7 * (d / 12.0).clamp(0.0, 1.0)
}

/// One feather laid on the outer face of the cloak, its root at (x, z), pointing down.
fn feather(cfg: &Cfg, f: &mut Field, x: f64, z: f64, length: f64, hw: f64, zt: f64, y0: f64, t: f64, lift: f64, splay: f64) {
    let surf = |xx: f64, zz: f64| v(xx, cloak_y(xx, zz, zt, y0) + 0.6 * t, zz);
    let (a, b) = (surf(x, z), surf(x + splay, z - length));
    let n = v(0.17 * x, 1.0, 0.17).unit();
    let b = b + n * lift;
    let d = (b - a).unit();
    let w = n.cross(d).unit();
    let n = d.cross(w);
    let ll = (b - a).len();
    let tf = cfg.pick(0.42, 0.75);
    let rr = M3([w, n, d]);
    f.add(Ellipsoid((a + b) / 2.0, v(hw, tf, ll * 0.54), rr), 0.04);
    f.sub(Cone(a + d * 0.2 + n * (tf + 0.05), b - d * 0.9 + n * (tf + 0.03), 0.1, 0.08), 0.03); // shaft
}

/// Three-strand plait along the polyline pts: overlapping slanted lobes, left and right in turn.
fn braid(cfg: &Cfg, f: &mut Field, pts: &[V3], r: f64) {
    let s = arclen(pts);
    let at = |u: f64| V3([0, 1, 2].map(|k| interp(u, &s, &pts.iter().map(|p| p[k]).collect::<Vec<_>>())));
    let step = r * 0.95;
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(a, b, r * 0.55, r * 0.55), 0.08);
    }
    for (i, u) in arange(0.0, s[s.len() - 1] - 0.3, step).collect::<Vec<_>>().into_iter().enumerate() {
        let c = at(u);
        let d = (at(u + 0.5) - c).unit();
        let side = d.cross(v(0.0, 1.0, 0.0)).unit();
        let sg = if i % 2 == 1 { 1.0 } else { -1.0 };
        let rr = r * (1.0 - 0.3 * u / s[s.len() - 1]);
        let ax = (d * 0.8 + side * sg * 0.75).unit();
        f.add(Ellipsoid(c + side * sg * rr * 0.42, v(rr * 0.72, rr * 0.72, rr * 1.25), basis(ax, v(0.0, 1.0, 0.0))), 0.04);
    }
    let (e, d) = (pts[pts.len() - 1], (pts[pts.len() - 1] - pts[pts.len() - 2]).unit());
    f.add(Ring(e - d * 0.35, d.unit(), r * 0.45, cfg.r_feature(0.28)), 0.05); // binding
    f.add(Cone(e - d * 0.3, e + d * 1.3, cfg.r_feature(0.42), cfg.r_feature(0.22)), 0.08); // tuft
}

/// Planked round shield: rim, eight radial plank grooves, domed boss on a flange.
fn shield(cfg: &Cfg, f: &mut Field, c: V3, nrm: V3) {
    let n = nrm.unit();
    let mm = basis(n, UP);
    let (aa, b) = (mm.0[0], mm.0[1]);
    let (rs, t) = (5.0, cfg.pick(0.9, 1.2));
    f.add(Disc(c, n, rs, t / 2.0, 0.2), 0.05);
    let front = c + n * t / 2.0;
    let ww = |x: f64, y: f64, z: f64| front + aa * x + b * y + n * z;
    for i in 0..8 {
        let a = 2.0 * PI * (i as f64 + 0.5) / 8.0;
        let (u, vv) = (a.cos(), a.sin());
        f.sub(Cone(ww(1.7 * u, 1.7 * vv, 0.04), ww((rs - 0.6) * u, (rs - 0.6) * vv, 0.04), 0.15, 0.15), 0.04);
    }
    f.add(Ring(c, n.unit(), rs - 0.1, (t * 0.6).max(cfg.r_feature(0.45))), 0.05);
    f.add(Ring(ww(0.0, 0.0, 0.02), n.unit(), 1.65, cfg.r_feature(0.3)), 0.05);
    f.add(Inter(Sphere(ww(0.0, 0.0, -0.5), 1.5), Plane(ww(0.0, 0.0, 0.0), (-n).unit()), 0.05), 0.08);
    for i in 0..8 {
        let a = 2.0 * PI * i as f64 / 8.0;
        f.add(Sphere(ww((rs - 0.75) * a.cos(), (rs - 0.75) * a.sin(), 0.02), cfg.r_feature(0.25)), 0.03);
    }
}

/// A snapped sword, a broken spear shaft and a dropped helmet lying on the ground.
fn battlefield(cfg: &Cfg, hh: f64, r_top: f64) -> Result<Manifold> {
    let mut g = Vec::new();
    // broken sword, lying flat: snapped blade with a jagged end, the point a little way off
    let tip = v(0.2, -8.9, hh + 0.4);
    let d = v(-1.0, 0.16, 0.0).unit();
    let (u, vv, w) = frame(d, UP);
    let r0 = M3([u, vv, w]);
    let mut spin = (-r0.0[0][2]).atan2(r0.0[1][2]).to_degrees(); // local y (blade thickness) up
    if (r0 * rot(0.0, 0.0, spin)).0[1][2] < 0.0 {
        spin += 180.0;
    }
    g.extend(bones::sword(cfg, tip, d, 3.8, spin));
    let side = UP.cross(d);
    for (k, off) in [-0.6, 0.45].into_iter().enumerate() {
        // jagged break
        let q = tip + side * off - d * (0.1 - 0.35 * k as f64);
        g.push(sub(Cuboid(q, v(0.7, 0.7, 1.0), 0.02, rot(0.0, 0.0, 40.0 + 20.0 * k as f64)), 0.02));
    }
    let p0 = v(2.2, -9.3, hh + 0.3);
    g.push(add(Blade::new(&[p0, p0 + v(1.2, 0.1, 0.0), p0 + v(2.7, 0.35, 0.0)], &[0.85, 0.8, 0.05], 0.8, UP), 0.05));
    g.push(add(Cone(p0 + v(0.2, 0.0, -0.3), p0 + v(1.9, 0.2, -0.3), 0.45, 0.35), 0.15));
    // broken spear shaft in two pieces, splintered ends, the head still on one
    for [a, b] in [[[-9.2, 2.4], [-6.0, 6.2]], [[-5.4, 7.6], [-2.6, 8.9]]] {
        let (a, b) = (v(a[0], a[1], hh + 0.45), v(b[0], b[1], hh + 0.45));
        g.push(add(Cone(a, b, 0.55, 0.55), 0.05));
        let e = (b - a).unit();
        for off in [-0.25, 0.25] {
            let sd = UP.cross(e) * off;
            let (end, out) = if a[0] < -8.0 { (b, e) } else { (a, -e) };
            g.push(add(Cone(end + sd, end + sd * 1.8 + out * (0.9 + off), 0.35, cfg.r_feature(0.2)), 0.05));
        }
    }
    let (a, e) = (v(-9.2, 2.4, hh + 0.4), v(-0.64, -0.76, 0.0).unit());
    g.push(add(Cone(a, a + e * 0.5, 0.65, 0.6), 0.1));
    g.push(add(Blade::new(&[a + e * 0.3, a + e * 1.1, a + e * 2.3], &[0.4, 0.8, 0.0], 0.75, UP), 0.1));
    // dropped helmet, tipped on its side
    let c = v(7.2, 4.6, hh + 0.9);
    let ax = v(0.55, -0.45, 0.7).unit();
    let dome = Ellipsoid(c, v(1.75, 1.75, 1.9), basis(ax, UP));
    g.push(add(Inter(dome, Plane(c - ax * 0.25, (-ax).unit()), 0.05), 0.0));
    g.push(sub(Ellipsoid(c - ax * 0.35, v(1.05, 1.05, 1.1), basis(ax, UP)), 0.05));
    g.push(add(Ring(c - ax * 0.2, ax.unit(), 1.65, cfg.r_feature(0.33)), 0.05));
    let mm = basis(ax, UP);
    for k in [0, 1] {
        // crossed ridge straps over the dome
        let pts =
            linspace(0.05, PI - 0.05, 11).map(|t| c + (mm.0[k] * t.cos() + ax * (1.05 * t.sin())) * 1.8).collect::<Vec<_>>();
        g.extend(
            pts.windows(2)
                .map(|w| (w[0], w[1]))
                .map(|(aa, bb)| add(Cone(aa, bb, cfg.r_feature(0.26), cfg.r_feature(0.26)), 0.05))
                .collect::<Vec<_>>(),
        );
    }
    let mut ground = Field::from_ops(&g, cfg.vox(0.09), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.2);
    ground.to_solid()
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 2113;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let (p, g) = stance(hh);
    let jt = p.solve();
    let (s, hs, rhh, rc, _) = (jt.s, jt.hs, jt.rh, jt.rc, jt.rp);
    let (pel, chest) = (jt.pelvis, jt.chest);
    let pc = |q: V3| chest + rc * (q * s);
    let up = UP;
    let fwd = v(0.0, -1.0, 0.0);
    let mut ops = pose::torso(&jt, -0.4, 0.95);
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(pc(v(sx * 1.3, -1.35, 0.35)), v(1.3, 1.05, 1.15) * s, rc), 0.6));
        ops.extend(pose::arm(&jt, sx, 0.92, false));
        ops.extend(pose::leg(&jt, sx, 0.95));
        let (bb, bd) = pose::boot_ops(&jt, sx, true, 0.55, g);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 0.82, false);
    let pp = |q: V3| jt.on_head(q);
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, hh + 33.0), cfg.vox(cfg.pick(0.095, 0.1)));
    ops.extend(det);
    ops.extend(hb);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    // tunic under a knee-length mail coat
    let zw = pel[2] + 1.4 * s;
    let zk = jt.knee[1.0][2].min(jt.knee[-1.0][2]);
    let tunic = Dress {
        c: v(pel[0], pel[1] - 0.35, 0.0),
        rx: 2.6 * s,
        ry: 2.35 * s,
        z_top: zw,
        z_bot: zk - 0.3,
        flare: 0.17,
        folds: (0.14, 12.0),
        hem_amp: 0.08,
        bead: cfg.pick(0.3, 0.5),
        back_bulge: 0.0,
    };
    let coat = Dress {
        c: v(pel[0], pel[1] - 0.35, 0.0),
        rx: 2.95 * s,
        ry: 2.7 * s,
        z_top: zw + 0.3,
        z_bot: zk + 1.1,
        flare: 0.17,
        folds: (0.14, 12.0),
        hem_amp: 0.08,
        bead: cfg.pick(0.32, 0.55),
        back_bulge: 0.0,
    };
    let hem = coat.z_bot;
    f.add(Gown::new(tunic, 0.0, seed, 6.0, (0.0, 0.0)), 0.2);
    f.add(Gown::new(coat, 0.0, seed + 1, 6.0, (0.0, 0.0)), 0.25);
    for sx in [-1.0, 1.0] {
        // short mail sleeves with a rolled edge
        let (sh, el) = (jt.sh[sx], jt.elbow[sx]);
        let au = (el - sh).unit();
        let end = sh + au * 3.0 * s;
        f.add(Cone(sh, end, 1.45 * s, 1.3 * s), 0.3);
        f.add(Ring(end, au.unit(), 1.18 * s, cfg.r_feature(0.3)), 0.08);
    }
    let arms = [-1.0, 1.0].map(|sx| [jt.sh[sx], jt.elbow[sx]]);
    let in_mail = |p: V3| {
        // no rings on the forearms and hands
        let bare = arms.iter().any(|&[sh, el]| {
            let ab = el - sh;
            let t = (p - sh).dot(ab) / ab.dot(ab);
            t > 0.66 && (p - sh - ab * t).len() < 1.6
        });
        p[2] > hem + 0.35 && p[2] < jt.neck[2] - 0.4 && (p[0] - pel[0]).hypot(p[1] - pel[1] + 0.35) < 4.6 && !bare
    };
    mail(&mut f, in_mail, v(pel[0], pel[1], 0.0), up, v(0.0, 1.0, 0.0), cfg.pick(0.8, 1.3), cfg.pick(0.11, 0.1));
    f.add(Ring(jt.neck - up * 0.7 * s, (up - fwd * 0.3).unit(), 1.3 * s, cfg.r_feature(0.3)), 0.08); // neck edge
    let waist = pel + up * 1.6 * s;
    let ring = pose::surface_ring(&f, waist, up, fwd, 44, 0.08, 12.0, None);
    pose::add_strap(&mut f, &ring, waist, cfg.fdm_min(0.85, 1.15), cfg.fdm_min(0.5, 1.0), true, 0.08, 2.5);
    if let Some(bk) = f.surface_point(waist, fwd, 7.0) {
        f.add(Cuboid(bk, v(0.65, 0.4, 0.55), 0.15, M3::ID), 0.05);
        f.sub(Cuboid(bk + fwd * 0.4, v(0.28, 0.25, 0.22), 0.05, M3::ID), 0.02);
    }
    // swan-feather cloak
    let zt = jt.neck[2] - 0.7;
    let y0 = chest[1] + 2.0;
    let zb = hh + 4.6;
    let t = cfg.pick(0.95, 1.25);
    let cloak = move |p: V3| {
        let r = 0.3;
        let d1 = (p[1] - cloak_y(p[0], p[2], zt, y0)).abs() * 0.75 - t / 2.0 + r;
        let d2 = p[0].abs() - cloak_hw(p[2], zt) + r;
        let d3 = (p[2] - zt).max(zb - p[2]) + r;
        v(d1.max(0.0), d2.max(0.0), d3.max(0.0)).len() + d1.max(d2).max(d3).min(0.0) - r
    };
    f.add(Func(cloak, v(-5.8, y0 - 3.2, zb - 0.5), v(5.8, y0 + 0.17 * (zt - zb) + 1.5, zt + 0.8)), 0.2);
    if cfg.fdm {
        // a cord along each side edge, where the slanting sheet would end in a thin wedge
        for sx in [-1.0, 1.0] {
            let side = |z: f64| {
                let x = sx * (cloak_hw(z, zt) - 0.35);
                v(x, cloak_y(x, z, zt, y0), z)
            };
            f.add(Tube::new(&linspace(zt - 0.4, zb + 0.6, 12).map(side).collect::<Vec<_>>(), &[0.75; 12], false), 0.1);
        }
    }
    for sx in [-1.0, 1.0] {
        // over the shoulders, with a clasp at each
        let sh = jt.sh[sx];
        let back = v(sx * 2.7, cloak_y(sx * 2.7, zt - 0.4, zt, y0), zt - 0.4);
        let top = sh + v(-sx * 0.5, 0.2, 1.1 * s);
        let front = sh + v(-sx * 0.9, -1.45 * s, 0.35);
        f.add(Cone(back, top, 0.75, 0.75), 0.45);
        f.add(Cone(top, front, 0.75, 0.55), 0.3);
        f.add(Disc(front + fwd * 0.3, v(sx * 0.2, -1.0, 0.3).unit(), 0.75, cfg.pick(0.7, 1.0) / 2.0, 0.15), 0.05);
    }
    f.add(Cone(v(-2.6, y0 - 0.55, zt - 0.3), v(2.6, y0 - 0.55, zt - 0.3), 0.7, 0.7), 0.6);
    let (mut z, mut row) = (zb + 2.3, 0);
    while z < zt - 0.3 {
        // staggered rows from the hem up, each overlapping the one below
        let hw = cloak_hw(z - 1.0, zt);
        for x in arange(-hw + 0.55 + 0.6 * (row % 2) as f64, hw - 0.45, 1.2).collect::<Vec<_>>() {
            feather(cfg, &mut f, x, z, 2.5, 0.66, zt, y0, t, 0.18, 0.0);
        }
        z += 1.55;
        row += 1;
    }
    for x in [-2.4_f64, -1.2, 1.2, 2.4] {
        // small feathers over the shoulders
        feather(cfg, &mut f, x, zt + 0.1, 1.9, 0.62, zt, y0, t, 0.05, 0.0);
    }
    for x in arange(-4.2, 4.3, 1.2).collect::<Vec<_>>() {
        // long flight feathers at the hem
        feather(cfg, &mut f, x, zb + 2.0, 4.1 + 0.3 * (x * 2.0).cos(), 0.62, zt, y0, t, 0.1, 0.08 * x);
    }
    // face, helm, braid
    f.apply_each(&hd);
    f.apply_each(&pose::nasal_helm(cfg, &jt));
    for sx in [-1.0, 1.0] {
        // hair showing at the temples under the helm
        f.add(Cone(pp(v(sx * 1.75, -0.4, 0.3)), pp(v(sx * 1.55, 0.3, -1.6)), 0.55 * hs, 0.45 * hs), 0.15);
    }
    f.add(Ellipsoid(pp(v(0.0, 1.15, -0.5)), v(1.75, 1.4, 1.5) * hs, rhh), 0.2); // hair at the nape
    let start = pp(v(0.0, 2.15, -0.9));
    let mut path = vec![start];
    for z in [zt - 0.4, zt - 2.2, zt - 4.0, zt - 5.4] {
        path.push(v(0.0, (cloak_y(0.0, z, zt, y0) + 0.6 * t + 0.85).max(start[1] - 0.3), z));
    }
    braid(cfg, &mut f, &path, 0.9);
    // spear upright in the right fist
    let rh = jt.hand[-1.0];
    let rs = cfg.r_haft(0.5);
    let (fb, fd) = pose::fist(cfg, rh, up, v(-1.0, 0.1, 0.0), s * 1.05);
    f.apply_each(&fb);
    f.apply_each(&fd);
    let butt = v(rh[0], rh[1], hh + 6.0);
    let head0 = v(rh[0], rh[1], hh + 26.0);
    f.add(Cone(butt, head0, rs, rs), 0.08);
    f.add(Cone(butt - up * 0.2, butt + up * 0.9, rs + 0.18, rs + 0.05), 0.05);
    f.add(Cone(head0 - up * 0.7, head0 + up * 0.5, rs + 0.25, rs + 0.1), 0.05); // socket
    f.add(Ring(head0 - up * 0.6, up.unit(), rs + 0.15, cfg.r_feature(0.25)), 0.05);
    let bt = cfg.pick(0.75, 1.15);
    f.add(
        Blade::new(
            &[0.3, 1.5, 2.6, 4.1].into_iter().map(|z| head0 + up * z).collect::<Vec<_>>(),
            &[0.45, 1.15, 0.8, 0.05],
            bt,
            v(0.0, 1.0, 0.0),
        ),
        0.08,
    );
    f.add(Cone(head0, head0 + up * 3.3, cfg.r_feature(0.36), cfg.r_feature(0.2)), 0.08); // midrib
    // shield on the left forearm
    let lh = jt.hand[1.0];
    let (fb, fd) = pose::fist(cfg, lh, up, v(0.6, -0.8, 0.0), s);
    f.apply_each(&fb);
    f.apply_each(&fd);
    let n = v(0.55, -0.84, 0.04).unit();
    let mid = (lh + jt.elbow[1.0]) / 2.0;
    let c = lh * 0.7 + jt.elbow[1.0] * 0.3 + n * 1.35;
    shield(cfg, &mut f, c, n);
    f.add(Cone(mid, c - n * 0.2, 0.6, 0.7), 0.15); // arm strap behind the boss
    f.floor(hh - 0.6);
    let top = f.surface_point(pp(v(0.0, 0.3, 1.0)), UP, 6.0);
    let head_top = top.map_or(jt.crown[2] - hh, |top| top[2] - hh);
    let m = f.to_solid()?;
    let m = largest(m);
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&battlefield(cfg, hh, r_top)?).union(&m), &[("head_top", head_top)])
}
