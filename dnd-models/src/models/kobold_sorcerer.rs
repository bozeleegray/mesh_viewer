//! Kobold Sorcerer, Small, 25 mm base: a kobold dragon-blooded spellcaster in a crouch, leaning on a gnarled staff
//! crowned with a dragon-tooth crystal, its other claw raised with a crackling ball of sorcerous fire. A ragged hide
//! mantle hangs over its shoulders, and it wears a necklace of bones and a hide loincloth on a rope belt.
use crate::geom::{linspace, v, M3, UP, V3};
use crate::kits::undead::even;
use crate::kits::{claws, kobold};
use crate::models::kobold_spear;
use crate::noise::Noise3;
use crate::rng::Rng;
use crate::sdf::{rod, Cone, Displace, Ellipsoid, Sphere, Tube};
use crate::{Built, Cfg, Result};
use std::f64::consts::PI;
use std::sync::Arc;

pub fn build(cfg: &Cfg) -> Result<Built> {
    let seed = 5454;
    kobold::build_figure(cfg, &kobold_spear::stance(cfg), seed, |f, body| {
        let mut rng = Rng::new(seed);
        kobold::loincloth(cfg, f, body.trunk(v(0.0, 0.0, 0.3))[2], seed, body.pelvis[1] + 0.1, 0.8);
        let (n0, n1) = body.neck;
        kobold::tooth_necklace(cfg, f, n0 + (n1 - n0) * 0.12, n1 - n0, v(0.0, -1.0, -0.3), 7, seed);
        let (bw, tw) = (body.up(kobold_spear::BUTT), body.up(v(-2.8, -3.1, 16.5)));
        let ax = (tw - bw).unit();
        let rh = cfg.r_haft(0.42);
        // gnarled staff
        let pts: Vec<V3> = linspace(0.0, 1.0, 7).map(|t| bw.lerp(tw, t) + v(0.25 * (t * 9.0).sin(), 0.2 * (t * 7.0).cos(), 0.0)).collect();
        f.add(even(&pts, rh), 0.05);
        for t in [0.3, 0.62, 0.85] {
            f.add(Sphere(bw.lerp(tw, t), rh * 1.35), 0.05); // knots
        }
        // claw-prongs clasping a crystal
        let cr0 = tw + ax * 0.6;
        for j in 0..3 {
            let a = 2.0 * PI * j as f64 / 3.0;
            let d = v(a.cos(), a.sin(), 0.0);
            let prong = [tw, tw + d * 0.9 + ax * 0.6, cr0 + d * 0.55 + ax * 1.4];
            f.add(Tube::new(&prong, &[rh, cfg.r_feature(0.3), cfg.r_feature(0.24)], false), 0.05);
        }
        f.add(rod(cr0 - ax * 0.2, cr0 + ax * 1.5, 0.62), 0.02); // crystal shaft
                                                                // point
        f.add(Cone(cr0 + ax * 1.5, cr0 + ax * 2.6, 0.62, cfg.r_feature(0.22)), 0.02);
        // hanging charms
        for sg in [-1.0, 1.0] {
            let c0 = tw - ax * 0.4 + v(sg * 0.5, -0.2, 0.0);
            f.add(rod(c0, c0 - UP * 1.6, cfg.r_feature(0.2)), 0.02);
            f.add(Ellipsoid(c0 - UP * 1.9, v(0.3, 0.3, 0.45), M3::ID), 0.02);
        }
        kobold::wrap_grip(cfg, f, body.up(kobold_spear::grip()), ax, kobold_spear::back(), rh, 0.85, -1.0);
        // raised claw with a ball of fire
        let [_, elbow, wrist] = body.arms[1.0];
        let fwd = (wrist - elbow).unit() + v(-0.1, 0.0, 0.15);
        kobold::alert_claw(cfg, f, wrist, fwd, v(0.0, -0.2, 1.0), cfg.pick(1.05, 1.25), 0.55, 1.3);
        let fire = wrist + fwd.unit() * 1.6 + UP;
        f.apply_ops(&claws::flame_ops(cfg, fire, 0.85, &Arc::new(Noise3::new(0.4, seed + 3))));
        // ragged hide mantle over the shoulders and back
        let nz = Arc::new(Noise3::new(0.5, seed + 5));
        let top = (body.sh[-1.0] + body.sh[1.0]) / 2.0 + body.lean * v(0.0, 0.3, 0.2);
        for j in 0..9 {
            let a = PI * (-0.15 + 1.3 * j as f64 / 8.0);
            let d = body.lean * v(a.cos(), a.sin() * 0.9 + 0.2, 0.0);
            let end = top + d * 1.7 + body.lean * v(0.0, 0.4, -2.4 - rng.uniform(0.0, 1.2));
            let nz = nz.clone();
            f.add(Displace(Cone(top + d, end, 0.55, 0.4), move |p: V3| 0.06 * nz.at(p), 0.08), 0.35);
        }
        let clasp = [v(0.0, -1.2, 0.0), v(0.0, -1.5, -0.6)].map(|q| top + body.lean * q);
        f.add(Cone(clasp[0], clasp[1], 0.3, cfg.r_feature(0.2)), 0.04); // fang clasp
    })
}
