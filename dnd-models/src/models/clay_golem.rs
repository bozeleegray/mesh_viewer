//! Clay Golem, Large, 50 mm base: a hulking, hand-shaped figure of river clay lumbering forward, both
//! fists raised together over its head to bring them crashing down, its crude face pressed with deep
//! thumb-gouged eyes and a slot of a mouth, a sigil tablet pressed into its brow and chest, on a floor of
//! cracked, drying mud strewn with clay shards.
use crate::bases::{base_dims, textured_base, Style};
use crate::geom::{linspace, rot, v, M3, UP, V3};
use crate::kits::common::largest;
use crate::kits::pose::{arm, leg, torso, Pose, Sides};
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Cuboid, Ellipsoid, Field, Func, Sphere};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::{PI, TAU};

use crate::kits::fiend::frame_z;

/// A sculptor's loop-tool drag: a shallow channel that follows the surface, with a raked ridge
/// pair left by the tool's tines beside it.
fn stroke(cfg: &Cfg, f: &mut Field, o: V3, tp: V3, d: V3, sd: V3, rng: &mut Rng, steps: i64, r: f64) {
    const STEP: f64 = 0.85;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let mut pts = vec![tp];
    let mut p = tp;
    for _ in 0..steps {
        let q = p + sd * STEP + d.cross(sd).unit() * rng.uniform(-0.12, 0.12);
        let sp = f.surface_point(o, q - o, 14.0);
        let Some(sp) = sp else { break };
        pts.push(sp);
        p = sp;
    }
    for (a, b) in pts.windows(2).map(|w| (w[0], w[1])) {
        f.sub(Cone(a + d * 0.12, b + d * 0.12, r, r * 0.9), fp(0.1, 0.3));
        if !cfg.fdm {
            let off = d.cross(b - a).unit() * (r + 0.62);
            for sg in [-1.0, 1.0] {
                f.sub(Cone(a + off * sg + d * 0.06, b + off * sg + d * 0.06, 0.16, 0.16), 0.08);
            }
        }
    }
}

