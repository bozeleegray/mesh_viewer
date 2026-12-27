//! Pit Fiend, Large, 50 mm base: a towering lord of the Hells, standing regal and terrible on a throne-dais
//! of black basalt, its vast bat wings mantled high behind it like a cloak, a great flanged mace held across
//! its body in the right fist, a ball of hellfire roiling in the raised left palm, a crown of horns on its
//! brow and its scaled tail coiled round its feet.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::pose::{Pose, Sides};
use crate::kits::{bones, claws, fiend, parts, pose};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

/// Cellular scale texture: every band voxel is raised by a dome round its nearest jittered cell centre,
/// so the skin reads as overlapping scales. weight: 0..1 where scales apply.
fn scales(f: &mut Field, weight: impl Fn(V3) -> f64 + Sync, cell: f64, amp: f64, seed: i64) {
    f.ripple(0.6, |p| {
        let w = weight(p);
        if w <= 0.001 {
            return 0.0;
        }
        let g = (p / cell).0.map(|x| x.floor() as i64);
        let mut best = f64::INFINITY;
        for n in 0..27 {
            let c = [g[0] + n / 9 - 1, g[1] + n / 3 % 3 - 1, g[2] + n % 3 - 1];
            let hash = c[0].wrapping_mul(73856093) ^ c[1].wrapping_mul(19349663) ^ c[2].wrapping_mul(83492791) ^ seed;
            let jitter = |a: usize| ((hash >> (10 * a)) & 1023) as f64 / 1023.0;
            let center = V3(std::array::from_fn(|a| (c[a] as f64 + 0.15 + 0.7 * jitter(a)) * cell));
            best = best.min((p - center).len());
        }
        let bump = (1.0 - best / (cell * 0.62)).clamp(0.0, 1.0).powf(0.6);
        -amp * w * (bump - 0.35)
    });
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1300;
    let diam = 50.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.15);
    let zz = |z: f64| hh + z;
    let mut rng = Rng::new(seed);
    // a wide, regal stance; ankles raised: digitigrade
    let pose = Pose {
        scale: 1.7,
        pelvis: v(0.0, 1.5, zz(23.0)),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(4.0, 0.0, -6.0),
        head_rot: v(-8.0, 0.0, 6.0),
        span_mul: 1.18,
        head_scale: 0.95,
        ankle: Sides(v(-6.6, 0.6, zz(6.2)), v(6.6, 3.0, zz(6.2))),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.35, -1.0, 0.0)),
        knee_pole: Sides(v(-0.55, -1.0, 0.0), v(0.55, -1.0, 0.0)),
        hand: Sides(v(-3.0, -7.6, zz(28.0)), v(15.0, -5.0, zz(36.0))),
        elbow_pole: Sides(v(-1.0, 0.2, -0.8), v(1.0, 0.4, -0.6)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let rc = jt.rc;
    let pc = |q: V3| jt.chest + rc * (q * s);
    let mut ops = pose::torso(&jt, 0.2, 1.3);
    ops.push(add(Ellipsoid(pc(v(0.0, 0.6, 1.6)), v(4.0, 2.4, 2.2) * s, rc), 0.9));
    let mut det = Vec::new();
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.12, true));
        ops.extend(pose::leg(&jt, sx, 1.18));
        let (an, tf) = (jt.ankle[sx], jt.toe[sx]);
        let sd = tf.cross(v(0.0, 0.0, 1.0));
        let ball = v(an[0], an[1], zz(1.3)) + tf * 3.2;
        // the long metatarsus down to the toes: it stands on them the hock a spur off the heel
        ops.push(add(Cone(an, ball, 1.5, 1.3), 0.4));
        ops.push(add(Sphere(an + v(0.0, 0.0, 0.2) + tf * -0.3, 1.45), 0.4));
        ops.push(add(Cone(an - tf * 0.4, an - tf * 1.9 + v(0.0, 0.0, -1.2), 0.8, cfg.r_feature(0.34)), 0.1));
        for a in [-1.0, 0.0, 1.0] {
            let d = (tf + sd * a * 0.4).unit();
            ops.push(add(Cone(ball, ball + d * 2.2 + v(0.0, 0.0, -0.3), 0.9, 0.75), 0.2));
            ops.push(add(
                Cone(ball + d * 2.2 + v(0.0, 0.0, -0.3), ball + d * 3.4 + v(0.0, 0.0, -1.0), 0.62, cfg.r_feature(0.32)),
                0.06,
            ));
        }
    }
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.35, false);
    let pp = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // mace across the body in the right fist
    let gh = jt.hand[-1.0];
    let maxx = v(0.55, -0.15, 1.0).unit();
    let (fb, fd) = pose::fist(cfg, gh, maxx, v(-1.0, -0.2, 0.0).unit(), s * 0.95);
    ops.extend(fb);
    det.extend(fd);
    let rhh = cfg.r_haft(0.85);
    let (butt, top) = (gh - maxx * 5.0, gh + maxx * 12.0);
    ops.push(add(Cone(butt, top, rhh, rhh * 0.95), 0.0));
    ops.push(add(Sphere(butt, rhh * 1.5), 0.2));
    let mh = top + maxx * 1.4;
    ops.push(add(Ellipsoid(mh, v(1.7, 1.7, 2.2), fiend::frame_z(maxx)), 0.3));
    let ref_ = maxx.cross(v(0.0, 0.0, 1.0)).unit();
    for j in 0..7 {
        // flanges
        let ang = 2.0 * PI * j as f64 / 7.0;
        let d = ref_ * ang.cos() + maxx.cross(ref_) * ang.sin();
        ops.push(add(Cuboid(mh + d * 1.8, v(cfg.pick(0.35, 0.52), 1.0, 1.8), 0.12, M3([maxx.cross(d), d, maxx])), 0.08));
    }
    ops.push(add(Cone(mh + maxx * 1.8, mh + maxx * 3.6, 0.8, cfg.r_feature(0.34)), 0.1)); // spike
    // left hand open, palm up, hellfire roiling off it
    let mut hops = Vec::new();
    let wl = jt.wrist[1.0];
    let hdl = (wl - jt.elbow[1.0]).unit();
    claws::hand(cfg, &mut hops, wl, hdl, v(0.0, 0.0, 1.0), s * 1.05, 28.0, 30.0, 0.9, 18.0);
    let mut fire = Vec::new();
    let fc = wl + hdl * 2.6 + v(0.0, 0.0, 3.0); // over the palm the hand actually reaches (the IK target is out of reach)
    fire.push(add(Sphere(fc, 3.4), 0.4)); // a great ball of hellfire
    fire.push(add(Cone(wl + hdl * 2.0 + v(0.0, 0.0, 0.6), fc, 1.0, 1.8), 0.5)); // rising off the palm
    for j in 0..7 {
        // licks swirling round and up off it
        let a = 2.0 * PI * j as f64 / 7.0;
        fiend::lick(
            cfg,
            &mut fire,
            fc + v(2.6 * a.cos(), 2.6 * a.sin(), 0.8),
            v(0.5 * (a + 1.2).cos(), 0.5 * (a + 1.2).sin(), 1.0),
            rng.uniform(4.0, 6.0),
            cfg.pick(cfg.r_feature(1.1), 1.3),
            &mut rng,
            v((a + 1.6).cos(), (a + 1.6).sin(), 0.4),
            j % 2 == 0,
            8,
        );
    }
    // tail coiling round the feet
    let tc =
        vec![jt.pelvis + jt.rp * v(0.0, 3.0, -1.2), v(-6.0, 14.0, zz(4.0)), v(-16.0, -2.0, zz(1.6)), v(-9.0, -13.0, zz(2.2))];
    let tpts = linspace(0.0, 1.0, 34).map(|t| fiend::cubic(&tc, t)).collect::<Vec<_>>();
    fiend::tube(&mut ops, &tpts, 2.4, 0.8, 0.3, 0.3);
    for i in (2..32).step_by(2) {
        // overlapping dorsal plates down the tail
        let tg = (tpts[i + 1] - tpts[i - 1]).unit();
        let r = 2.4 - 1.6 * i as f64 / 33.0;
        ops.push(add(
            Ellipsoid(tpts[i] + v(0.0, 0.0, r * 0.4) - tg * 0.3, v(r * 1.05, r * 0.9, 0.5 * r + 0.3), fiend::frame_z(tg)),
            0.2,
        ));
    }
    let (end, td) = (tpts[tpts.len() - 1], (tpts[tpts.len() - 1] - tpts[tpts.len() - 3]).unit());
    let sdd = td.cross(v(0.0, 0.0, 1.0)).unit();
    ops.push(add(Cone(end, end + td * 2.6, 0.9, cfg.r_feature(0.34)), 0.12));
    for sg in [-1.0, 1.0] {
        ops.push(add(Cone(end + td * 1.0, end + td * 0.2 + sdd * sg * 1.4, 0.6, cfg.r_feature(0.32)), 0.06));
    }
    // wings: larger, mantled high and swept forward round it like a cloak (knuckles and thumb claw from _wing)
    let t_mem = cfg.pick(0.85, 1.1);
    let mut wings = Vec::new();
    let ks = 1.32;
    for sx in [-1.0, 1.0] {
        let root = pc(v(sx * 2.2, 1.8, 2.0));
        let (w, _) = fiend::bone_wing(cfg, sx, V3::splat(0.0), &mut rng, t_mem / ks, false);
        // swing the wing's span forward round the body
        wings.extend(fiend::placed(w, ks, rot(0.0, 0.0, -sx * 52.0), root, 0.0));
    }
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(62.0)), h);
    f.apply_ops(&ops);
    let hcen = jt.head;
    let scale_mask = |p: V3| {
        // scales over the limbs, back and tail; not on the face, chest plates or mace
        let far_head = (((p - hcen).len() - 4.0) / 1.0).clamp(0.0, 1.0);
        let ax = (top - butt).unit();
        let t = (p - butt).dot(ax).clamp(0.0, (top - butt).len() + 3.0);
        let far_mace = (((p - (butt + ax * t)).len() - 1.6) / 0.6).clamp(0.0, 1.0);
        far_head * far_mace
    };
    scales(&mut f, scale_mask, cfg.pick(0.95, 1.2), cfg.pick(0.22, 0.28), seed as i64);
    wings.extend(fire);
    f.apply_ops(&wings);
    f.apply_each(&det);
    f.apply_each(&hops);
    let (hs, rh) = (jt.hs, jt.rh);
    let ee = |q: V3, r: V3| Ellipsoid(pp(q), r * hs, rh);
    // face: jutting brow, fangs, spiny beard, crown of horns, two great curled horns
    f.add(ee(v(0.0, -1.95, 0.5), v(1.75, 0.62, 0.5)), 0.3); // a heavy, jutting brow
    for sx in [-1.0, 1.0] {
        f.add(ee(v(sx * 1.0, -1.85, 0.85), v(0.7, 0.5, 0.4)), 0.25); // brow knots over each eye
        f.add(ee(v(sx * 1.3, -1.2, -1.55), v(0.6, 0.9, 0.7)), 0.35); // the wide jaw hinge
    }
    f.add(ee(v(0.0, -1.6, -1.75), v(1.65, 1.05, 0.85)), 0.4); // a wide, heavy jaw
    f.sub(ee(v(0.0, -2.35, -1.45), v(1.15, 0.4, 0.3)), 0.08); // snarling mouth
    for sx in [-1.0, 1.0] {
        f.sub(ee(v(sx * 0.62, -2.05, 0.1), v(0.35, 0.3, 0.22)), 0.08);
        f.add(Sphere(pp(v(sx * 0.62, -1.92, 0.1)), cfg.r_feature(0.3)), 0.04);
        // great upper fangs
        f.add(Cone(pp(v(sx * 0.85, -2.35, -1.2)), pp(v(sx * 0.85, -2.5, -2.05)), cfg.r_feature(0.5), cfg.r_feature(0.3)), 0.04);
        // lower tusks
        f.add(Cone(pp(v(sx * 0.55, -2.35, -1.8)), pp(v(sx * 0.6, -2.5, -1.2)), cfg.r_feature(0.42), cfg.r_feature(0.3)), 0.04);
        f.add(Cone(pp(v(sx * 0.3, -2.4, -1.25)), pp(v(sx * 0.3, -2.45, -1.55)), cfg.r_feature(0.34), cfg.r_feature(0.3)), 0.03);
        // great curled horns
        f.apply_ops(&bones::bezier_tube(
            pp(v(sx * 1.4, -0.2, 1.4)),
            pp(v(sx * 3.8, 1.0, 1.0)),
            pp(v(sx * 3.2, -0.8, -1.4)),
            cfg.r_feature(1.0),
            cfg.r_feature(0.4),
            14,
            0.2,
        ));
    }
    let crown = linspace(-1.5, 1.5, 12).map(|a| pp(v(1.7 * a.sin(), -1.55 * a.cos() * 0.9 + 0.25, 1.55))).collect::<Vec<_>>();
    for (q0, q1) in crown.windows(2).map(|w| (w[0], w[1])) {
        // a regal circlet of bone round the brow
        f.add(Cone(q0, q1, cfg.r_feature(0.45), cfg.r_feature(0.45)), 0.15);
    }
    for j in 0..9 {
        // its crown of horns, tallest at the centre, alternating long and short
        let a = -1.3 + 2.6 * j as f64 / 8.0;
        let q = pp(v(1.7 * a.sin(), -1.55 * a.cos() * 0.9 + 0.25, 1.65));
        let d = rh * v(a.sin() * 0.45, 0.45, 1.0).unit();
        let ll = (2.6 - 1.0 * a.abs()) * (if j % 2 == 0 { 1.0 } else { 0.6 });
        f.add(Cone(q, q + d * ll, cfg.r_feature(0.55), cfg.r_feature(0.3)), 0.1);
    }
    for j in 0..7 {
        // spiny beard
        let x = -0.9 + 0.3 * j as f64;
        let q = pp(v(x, -1.9, -2.2));
        f.add(Cone(q, q + rh * v(x * 0.2, -0.3, -1.4), cfg.r_feature(0.4), cfg.r_feature(0.28)), 0.08);
    }
    // scale armour: chest plates, banded belly, plated shoulders, spurs
    for row in 0..4 {
        for col in 0..5 {
            let x = -2.4 + 1.2 * col as f64 + 0.6 * (row % 2) as f64;
            if let Some(tp) =
                f.surface_point(pc(v(x * 0.6, 0.0, 2.0 - 1.1 * row as f64)), (rc * v(x * 0.25, -1.0, 0.1)).unit(), 8.0)
            {
                let nn = (rc * v(x * 0.25, -1.0, 0.25)).unit();
                f.add(Ellipsoid(tp + nn * 0.05, v(1.1, 0.85, 0.4), fiend::frame_z(nn)), 0.15);
            }
        }
    }
    for j in 0..5 {
        if let Some(tp) =
            f.surface_point(jt.pelvis + rc * v(0.0, 0.0, 1.0 + 0.9 * j as f64) * s, (rc * v(0.0, -1.0, 0.0)).unit(), 8.0)
        {
            f.add(Ellipsoid(tp, v(2.0, 0.5, 0.45), rc), 0.15);
        }
    }
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        for j in 0..3 {
            f.add(
                Ellipsoid(sh + rc * v(sx * 0.3 * j as f64, 0.2 * j as f64, 1.4 - 0.6 * j as f64) * s, v(1.5, 1.4, 0.45) * s, rc),
                0.2,
            );
        }
        for [a, b] in [[jt.elbow[sx], jt.wrist[sx]], [jt.knee[sx], jt.ankle[sx]]] {
            let out = ((b - a).cross(v(0.0, 0.0, 1.0)) * -sx + v(0.0, 0.0, 0.3)).unit();
            if let Some(tp) = f.surface_point((a + b) / 2.0, out, 5.0) {
                f.add(Cone(tp - out * 0.2, tp + (out - (b - a).unit() * 0.6).unit() * 1.6, 0.6, cfg.r_feature(0.32)), 0.1);
            }
        }
    }
    f.floor(hh - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(jt.head, v(0.0, 0.0, 1.0), 5.0);
    let head_top = tp.map_or(jt.crown[2] - hh, |tp| tp[2] - hh);
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // basalt dais: two steps with carved, moulded edges, a brazier of hellfire, glowing fissures, a skull
    let mut gops = vec![
        add(Cuboid(v(0.0, 4.0, zz(0.3)), v(16.0, 16.0, 1.0), 0.4, M3::ID), 0.0),
        add(Cuboid(v(0.0, 10.0, zz(1.1)), v(13.0, 10.0, 1.0), 0.4, M3::ID), 0.0),
    ];
    for [cy, hx, hy, zt] in [[4.0, 16.0, 16.0, zz(1.3)], [10.0, 13.0, 10.0, zz(2.1)]] {
        // a bead moulding along each step's edge
        for [a0, a1] in [[[-hx, cy - hy], [hx, cy - hy]], [[-hx, cy - hy], [-hx, cy + hy]], [[hx, cy - hy], [hx, cy + hy]]] {
            gops.push(add(
                Cone(v(a0[0], a0[1], zt - 0.35), v(a1[0], a1[1], zt - 0.35), cfg.pick(0.42, 0.58), cfg.pick(0.42, 0.58)),
                0.1,
            ));
        }
        for x in linspace(-hx + 2.0, hx - 2.0, 7) {
            // carved rune panels on its riser
            gops.push(sub(Cuboid(v(x, cy - hy - 0.1, zt - 0.9), v(0.8, 0.3, 0.3), 0.05, M3::ID), 0.03));
        }
    }
    let bz = vec![-11.0, 12.0]; // a brazier on three legs at the back of the dais, heaped with hellfire
    for j in 0..3 {
        let a = 2.0 * PI * j as f64 / 3.0 + 0.5;
        gops.push(add(
            Cone(
                v(bz[0] + 1.6 * a.cos(), bz[1] + 1.6 * a.sin(), zz(2.0)),
                v(bz[0] + 0.8 * a.cos(), bz[1] + 0.8 * a.sin(), zz(5.4)),
                cfg.pick(0.42, 0.58),
                cfg.pick(0.42, 0.58),
            ),
            0.1,
        ));
    }
    gops.push(add(Ellipsoid(v(bz[0], bz[1], zz(6.0)), v(2.4, 2.4, 1.2), M3::ID), 0.2));
    gops.push(sub(Ellipsoid(v(bz[0], bz[1], zz(6.9)), v(2.0, 2.0, 0.9), M3::ID), 0.1));
    gops.push(add(Ring(v(bz[0], bz[1], zz(6.7)), UP, 2.25, 0.4), 0.1));
    let mut frng = Rng::new(seed + 9);
    for j in 0..6 {
        let a = 2.0 * PI * j as f64 / 6.0 + 0.3;
        let q0 = v(bz[0] + 1.0 * a.cos(), bz[1] + 1.0 * a.sin(), zz(6.6));
        gops.push(add(
            Cone(
                q0,
                q0 + v(0.4 * (a + 1.0).cos(), 0.4 * (a + 1.0).sin(), frng.uniform(1.6, 2.6)),
                cfg.pick(0.6, 0.75),
                cfg.pick(cfg.r_feature(0.32), 0.5),
            ),
            0.25,
        ));
    }
    for _ in 0..5 {
        // fissures split across the dais, their lips crusted, a glowing seam welling in each
        let a = rng.uniform(0.0, 2.0 * PI);
        let p0 = v(4.0 * a.cos(), 4.0 + 4.0 * a.sin(), zz(2.2));
        let p1 = p0 + v(8.0 * a.cos(), 8.0 * a.sin(), 0.0);
        let sdv = v(-a.sin(), a.cos(), 0.0);
        if cfg.fdm {
            // FDM: a plain, wider fissure
            gops.push(sub(Cone(p0, p1, 0.65, 0.5), 0.15));
            continue;
        }
        gops.push(sub(Cone(p0, p1, 0.6, 0.45), 0.08));
        for sg in [-1.0, 1.0] {
            gops.push(add(Cone(p0 + sdv * sg * 0.85, p1 + sdv * sg * 0.7, 0.36, 0.3), 0.15)); // crusted lips
        }
        // the glowing seam, raised inside
        gops.push(add(Cone(p0 - v(0.0, 0.0, 0.45), p1 - v(0.0, 0.0, 0.45), 0.34, 0.25), 0.12));
    }
    gops.extend(parts::small_skull(cfg, v(13.0, -14.0, zz(1.6)), -30.0, -10.0, 0.0, 1.5, false, None));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.12), 0.8);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(diam, Style::Rocky, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m_fig), &[("head_top", head_top)])
}
