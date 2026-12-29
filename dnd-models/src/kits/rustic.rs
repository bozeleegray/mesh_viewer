//! Parts that the working people of the Rustic Town share (Weaver, Tanner, Village Brewer): an arm with its hand round
//! something, an apron, a woven basket.
use crate::geom::{basis, linspace, v, M3, UP, V3};
use crate::kits::folk::{curve, grip, hoop, interp, shell, sleeved, two_bone, Gown, Local};
use crate::sdf::{add, Cone, Func, Op};
use crate::Cfg;
use std::f64::consts::{PI, TAU};

/// What a hand holds: a point on it, its direction, its radius, the direction to the back of the hand, and the end of the
/// axis (+1 or -1) at which the thumb lies.
#[derive(Clone, Copy)]
pub struct Hold {
    pub c: V3,
    pub axis: V3,
    pub rh: f64,
    pub out: V3,
    pub thumb: f64,
}

/// Arm from the shoulder, its sleeve tied up above the elbow, and the hand closed round `hold`. s: scale of the arm (1: 8 mm
/// long), `hand`: scale of the hand, `pole`: where the elbow points. Returns the parts, the elbow and the wrist.
pub fn arm(cfg: &Cfg, sh: V3, hold: Hold, pole: V3, s: f64, hand: f64) -> (Vec<Op>, V3, V3) {
    let axis = hold.axis.unit();
    let out = hold.out.perp(axis);
    let (e, w) = two_bone(sh, hold.c + out * (hold.rh + 0.95 * hand), 4.1 * s, 3.9 * s, pole);
    let d = (w - e).unit();
    let mut o = sleeved(cfg, sh, e, w, s);
    o.push(add(Cone(w - d * 0.3, hold.c + out * (hold.rh + 0.45 * hand), 0.64 * s.max(hand), 0.6 * hand), 0.15));
    o.extend(grip(cfg, hold.c, axis, out, hold.rh, hand, hold.thumb));
    (o, e, w)
}

/// Apron on the front of a garment: a sheet along `g`, as wide on each side as `half` says for a height, with a rolled edge.
pub fn apron<F: Fn(f64, f64) -> f64 + Send + Sync + 'static>(cfg: &Cfg, g: Gown<F>, half: &'static [(f64, f64)]) -> Vec<Op> {
    let (z0, z1) = (g.rows[0][0], g.rows[g.rows.len() - 1][0]);
    // angle at which the cloth is `half` wide
    let side = |z: f64| {
        let (mut lo, mut hi) = (0.0, 88.0);
        for _ in 0..20 {
            let a = 0.5 * (lo + hi);
            if g.frame.local(g.on(a, z, 0.0).0)[0] < interp(z, half) { lo = a } else { hi = a }
        }
        lo
    };
    let (a, b) = (z0 + 0.25, z1 - 0.25);
    let hem = side(a);
    let mut line: Vec<(f64, f64)> = linspace(b, a, 9).map(|z| (-side(z), z)).collect();
    line.extend(linspace(-hem, hem, 7).skip(1).take(5).map(|d| (d, a)));
    line.extend(linspace(a, b, 9).map(|z| (side(z), z)));
    let line = g.line(&line, -0.05);
    let r = cfg.pick(0.3, 0.45);
    let edge = curve(&line, &[r]);
    let top = curve(&[line[0], g.on(0.0, b, 0.0).0, line[line.len() - 1]], &[r]);
    vec![
        add(shell(g, cfg.pick(0.6, 0.75), move |q| (q[0].abs() - interp(q[2], half)).max(q[1] + 0.4)), 0.05),
        add(edge, 0.08),
        add(top, 0.08),
    ]
}

/// Basket of withies woven round stakes, with a plaited rim: radius at the foot, height. Filled to 1 mm below the rim.
pub fn basket(cfg: &Cfg, c: V3, r: f64, h: f64) -> Vec<Op> {
    basket_in(cfg, &Local::new(c, M3::ID, 1.0), r, h, 0.1)
}

/// `basket` in a frame of scale 1, for one that leans; `flare`: how much wider it gets per mm of height.
pub fn basket_in(cfg: &Cfg, l: &Local, r: f64, h: f64, flare: f64) -> Vec<Op> {
    let l = *l;
    let n = cfg.pick(9.0, 7.0);
    let rh = cfg.pick(0.62, 0.8);
    let weave = move |p: V3| {
        let q = l.local(p);
        let (d, a) = (q[0].hypot(q[1]), q[1].atan2(q[0]));
        let row = (q[2] / rh).floor();
        let z = (q[2] / rh - row - 0.5) * 2.0;
        let r0 = r + flare * q[2];
        let relief = 0.16 * (n * a + PI * row).cos() + 0.2 * (1.0 - z * z).max(0.0).sqrt();
        ((d - r0 - relief) * 0.7).max(q[2] - h).max(-((d - r0 + 0.65).max(h - 1.0 - q[2])))
    };
    let rim = r + flare * h;
    let (c, e) = (l.p(0.0, 0.0, 0.5 * h - 0.1), l.r.extent(v(rim + 0.6, rim + 0.6, 0.5 * h + 0.3)));
    let mut o = vec![add(Func(weave, c - e, c + e), 0.0)];
    let t = cfg.pick(0.32, 0.46);
    for k in 0..24 {
        let a = TAU * k as f64 / 24.0;
        let q = |a: f64, u: f64| l.p(a.cos() * (rim + u), a.sin() * (rim + u), h);
        let s = if k % 2 == 0 { 0.13 } else { -0.13 };
        o.push(add(Cone(q(a, s), q(a + 0.3, -s), t, t), 0.04));
    }
    o
}

/// Ball of yarn: the windings run round it in three directions.
pub fn yarn(cfg: &Cfg, c: V3, r: f64, turn: M3) -> Vec<Op> {
    let mut o = vec![add(crate::sdf::Sphere(c, r), 0.04)];
    let t = cfg.pick(0.2, 0.3);
    for (axis, hint) in [(v(1.0, 0.2, 0.3), UP), (v(-0.3, 1.0, 0.4), UP), (v(0.2, -0.4, 1.0), v(1.0, 0.0, 0.0))] {
        let ax = basis(turn * axis, turn * hint).0[2];
        for u in cfg.choose(vec![-0.45, 0.0, 0.45], vec![0.0]) {
            let off = u * r;
            o.push(add(hoop(c + ax * off, ax, (r * r - off * off).sqrt() - 0.02, t), 0.04));
        }
    }
    o
}