/// Distance to the edges of the Voronoi cells of 2-D seeds, minus w, cut only above z_lo: a
/// network of polygonal mud cracks.
fn cracks(seeds: Vec<[f64; 2]>, w: f64, z_lo: f64) -> impl Fn(V3) -> f64 {
    move |p| {
        let (mut near, mut next) = (f64::INFINITY, f64::INFINITY);
        for s in &seeds {
            let d = (p[0] - s[0]).hypot(p[1] - s[1]);
            if d < near {
                (near, next) = (d, near);
            } else {
                next = next.min(d);
            }
        }
        (0.5 * (next - near) - w).max(z_lo - p[2])
    }
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    const DIAM: f64 = 50.0;
    const SEED: u64 = 1133;
    let fp = |resin, fdm| cfg.pick(resin, fdm);
    let (_, h, r_top) = base_dims(DIAM);
    let hs = cfg.vox(0.15);
    let z1 = |z: f64| h + z;
    let mut rng = Rng::new(SEED);
    let js = Pose {
        scale: 1.75,
        pelvis: v(0.0, 1.5, z1(16.4)),
        pelvis_rot: v(6.0, 0.0, 0.0),
        chest_rot: v(-8.0, 0.0, 0.0),
        head_rot: v(6.0, 0.0, 0.0),
        span_mul: 1.2,
        head_scale: 0.95,
        leg_mul: 0.8,
        arm_mul: 1.0,
        torso_mul: 0.95,
        ankle: Sides(v(-6.0, -3.5, z1(2.8)), v(6.0, 5.0, z1(2.8))),
        toe: Sides(v(-0.2, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.4, -1.0, 0.0), v(0.4, -1.0, 0.0)),
        hand: Sides(v(-1.6, -3.0, z1(47.5)), v(1.6, -3.0, z1(47.5))),
        elbow_pole: Sides(v(-1.0, -0.2, 0.0), v(1.0, -0.2, 0.0)),
    }
    .solve();
    let s = js.s;
    let rc = js.rc;
    let pcs = |q: V3| js.chest + rc * (q * s);
    let mut ops = torso(&js, 0.8, 1.35);
    // hunched mass
    // barrel belly
    ops.extend([
        add(Ellipsoid(pcs(v(0.0, 0.4, 1.4)), v(4.6, 2.8, 2.6) * s, rc), 1.0),
        add(Ellipsoid(pcs(v(0.0, -0.6, -1.6)), v(3.6, 2.6, 2.8) * s, rc), 1.0),
    ]);
    for sx in [-1.0, 1.0] {
        ops.extend(arm(&js, sx, 1.45, false));
        ops.extend(leg(&js, sx, 1.62));
        ops.push(add(Sphere(js.sh[sx] + v(0.0, 0.0, 0.6), 2.9), 0.9));
        let (hp, kn, an, tf) = (js.hip[sx], js.knee[sx], js.ankle[sx], js.toe[sx]);
        // heavy, slumped clay legs: a sagging calf mass that bellies out and down toward the ankle
        let sh_d = (an - kn).unit();
        ops.extend([
            add(Ellipsoid(kn + (an - kn) * 0.55 + v(sx * 0.3, 0.5, -0.4), v(2.9, 2.9, 3.6), frame_z(sh_d)), 0.9),
            add(Ellipsoid(hp + (kn - hp) * 0.55 + v(sx * 0.4, 0.3, -0.5), v(3.6, 3.5, 4.2), frame_z((kn - hp).unit())), 0.9),
        ]);
        // the clay slumps over the ankles in two sagging rolls, then onto broad stumpy feet
        for (zz, rr) in [(0.4, 3.0), (1.9, 2.85)] {
            ops.push(add(Ellipsoid(an + v(0.0, 0.25, zz), v(rr, rr * 0.95, 1.35), M3::ID), 0.75));
        }
        let fc = v(an[0], an[1], z1(1.4)) + tf * 1.6;
        // stumpy toeless feet
        ops.extend([add(Cone(an + UP, fc, 2.6, 2.5), 0.8), add(Ellipsoid(fc + tf * 0.9, v(2.7, 2.7, 1.55), frame_z(UP)), 0.6)]);
    }
    // clay slumped into the crotch
    ops.push(add(Ellipsoid(js.pelvis + v(0.0, 0.3, -2.6), v(2.8, 2.6, 2.6), M3::ID), 0.9));
    // two fists clasped overhead (each fist built below, after the clay noise)
    let hc = (js.hand[-1.0] + js.hand[1.0]) / 2.0;
    let fist_c = Sides(hc - v(1.75, 0.0, 0.0), hc + v(1.75, 0.0, 0.0));
    for sx in [-1.0, 1.0] {
        ops.push(add(Ellipsoid(fist_c[sx] + v(sx * 0.25, 0.3, 0.0), v(2.15, 2.2, 2.3), M3::ID), 0.6));
        ops.push(add(Cone(js.wrist[sx], fist_c[sx] + v(sx * 0.4, 0.4, -1.0), 1.9, 1.8), 0.6));
    }
    // the head: a lump sunk between the shoulders
    let hd = js.head;
    let rh = js.rh;
    let p = |q: V3| hd + rh * (q * s);
    ops.extend([
        add(Ellipsoid(p(v(0.0, -0.3, -0.2)), v(2.3, 2.2, 2.4) * s, rh), 0.9),
        add(Cone(js.neck - v(0.0, 0.0, 1.5), p(v(0.0, 0.0, -1.0)), 2.6 * s * 0.8, 2.0 * s * 0.8), 1.0),
    ]);
    let mut f = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z1(56.0)), hs);
    f.apply_ops(&ops);

    // lumpy hand-worked clay
    let (n1, n2) = (Noise3::new(2.4, SEED), Noise3::new(0.8, SEED + 1));
    f.ripple(0.8, |p| 0.3 * n1.at(p) + 0.06 * n2.at(p));

    // fists: curled finger rolls on the front, knuckle row, thumbs across the top
    let fr = fp(0.52, 0.6);
    for sx in [-1.0, 1.0] {
        let c = fist_c[sx];
        let zs = [1.0, 0.34, -0.32, -0.95];
        // fingers of a slightly different length
        let lens = [0.2, -0.25, -0.1, 0.35];
        for (j, dz) in zs.iter().copied().enumerate() {
            let a = c + v(sx * 1.95, -1.3, dz * 1.1);
            let m = c + v(sx * 0.6, -1.95, dz * 1.05 - 0.05);
            let b = c + v(-sx * (0.2 + lens[j]), -1.55, dz * 1.0 - 0.2);
            // a curled finger, bent at the middle joint
            f.add(Cone(a, m, fr, fr), 0.14);
            f.add(Cone(m, b, fr, fr * 0.85), 0.14);
            // its knuckle
            f.add(Sphere(c + v(sx * 2.15, -0.75, dz * 1.1), 0.68), 0.18);
        }
        // creases between the fingers
        if !cfg.fdm {
            for dz in [0.67, 0.01, -0.64] {
                f.sub(Cone(c + v(sx * 2.4, -1.4, dz * 1.08), c + v(sx * 0.6, -2.35, dz * 1.03 - 0.05), 0.12, 0.12), 0.04);
                f.sub(Cone(c + v(sx * 0.6, -2.35, dz * 1.03 - 0.05), c + v(-sx * 0.1, -1.9, dz - 0.2), 0.12, 0.1), 0.04);
            }
        }
        // thumb across the top
        f.add(Cone(c + v(sx * 1.7, -0.6, 1.75), c + v(-sx * 0.9, -1.2, 1.45), 0.6, 0.5), 0.18);
        // thumb joint
        f.add(Sphere(c + v(sx * 1.7, -0.4, 1.7), 0.62), 0.15);
    }

    // face: a heavy brow ledge, deep thumb-pressed sockets, pinched nose, gouged mouth slot
    f.add(Ellipsoid(p(v(0.0, -1.95, 0.62)), v(1.95, 0.75, 0.55) * s, rh), 0.35);
    for sx in [-1.0, 1.0] {
        f.sub(Ellipsoid(p(v(sx * 0.78, -2.3, 0.0)), v(0.62, 0.85, 0.55) * s, rh), 0.2);
        // dull eye nubs deep in the sockets
        f.add(Sphere(p(v(sx * 0.78, -1.62, -0.02)), 0.42), 0.1);
        // cheek lumps
        f.add(Ellipsoid(p(v(sx * 1.25, -1.8, -0.55)), v(0.55, 0.45, 0.45) * s, rh), 0.3);
    }
    // pinched nose
    f.add(Ellipsoid(p(v(0.0, -2.25, -0.4)), v(0.36, 0.45, 0.6) * s, rh), 0.25);
    f.sub(Sphere(p(v(-0.14, -2.6, -0.62)), 0.2), 0.05);
    f.sub(Sphere(p(v(0.14, -2.6, -0.62)), 0.2), 0.05);
    // lower lip ridge
    f.add(Ellipsoid(p(v(0.0, -2.05, -1.55)), v(1.15, 0.5, 0.28) * s, rh), 0.2);
    // deep mouth slot
    f.sub(Cuboid(p(v(0.0, -2.35, -1.2)), v(1.0, 0.7, 0.2) * s, 0.14, rh), 0.1);

    // sigil tablets: brow and chest, rimmed, incised marks
    let brow_dir = rh * v(0.0, -1.0, 0.35);
    let brow = f.surface_point(p(v(0.0, 0.0, 0.95)), brow_dir, 8.0);
    let chest_dir = rc * v(0.0, -1.0, 0.1);
    let chest = f.surface_point(pcs(v(0.0, 0.0, 0.6)), chest_dir, 12.0);
    for (c, nrm, rr, ln, th) in [(brow, brow_dir.unit(), (1.7, 1.05), 0.9, 0.7), (chest, chest_dir.unit(), (2.7, 2.7), 1.7, 0.6)]
    {
        let Some(c) = c else { continue };
        let fz = frame_z(nrm);
        f.add(Ellipsoid(c + nrm * 0.15, v(rr.0, rr.1, th), fz), 0.25);
        let top = c + nrm * (th + 0.1);
        // recessed field inside a rim
        f.sub(Ellipsoid(top + nrm * 0.25, v(rr.0 * 0.7, rr.1 * 0.7, 0.32), fz), 0.15);
        let top = top - nrm * 0.05;
        let (u, vs) = (fz.0[0], fz.0[1]);
        for _ in 0..5 {
            let a = rng.uniform(0.0, PI);
            let q = top + u * rng.uniform(-0.45, 0.45) * rr.0 + vs * rng.uniform(-0.45, 0.45) * rr.1;
            let d = (u * a.cos() + vs * a.sin()) * ln * 0.5;
            f.sub(Cone(q - d, q + d, fp(0.24, 0.32), fp(0.24, 0.32)), fp(0.04, 0.15));
        }
        for _ in 0..3 {
            let q = top + u * rng.uniform(-0.4, 0.4) * rr.0 + vs * rng.uniform(-0.4, 0.4) * rr.1;
            f.sub(Sphere(q, 0.3), 0.04);
        }
    }

    // knee and ankle folds: clay creases where the legs bend
    for sx in [-1.0, 1.0] {
        let (hp, kn, an) = (js.hip[sx], js.knee[sx], js.ankle[sx]);
        let (th_d, sh_d) = ((kn - hp).unit(), (an - kn).unit());
        // the side the knee pokes out on
        let bend = (th_d - sh_d).unit();
        let side = if th_d.cross(sh_d).len() > 0.001 { th_d.cross(sh_d).unit() } else { v(1.0, 0.0, 0.0) };
        // creases behind the knee and folds across the front
        for (j, t) in [-1.3_f64, 0.0, 1.3].into_iter().enumerate() {
            let o = kn + (if t > 0.0 { sh_d } else { -th_d }) * t.abs() * 0.8;
            let back = f.surface_point(o, -bend, 10.0);
            if let Some(back) = back {
                f.sub(Cone(back - side * 1.6 - bend * 0.15, back + side * 1.6 - bend * 0.15, 0.32, 0.32), 0.12);
            }
            let front = f.surface_point(o, bend + v(0.0, 0.0, -0.2), 10.0);
            if let Some(front) = front {
                if j != 1 {
                    // a soft fold of clay
                    f.add(Ellipsoid(front - bend * 0.35, v(1.9, 0.8, 0.75), M3([side, bend.cross(side).unit(), bend])), 0.5);
                    f.sub(Cone(front - side * 1.4 + sh_d * 0.75, front + side * 1.4 + sh_d * 0.75, 0.24, 0.24), 0.1);
                }
            }
        }
        // creases between the sagging ankle rolls
        if !cfg.fdm {
            for zz in [z1(3.95), z1(5.5)] {
                let o = v(an[0], an[1] + 0.2, zz);
                for a in linspace(0.0, TAU, 9).take(8) {
                    let dd = v(a.cos(), a.sin(), 0.0);
                    let tp = f.surface_point(o, dd, 6.0);
                    if let Some(tp) = tp {
                        let tan = v(-dd[1], dd[0], 0.0);
                        f.sub(Cone(tp - tan * 0.9 - dd * 0.05, tp + tan * 0.9 - dd * 0.05, 0.22, 0.22), 0.06);
                    }
                }
            }
        }
    }

    // thumb gouges, loop-tool strokes and drying cracks over the body
    let pts = [
        js.chest,
        js.pelvis,
        js.knee[-1.0],
        js.knee[1.0],
        js.elbow[-1.0],
        js.elbow[1.0],
        js.sh[-1.0],
        js.sh[1.0],
        pcs(v(0.0, 0.0, -1.5)),
        js.head,
    ];
    for _ in 0..64 {
        let o = rng.choice(&pts);
        let d = rng.normal3(0.0, 1.0).unit();
        let tp = f.surface_point(o, d, 12.0);
        let Some(tp) = tp else { continue };
        let sd = d.cross(rng.normal3(0.0, 1.0)).unit();
        let u = rng.unit();
        if u < 0.42 {
            let fg = M3([sd.cross(d), sd, d]);
            // thumb gouge
            f.sub(Ellipsoid(tp + d * 0.3, v(1.0, 1.75, 0.8), fg), fp(0.18, 0.4));
            let lp = f.surface_point(o, tp + sd * 1.7 - o, 14.0);
            if let Some(lp) = lp {
                if !cfg.fdm {
                    // the clay it pushed up
                    f.add(Ellipsoid(lp - d * 0.1, v(0.9, 0.5, 0.4), fg), 0.25);
                }
            }
        } else {
            if u < 0.74 {
                let steps = rng.integers(4, 7);
                stroke(cfg, &mut f, o, tp, d, sd, &mut rng, steps, fp(0.34, 0.5));
            } else {
                let mut p0 = tp - sd * 1.8;
                // a zig-zag drying crack
                for _ in 0..5 {
                    let p1 = p0 + sd * 0.85 + d.cross(sd).unit() * rng.uniform(-0.45, 0.45);
                    f.sub(Cone(p0 + d * 0.15, p1 + d * 0.15, fp(0.27, 0.4), fp(0.2, 0.36)), fp(0.03, 0.2));
                    p0 = p1;
                }
            }
        }
    }
    // slumped, dripping lumps under the arms and down the flanks
    for (o, d) in [
        (js.elbow[-1.0], v(0.0, 0.0, -1.0)),
        (js.elbow[1.0], v(0.0, 0.0, -1.0)),
        (pcs(v(2.6, -0.8, 0.0)), v(0.7, -0.6, -0.3)),
        (pcs(v(-2.6, -0.4, -0.6)), v(-0.7, -0.5, -0.3)),
    ] {
        let tp = f.surface_point(o, d.unit(), 8.0);
        if let Some(tp) = tp {
            f.add(Ellipsoid(tp + v(0.0, 0.0, -0.5), v(0.85, 0.85, 1.35), M3::ID), 0.4);
            f.add(Sphere(tp + v(0.0, 0.0, -1.75), 0.6), 0.3);
        }
    }
    f.floor(h - 0.6);
    f.within(r_top - 0.3);
    let tp = f.surface_point(hd, UP, 6.0);
    let head_top = tp.unwrap_or(js.crown)[2] - h;
    let m_fig = f.to_solid()?;

    // drying mud: a cracked slab of mud, a puddle with a raised rim, footprints, clay chunks
    let r_mud = r_top - 1.6;
    let slab = 0.55;
    let mut ground = Field::new(v(-r_top, -r_top, h - 0.7), v(r_top, r_top, z1(3.2)), cfg.vox(0.12));
    ground.map(|p, _| {
        let r = p[0].hypot(p[1]);
        (p[2] - z1(slab) + 0.25 * ((r - (r_mud - 3.0)) / 3.0).clamp(0.0, 1.0) * slab).max(r - r_mud)
    });
    let pc = v(10.5, -12.5, 0.0);
    // puddle rim heaped up
    ground.add(Ellipsoid(v(pc[0], pc[1], z1(slab - 0.1)), v(6.0, 4.5, 0.8), M3::ID), 0.6);
    // the puddle, flat water
    ground.sub(Ellipsoid(v(pc[0], pc[1], z1(slab + 0.95)), v(4.4, 3.0, 1.05), M3::ID), 0.25);
    // footprints of the stumpy feet behind it, the mud squeezed up around them
    for (fx, fy, yaw) in [(-6.2, 13.0, 8.0), (6.4, 19.0, -6.0)] {
        let turn = rot(0.0, 0.0, yaw);
        ground.add(Ellipsoid(v(fx, fy, z1(slab - 0.1)), v(3.7, 4.3, 0.6), turn), 0.5);
        ground.sub(Ellipsoid(v(fx, fy, z1(slab + 0.75)), v(2.5, 3.0, 0.95), turn), 0.2);
        // deeper toe-end push
        ground.sub(Ellipsoid(v(fx, fy - 2.4, z1(slab + 0.6)), v(1.8, 0.9, 0.7), turn), 0.15);
    }
    // polygonal mud cracks across the slab (not through the puddle water or the prints' floors)
    let mut seeds: Vec<[f64; 2]> = Vec::new();
    while seeds.len() < 34 {
        let q = [rng.uniform(-r_mud, r_mud), rng.uniform(-r_mud, r_mud)];
        if q[0].hypot(q[1]) < r_mud + 2.0 && seeds.iter().all(|s| (q[0] - s[0]).hypot(q[1] - s[1]) > 4.2) {
            seeds.push(q);
        }
    }
    let cw = fp(0.22, 0.4);
    ground.sub(Func(cracks(seeds, cw, z1(slab * 0.25)), v(-r_top, -r_top, z1(0.1)), v(r_top, r_top, z1(2.0))), 0.05);
    // broken clay chunks fallen from the golem: angular, tilted, a curled flake or two
    for _ in 0..8 {
        let mut c = V3::splat(0.0);
        for _ in 0..20 {
            let (a, r) = (rng.uniform(0.0, TAU), rng.uniform(11.0, r_mud - 3.0));
            c = v(r * a.cos(), r * a.sin(), 0.0);
            let clear = |x: f64, y: f64| (c[0] - x).hypot(c[1] - y);
            if clear(pc[0], pc[1]) > 7.0 && clear(-6.2, 13.0) > 5.0 && clear(6.4, 19.0) > 5.0 {
                break;
            }
        }
        let yaw = rng.uniform(0.0, PI);
        let tilt = rng.uniform(10.0, 28.0);

        let turn = rot(0.0, 0.0, yaw.to_degrees()) * rot(tilt, 0.0, 0.0);
        let mut sz = v(rng.uniform(1.3, 2.3), rng.uniform(1.0, 1.7), rng.uniform(0.45, 0.7));
        sz[2] = cfg.fdm_min(sz[2] * 2.0, 1.1) / 2.0;
        let cc = v(c[0], c[1], z1(slab + 0.25 + sz[1] * tilt.to_radians().sin() * 0.6));
        ground.add(Cuboid(cc, sz, 0.4, turn), 0.15);
        // lumpy, not a tile
        ground.add(
            Ellipsoid(cc + turn * v(sz[0] * 0.3, -sz[1] * 0.2, sz[2] * 0.4), v(sz[0] * 0.6, sz[1] * 0.6, sz[2] * 0.9), turn),
            0.2,
        );
        // snapped-off corners: fractured facets
        for _ in 0..2 {
            let sg = [rng.choice(&[-1.0, 1.0]), rng.choice(&[-1.0, 1.0])];
            let corner = cc + turn * v(sg[0] * sz[0], sg[1] * sz[1], 0.0);
            ground.sub(Cuboid(corner, v(0.9, 0.7, 1.2), 0.05, turn * rot(0.0, 0.0, 0.7_f64.to_degrees())), 0.03);
        }
        let f_n = turn * UP;
        // a thumb print on the chunk
        ground.sub(Ellipsoid(cc + f_n * (sz[2] + 0.15), v(sz[0] * 0.5, sz[1] * 0.45, 0.25), turn), 0.1);
    }
    ground.floor(h - 0.6);
    ground.within(r_top - 0.4);
    let base = textured_base(DIAM, Style::Rocky, SEED, cfg)?;
    let out = base.union(&ground.to_solid()?).union(&m_fig);
    // drop sealed pin-hole voids
    figure(largest(out), &[("head_top", head_top)])
}
