//! Half-Red Dragon Veteran, Medium, 25 mm base: a battle-hardened warrior with a red dragon's blood, in full plate,
//! striding over scorched flagstones with a longsword raised high behind the right shoulder for a cut and the left
//! hand thrust forward wreathed in fire, swept-back horns rising from a scaled brow.
use crate::bases::{base_dims, on_base, Style};
use crate::geom::{linspace, v, Pair, M3, UP, V3};
use crate::kits::human::Pose;
use crate::kits::{claws, human, parts};
use crate::mesh::largest;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{add, Cone, Ellipsoid, Field, Ring, Sphere, Tube};
use crate::{figure, Built, Cfg, Result};
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 1984;
    let diam = 25.0;
    let (_, top, r_top) = base_dims(diam);
    let h = cfg.vox(0.084);
    let zz = |z: f64| top + z;
    let mut rng = Rng::new(seed);
    let pose = Pose {
        scale: 1.0,
        pelvis: v(0.0, 0.6, zz(10.4)),
        pelvis_rot: v(4.0, 0.0, 14.0),
        chest_rot: v(6.0, 0.0, 22.0),
        head_rot: v(-6.0, 0.0, -12.0),
        span_mul: 1.12,
        head_scale: 0.95,
        arm_mul: 1.0,
        leg_mul: 1.0,
        ankle: Pair([v(-2.8, 3.2, zz(1.4)), v(2.2, -3.4, zz(1.4))]),
        toe: Pair([v(-0.4, -0.9, 0.0), v(0.1, -1.0, 0.0)]),
        knee_pole: Pair([v(-0.3, -1.0, 0.0), v(0.2, -1.0, 0.0)]),
        hand: Pair([v(-3.6, 2.6, zz(21.2)), v(3.0, -6.0, zz(15.8))]),
        elbow_pole: Pair([v(-1.0, 0.4, -0.2), v(1.0, 0.2, -0.8)]),
        ..Pose::default()
    };
    let jt = human::solve_pose(&pose);
    let (s, rc, rp) = (jt.s, jt.rc, jt.rp);
    let mut ops = human::torso_ops(&jt, 0.0, 1.12);
    let mut det = Vec::new();
    let chest = jt.chest;
    let (fwd_c, up_c) = (rc * v(0.0, -1.0, 0.0), rc * UP);
    ops.push(add(Ellipsoid(chest + fwd_c * 0.6 * s - up_c * 0.2, v(2.85, 2.3, 2.6) * s, rc), 0.4)); // breastplate
    for sx in [-1.0, 1.0] {
        ops.extend(human::arm_ops(&jt, sx, 1.18, false));
        ops.extend(human::leg_ops(&jt, sx, 1.14));
        let (bb, bd) = human::boot_ops(&jt, sx, false, 0.5, top);
        ops.extend(bb);
        det.extend(bd);
    }
    let (hb, hd) = human::head_ops(cfg, &jt, false, false, 1.15, false);
    let p = |q: V3| jt.on_head(q);
    ops.extend(hb);
    det.extend(hd);
    // sword raised behind the right shoulder, two-handed? no: right hand, blade angled back for a cut
    let hr = jt.hand[-1.0];
    let bax = v(0.35, 0.55, 0.75).unit(); // pommel -> tip direction
    let (fb, fd) = human::fist_ops(cfg, hr, -bax, v(-1.0, 0.0, 0.0), s * 1.12);
    ops.extend(fb);
    det.extend(fd);
    let tip = hr + bax * 12.0;
    let sw = parts::sword_ops(cfg, tip, -bax, 10.0, 90.0);
    let mut f = Field::new(v(-r_top, -r_top, top - 0.7), v(r_top, r_top, zz(36.0)), h);
    f.apply_ops(&ops);
    f.apply_each(&det);
    // sword placed so its grip sits in the fist: shift by the grip centre offset
    f.apply_ops(&sw);
    // plate details
    // ridge
    f.add(Cone(chest + fwd_c * 2.55 * s + up_c * 1.6, chest + fwd_c * 2.6 * s - up_c * 1.8, cfg.r_feature(0.34), cfg.r_feature(0.34)), 0.15);
    let pel = jt.pelvis;
    let upp = rp * UP;
    // fauld lames
    for j in 0..3 {
        let c = pel + upp * (0.9 - 0.9 * (j as f64));
        f.add(Ring(c, upp.unit(), (2.75 + 0.22 * (j as f64)) * s, cfg.r_feature(0.45)), 0.2);
    }
    for sx in [-1.0, 1.0] {
        let sh = jt.sh[sx];
        let out = (sh - chest).unit();
        f.add(Ellipsoid(sh + out * 0.3 + up_c * 0.35, v(1.55, 1.55, 1.15) * s, rc), 0.25); // pauldron
        f.add(Ring(sh + out * 0.3 - up_c * 0.35, (out + up_c).unit(), 1.5 * s, cfg.r_feature(0.32)), 0.1);
        let (el, kn) = (jt.elbow[sx], jt.knee[sx]);
        f.add(Sphere(el, 0.95 * s), 0.2); // couter
        f.add(Ellipsoid(kn + v(0.0, -0.35, 0.0), v(1.05, 0.8, 1.0) * s, M3::ID), 0.2);
        // poleyn
    }
    // open left hand with fire
    let mut ho = Vec::new();
    claws::hand(cfg, &mut ho, jt.wrist[1.0], (jt.hand[1.0] - jt.elbow[1.0]).unit(), v(0.0, -0.3, 1.0), 1.05, 22.0, 26.0, 0.8, 18.0);
    f.apply_each(&ho);
    let nfl = Arc::new(Noise3::new(0.4, seed + 4));
    f.apply_ops(&claws::flame_ops(cfg, jt.hand[1.0] + v(0.0, -0.4, 1.2), 1.25, &nfl));
    // draconic head: horns, spine crest, scale plates, fangs
    let hs = jt.hs;
    for sx in [-1.0, 1.0] {
        let ctrl = [p(v(sx * 1.1, -1.2, 1.5)), p(v(sx * 1.6, 0.2, 3.1)), p(v(sx * 2.0, 2.6, 3.6)), p(v(sx * 2.2, 4.4, 2.6))];
        let qq = linspace(0.0, 1.0, 14)
            .map(|t| {
                ctrl[0] * (1.0 - t).powi(3) + ctrl[1] * (3.0 * (1.0 - t).powi(2) * t) + ctrl[2] * (3.0 * (1.0 - t) * t * t) + ctrl[3] * t.powi(3)
            })
            .collect::<Vec<_>>();
        let rr = (0..14).map(|i| (0.7 * (1.0 - i as f64 / 13.0).powf(0.7)).max(cfg.r_feature(0.2))).collect::<Vec<_>>();
        f.add(Tube::new(&qq, &rr, false), 0.15);
        for (q, r) in [
            (v(sx * 1.3, -1.55, -0.35), v(0.5, 0.35, 0.4)),
            (v(sx * 1.05, -1.95, 0.7), v(0.45, 0.3, 0.25)),
            (v(sx * 1.6, -1.0, 0.2), v(0.4, 0.4, 0.35)),
        ] {
            f.add(Ellipsoid(p(q), r * hs, jt.rh), 0.12); // scale plates over cheek, brow and temple
        }
        // fangs
        f.add(Cone(p(v(sx * 0.38, -2.25, -1.42)), p(v(sx * 0.36, -2.32, -1.95)), cfg.r_feature(0.3), cfg.r_feature(0.22)), 0.03);
    }
    // crest of spines down the midline, crown to nape
    for j in 0..4 {
        let a = ((35 + 36 * j) as f64).to_radians();
        let q = p(v(0.0, 2.25 * a.sin() + 0.2, 2.25 * a.cos() + 0.1));
        let d = (q - p(v(0.0, 0.2, 0.1))).unit();
        f.add(Cone(q - d * 0.2, q + d * 1.0 + (p(v(0.0, 1.0, 0.0)) - p(v(0.0, 0.0, 0.0))) * 0.5, 0.6, cfg.r_feature(0.26)), 0.1);
    }
    // breastplate rim and gorget, vambraces and greaves
    f.add(Ring(chest - up_c * 2.3 * s + fwd_c * 0.4 * s, up_c.unit(), 2.55 * s, cfg.r_feature(0.4)), 0.15);
    f.add(Ring(jt.neck - up_c * 0.2, up_c.unit(), 1.25 * s, cfg.r_feature(0.45)), 0.15);
    for sx in [-1.0, 1.0] {
        let (el, wr) = (jt.elbow[sx], jt.wrist[sx]);
        f.add(Cone(el + (wr - el) * 0.25, wr - (wr - el) * 0.1, 0.95 * s, 0.85 * s), 0.15);
        let (kn, an) = (jt.knee[sx], jt.ankle[sx]);
        f.add(Cone(kn + (an - kn) * 0.2, an + (kn - an) * 0.45, 1.2 * s, 1.0 * s), 0.15);
    }
    f.floor(top - 0.6);
    f.within(r_top - 0.25);
    let head_top = jt.crown[2] - top;
    let m_fig = f.to_solid()?;
    let m_fig = largest(m_fig);
    // scorched flagstones: scorch blisters, spent bolts, a cracked shield boss
    let mut gops = Vec::new();
    for c in [(-6.5, -6.0), (6.8, 3.0), (-2.0, -9.0)] {
        for _ in 0..4 {
            let q = v(c.0 + rng.uniform(-1.4, 1.4), c.1 + rng.uniform(-1.4, 1.4), top - 0.05);
            gops.push(add(Ellipsoid(q, v(rng.uniform(0.5, 0.9), rng.uniform(0.5, 0.9), 0.22), M3::ID), 0.2));
        }
    }
    for (a, b) in [((-8.4, 2.0), (-4.6, 4.4)), ((5.2, -8.0), (8.4, -5.6))] {
        let (p0, p1) = (v(a.0, a.1, zz(0.35)), v(b.0, b.1, zz(0.35)));
        let d = (p1 - p0).unit();
        gops.push(add(Cone(p0, p1, cfg.r_feature(0.32), cfg.r_feature(0.32)), 0.05)); // bolt shaft
        gops.push(add(Cone(p1, p1 + d * 0.9, 0.42, cfg.r_feature(0.18)), 0.05)); // head
        let sd = v(-d[1], d[0], 0.0);
        for sg in [-1.0, 1.0] {
            // fletching
            gops.push(add(Cone(p0 + d * 0.2, p0 + d * 1.0 + sd * sg * 0.35, cfg.r_feature(0.3), cfg.r_feature(0.3)), 0.05));
        }
    }
    let sb = v(6.8, 7.0, top);
    gops.push(add(Ellipsoid(sb + v(0.0, 0.0, 0.3), v(2.0, 2.0, 0.55), M3::ID), 0.15));
    gops.push(add(Sphere(sb + v(0.0, 0.0, 0.6), 0.9), 0.15));
    let mut ground = Field::from_ops(&gops, cfg.vox(0.08), 0.6);
    ground.floor(top - 0.6);
    ground.within(r_top - 0.3);
    figure(on_base(cfg, diam, Style::Flagstone, seed, &[ground.to_solid()?, m_fig])?, &[("head_top", head_top)])
}
