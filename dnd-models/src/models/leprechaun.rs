//! Leprechaun, Small, 25 mm base: the solitary fairy shoemaker of Irish folklore (leipreachán, luchorpán),
//! a little wizened old man in a cocked hat, a coat with rows of buttons and a leather apron, who sits alone
//! under a hedge or on a ditch-bank mending a single shoe, and whose hidden crock of gold can be had by anyone
//! who catches him and never takes their eyes off him. He sits on a mossy tree stump, leaning over the shoe on
//! his knee, hammer raised, the clay pipe (dúidín) clamped in his teeth.
use crate::bases::{Style, base_dims, textured_base};
use crate::geom::{M3, UP, V3, linspace, rot, v};
use crate::kits::pose;
use crate::kits::pose::{Pose, Sides};
use crate::kits::prims::TricornBrim;
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{Cone, Cuboid, Ellipsoid, Field, Ring, Sphere, Tube, add, sub};
use crate::{Built, Cfg, Result, figure};
use std::f64::consts::PI;

const STUMP: [f64; 2] = [0.2, 2.6];
const STUMP_TOP: f64 = 4.3;
const STUMP_R: f64 = 2.9;
/// Columns: side, forward, up (orthonormal), forward along fwd.
fn frame_part(fwd: V3, up: V3) -> M3 {
    let f = fwd.unit();
    let s = f.cross(up).unit();
    M3([s, f, s.cross(f)])
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1170;
    let diam = 25.0;
    let (_, hh, r_top) = base_dims(diam);
    let h = cfg.vox(0.07);
    let mut rng = Rng::new(seed);
    let zz = |z: f64| hh + z;
    let [sx0, sy0] = STUMP;
    let mut pose = Pose {
        scale: 0.6,
        pelvis: v(sx0, sy0 - 0.2, zz(STUMP_TOP + 1.05)),
        pelvis_rot: v(-8.0, 0.0, 0.0),
        chest_rot: v(24.0, 0.0, 4.0),
        head_rot: v(-18.0, 0.0, -6.0),
        head_scale: 1.32,
        arm_mul: 1.08,
        leg_mul: 0.92,
        span_mul: 1.0,
        ankle: Sides(v(-1.9, -3.2, zz(1.25)), v(2.0, -2.6, zz(1.25))),
        toe: Sides(v(-0.35, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.6), v(0.3, -1.0, 0.6)),
        hand: Sides(v(-3.0, -1.0, zz(12.0)), v(2.0, -2.5, zz(7.0))),
        elbow_pole: Sides(v(-1.0, 0.6, -0.4), v(1.0, 0.3, -0.8)),
        ..Pose::default()
    };
    let j0 = pose.solve();
    let knee_l = j0.knee[1.0];
    // the shoe lies sole-up across his left knee, toe pointing in and forward
    let shoe_c = knee_l + v(-0.45, -0.2, 1.95);
    let shoe_f = v(-0.85, -0.5, 0.05).unit();
    let ms = frame_part(shoe_f, v(0.0, 0.0, 1.0));
    // left hand holds the shoe's heel from outside; right hand raised with the hammer
    let hold = shoe_c - shoe_f * 1.25 + ms.0[0] * 0.15 + v(0.0, 0.0, 0.55);
    pose.hand = Sides(v(-3.1, -2.4, zz(12.2)), hold + v(0.5, 0.25, 0.25));
    let jt = pose.solve();
    let s = jt.s;
    let mut ops = pose::torso(&jt, 0.6, 0.95);
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, cfg.pick(1.0, 1.1), false));
        ops.extend(pose::leg(&jt, sx, 0.95));
    }
    let (hb, mut hd) = pose::head(cfg, &jt, false, false, 0.95, false);
    let pp = |q: V3| jt.on_head(q);
    hd.remove(0); // his own long hooked nose replaces the kit's
    ops.extend(hb);
    let mut shoe_det = Vec::new();
    for sx in [-1.0, 1.0] {
        let (bb, bd) = pose::boot_ops(&jt, sx, false, 0.18, hh - 0.25);
        ops.extend(bb);
        shoe_det.extend(bd);
    }
    // coat: a skirt flaring from the waist over the stump, a collar, cuffs
    let (pel, rp, rc) = (jt.pelvis, jt.rp, jt.rc);
    let up_p = rp * v(0.0, 0.0, 1.0);
    let up_c = rc * v(0.0, 0.0, 1.0);
    let fwd_c = rc * v(0.0, -1.0, 0.0);
    let side_c = rc * v(1.0, 0.0, 0.0);
    ops.push(add(Cone(pel + up_p * 1.8 * s + v(0.0, 0.3, 0.0), pel - up_p * 1.6 * s + v(0.0, 0.6, 0.0), 3.25 * s, 3.7 * s), 0.5));
    let mut f = Field::new(v(-r_top, -r_top, hh - 0.7), v(r_top, r_top, zz(18.5)), h);
    f.apply_ops(&ops);
    f.apply_each(&hd);
    f.apply_each(&if !cfg.fdm { shoe_det } else { Vec::new() });
    let (rh, hs) = (jt.rh, jt.hs);
    // face: long hooked nose, bushy brows, crow's-feet, sly grin, big ears
    let nose = vec![pp(v(0.0, -2.15, 0.2)), pp(v(0.0, -2.75, -0.35)), pp(v(0.0, -3.05, -0.85)), pp(v(0.0, -2.85, -1.15))];
    f.add(Tube::new(&nose, &[0.26 * hs, 0.3 * hs, 0.36 * hs, 0.28 * hs], false), 0.15);
    for sx in [-1.0, 1.0] {
        f.add(Sphere(pp(v(sx * 0.32, -2.45, -0.95)), 0.24 * hs), 0.12); // nostril wings
        f.sub(Sphere(pp(v(sx * 0.25, -2.6, -1.15)), 0.1 * hs), 0.03);
        let brow = vec![pp(v(sx * 0.15, -2.2, 0.5)), pp(v(sx * 0.6, -2.25, 0.62)), pp(v(sx * 1.15, -2.0, 0.7))];
        // bushy brows
        f.add(Tube::new(&brow, &[cfg.r_feature(0.24 * hs * 1.0), 0.28 * hs, cfg.r_feature(0.2 * hs)], false), 0.1);
        f.add(Ellipsoid(pp(v(sx * 0.95, -1.95, -0.85)), v(0.5, 0.35, 0.38) * hs, rh), 0.15); // cheeks
        if !cfg.fdm {
            for j in 0..3 {
                // crow's-feet
                let a = pp(v(sx * 1.2, -1.85, -0.05 + 0.2 * (j as f64 - 1.0)));
                f.sub(Cone(a, a + rh * v(sx * 0.55, 0.3, 0.14 * (j as f64 - 1.0)) * hs, 0.055 * hs, 0.055 * hs), 0.03);
            }
        }
        // big ears, the tops a little pointed
        let e0 = pp(v(sx * 1.95, 0.15, -0.35));
        let me = rh * rot(0.0, 0.0, -sx * 22.0);
        f.add(Ellipsoid(e0, v(cfg.pick(0.48, 0.6), 0.62, 0.95) * hs, me), 0.15);
        f.add(
            Cone(
                e0 + rh * v(0.0, 0.05, 0.4) * hs,
                e0 + rh * v(sx * 0.25, 0.25, 1.25) * hs,
                cfg.pick(0.42, 0.55) * hs,
                cfg.pick(0.32, 0.45),
            ),
            0.15,
        );
        if !cfg.fdm {
            f.sub(Sphere(e0 + rh * v(sx * 0.42, -0.05, 0.0) * hs, 0.26 * hs), 0.08); // ear hollow
        }
    }
    let grin = linspace(-1.0, 1.0, 7)
        .map(|a| pp(v(a * 0.75, -2.2 + 0.2 * a.abs().powf(1.6), -1.55 + 0.32 * a + 0.1 * a.abs())))
        .collect::<Vec<_>>();
    f.sub(Tube::new(&grin, &vec![0.085 * hs; grin.len()], false), 0.05); // lop-sided grin, up on his left
    for j in 0..2 {
        // forehead creases
        let (a, b) = (pp(v(-0.85, -2.05, 1.05 + 0.25 * j as f64)), pp(v(0.85, -2.05, 1.05 + 0.25 * j as f64)));
        if !cfg.fdm {
            f.sub(Tube::new(&[a, pp(v(0.0, -2.18, 1.1 + 0.25 * j as f64)), b], &vec![0.055 * hs; 3], false), 0.03);
        }
    }
    // long chin beard: combed locks from the jaw gathering to a point on his chest
    let tip = pp(v(0.1, -1.6, -4.1));
    for j in 0..11 {
        let a = -1.0 + 2.0 * j as f64 / 10.0;
        let r0 = pp(v(a * 1.25, -1.55 + 0.55 * a.abs(), -1.6 + 0.45 * a.abs()));
        let mid = pp(v(a * 0.75, -2.05, -2.8));
        let end = tip + rh * v(a * 0.3, rng.uniform(-0.1, 0.15), rng.uniform(0.0, 0.5)) * hs;
        f.add(
            Tube::new(&[r0, mid, end], &[cfg.pick(0.36, 0.5), cfg.pick(0.34, 0.48), cfg.pick(0.32, 0.44)], false),
            cfg.pick(0.12, 0.1),
        );
    }
    for j in 0..5 {
        // moustache under the nose, sweeping out to the cheeks
        for sx in [-1.0, 1.0] {
            let a0 = pp(v(sx * 0.15, -2.45, -1.32));
            let a1 = pp(v(sx * (0.75 + 0.06 * j as f64), -2.2, -1.5 - 0.06 * j as f64));
            f.add(Cone(a0, a1, cfg.pick(0.3, 0.4), cfg.pick(0.3, 0.36)), 0.08);
        }
    }
    // white hair under the hat at the back and sides
    for j in 0..9 {
        let a = PI * (0.25 + 0.5 * j as f64 / 8.0) * 2.0 - PI / 2.0;
        let q = pp(v(1.9 * a.cos(), 0.2 + 1.9 * a.sin() * 0.9 + 0.4, 0.4));
        let out = (q - jt.head).unit();
        f.add(Cone(q, q + out * 0.35 - rh * v(0.0, 0.0, 1.0) * 0.9, cfg.pick(0.38, 0.5), cfg.pick(0.33, 0.45)), 0.12);
    }
    // cocked hat
    let crown_c = pp(v(0.0, 0.25, 1.6));
    f.add(Ellipsoid(crown_c, v(2.1, 2.3, 1.55) * hs, rh), 0.0);
    f.add(
        TricornBrim {
            c: pp(v(0.0, 0.25, 0.95)),
            m: rh,
            rc: 1.95 * hs,
            r_out: 3.15 * hs,
            t: cfg.pick(0.9, 1.15),
            rise: 1.7 * hs,
            corner: 0.24,
        },
        0.25 * hs,
    );
    let band = linspace(0.0, 2.0 * PI, 25).map(|a| pp(v(2.15 * a.sin(), 0.25 - 2.35 * a.cos(), 1.12))).collect::<Vec<_>>();
    f.add(Tube::new(&band, &vec![cfg.r_feature(0.22 * hs); 25], false), 0.06 * hs);
    f.sub(Ellipsoid(pp(v(0.0, 0.25, 3.25)), v(1.0, 1.35, 0.3) * hs, rh), 0.3 * hs); // pinched crown
    let bk = pp(v(0.0, -2.05, 1.2)); // square buckle on the band at the front
    f.add(Cuboid(bk, v(0.55, 0.22, 0.45) * hs, 0.08, rh), 0.05);
    if !cfg.fdm {
        f.sub(Cuboid(bk + rh * v(0.0, -0.22, 0.0) * hs, v(0.3, 0.12, 0.22) * hs, 0.04, rh), 0.03);
    }
    // clay pipe from the right corner of the mouth: stem down and out, bowl turned up
    let pm = pp(v(-0.65, -2.25, -1.55));
    let p1 = pm + rh * v(-0.6, -0.9, -0.55) * hs;
    let p2 = p1 + rh * v(-0.35, -0.7, -0.2) * hs;
    f.add(Tube::new(&[pm, p1, p2], &vec![cfg.pick(0.34, 0.5); 3], false), 0.08);
    let bowl_a = p2 + v(0.0, 0.0, -0.1);
    let bowl_b = bowl_a + v(0.0, -0.1, 0.95);
    f.add(Cone(bowl_a, bowl_b, cfg.pick(0.45, 0.55), cfg.pick(0.55, 0.62)), 0.1);
    if !cfg.fdm {
        f.sub(Cone(bowl_b - v(0.0, 0.0, 0.25), bowl_b + v(0.0, 0.0, 0.3), 0.2, 0.2), 0.04);
    }
    // coat details: collar, cuffs, two rows of buttons, skirt hem
    let chest = jt.chest;
    let col = linspace(-2.3, 2.3, 15)
        .map(|a| jt.neck + side_c * 1.35 * s * a.sin() + fwd_c * 1.15 * s * a.cos() - up_c * 0.15 * s)
        .collect::<Vec<_>>();
    f.add(Tube::new(&col, &vec![cfg.pick(0.42, 0.55); 15], false), 0.12); // turned-down collar roll
    for sx in [-1.0, 1.0] {
        for j in 0..3 {
            if let Some(q) = f.surface_point(chest - up_c * (0.6 + 0.9 * j as f64) * s, fwd_c + side_c * sx * 0.32, 6.0) {
                f.add(Sphere(q, cfg.r_feature(0.27)), 0.04); // buttons
            }
        }
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        let cu = wr + (el - wr) * 0.22;
        // turned-back cuffs
        f.add(Cone(wr + (el - wr) * 0.06, cu, 0.66 * s * cfg.pick(1.15, 1.25), 0.66 * s * cfg.pick(1.15, 1.25)), 0.08);
    }
    // leather apron: lying on the thighs from the waist to the knees, then hanging over the knees
    let kn_mid = (jt.knee[-1.0] + jt.knee[1.0]) / 2.0;
    let hip_mid = (jt.hip[-1.0] + jt.hip[1.0]) / 2.0;
    let waist = pel + up_p * 1.6 * s + rp * v(0.0, -2.35, 0.0) * s;
    let (lap0, lap1) = (hip_mid + v(0.0, -0.9, 0.95), kn_mid + v(0.0, -0.1, 0.95));
    let t_ap = cfg.pick(0.36, 0.52);
    let segs = vec![
        (waist + v(0.0, 0.0, -0.2), lap0, 1.75),
        (lap0, lap1, 2.05),
        (lap1 + v(0.0, -0.15, 0.0), kn_mid + v(0.0, -1.05, -2.6), 2.15),
    ];
    for (a, b, w) in segs.iter().copied() {
        let ma = frame_part(b - a, v(0.0, -0.3, 1.0));
        let ll = (b - a).len() / 2.0 + 0.25;
        f.add(Cuboid((a + b) / 2.0, v(w, ll, t_ap), 0.14, ma), 0.25);
    }
    let (a, b, _) = segs[segs.len() - 1];
    let ma = frame_part(b - a, v(0.0, -0.3, 1.0));
    let hem = linspace(-2.0, 2.0, 9).map(|x| b + ma.0[0] * x + ma.0[1] * 0.2).collect::<Vec<_>>();
    f.add(Tube::new(&hem, &vec![cfg.pick(0.3, 0.45); 9], false), 0.08);
    if !cfg.fdm {
        for x in [-1.75, 1.75] {
            // stitched edge seams down the hanging part
            f.sub(Cone(a + ma.0[0] * x + ma.0[2] * 0.3, b + ma.0[0] * x + ma.0[2] * 0.3 - ma.0[1] * 0.3, 0.06, 0.06), 0.03);
        }
    }
    // coat lapels: two ridges from the collar down to the waist
    for sx in [-1.0, 1.0] {
        let mut pts = Vec::new();
        for t in linspace(0.0, 1.0, 5) {
            let o = jt.neck - up_c * (0.5 + 3.2 * t) * s + side_c * sx * (0.55 + 0.9 * t) * s;
            if let Some(q) = f.surface_point(o - fwd_c * 0.5 + up_c * 0.0 - fwd_c * 0.0 + (jt.chest - jt.neck) * 0.0, fwd_c, 5.0)
            {
                pts.push(q);
            }
        }
        if pts.len() >= 2 {
            f.add(Tube::new(&pts, &vec![cfg.pick(0.26, 0.4); pts.len()], false), 0.08);
        }
    }
    // coat tails hanging down the back of the stump
    for sx in [-1.0, 1.0] {
        let q0 = pel + v(sx * 0.85, 1.75, 0.5);
        let q1 = v(sx0 + sx * 0.85, sy0 + STUMP_R + 0.2, zz(STUMP_TOP - 0.1));
        let q2 = v(sx0 + sx * 1.0, sy0 + STUMP_R + 0.45, zz(STUMP_TOP - 2.6));
        for (a, b, w) in [(q0, q1, 0.8), (q1, q2, 0.78)] {
            let mt = frame_part(b - a, v(0.0, 1.0, 0.3));
            f.add(Cuboid((a + b) / 2.0, v(w, (b - a).len() / 2.0 + 0.25, cfg.pick(0.3, 0.5)), 0.14, mt), 0.2);
        }
        f.add(Sphere(q2 + v(0.0, 0.05, 0.1), cfg.r_feature(0.3)), 0.08); // button at the tail
    }
    let belt =
        linspace(-1.9, 1.9, 13).map(|a| waist + rp * v(3.1 * a.sin(), 2.35 * (1.0 - a.cos()), 0.0) * s).collect::<Vec<_>>();
    f.add(Tube::new(&belt, &vec![cfg.r_feature(0.24); 13], false), 0.08); // apron tie
    // shoe buckles on his own shoes; stocking ribs on resin
    for sx in [-1.0, 1.0] {
        let an = jt.ankle[sx];
        let t = jt.toe[sx];
        let t = v(t[0], t[1], 0.0).unit();
        let q = v(an[0], an[1], hh + 0.95) + t * 0.95;
        let mbb = frame_part(t, v(0.0, 0.0, 1.0));
        f.add(Cuboid(q, v(0.55, 0.42, 0.3), 0.12, mbb * rot(-30.0, 0.0, 0.0)), cfg.pick(0.12, 0.2));
        let kn = jt.knee[sx];
        // breeches band
        f.add(Ring(kn + (an - kn) * 0.12, (an - kn).unit(), 0.62 * s * 0.95 + 0.05, cfg.r_feature(0.24)), 0.06);
    }
    // the shoe on his knee, sole up, with a buckle
    f.add(Ellipsoid(shoe_c, v(0.85, 1.75, 0.62), ms), 0.15);
    f.add(Ellipsoid(shoe_c - shoe_f * 1.05 + ms.0[2] * 0.05, v(0.8, 0.75, 0.68), ms), 0.15); // heel counter
    f.add(Cuboid(shoe_c - ms.0[2] * 0.62 + shoe_f * 0.2, v(0.74, 1.6, 0.22), 0.12, ms), 0.12); // sole (up)
    f.add(Cuboid(shoe_c - ms.0[2] * 0.7 - shoe_f * 1.15, v(0.65, 0.45, 0.2), 0.1, ms), 0.08); // heel block
    if !cfg.fdm {
        f.sub(Ellipsoid(shoe_c + ms.0[2] * 0.55 - shoe_f * 0.55, v(0.5, 0.7, 0.3), ms), 0.06); // opening
        for j in 0..5 {
            // nail heads round the sole
            f.add(Sphere(shoe_c - ms.0[2] * 0.74 + shoe_f * (-0.8 + 0.5 * j as f64) + ms.0[0] * 0.6, 0.12), 0.02);
        }
    }
    // hands: the left fist round the heel, the right with the hammer
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, hold + ms.0[0] * 0.3, -ms.0[0], v(0.6, 0.3, 0.6), s * cfg.pick(1.1, 1.25));
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    f.add(Cone(jt.wrist[1.0], hold + ms.0[0] * 0.3 + v(0.3, 0.1, 0.2), cfg.pick(0.42, 0.56), cfg.pick(0.38, 0.52)), 0.2);
    let g = pose.hand.0;
    let hax = v(-0.25, -0.55, 0.8).unit();
    f.apply_each(&{
        let (a, b) = pose::fist(cfg, g, hax, v(-1.0, 0.2, 0.2), s * cfg.pick(1.1, 1.25));
        a.into_iter().chain(b).collect::<Vec<_>>()
    });
    f.add(Cone(jt.wrist[-1.0], g, cfg.pick(0.42, 0.56), cfg.pick(0.38, 0.52)), 0.2);
    if cfg.fdm {
        for sx in [-1.0, 1.0] {
            f.add(Cone(jt.elbow[sx], jt.wrist[sx], 0.62, 0.56), 0.2);
        }
    }
    let (h0, h1) = (g - hax * 1.0, g + hax * 2.4);
    f.add(Cone(h0, h1, cfg.pick(cfg.r_haft(0.3), 0.6), cfg.pick(cfg.r_haft(0.3), 0.6)), 0.05); // hammer handle
    let hd_dir = hax.cross(v(1.0, 0.0, 0.0)).unit(); // head across the handle, face toward the shoe
    let hd_dir = if hd_dir[1] < 0.0 { hd_dir } else { -hd_dir };
    f.add(Cone(h1 - hd_dir * 0.6, h1 + hd_dir * 1.0, 0.5, 0.42), 0.08);
    f.add(Cone(h1 + hd_dir * 1.0, h1 + hd_dir * 1.35, 0.58, 0.58), 0.05); // striking face
    f.add(Cone(h1 - hd_dir * 0.6, h1 - hd_dir * 1.3 - hax * 0.3, 0.42, cfg.pick(cfg.r_feature(0.2), 0.5)), 0.06); // wedge peen
    // clip to the base
    f.floor(hh - 0.6);
    f.within(r_top - 0.25);
    let head_top = crown_c[2] + 1.55 * hs - hh;
    let m = f.to_solid()?;
    let m = largest(m);
    // ground: stump, mushroom, crock of gold, coins, shamrocks, awl
    let mut gops = Vec::new();
    let sb = v(sx0, sy0, hh);
    let st = sb + v(0.0, 0.0, STUMP_TOP);
    gops.push(add(Cone(sb + v(0.0, 0.0, 0.1), st - v(0.0, 0.0, 0.3), STUMP_R + 0.35, STUMP_R), 0.2));
    gops.push(add(Cone(st - v(0.0, 0.0, 0.6), st - v(0.0, 0.0, 0.3), STUMP_R - 0.05, STUMP_R - 0.25), 0.2));
    for j in 0..16 {
        // bark furrows
        let a = 2.0 * PI * j as f64 / 16.0 + rng.uniform(-0.1, 0.1);
        let u = v(a.cos(), a.sin(), 0.0);
        gops.push(sub(
            Cone(sb + u * (STUMP_R + 0.45) + v(0.0, 0.0, 0.4), st + u * (STUMP_R + 0.05) - v(0.0, 0.0, 0.6), 0.1, 0.1),
            0.04,
        ));
    }
    for j in 0..5 {
        // root flares
        let a = 2.0 * PI * (j as f64 + 0.3) / 5.0;
        let u = v(a.cos(), a.sin(), 0.0);
        gops.push(add(Cone(sb + u * 2.2 + v(0.0, 0.0, 1.2), sb + u * 4.3 + v(0.0, 0.0, 0.1), 0.75, 0.35), 0.4));
    }
    // crock of gold at his right front
    let ck = v(-6.4, -3.6, hh);
    gops.push(add(Ellipsoid(ck + v(0.0, 0.0, 1.7), v(2.25, 2.25, 1.95), M3::ID), 0.1)); // pot belly
    gops.push(add(Ring(ck + v(0.0, 0.0, 3.35), UP, 1.75, cfg.pick(0.32, 0.5)), 0.12)); // rim
    gops.push(sub(Cone(ck + v(0.0, 0.0, 3.35), ck + v(0.0, 0.0, 4.4), 1.3, 1.3), 0.08));
    gops.push(add(Ellipsoid(ck + v(0.0, 0.0, 3.25), v(1.6, 1.6, 0.9), M3::ID), 0.2)); // heap of gold
    for _ in 0..14 {
        // coins on the heap
        let a = rng.uniform(0.0, 2.0 * PI);
        let r = rng.uniform(0.0, 1.35);
        let q = ck + v(r * a.cos(), r * a.sin(), 3.25 + 0.88 * (1.0 - (r / 1.6).powi(2)).max(0.0).sqrt());
        let nrm = (v(a.cos() * r * 0.5, a.sin() * r * 0.5, 1.0) + rng.normal3(0.0, 1.0) * 0.25).unit();
        gops.push(add(Ellipsoid(q, v(0.55, 0.55, cfg.pick(0.3, 0.5)), frame_part(nrm.cross(v(1.0, 0.0, 0.0)), nrm)), 0.08));
    }
    // coins spilling over the rim and down to the grass
    let spill =
        vec![v(0.9, 1.3, 2.9), v(1.6, 2.05, 2.0), v(2.15, 2.55, 0.9), v(2.7, 3.1, 0.25), v(3.6, 2.4, 0.2), v(2.0, 3.9, 0.2)];
    for V3([ox, oy, oz]) in spill.iter().copied() {
        let q = if oz > 0.5 { ck + v(ox, -oy * 0.35 + 0.0, oz) } else { ck + v(ox, -oy, oz) };
        let nrm = (rng.normal3(0.0, 1.0) * 0.35 + v(0.0, 0.0, 1.0)).unit();
        gops.push(add(Ellipsoid(q, v(0.55, 0.55, cfg.pick(0.3, 0.5)), frame_part(nrm.cross(v(1.0, 0.0, 0.0)), nrm)), 0.1));
    }
    // mushroom at the stump foot
    let mb = v(3.4, 4.7, hh);
    gops.push(add(Cone(mb, mb + v(0.1, 0.0, 1.5), cfg.pick(0.45, 0.6), cfg.pick(0.38, 0.55)), 0.1));
    gops.push(add(Ellipsoid(mb + v(0.1, 0.0, 1.6), v(0.95, 0.95, cfg.pick(0.45, 0.55)), M3::ID), 0.15));
    // shamrocks: clumps of three heart-shaped leaflets on short stems
    for (cx, cy, rot_) in [(5.8, -4.6, 0.3), (-2.0, -7.6, 1.2), (7.2, 1.6, 2.0), (-7.4, 2.2, 0.7), (1.6, -8.0, 2.6)] {
        for k2 in 0..cfg.choose(3, 2) {
            let c = v(
                cx + 0.9 * (rot_ + 2.1 * k2 as f64).cos(),
                cy + 0.9 * (rot_ + 2.1 * k2 as f64).sin(),
                hh + 0.2 + 0.15 * k2 as f64,
            );
            gops.push(add(
                Cone(v(c[0], c[1], hh + 0.1), c, cfg.pick(cfg.r_feature(0.2), 0.5), cfg.pick(cfg.r_feature(0.2), 0.5)),
                0.05,
            ));
            for i in 0..3 {
                let a = rot_ + k2 as f64 + 2.0 * PI * i as f64 / 3.0;
                let u = v(a.cos(), a.sin(), 0.0);
                let ml = frame_part(u, v(0.0, 0.0, 1.0));
                for sg in [-1.0, 1.0] {
                    // two lobes make the heart
                    gops.push(add(
                        Ellipsoid(
                            c + u * 0.62 + ml.0[0] * sg * 0.26 + v(0.0, 0.0, 0.05),
                            v(0.4, 0.52, cfg.pick(0.33, 0.55)),
                            ml * rot(8.0, 0.0, sg * 18.0),
                        ),
                        0.12,
                    ));
                }
            }
        }
    }
    // cobbler's awl dropped by his right foot
    let aw = v(-3.6, -6.0, hh + 0.45);
    let ad = v(1.0, -0.35, 0.0).unit();
    gops.push(add(Ellipsoid(aw, v(1.05, 0.45, 0.45), frame_part(ad, v(0.0, 0.0, 1.0)) * rot(0.0, 0.0, 90.0)), 0.1)); // handle
    gops.push(add(
        Cone(
            aw + ad * 0.9,
            aw + ad * 2.5 + v(0.0, 0.0, -0.2),
            cfg.pick(cfg.r_feature(0.2), 0.5),
            cfg.pick(cfg.r_feature(0.15), 0.45),
        ),
        0.05,
    ));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.07), 0.6);
    ground.floor(hh - 0.6);
    ground.within(r_top - 0.3);
    // growth rings on the stump top (resin)
    if !cfg.fdm {
        let zt = st[2];
        ground.map(|p, d| {
            let rr = ((p[0] - sx0).powi(2) + (p[1] - sy0).powi(2)).sqrt();
            let ring = if rr < STUMP_R - 0.4 {
                0.06 * (rr * 2.0 * PI / 0.55).sin() * (1.0 - (p[2] - zt).abs() / 0.25).clamp(0.0, 1.0)
            } else {
                0.0
            };
            d + ring
        });
    }
    let base = textured_base(diam, Style::Earth, seed, cfg)?;
    figure(base.union(&ground.to_solid()?).union(&m), &[("head_top", head_top)])
}
