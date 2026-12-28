//! Doppelganger, Medium, 25 mm base: a shapeshifter caught mid-change beside a cracked standing mirror,
//! its right half still a cloaked traveller (hair, a jerkin with buttons, a boot, a dagger and a
//! wind-blown half-cape), its left half already shed back into its true form: a gaunt, hairless, wrinkled
//! grey body with over-long limbs, long-fingered claws and a blank, bulging-eyed half-face. The seam
//! between the two halves melts and drips.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, modulo, rot, v};
use crate::kits::monster::human::dagger_ops;
use crate::kits::pose::{Pose, Sides};
use crate::kits::{claws, pose};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::Prim;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Func, Op, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// A half-cape: a sheet of even thickness t wrapped round a vertical axis through c from angle a0 to a1, from zt down to
/// about zb, flaring toward an uneven hem, with irregular folds that deepen downward, its lower part blown aside by a wind.
#[allow(clippy::too_many_arguments)]
fn half_cape(c: V3, rx: f64, ry: f64, zt: f64, zb: f64, a0: f64, a1: f64, t: f64, wind: [f64; 2], seed: u64) -> impl Prim {
    let mut rng = Rng::new(seed);
    let [p0, p1, p2] = std::array::from_fn(|_| rng.uniform(0.0, 2.0 * PI));
    let sheet = move |p: V3| {
        let depth = (zt - p[2]).max(0.0);
        let frac = (depth / (zt - zb)).clamp(0.0, 1.0);
        let blow = frac.powf(1.6);
        let (x, y) = (p[0] - c[0] - wind[0] * blow, p[1] - c[1] - wind[1] * blow);
        let th = modulo(x.atan2(-y), 2.0 * PI);
        let (f7, f11, f17) = (7.0 * th + p0, 11.0 * th + p1 + 1.5 * frac, 17.0 * th + p2);
        let fold = 0.45 * frac.powf(0.8);
        let rip = (f7.sin() + 0.55 * f11.sin() + 0.3 * f17.sin()) / 1.4;
        let rc = 1.0 / (th.sin() / rx).hypot(th.cos() / ry) + 0.32 * depth + fold * rip;
        let r = x.hypot(y);
        // the folds tilt the sheet: keep its true thickness even
        let slope = fold * (7.0 * f7.cos() + 6.05 * f11.cos() + 5.1 * f17.cos()) / 1.4 / r.max(0.5);
        let zb = zb + 0.5 * (5.0 * th + p1).sin() + 0.25 * (13.0 * th + p2).sin();
        let bead = 1.0 + 0.45 * (1.0 - (p[2] - zb) / 0.7).clamp(0.0, 1.0); // a rolled hem
        let rb = 0.45 * t; // every edge rounded to nearly half the sheet thickness
        let q = v(
            (r - rc).abs() - (0.5 * t * bead * (1.0 + slope * slope + 0.32 * 0.32).sqrt() - rb),
            (p[2] - zt).max(zb + 0.45 * (r - rc) - p[2]) + rb, // the hem cut square to the leaning sheet, not level
            (a0 - th).max(th - a1) * rc + rb,
        );
        q.max(V3::default()).len() + q[0].max(q[1]).max(q[2]).min(0.0) - rb
    };
    let e = rx.max(ry) + 0.32 * (zt - zb) + 1.5 + wind[0].abs().max(wind[1].abs()); // flare and wind both widen the hem
    Func(sheet, v(c[0] - e, c[1] - e, zb - 1.0), v(c[0] + e, c[1] + e, zt + 1.0))
}

/// A coopered barrel: a bulging body between flat heads, iron hoops and sunken heads.
fn barrel_ops(cfg: &Cfg, c: V3, axis: V3, r0: f64, hh: f64, bulge: f64) -> Vec<Op> {
    let (c, ax) = (c, axis.unit());
    let fn_ = move |p: V3| {
        let d = p - c;
        let zl = d.dot(ax);
        let rr = (d.dot(d) - zl * zl).max(0.0).sqrt();
        let rad = r0 + (1.0 - (zl / hh).clamp(-1.0, 1.0).powi(2)) * bulge;
        (rr - rad).max(zl.abs() - hh)
    };
    let e = r0 + bulge + hh + 0.5;
    let mut ops = vec![add(Func(fn_, c - V3::splat(e), c + V3::splat(e)), 0.0)];
    for u in [-0.82, -0.5, 0.5, 0.82] {
        ops.push(add(Ring(c + ax * hh * u, ax.unit(), r0 + bulge * (1.0 - u * u) + 0.02, cfg.pick(0.16, 0.3)), 0.03)); // hoops
    }
    for sg in [-1.0, 1.0] {
        ops.push(sub(Ellipsoid(c + ax * sg * (hh + 0.05), v(r0 - 0.5, r0 - 0.5, 0.18), frame_part(ax)), 0.05)); // sunken head
    }
    ops
}

