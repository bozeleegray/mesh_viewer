//! Swarm of Rats (new monster), Medium, 25 mm base: a seething heap of rats pouring out of a broken
//! sewer grate across wet cobbles, some climbing over the others, heads up and snapping.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{interp, linspace, rot, v, M3, UP, V3};
use crate::kits::common::{arclen, gradient, nearest};
use crate::kits::parts::bone_ops;
use crate::kits::undead::spline;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, sub, Cone, Cuboid, Ellipsoid, Field, Op, Ring, Sphere};
use crate::{figure, Built, Cfg, Manifold, Result};

/// Points at even steps along the curve through `ctrl`, and how far along it each lies (0 to 1).
fn catmull(ctrl: &[V3], n: usize) -> (Vec<V3>, Vec<f64>) {
    let pts = spline(ctrl, 12);
    let s = arclen(&pts);
    let at = |x: f64| V3(std::array::from_fn(|k| interp(x, &s, &pts.iter().map(|p| p[k]).collect::<Vec<_>>())));
    let end = s[s.len() - 1];
    linspace(0.0, end, n).map(|x| (at(x), x / end)).unzip()
}

/// Columns: right, along t, up.
fn frame_at(t: V3) -> M3 {
    let t = t.unit();
    let x = t.cross(UP).unit();
    let z = x.cross(t);
    M3([x, t, z])
}

/// What the details of a rat are set on: the line of its body, the frame of its head, that of its body, its size.
struct Rat {
    pts: Vec<V3>,
    head: M3,
    body: M3,
    s: f64,
}

