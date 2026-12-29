//! Ancient Bronze Dragon (#1036), Gargantuan, on the 50 mm base: `kits::great_dragon` with the bronze dragon's head. It perches on a sea
//! stack of basalt columns in the surf, the wheel and the bell of a lost ship at its foot, an old harpoon in its shoulder.
use crate::bases::{base_dims, Style};
use crate::geom::{rot, v, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::dragon_lairs::{barnacle, cover, shaft, starfish, surf, wheel};
use crate::kits::folk::{boulder, curve, hoop};
use crate::kits::great_dragon::{ancient_pose, build as dragon, on_tower, up, ANCIENT, TOWER};
use crate::kits::legends::water;
use crate::kits::place::Local;
use crate::rng::Rng;
use crate::sdf::{add, sub, Func, Op};
use crate::{Built, Cfg, Result};

/// Six-sided columns round a core: the inner ones carry the dragon, lower ones stand before them.
fn basalt() -> Op {
    let [r0, top] = TOWER;
    let h = base_dims(50.0).1;
    let pitch = 2.6;
    let mut columns = Vec::new();
    let mut rng = Rng::new(10365);
    for i in -5i32..=5 {
        for j in -5i32..=5 {
            let (x, y) = (pitch * (i as f64 + 0.5 * (j & 1) as f64), pitch * 0.866 * j as f64);
            let r = x.hypot(y);
            let front = y < -4.0;
            let z = if r < 5.9 {
                top - 0.02
            } else if front && r < 8.6 {
                rng.uniform(1.8, 3.4) // under the tail
            } else if front && r < 10.6 {
                rng.uniform(0.6, 1.9)
            } else {
                continue;
            };
            columns.push((x, y, z, rng.uniform(0.0, 3.0)));
        }
    }
    let f = move |p: V3| {
        let z = p[2] - h;
        // the core closes the gaps between the columns and reaches the rim, where the feet are
        let core = (p[0].hypot(p[1]) - (r0 - 0.55 + 0.05 * (top - z))).max(z - (top - 0.25));
        let mut d = core;
        for &(x, y, t, shift) in &columns {
            let (a, b) = ((p[0] - x).abs(), (p[1] - y).abs());
            if a.max(b) > 3.0 && d < 1.0 {
                continue;
            }
            // cross joints
            let k = (z + shift) / 3.1;
            let joint = (k - k.round()).abs() * 3.1;
            let w = 0.5 * pitch - 0.12 - 0.16 * (1.0 - (joint / 0.28).min(1.0));
            let side = a.max(0.5 * a + 0.866 * b) - w;
            // the edge of the top is worn
            d = d.min(side.max(z - t).max(0.7 * (side + z - t) + 0.12));
        }
        0.9 * d
    };
    add(Func(f, up(-9.4, -12.4, -0.6), up(9.4, 9.4, top + 0.2)), 0.0)
}

/// Bell of bronze lying on its side, its mouth toward -y of the frame.
fn bell(l: &Local) -> Vec<Op> {
    let axis = l.dir(0.0, 1.0, 0.0);
    vec![
        add(l.disc([0.0, -1.5, 0.0], [0.0, 1.0, 0.0], 1.7, 1.15, 0.1), 0.05),
        add(l.ell([0.0, 1.0, 0.0], [1.12, 0.8, 1.12]), 0.15),
        add(hoop(l.p(0.0, -1.5, 0.0), axis, 1.75, 0.34), 0.08),
        add(hoop(l.p(0.0, 0.2, 0.0), axis, 1.3, 0.26), 0.06),
        add(hoop(l.p(0.0, 2.1, 0.0), l.dir(1.0, 0.0, 0.0), 0.6, 0.34), 0.08),
        sub(l.ell([0.0, -1.7, 0.0], [1.2, 1.9, 1.2]), 0.05),
        add(l.cone([0.0, 0.4, 0.0], [0.0, -1.2, -0.7], 0.36, 0.42), 0.05),
        add(l.sphere([0.0, -1.3, -0.75], 0.55), 0.1),
    ]
}

fn shore(cfg: &Cfg) -> Vec<Op> {
    let mut o = Vec::new();
    // ship's wheel, leaning on the columns
    o.extend(wheel(cfg, &Local::new(up(-9.2, -10.4, 3.0), rot(62.0, 0.0, -40.0), 1.0), 2.7, 8, true));
    o.extend(bell(&Local::new(up(5.4, -11.9, 1.3), rot(6.0, 0.0, 24.0), 1.0)));
    let mut rng = Rng::new(10366);
    for (i, (x, y, r)) in [(-13.4, -3.4, 1.4), (11.2, -7.6, 1.3), (-11.8, 6.6, 1.6), (-8.4, 11.6, 1.2), (-13.6, 1.4, 1.0)].into_iter().enumerate() {
        o.push(add(boulder(up(x, y, 0.4), v(1.2 * r, r, 0.95 * r), rot(0.0, 0.0, 41.0 * i as f64), 10370 + i as u64), 0.1));
        // barnacles on its level top
        for k in 0..3 {
            let (s, c) = (2.1 * k as f64 + i as f64).sin_cos();
            o.extend(barnacle(up(x + 0.5 * r * c, y + 0.5 * r * s, 0.25 + 0.95 * r), UP, rng.uniform(0.42, 0.6)));
        }
    }
    let on = |deg: f64, z: f64| (on_tower(deg, 0.0, z), (on_tower(deg, 1.0, z) - on_tower(deg, 0.0, z)).unit());
    let (c, n) = on(-12.0, 9.9);
    o.extend(starfish(cfg, c, n, 1.1, 0.5));
    let (c, n) = on(-44.0, 8.8);
    o.extend(starfish(cfg, c, n, 1.3, 1.1));
    // surf
    o.extend(surf(&[[-14.6, -7.0], [-10.6, -13.0], [-4.8, -14.4], [1.6, -15.8]], 0.75, 10367));
    o.extend(surf(&[[8.4, -12.6], [10.6, -11.0], [12.8, -9.4], [14.2, -6.6]], 0.65, 10368));
    o.extend(surf(&[[-14.6, 4.2], [-10.4, 9.4], [-5.4, 13.8], [0.4, 15.6]], 0.7, 10369));
    o
}

/// Harpoon in the left shoulder, a length of its line still hanging down, and a broken pike beside it.
fn scars(cfg: &Cfg) -> Vec<Op> {
    let (a, d) = (up(3.8, -3.0, 21.6), v(0.72, -0.64, 0.28).unit());
    let mut o = shaft(cfg, a, d, 5.0, false);
    let r = cfg.r_haft(0.36);
    let e = a + d * 3.6;
    for k in [-0.35, 0.35] {
        o.push(add(hoop(e + d * k, d, r + 0.15, 0.32), 0.05));
    }
    // the line falls back against the shoulder and the upper arm
    o.push(add(curve(&[e, e - UP * 2.0 - d * 0.6, a - UP * 3.4 + d * 1.3, up(5.6, -3.6, 17.4)], &[r]), 0.1));
    o.extend(shaft(cfg, up(4.1, -1.4, 23.0), v(0.9, -0.3, 0.42), 3.0, false));
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let waves = water(10364, vec![[4.0, -14.0, 1.6], [-12.0, -9.0, 1.8]]);
    let mut scene = vec![cover(ANCIENT, 1.1, waves), basalt()];
    scene.extend(shore(cfg));
    let mut pose = ancient_pose();
    pose.head.1 = [24.0, -12.0];
    pose.holes = vec![(-1.0, 1, 0.6, 1.1), (1.0, 0, 0.66, 1.0), (1.0, 2, 0.55, 1.1)];
    dragon(cfg, Color::Bronze, 10363, &pose, Style::Rocky, &scene, &scars(cfg))
}
