//! Juvenile Shadow Dragon (#1077), Medium, on the 25 mm base: the pose of `kits::great_dragon` at half the size, with the head of the Shadow
//! Dragon. Somebody left the lights on. It has knocked over the last street lantern and stands on it until it goes out, very pleased; the
//! candles are done already.
use crate::bases::Style;
use crate::geom::{rot, v, UP, V3};
use crate::kits::dragon_heads::Color;
use crate::kits::folk::{hoop, Local};
use crate::kits::great_dragon::{adult_pose, build_small, up, Pose, REST};
use crate::kits::shade::{snuffed, trail, wisp};
use crate::kits::true_dragon::WingPose;
use crate::sdf::{add, sub, Cone, Op};
use crate::{Built, Cfg, Result};

/// Head cocked to look down at the lantern, wings up, a little too large for it.
fn pose() -> Pose {
    let mut p = adult_pose().look(-1.6, 26.0, -14.0, 14.0).flat();
    let wing = |k: f64| WingPose {
        shoulder: v(2.3, -1.2, 16.2),
        elbow: v(6.8, 2.4, 21.6),
        wrist: v(8.4, 1.2, 29.6 - k),
        tips: [v(9.4 + 1.6 * k, 0.6, 41.6 - 2.0 * k), v(14.4 + k, 4.0, 37.4 - 2.4 * k), v(16.4, 8.4, 29.4 - 2.0 * k), v(12.8, 12.6, 20.6)],
        hint: v(0.0, 1.0, -0.25),
        thumb: None,
        flank: [v(3.0, 2.4, 14.4), v(3.1, 6.0, 12.4)],
    };
    p.wings = [wing(1.0), wing(0.0)];
    p
}

/// The lantern on its side is a frame of iron round panes; its post is broken off, smoke leaks from it.
fn lantern(cfg: &Cfg) -> Vec<Op> {
    let l = Local(up(-5.4, -9.4, 0.5 * REST), rot(0.0, 0.0, -10.0), 1.0);
    let (w, z) = (3.0, 0.5 * REST);
    let r = cfg.pick(0.42, 0.5);
    let mut o = vec![add(l.cuboid([0.0, 0.0, 0.0], [w - 0.45, w - 0.45, z - 0.2], 0.1), 0.05)];
    let at = |a: usize, x: f64, y: f64| if a == 0 { [x, y] } else { [y, x] };
    for s in [-1.0, 1.0] {
        // top and bottom, the posts of the frame, a bar across every pane
        o.push(add(l.cuboid([0.0, 0.0, s * (z - 0.4)], [w, w, 0.4], 0.12), 0.06));
        for t in [-1.0, 1.0] {
            o.push(add(l.cone([s * (w - 0.35), t * (w - 0.35), -z + 0.3], [s * (w - 0.35), t * (w - 0.35), z - 0.3], r, r), 0.06));
        }
        for a in 0..2 {
            let ([x0, y0], [x1, y1]) = (at(a, -w + 0.4, s * (w - 0.4)), at(a, w - 0.4, s * (w - 0.4)));
            o.push(add(l.cone([x0, y0, 0.0], [x1, y1, 0.0], 0.8 * r, 0.8 * r), 0.05));
        }
    }
    // cap and ring point away from the dragon, the stump of the post is on the other side
    o.push(add(l.cone([-w + 0.2, 0.0, 0.0], [-w - 1.6, 0.0, -0.1], 1.9, 0.8), 0.1));
    o.push(add(hoop(l.p(-w - 2.5, 0.0, -1.3), l.dir(0.0, 1.0, 0.25), 1.2, cfg.r_haft(0.45)), 0.1));
    o.push(add(l.cone([-w - 1.4, 0.0, -0.1], [-w - 2.3, 0.0, -0.3], 0.6, 0.5), 0.1));
    // one pane has cracked
    o.push(sub(l.tube(&[[-1.6, -w + 0.3, 1.8], [-0.4, -w + 0.3, 0.8], [-0.9, -w + 0.3, -0.4], [0.6, -w + 0.3, -1.6]], &[0.3]), 0.08));
    for (x, h) in [(-2.0, 6.0), (1.9, 5.2)] {
        o.push(wisp(cfg, l.p(x, -w + 0.4, z - 0.5), v(0.05 * x, -0.25, 1.0), h, 0.62, 0.12 * x.signum()));
    }
    o
}

fn scene(cfg: &Cfg) -> Vec<Op> {
    let mut o = lantern(cfg);
    for (x, y, r, h, b) in [(4.4, -14.0, 1.15, 3.8, 0.12), (7.2, -12.4, 1.2, 2.6, -0.14), (6.4, -15.2, 1.1, 1.8, 0.16)] {
        o.extend(snuffed(cfg, up(x, y, 0.0), r, h, b));
    }
    // the candlestick they came from
    o.push(add(Cone(up(10.0, -10.8, 0.7), up(12.4, -8.0, 0.8), 0.6, 0.6), 0.1));
    o.push(add(crate::kits::place::Disc { a: up(9.6, -11.3, 1.0), b: up(10.0, -10.8, 1.0), ra: 1.6, rb: 1.6, ease: 0.15 }, 0.1));
    o
}

fn tatters(cfg: &Cfg, p: &Pose) -> Vec<Op> {
    let body: Vec<(V3, f64)> = p.spine[6..].iter().map(|(q, r)| (up(q[0], q[1], q[2]), *r)).collect();
    let mut o = trail(cfg, &body, [4.4, 2.6], 10773);
    for s in [-1.0, 1.0] {
        let q = p.hind[0].joints[2];
        o.push(wisp(cfg, up(s * q[0], q[1], q[2]), v(0.4 * s, 1.0, 0.0) + UP * 0.4, 4.0, 0.7, 0.2 * s));
    }
    o
}

pub fn build(cfg: &Cfg) -> Result<Built> {
    let p = pose();
    build_small(cfg, Color::Shadow, 10772, &p, Style::Cobblestone, &scene(cfg), &tatters(cfg, &p))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kits::great_dragon::reach;

    #[test]
    fn scene_stands_on_the_base() {
        crate::kits::gith::assert_whole(2.0 * reach(pose().scale), |cfg| {
            let mut o = vec![add(crate::kits::place::Disc { a: up(0.0, 0.0, -1.0), b: up(0.0, 0.0, 0.0), ra: 20.0, rb: 20.0, ease: 0.1 }, 0.0)];
            o.extend(scene(cfg));
            o
        });
    }
}