/// One rat: body along a short spline from the snout (local -y) to the rump, legs, ears, tail.
/// pos: rump-ish centre on its support (x, y, z of the belly); yaw in degrees; ground: z of the
/// floor under the feet; s: size; pitch: nose-up tilt in degrees (climbing or rearing); rear: forepaws
/// raised off the ground; emerge: only the forequarters, coming up out of the drain (no hind legs or
/// tail).
#[allow(clippy::too_many_arguments)]
fn rat_ops(
    cfg: &Cfg,
    pos: V3,
    yaw: f64,
    head_up: f64,
    tail_curl: f64,
    ground: f64,
    s: f64,
    pitch: f64,
    rear: bool,
    emerge: bool,
) -> (Vec<Op>, Rat) {
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rh = |r| cfg.r_haft(r);
    let r = rot(0.0, 0.0, yaw) * rot(-pitch, 0.0, 0.0);
    let p = |x: f64, y: f64, z: f64| pos + r * (v(x, y, z) * s);
    let ctrl = [
        p(0.0, -4.6, 1.1 + head_up),
        p(0.0, -3.4, 1.4 + head_up * 0.7),
        p(0.0, -1.8, 1.6 + head_up * 0.3),
        p(0.0, 0.0, 1.7),
        p(0.0, 1.8, 1.55),
        p(0.0, 2.8, 1.2),
    ];
    let (pts, u) = catmull(&ctrl, 50);
    let tang = gradient(&pts);
    // a narrow, pointed snout, widening behind the eyes; FDM keeps a sturdier one. Half widths and half heights
    let at = [0.0, 0.12, 0.25, 0.34, 0.55, 0.8, 1.0];
    let wide = [fp(0.2, 0.3), fp(0.4, 0.55), fp(0.68, 0.8), 0.75, 1.25, 1.35, 0.75];
    let high = [fp(0.24, 0.3), fp(0.44, 0.52), fp(0.7, 0.75), 0.75, 1.1, 1.15, 0.7];
    let mut ops = Vec::new();
    for i in (0..pts.len()).step_by(2) {
        let radii = v(interp(u[i], &at, &wide) * s, tang[i].len() * 1.8 + 0.15, interp(u[i], &at, &high) * s);
        ops.push(add(Ellipsoid(pts[i], radii, frame_at(tang[i])), 0.25 * s));
    }
    let head = frame_at(tang[8]);
    for sx in [-1.0, 1.0] {
        // large, thin round ear
        let ear = pts[13] + head * v(sx * 0.6, 0.0, 0.62) * s;
        let radii = v(fp(0.5, 0.58), fp(0.28, 0.58), 0.55) * s;
        ops.push(add(Ellipsoid(ear, radii, head * rot(0.0, sx * -20.0, 0.0)), 0.1));
    }
    // legs: short, to the floor (or to whatever the rat stands on)
    for yo in [-1.6, 1.2] {
        if emerge && yo > 0.0 {
            continue;
        }
        for sx in [-1.0, 1.0] {
            let hip = p(sx * 0.7, yo, 1.3);
            // forepaws raised and spread, clawing at the air
            if rear && yo < 0.0 {
                let ft = p(sx * 1.0, yo - 1.5, 1.0 + 0.3 * sx);
                ops.push(add(Cone(hip, ft, rh(0.4), rh(0.33)), 0.15));
                ops.push(add(Ellipsoid(ft + r * v(0.0, -0.25, 0.1), v(0.3, 0.42, 0.22), r), 0.1));
                continue;
            }
            let mut ft = p(sx * 1.05, yo - 0.4, 0.0);
            ft[2] = ft[2].max(ground) + 0.2;
            ops.push(add(Cone(hip, ft, rh(0.4), rh(0.33)), 0.15));
            ops.push(add(Ellipsoid(ft + r * v(0.0, -0.3, -0.05), v(0.35, 0.55, 0.22), M3::ID), 0.1));
        }
    }
    // tail: long, thin, naked, curling away and dropping to the floor
    if !emerge {
        let t0 = pts[pts.len() - 1];
        let tail: Vec<V3> = (0..12)
            .map(|k| {
                let k = k as f64;
                let a = (k * 14.0 * tail_curl).to_radians();
                let mut q = p(a.sin() * 0.75 * k, 2.8 + 0.62 * k * (a * 0.5).cos(), 1.0);
                q[2] = (ground + 0.35).max(t0[2] - 0.45 * k);
                if k == 0.0 {
                    t0
                } else {
                    q
                }
            })
            .collect();
        for (i, w) in tail.windows(2).enumerate() {
            ops.push(add(Cone(w[0], w[1], rh(0.42 - 0.02 * i as f64), rh(0.4 - 0.02 * i as f64)), 0.05));
        }
    }
    (ops, Rat { pts, head, body: r, s })
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 25.0;
    const SEED: u64 = 24;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let rf = |r| cfg.r_feature(r);
    let (_, h, _) = base_dims(DIAM);
    let hs = cfg.vox(fp(0.065, 0.075));
    // rats: (x, y, z of belly, yaw, head up, tail curl); the middle two climb on the others
    // (x, y, belly z, yaw, head up, tail curl, size, pitch, mouth open, rearing, emerging)
    // scrambling steeply up over the others
    // rearing on top of the heap, forepaws up
    // coming up out of the drain
    let spec = [
        (-4.2, -2.0, 0.0, -20.0, 0.6, 1.4, 1.0, 0.0, true, false, false),
        (3.6, -3.2, 0.0, 25.0, 0.4, -1.3, 0.85, 0.0, false, false, false),
        (0.2, -6.6, 0.0, 5.0, 1.1, 1.6, 1.12, 0.0, true, false, false),
        (-6.0, 3.6, 0.0, -60.0, 0.2, -1.6, 0.8, 0.0, false, false, false),
        (5.4, 3.2, 0.0, 70.0, 0.3, 1.2, 0.95, 0.0, true, false, false),
        (-1.4, 0.6, 2.0, -10.0, 0.8, -1.8, 1.0, 24.0, false, false, false),
        (2.6, 0.6, 1.7, 30.0, 0.6, 1.5, 0.95, 42.0, true, true, false),
        (1.1, 8.8, -1.9, 0.0, 0.6, 1.0, 0.9, 62.0, true, false, true),
    ];
    let (mut ops, mut details) = (Vec::new(), Vec::new());
    for (x, y, z, yaw, up, curl, sc, pt, mo, rr, em) in spec.iter().copied() {
        // no undersized rats on FDM
        let sc = fp(sc, sc.max(1.0));
        let (o, d) = rat_ops(cfg, v(x, y, h + z), yaw, up, curl, h, sc, pt, rr, em);
        ops.extend(o);
        details.push((d, mo));
    }
    let mut f = Field::from_ops(&ops, hs, 1.2);

    let n1 = Noise3::new(0.35, SEED);
    f.ripple(0.4, |p| fp(0.03, 0.05) * n1.at(p));
    if !cfg.fdm {
        // fur: short streaks lying back along each rat (anisotropic noise in the nearest rat's frame)
        let middles: Vec<V3> = details.iter().map(|(d, _): &(Rat, bool)| d.pts[d.pts.len() / 2]).collect();
        let nf = Noise3::new(1.0, SEED + 3);
        f.ripple(0.3, |p| {
            let k = nearest(&middles, p).0;
            // into the rat's frame (local y runs nose to tail)
            let q = details[k].0.body.inv(p - middles[k]);
            0.018 * nf.at(v(q[0] / 0.16, q[1] / 0.7, q[2] / 0.16))
        });
    }
    for (Rat { pts, head, s: sc, .. }, mouth) in &details {
        let (sc, snout, head) = (*sc, pts[0], *head);
        let M3([hx, hy, hz]) = head;
        for sx in [-1.0, 1.0] {
            // eyes close to the snout
            f.add(Sphere(pts[8] + (hx * sx * 0.48 + hz * 0.22) * sc, 0.2 * sc), 0.02);
        }
        // nose
        f.add(Sphere(snout - hy * 0.1, 0.17 * sc), 0.04);
        if *mouth && !cfg.fdm {
            // jaws parted on the long yellow incisors: the dropped lower jaw, the gape, upper and lower incisors
            f.add(Ellipsoid(pts[4] - hz * 0.52 * sc - hy * 0.1, v(0.34, 0.75, 0.3) * sc, head * rot(14.0, 0.0, 0.0)), 0.08);
            f.sub(Ellipsoid(pts[3] - hz * 0.24 * sc, v(0.24, 0.7, 0.11) * sc, head * rot(-6.0, 0.0, 0.0)), 0.04);
            f.add(Cone(snout - hz * 0.12 + hy * 0.12, snout - hz * 0.42 + hy * 0.08, rf(0.12), rf(0.1)), 0.01);
            f.add(Cone(pts[3] - hz * 0.62 * sc - hy * 0.1, pts[2] - hz * 0.4 * sc - hy * 0.12, rf(0.13), rf(0.12)), 0.02);
        } else {
            // incisors
            f.add(Cone(snout - hz * 0.2, snout - hz * 0.45 - hy * 0.05, rf(0.1), rf(0.06)), 0.01);
        }
        // whisker pads swelling each side of the snout, dotted with follicles (resin)
        if !cfg.fdm {
            for sx in [-1.0, 1.0] {
                let wp = pts[3] + (hx * sx * 0.3 + hz * 0.02) * sc;
                f.add(Sphere(wp, 0.27 * sc), 0.1);
                for j in 0..3 {
                    let j = j as f64;
                    f.sub(Sphere(wp + (hx * sx * 0.25 + hy * (0.1 * j - 0.1) + hz * (0.08 - 0.08 * j)) * sc, 0.06), 0.01);
                }
            }
        }
    }
    f.floor(h - 0.6);
    let m_body = f.to_solid()?;

    // sewer floor: broken grate over a drain, a bone, a cheese rind
    let t = h + 0.1;
    let mut gops = Vec::new();
    let gc = v(0.5, 7.8, t + 0.35);
    let rg = rot(0.0, 0.0, 8.0);
    let bar = fp(0.3, 0.5);
    // frame
    gops.push(add(Cuboid(gc, v(4.4, 2.6, fp(0.35, 0.5)), 0.1, rg), 0.0));
    gops.push(sub(Cuboid(gc + v(0.0, 0.0, 0.1), v(fp(3.8, 3.5), fp(2.0, 1.7), 0.6), 0.05, rg), 0.02));
    for k in -3..4 {
        if [0, 1].contains(&k) {
            // two bars broken out
            continue;
        }
        let q = gc + rg * v(k as f64 * 1.05, 0.0, 0.0);
        gops.push(add(Cuboid(q, v(bar, 2.2, fp(0.3, 0.5)), 0.05, rg), 0.02));
    }
    // a bent bar
    gops.push(add(Cuboid(gc + rg * v(0.5, -2.2, 0.4), v(bar, 1.2, fp(0.3, 0.5)), 0.05, rg * rot(0.0, 25.0, 60.0)), 0.02));
    // rivets at the frame corners and along the sides
    for cx in [-4.0, 4.0] {
        for cy in [-2.25, 0.0, 2.25] {
            gops.push(add(Sphere(gc + rg * v(cx, cy, fp(0.35, 0.5)), fp(0.3, 0.5)), 0.03));
        }
    }
    // rust pitting on the iron
    if !cfg.fdm {
        let mut rng = Rng::new(SEED + 2);
        for _ in 0..26 {
            let q = gc + rg * v(rng.uniform(-4.3, 4.3), rng.choice(&[-2.4, 2.4]) + rng.uniform(-0.15, 0.15), 0.36);
            gops.push(sub(Sphere(q, rng.uniform(0.08, 0.14)), 0.02));
        }
    }
    // wet puddles in the hollows between the cobbles: smooth, flat, glassy
    // (resin: on FDM they leave webs in the cobble joints)
    if !cfg.fdm {
        for (x, y, rx, ry, a) in [(-8.0, 5.6, 2.2, 1.4, 20.0), (6.8, -8.0, 1.8, 1.2, -35.0), (-3.6, -9.8, 1.4, 0.9, 10.0)] {
            gops.push(add(Ellipsoid(v(x, y, t - 0.12), v(rx, ry, 0.34), rot(0.0, 0.0, a)), 0.3));
        }
    }
    // refuse: a broken crock, a rag and a dropped coin pouch with a few coins spilled from its mouth
    gops.push(add(Ellipsoid(v(-9.2, 1.4, t + 0.3), v(0.9, 0.7, 0.55), M3::ID), 0.1));
    if !cfg.fdm {
        // its broken mouth
        gops.push(sub(Ellipsoid(v(-9.0, 1.6, t + 0.85), v(0.6, 0.4, 0.45), M3::ID), 0.05));
    }
    // rag
    gops.push(add(Cuboid(v(9.4, 0.8, t + 0.15), v(1.0, 0.7, 0.32), 0.12, rot(4.0, -5.0, 40.0)), 0.15));
    let pc = v(-6.6, -7.8, t + 0.6);
    // pouch
    gops.push(add(Ellipsoid(pc, v(0.95, 0.85, 0.75), M3::ID), 0.1));
    // gathered neck
    gops.push(add(Cone(pc + v(0.4, -0.6, 0.35), pc + v(0.8, -1.0, 0.45), 0.42, 0.5), 0.1));
    // drawstring
    gops.push(add(Ring(pc + v(0.45, -0.65, 0.38), v(0.4, -0.4, 0.1).unit(), 0.42, fp(0.3, 0.5)), 0.03));
    for (dx, dy, _) in [(1.5, -1.6, 0.0), (2.0, -1.0, 20.0), (1.2, -2.3, -15.0)] {
        // coins
        gops.push(add(Cone(v(pc[0] + dx, pc[1] + dy, t + 0.05), v(pc[0] + dx, pc[1] + dy, t + fp(0.45, 0.8)), 0.55, 0.55), 0.02));
    }
    gops.extend(bone_ops(cfg, v(-9.4, -4.0, t + 0.3), v(-7.4, -7.0, t + 0.3), 0.4, 0.7));
    // cheese rind
    gops.push(add(Cuboid(v(8.6, -5.0, t + 0.4), v(1.2, 0.5, 0.4), 0.15, rot(0.0, 0.0, 30.0)), 0.0));
    let mut gf = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    gf.floor(h - 0.6);
    let base = textured_base(DIAM, Style::Cobblestone, SEED, cfg)?;
    // the drain under the grate: a pit cut into the base with dark water standing in it, rippling
    let pit = Field::from_ops(&[add(Cuboid(gc + v(0.0, 0.0, -0.9), v(3.3, 1.6, 1.3), 0.3, rg), 0.0)], cfg.vox(0.1), 0.4);
    let base = base.difference(&pit.to_solid()?);
    let mut wops = vec![add(Cuboid(gc + v(0.0, 0.0, -1.98), v(3.4, 1.7, 0.33), 0.1, rg), 0.0)];
    // ripples round the emerging rat
    for rr1 in [0.9, 1.5] {
        wops.push(add(Ring(v(1.1, 7.6, gc[2] - 1.95), UP, rr1, 0.36), 0.1));
    }
    let wf = Field::from_ops(&wops, cfg.vox(0.08), 0.4);
    figure(Manifold::batch_union(&[base, wf.to_solid()?, gf.to_solid()?, m_body]), &[])
}