fn frame_part(z: V3) -> M3 {
    let z = z.unit();
    let x = (if z[2].abs() < 0.9 { z.cross(v(0.0, 0.0, 1.0)) } else { z.cross(v(1.0, 0.0, 0.0)) }).unit();
    M3([x, z.cross(x), z])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1152;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.102);
    let at_z = |z: f64| hh + z;
    let pose = Pose {
        scale: 0.95,
        pelvis: v(0.0, 0.6, at_z(13.8)),
        pelvis_rot: v(4.0, 0.0, -10.0),
        chest_rot: v(6.0, 0.0, -14.0),
        head_rot: v(-4.0, 0.0, 16.0),
        span_mul: 0.9,
        head_scale: 1.0,
        ankle: Sides(v(-2.2, -2.6, at_z(1.6)), v(2.6, 3.4, at_z(1.6))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-5.0, -4.6, at_z(15.0)), v(6.6, -4.0, at_z(17.4))),
        elbow_pole: Sides(v(-0.8, 0.4, -0.6), v(1.0, 0.3, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (rc, rp) = (jt.rc, jt.rp);
    let pcc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, -0.3, 0.95);
    let mut det = Vec::new();
    // right side (sx = -1): clothed traveller; left side (sx = +1): gaunt true form
    ops.extend(pose::arm(&jt, -1.0, 1.12, false));
    ops.extend(pose::leg(&jt, -1.0, 1.05));
    let (bb, bd) = pose::boot_ops(&jt, -1.0, true, 0.45, hh);
    ops.extend(bb);
    det.extend(bd);
    ops.extend(pose::arm(&jt, 1.0, 0.7, true));
    ops.extend(pose::leg(&jt, 1.0, 0.7));
    let (an, tf) = (jt.ankle[1.0], jt.toe[1.0]);
    // long bare foot
    ops.push(add(
        Ellipsoid(an + tf * 1.4 + v(0.0, 0.0, -0.9), v(0.55, 2.0, 0.45), M3([tf.cross(v(0.0, 0.0, 1.0)), tf, v(0.0, 0.0, 1.0)])),
        0.4,
    ));
    for a in [-1.0, 0.0, 1.0] {
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let q = an + tf * 3.0 + sd * a * 0.35 + v(0.0, 0.0, -1.1);
        ops.push(add(Cone(q, q + tf * 0.9, cfg.pick(0.3, 0.5), cfg.r_feature(0.27)), 0.06));
    }
    let (hb, hd) = pose::head(cfg, &jt, true, true, 0.92, false);
    let pp = |q: V3| jt.on_head(q);
    let frame_y =
        |y: V3, z: V3| M3([y.unit().cross(z.unit()).unit(), y.unit(), y.unit().cross(z.unit()).unit().cross(y.unit()).unit()]);
    ops.extend(hb);
    det.extend(hd);
    // dagger in the right fist
    let gh = jt.hand[-1.0];
    let dax = v(-0.2, -0.8, 0.5).unit();
    let (fb, fd) = pose::fist(cfg, gh, dax, v(-1.0, 0.2, 0.2).unit(), 0.95);
    ops.extend(fb);
    det.extend(fd);
    ops.extend(dagger_ops(cfg, gh, dax, v(0.0, 0.3, 1.0).unit(), 4.2, 0.95, true));
    // long three-jointed claw on the left
    let mut hops = Vec::new();
    claws::hand(
        cfg,
        &mut hops,
        jt.wrist[1.0],
        (jt.hand[1.0] - jt.elbow[1.0]).unit(),
        v(0.0, -0.6, -1.0),
        1.25,
        26.0,
        30.0,
        1.0,
        18.0,
    );
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, at_z(28.0)), h);
    f.apply_ops(&ops);
    // thin the left half: carve its waist and ribs
    for j in 0..4 {
        if let Some(tp) = f.surface_point(pcc(v(0.8, 0.0, 0.8 - 0.8 * j as f64)), (rc * v(1.0, -0.3, 0.0)).unit(), 6.0) {
            f.sub(Ellipsoid(tp, v(0.25, 1.6, 0.25), rc * rot(0.0, 0.0, 70.0)), 0.1);
        }
    }
    f.sub(Ellipsoid(jt.pelvis + rp * v(2.6, -0.2, 2.0) * s, v(1.0, 1.6, 1.6) * s, rp), 0.6); // narrow waist
    f.apply_each(&det);
    f.apply_each(&hops);
    // wrinkled grey hide on the true-form half: fine creases across the limbs and body, faint pitting
    let nw = Noise3::new(1.2, seed + 3);
    let amp = cfg.pick(0.03, 0.03);
    f.ripple(0.3, |p| {
        if p[2] <= hh + 0.6 {
            return 0.0;
        }
        let mask = ((rc.inv(p - jt.chest)[0] - 0.2) / 0.7).clamp(0.0, 1.0);
        let w = nw.at(p);
        mask * (amp * (6.5 * p[2] + 2.0 * p[0] + 5.0 * w).sin() + 0.025 * w)
    });
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // the blank left half-face: smooth over the nose and ear, a huge round eye, a slit mouth
    f.add(ee(v(1.05, -1.4, -0.4), v(0.85, 0.9, 1.1)), 0.45); // smooth the cheek over, leaving the nose to the human half
    f.add(ee(v(1.9, 0.2, -0.3), v(0.35, 0.8, 0.9)), 0.4); // ear smoothed away
    f.sub(Sphere(pp(v(0.8, -2.05, 0.15)), 0.7 * hs), 0.14);
    f.add(Sphere(pp(v(0.8, -1.82, 0.15)), 0.66 * hs), 0.03); // huge, smooth, glossy round eye bulging from its socket
    f.add(Ring(pp(v(0.8, -2.0, 0.15)), (rh * v(0.25, -1.0, 0.0)).unit(), 0.66 * hs, cfg.pick(0.14, 0.45)), 0.12); // lid rim
    f.sub(ee(v(0.6, -2.1, -1.45), v(0.5, 0.25, 0.08)), 0.04); // slit mouth
    f.add(ee(v(0.9, 0.3, 1.0), v(1.1, 2.0, 1.4)), 0.4); // hairless dome on the left
    // hair on the human (right) half: a cap of hair over the right of the crown with a side-swept fringe
    f.add(ee(v(-0.75, 0.2, 0.95), v(1.2, 1.95, 1.4)), 0.3);
    f.add(ee(v(-0.85, -1.55, 1.15), v(0.95, 0.55, 0.42)), 0.25); // fringe
    f.add(ee(v(-0.25, -2.1, 0.62), v(0.4, 0.14, 0.12)), 0.08); // human eyebrow
    f.add(ee(v(-0.35, -2.25, -1.35), v(0.38, 0.12, 0.1)), 0.06); // lip
    // clothes on the right half: jerkin, belt, half-cape and half-hood
    f.add(Ellipsoid(pcc(v(-1.3, -0.1, 0.0)), v(1.9, 2.25, 3.1) * s, rc), 0.4);
    let pel = jt.pelvis;
    let up = rp * v(0.0, 0.0, 1.0);
    for j in 0..5 {
        let a = -PI * 0.95 + j as f64 * PI * 0.95 / 4.0;
        let q = pel + up * 0.8 + rp * v(2.5 * a.sin(), -2.4 * a.cos(), 0.0) * s;
        f.add(Sphere(q, 0.42), 0.15); // belt over the right half
    }
    let sh = jt.sh[-1.0];
    // jerkin edges: a hem band round the right half, a front opening edge with buttons, a rolled collar
    let hem = pose::surface_ring(&f, pel + up * 1.1, up, rp * v(-1.0, 0.0, 0.0), 14, 0.05, 12.0, Some((-1.6, 1.6)));
    pose::add_strap(&mut f, &hem, pel + up * 1.1, 0.55, cfg.pick(0.3, 0.5), false, 0.1, 2.5);
    let fwdc = rc * v(0.0, -1.0, 0.0);
    let mut edge = Vec::new();
    for j in 0..7 {
        let o = pcc(v(-0.55, 0.0, 2.2 - 0.85 * j as f64));
        let mut tp = f.surface_point(o, fwdc, 6.0);
        if tp.is_none() {
            tp = f.surface_point(o - fwdc * 4.0, fwdc, 6.0);
        }
        if let Some(tp) = tp {
            edge.push(tp);
        }
    }
    for (aa, bbb) in edge.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(aa + fwdc * 0.05, bbb + fwdc * 0.05, cfg.pick(0.22, 0.5), cfg.pick(0.22, 0.5)), 0.08); // opening edge
    }
    for q in edge[1..edge.len() - 1].iter().copied() {
        f.add(Sphere(q + fwdc * 0.18 + rc * v(-0.45, 0.0, 0.0), cfg.pick(0.24, 0.4)), 0.04); // buttons
    }
    let col = pose::surface_ring(
        &f,
        jt.neck - rc * v(0.0, 0.0, 0.35),
        rc * v(0.0, 0.0, 1.0),
        rc * v(-1.0, 0.0, 0.0),
        10,
        0.0,
        12.0,
        Some((-1.5, 1.4)),
    );
    for (aa, bbb) in col.windows(2).map(|w| (w[0], w[1])) {
        f.add(Cone(aa, bbb, cfg.pick(0.34, 0.55), cfg.pick(0.34, 0.55)), 0.12); // rolled collar
    }
    if !cfg.fdm {
        pose::sleeve_folds(&mut f, jt.elbow[-1.0], jt.wrist[-1.0], 0.95 * s, 3, s, UP);
    }
    // the hood, thrown back: a soft cowl bunched behind the right of the neck, its hollow facing up
    let hq = jt.neck + rc * v(-0.9, 1.5, 0.1) * s;
    f.add(Ellipsoid(hq, v(1.55, 1.15, 1.0) * s, rc * rot(-20.0, 0.0, 0.0)), 0.35);
    f.sub(Ellipsoid(hq + rc * v(0.0, 0.1, 0.75) * s, v(0.95, 0.55, 0.6) * s, rc * rot(-20.0, 0.0, 0.0)), 0.1);
    // half-cape from the right shoulder, flaring, folded, the hem blown back and out
    let cc = v(jt.chest[0] - 0.2, jt.chest[1] + 0.3, 0.0);
    let yaw = fwdc[0].atan2(-fwdc[1]);
    let cape = half_cape(
        cc,
        3.3 * s,
        2.65 * s,
        sh[2] + 0.4,
        at_z(2.6),
        modulo(PI - 0.25 + yaw, 2.0 * PI),
        modulo(1.5 * PI + 0.2 + yaw, 2.0 * PI),
        cfg.pick(1.0, 1.9),
        [-0.7, 1.0],
        seed,
    );
    f.add(cape, 0.3);
    f.add(Ellipsoid(sh + v(0.2, 0.5, 0.25), v(1.5, 1.6, 0.9) * s, rc), 0.4); // cape over the shoulder
    // the rippling, dripping seam down the midline
    // a melting boundary: the grey flesh rolls over the human skin in overlapping, sagging folds along the
    // midline, with long drips running down from it
    let lat = rc * v(1.0, 0.0, 0.0);
    for j in 0..26 {
        let t = j as f64 / 25.0;
        let o = jt.head + (jt.pelvis - jt.head) * t;
        for (sg, d) in [(-1.0, (rc * v(0.05, -1.0, 0.0)).unit()), (1.0, (rc * v(0.05, 1.0, 0.0)).unit())] {
            let Some(tp) = f.surface_point(o + lat * 0.25 * (j as f64 * 1.3).sin(), d, 6.0) else { continue };
            let down = (v(0.0, 0.0, -1.0) - d * -d[2]).unit();
            let ln = 0.4 + 0.15 * (j as f64 * 2.1 + sg).sin();
            // a sagging lip of flesh
            f.add(Ellipsoid(tp + lat * 0.15 - d * 0.12, v(0.42, ln, cfg.pick(0.3, 0.52)), frame_y(down, d)), 0.22);
            if (j + usize::from(sg > 0.0)) % 6 == 1 && (0.15 < t && t < 0.95) {
                let ll = 0.9 + 0.9 * (j * 7 % 5) as f64 / 4.0;
                let q1 = tp + lat * 0.25 + down * ll;
                let q1 = q1 + d * 0.15;
                f.add(Cone(tp + lat * 0.2 + down * 0.3, q1, cfg.pick(0.36, 0.6), cfg.pick(0.33, 0.58)), 0.08); // drip
                f.add(Sphere(q1 + down * 0.1, cfg.pick(0.42, 0.6)), 0.06); // its bead
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 4.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // cellar floor: a cracked standing mirror, a dropped coin purse
    let mc = v(6.5, 4.5, at_z(6.0));
    let rm = rot(0.0, 0.0, -40.0);
    let mm = |q: V3| mc + rm * q;
    // frame glass recess foot
    let mut gops = vec![
        add(Cuboid(mm(v(0.0, 0.15, 0.0)), v(2.6, 0.65, 5.6), 0.3, rm), 0.0),
        sub(Cuboid(mm(v(0.0, -0.55, 0.2)), v(2.0, 0.35, 4.9), 0.2, rm), 0.05),
        add(Cuboid(mm(v(0.0, 0.0, -5.6)), v(3.2, 1.4, 0.4), 0.2, rm), 0.2),
    ];
    for sx in [-1.0, 1.0] {
        // turned side posts finials claw feet
        gops.push(add(Cone(mm(v(sx * 2.6, -0.1, -5.2)), mm(v(sx * 2.6, -0.1, 5.6)), 0.55, 0.55), 0.1));
        gops.push(add(Sphere(mm(v(sx * 2.6, -0.1, 6.1)), 0.65), 0.1));
        gops.push(add(Sphere(mm(v(sx * 2.9, -0.5, -5.8)), 0.5), 0.1));
    }
    gops.push(add(Ellipsoid(mm(v(0.0, -0.05, 5.6)), v(2.2, 0.55, 1.1), M3::ID), 0.25)); // arched crest
    if !cfg.fdm {
        gops.push(sub(Sphere(mm(v(0.0, -0.75, 5.9)), 0.4), 0.08)); // a carved rosette in the crest
    }
    // the reflection: the true form's head and shoulders in low relief on the glass, with its one great eye
    let gz = -0.2 - 0.02; // glass plane (local y)
    gops.push(add(Ellipsoid(mm(v(0.3, gz, 2.1)), v(0.95, 0.22, 1.2), rm), 0.1));
    gops.push(add(Ellipsoid(mm(v(0.3, gz, 0.0)), v(1.65, 0.2, 0.95), rm), 0.3));
    gops.push(add(Cone(mm(v(0.3, gz + 0.1, 0.8)), mm(v(0.3, gz + 0.1, 1.4)), 0.42, 0.42), 0.15));
    gops.push(sub(Sphere(mm(v(0.55, gz - 0.3, 2.3)), 0.36), 0.04));
    let ip = [-0.9, 3.4]; // impact point the cracks radiate from
    let cr = cfg.pick(0.12, 0.22);
    for [ang, ln] in [[-0.3_f64, 3.0_f64], [0.6, 2.2], [1.4, 1.8], [2.3, 2.6], [3.3, 1.5], [4.2, 3.6], [5.2, 2.0]] {
        let (a, lo, hi) = (v(ip[0], ip[1], 0.0), v(-1.9, -4.7, 0.0), v(1.9, 5.0, 0.0));
        let mid = (a + v(ang.cos(), ang.sin(), 0.0) * ln * 0.5 + v(0.2, -0.1, 0.0)).max(lo).min(hi);
        let b = (a + v((ang + 0.15).cos(), (ang + 0.15).sin(), 0.0) * ln).max(lo).min(hi);
        for (u, vv) in [(a, mid), (mid, b)] {
            gops.push(sub(Cone(mm(v(u[0], gz - 0.05, u[1])), mm(v(vv[0], gz - 0.05, vv[1])), cr, cr), 0.02));
        }
    }
    gops.push(sub(Sphere(mm(v(ip[0], gz - 0.3, ip[1])), 0.36), 0.04)); // the impact pit
    // cellar: an upright barrel, a crate, a cask on its side and cobwebs between them
    gops.extend(barrel_ops(cfg, v(-7.6, 3.0, at_z(2.2)), v(0.0, 0.0, 1.0), 1.55, 2.2, 0.3));
    gops.extend(barrel_ops(cfg, v(7.6, -3.6, at_z(1.05)), v(0.35, 1.0, 0.0), 0.8, 1.35, 0.22));
    gops.push(add(Cuboid(v(7.0, -6.0, at_z(0.5)), v(0.5, 0.35, 0.5), 0.12, rot(0.0, 0.0, 25.0)), 0.05)); // chock
    let rk = rot(0.0, 0.0, 22.0);
    let kc = v(-4.0, 7.0, at_z(1.4));
    let kk = |q: V3| kc + rk * q;
    gops.push(add(Cuboid(kc, v(1.55, 1.55, 1.4), 0.08, rk), 0.0)); // crate
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            gops.push(add(Cuboid(kk(v(sx * 1.45, sy * 1.45, 0.0)), v(0.25, 0.25, 1.42), 0.06, rk), 0.02)); // corner posts
        }
        for sz in [-1.0, 1.0] {
            gops.push(add(Cuboid(kk(v(0.0, sx * 1.47, sz * 1.25)), v(1.5, 0.22, 0.22), 0.06, rk), 0.02)); // rails
            gops.push(add(Cuboid(kk(v(sx * 1.47, 0.0, sz * 1.25)), v(0.22, 1.5, 0.22), 0.06, rk), 0.02));
        }
    }
    gops.push(add(Cuboid(kk(v(0.0, -1.5, 0.0)), v(0.2, 0.2, 1.75), 0.06, rk * rot(0.0, 42.0, 0.0)), 0.02)); // diagonal brace
    if !cfg.fdm {
        for z in [-0.45, 0.45] {
            gops.push(add(Cuboid(kk(v(0.0, -1.6, z)), v(1.2, 0.12, 0.1), 0.05, rk), 0.01)); // raised plank seams
        }
    }
    // cobweb in the corner between the barrel and the crate: radial threads and two spiral rounds
    let wc = v(-6.6, 5.6, at_z(2.0));
    let anchors = vec![
        v(-7.0, 4.3, at_z(4.2)),
        v(-5.3, 5.6, at_z(2.8)),
        v(-5.2, 6.4, at_z(0.3)),
        v(-7.6, 6.6, at_z(0.1)),
        v(-8.6, 4.4, at_z(1.8)),
    ];
    let wr = cfg.pick(0.34, 0.55);
    for a in anchors.iter().copied() {
        gops.push(add(Cone(wc, a, wr, wr), 0.02));
    }
    for u in [0.4, 0.75] {
        let ring = anchors.iter().copied().map(|a| wc + (a - wc) * u).collect::<Vec<_>>();
        for (a, b) in ring.iter().copied().zip([&ring[1..], &ring[..1]].concat().iter().copied()) {
            let mid = (a + b) / 2.0 + v(0.0, 0.0, -0.15) + (wc - (a + b) / 2.0) * 0.12;
            gops.push(add(Cone(a, mid, wr, wr), 0.02));
            gops.push(add(Cone(mid, b, wr, wr), 0.02));
        }
    }
    let pc = v(-6.0, -5.4, at_z(0.5));
    gops.push(add(Ellipsoid(pc, v(1.0, 0.8, 0.7), M3::ID), 0.1));
    gops.push(add(Cone(pc + v(0.0, 0.0, 0.5), pc + v(0.2, 0.1, 1.2), 0.4, cfg.pick(0.3, 0.5)), 0.1));
    for j in 0..4 {
        // coins
        gops.push(add(
            Cone(
                pc + v(1.2 + 0.7 * j as f64, -0.6 + 0.3 * j as f64, -0.45),
                pc + v(1.2 + 0.7 * j as f64, -0.6 + 0.3 * j as f64, -0.25),
                cfg.pick(0.42, 0.55),
                cfg.pick(0.42, 0.55),
            ),
            0.02,
        ));
    }
    let mut ground = Field::from_ops(&gops, cfg.vox(0.1), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    let base = textured_base(diam, Style::Flagstone, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
