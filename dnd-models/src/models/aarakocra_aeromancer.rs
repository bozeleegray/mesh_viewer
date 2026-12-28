//! Aarakocra Aeromancer, Medium, 25 mm base: a bird-folk of the high places standing on a rock, her staff
//! raised in the right hand and its wind-ring turning at the top, the left hand open, palm up. Eagle head with a
//! strong hooked beak and a crest of feathers swept back from the crown; a feathered breast and back, a folded pair
//! of wings lying over the shoulders and back; bare arms with three-fingered hands; scaled legs ending in talons.
//! Base: earth, a rock on the peak. Original design; stand-in stat block: Aarakocra (SRD 5.1).
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{linspace, v, V3, UP};
use crate::kits::avian::{feather, grad, plate};
use crate::kits::pose::{self, Joints, Pose, Sides};
use crate::mesh::largest;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Field, Op, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::f64::consts::PI;

/// Scaled foot of a bird on the ground at g: three forward toes from the ankle, each ending in a curved talon, and a
/// hind toe. sx: side of the figure (-1 right, +1 left).
fn talons(cfg: &Cfg, jt: &Joints, sx: f64, g: f64) -> Vec<Op> {
    let s = jt.s;
    let an = jt.ankle[sx];
    let mut ops = Vec::new();
    for dx in [-0.5, 0.0, 0.5] {
        let pts = [
            an,
            v(an[0] + dx * 0.6 * s, an[1] - 0.9 * s, g + 0.45),
            v(an[0] + dx * 1.1 * s, an[1] - 2.0 * s, g + 0.4),
        ];
        ops.push(add(Tube::new(&pts, &[0.46 * s, 0.4 * s, 0.36 * s], true), 0.1));
        let tip = pts[2];
        ops.push(add(Cone(tip, v(tip[0], tip[1] - 0.5 * s, g + 0.2), 0.34 * s, cfg.tip(0.1 * s)), 0.08)); // talon
    }
    let hind = [an, v(an[0], an[1] + 0.6 * s, g + 0.6), v(an[0], an[1] + 1.0 * s, g + 0.4)];
    ops.push(add(Tube::new(&hind, &[0.42 * s, 0.36 * s, 0.34 * s], true), 0.1));
    ops
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1963;
    let diam = 25.0;
    let (_, h0, r_top) = base_dims(diam);
    let h = cfg.vox(0.087);
    let mut rng = Rng::new(seed);
    let g = h0 - 0.15; // the soles
    let za = g + 1.35; // the ankles
    let tt = cfg.pick(0.72, 1.0); // feather thickness
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.6, h0 + 13.0),
        pelvis_rot: v(0.0, 0.0, 0.0),
        chest_rot: v(-4.0, 0.0, 0.0), // a little back, from the hips
        head_rot: v(-6.0, 0.0, 0.0),  // head lifted toward the wind
        head_scale: 1.0,
        ankle: Sides(v(-1.9, 0.4, za), v(1.9, 0.4, za)),
        toe: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        knee_pole: Sides(v(-0.3, -1.0, 0.0), v(0.3, -1.0, 0.0)),
        hand: Sides(v(-3.8, -3.6, h0 + 9.5), v(3.4, -4.4, h0 + 10.2)),
        elbow_pole: Sides(v(-1.0, 0.4, -0.5), v(1.0, 0.4, -0.5)),
        ..Pose::default()
    };
    let jt = pose.solve();
    let s = jt.s;
    let (mut ops, mut det) = (Vec::new(), Vec::new());
    ops.extend(pose::torso(&jt, 0.0, 0.95));
    for sx in [-1.0, 1.0] {
        ops.extend(pose::arm(&jt, sx, 1.0, true));
        ops.extend(pose::leg(&jt, sx, 0.9));
        ops.extend(talons(cfg, &jt, sx, g));
    }
    // head: human skull and face from the pose kit, with a hooked beak in place of the nose and mouth
    let (hb, hd) = pose::head(cfg, &jt, false, false, 1.0, false);
    ops.extend(hb);
    det.extend(hd);
    let hs = jt.hs;
    let p = |q: V3| jt.on_head(q);
    ops.push(add(Cone(p(v(0.0, -1.9, -0.9)), p(v(0.0, -3.1, -1.25)), 0.78 * hs, 0.5 * hs), 0.25)); // beak
    ops.push(add(Sphere(p(v(0.0, -3.1, -1.7)), 0.42 * hs), 0.15)); // the hook at its tip
    // the staff, in the right hand, from below the soles to a wind-ring at its head
    let hr = jt.hand[-1.0];
    let staff_top = v(hr[0] - 0.3, hr[1] - 0.2, h0 + 23.0);
    let staff = [v(hr[0] + 0.2, hr[1] + 0.1, g - 0.3), hr, staff_top];
    ops.push(add(Tube::new(&staff, &[cfg.r_feature(0.36), cfg.r_feature(0.34), cfg.r_feature(0.3)], true), 0.05));
    let (fb, fd) = pose::fist(cfg, hr, v(0.05, 0.0, 1.0), v(-1.0, 0.0, 0.2), s);
    ops.extend(fb);
    det.extend(fd);
    det.push(add(Ring(staff_top + v(0.0, 0.0, -0.6), UP, 1.1, cfg.r_feature(0.3)), 0.05)); // wind-ring
    // open left hand, palm up, fingers forward
    ops.extend(pose::open_hand(cfg, jt.hand[1.0], v(0.0, -1.0, 0.0), UP, s, 1.0));
    let mut f = Field::new(v(-r_top, -r_top, h0 - 0.7), v(r_top, r_top, h0 + 25.0), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // --------------------------------------------------------------- contour feathers: breast and back, shingled
    let mut shingle = Vec::new();
    for (zi, zl) in linspace(-1.2, 4.2, 7).into_iter().enumerate() {
        let o = jt.chest + jt.rc * (v(0.0, 0.1, zl) * s);
        for j in 0..16 {
            let a = 2.0 * PI * (j as f64 + 0.5 * (zi % 2) as f64) / 16.0 + rng.uniform(-0.05, 0.05);
            let d = jt.rc * v(a.sin(), -a.cos(), 0.0);
            let Some(pt) = f.surface_point(o, d, 6.0) else {
                continue;
            };
            let nrm = grad(&f, pt);
            let flow = (v(0.0, 0.0, -1.0) + v(0.0, 0.25, 0.0)).unit();
            let sc = rng.uniform(0.9, 1.1) * s;
            plate(cfg, &mut shingle, pt, nrm, flow, 1.3 * sc, 0.32 * sc, 0.8 * sc, tt, 0.05, 0.28, 0.03);
        }
    }
    f.apply_ops(&shingle);
    // --------------------------------------------------------------- folded wings: long vanes lying over the shoulders and back
    let mut wings = Vec::new();
    for sx in [-1.0, 1.0] {
        for row in 0..3 {
            for i in 0..6 {
                let u = i as f64 / 5.0;
                let o = jt.chest + jt.rc * (v(sx * (0.9 + 0.45 * row as f64), 0.7, 4.4 - 6.4 * u) * s);
                let d = jt.rc * v(sx * (0.6 - 0.2 * u), 1.0, -0.25 * u).unit();
                let Some(pt) = f.surface_point(o, d, 6.0) else {
                    continue;
                };
                let nrm = grad(&f, pt);
                let flow = jt.rc * v(sx * 0.12, 0.35, -1.0);
                let len = (3.6 - 0.9 * row as f64) * s * (1.0 - 0.25 * u);
                plate(cfg, &mut wings, pt, nrm, flow, len, 0.42 * s, 0.9 * s, tt, 0.05, 0.28, 0.03);
            }
        }
    }
    f.apply_ops(&wings);
    // --------------------------------------------------------------- crest: feathers swept back from the crown
    let mut crest = Vec::new();
    for i in 0..5 {
        let k = i as f64 - 2.0;
        let Some(pt) = f.surface_point(p(v(0.0, 0.1, 0.0)), jt.rh * v(0.32 * k, 1.0, 0.75 + 0.1 * k.abs()).unit(), 6.0)
        else {
            continue;
        };
        let nrm = grad(&f, pt);
        let flow = jt.rh * v(0.32 * k, 1.0, 0.35);
        plate(cfg, &mut crest, pt, nrm, flow, 2.2 * hs, 0.34 * hs, 0.6 * hs, tt, 0.05, 0.28, 0.03);
    }
    f.apply_ops(&crest);
    // one flight feather tied to the top of the staff, its quill along the shaft
    let mut ops = Vec::new();
    for (i, a) in [-0.35f64, 0.35].into_iter().enumerate() {
        let d = v(a.sin(), 0.0, a.cos()).unit();
        feather(cfg, &mut ops, staff_top - v(0.0, 0.0, 0.4 + 0.3 * i as f64), d, 2.6, 0.5, v(0.0, 1.0, 0.0), tt, 0.03);
    }
    f.apply_ops(&ops);
    f.floor(h0 - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - h0;
    let m_fig = largest(f.to_solid()?);
    figure(on_base(cfg, diam, Style::Earth, seed, &[m_fig])?, &[("head_top", head_top)])
}
