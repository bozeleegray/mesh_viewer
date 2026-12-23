//! Animations: the start-up die, and the printer shown while files are built.
//! Everything is drawn with egui shapes; nothing is loaded from disk.

use std::time::Instant;
use three_d::egui;
use three_d::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke};

type V3 = [f32; 3];

const GOLD: Color32 = Color32::from_rgb(232, 190, 96);
const EMBER: Color32 = Color32::from_rgb(255, 140, 60);
const INK: Color32 = Color32::from_rgb(17, 18, 24);

/// Length of the start-up animation in seconds; a click or a key ends it early.
const SPLASH_S: f32 = 2.4;
const FADE_S: f32 = 0.35;
const ROLL_S: f32 = 1.5;

// ----- geometry -------------------------------------------------------------

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-9);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Rotation about a unit axis.
fn turn(p: V3, axis: V3, angle: f32) -> V3 {
    let (s, c) = angle.sin_cos();
    let (k, d) = (cross(axis, p), dot(axis, p) * (1.0 - c));
    [0, 1, 2].map(|i| p[i] * c + k[i] * s + axis[i] * d)
}

/// The 12 corners of an icosahedron with radius 1.
fn corners() -> Vec<V3> {
    let g = (1.0 + 5f32.sqrt()) / 2.0;
    let mut v = Vec::with_capacity(12);
    for a in [-1.0, 1.0] {
        for b in [-g, g] {
            v.extend([[0.0, a, b], [a, b, 0.0], [b, 0.0, a]].map(unit));
        }
    }
    v
}

/// Index triples of its 20 faces: corners that are pairwise neighbours, wound outward.
fn faces(v: &[V3]) -> Vec<[usize; 3]> {
    let near = |a: usize, b: usize| dot(v[a], v[b]) > 0.4;
    let mut f = Vec::with_capacity(20);
    for a in 0..12 {
        for b in a + 1..12 {
            for c in b + 1..12 {
                if near(a, b) && near(b, c) && near(a, c) {
                    let outward = dot(cross(v[a], v[b]), v[c]) > 0.0;
                    f.push(if outward { [a, b, c] } else { [a, c, b] });
                }
            }
        }
    }
    f
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Draws the die seen from +Z after `rotate`, with `label` on the face nearest the viewer.
fn draw_die(p: &Painter, center: Pos2, radius: f32, rotate: &dyn Fn(V3) -> V3, label: Option<&str>, alpha: f32) {
    let v: Vec<V3> = corners().into_iter().map(rotate).collect();
    let light = unit([-0.4, 0.7, 0.8]);
    let at = |q: V3| {
        let depth = 3.6 / (3.6 - q[2]); // mild perspective
        egui::pos2(center.x + q[0] * radius * depth, center.y - q[1] * radius * depth)
    };
    let mut front: Option<(f32, V3)> = None;
    for f in faces(&v) {
        let [a, b, c] = f.map(|i| v[i]);
        let mid = [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3.0);
        let n = unit(mid);
        // The die is convex, so hiding faces that point away is all the sorting it needs.
        let view = unit([-mid[0], -mid[1], 3.6 - mid[2]]);
        if dot(n, view) <= 0.0 {
            continue;
        }
        let shade = 0.18 + 0.82 * dot(n, light).max(0.0);
        let fill = mix(Color32::from_rgb(38, 12, 18), Color32::from_rgb(196, 44, 52), shade);
        let t = [at(a), at(b), at(c)];
        p.add(Shape::convex_polygon(t.to_vec(), fill.gamma_multiply(alpha), Stroke::NONE));
        // Separate lines: a closed outline grows spikes at sharp corners.
        let edge = Stroke::new((radius * 0.018).max(1.0), GOLD.gamma_multiply(alpha));
        for i in 0..3 {
            p.line_segment([t[i], t[(i + 1) % 3]], edge);
        }
        if front.map_or(true, |(z, _)| n[2] > z) {
            front = Some((n[2], mid));
        }
    }
    if let (Some((z, mid)), Some(label)) = (front, label) {
        let show = ((z - 0.90) / 0.10).clamp(0.0, 1.0) * alpha;
        p.text(at(mid), Align2::CENTER_CENTER, label, FontId::proportional(radius * 0.40), GOLD.gamma_multiply(show));
    }
}

// ----- start-up -------------------------------------------------------------

#[derive(Default)]
pub struct Splash {
    started: Option<Instant>,
    done: bool,
}

impl Splash {
    pub fn new(enabled: bool) -> Splash {
        Splash { started: None, done: !enabled }
    }

    pub fn active(&self) -> bool {
        !self.done
    }

    pub fn draw(&mut self, ctx: &egui::Context) {
        if self.done {
            return;
        }
        // The clock starts with the first frame, so a slow start does not eat the animation.
        let t = self.started.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        let skip = ctx.input(|i| {
            i.pointer.any_pressed() || i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        });
        if t >= SPLASH_S || skip {
            self.done = true;
            return;
        }
        let rect = ctx.screen_rect();
        egui::Area::new(egui::Id::new("splash")).order(egui::Order::Foreground).fixed_pos(rect.min).show(ctx, |ui| {
            ui.allocate_rect(rect, egui::Sense::click_and_drag()); // nothing below reacts
            draw_splash(ui.painter(), rect, t);
        });
    }
}

fn draw_splash(p: &Painter, rect: Rect, t: f32) {
    let alpha = ((SPLASH_S - t) / FADE_S).clamp(0.0, 1.0);
    p.rect_filled(rect, 0.0, INK.gamma_multiply(alpha));
    let r = (rect.height().min(rect.width()) * 0.17).max(40.0);
    let roll = ease_out(t / ROLL_S);

    // The die rolls in from the left, bouncing lower each time, and stops on a face.
    let hop = ((1.0 - roll) * std::f32::consts::PI * 3.0).sin().abs() * (1.0 - roll) * r * 2.2;
    let center = egui::pos2(
        rect.center().x - (1.0 - roll) * rect.width() * 0.55,
        rect.center().y - r * 0.55 - hop,
    );
    let floor = rect.center().y + r * 0.62;
    let squash = 1.0 - (hop / (r * 3.0)).min(0.6);
    let shadow: Vec<Pos2> = (0..32)
        .map(|i| {
            let a = i as f32 / 32.0 * std::f32::consts::TAU;
            egui::pos2(center.x + a.cos() * r * 0.85 * squash, floor + a.sin() * r * 0.13 * squash)
        })
        .collect();
    p.add(Shape::convex_polygon(shadow, Color32::from_black_alpha(130).gamma_multiply(alpha), Stroke::NONE));

    let v = corners();
    let f = faces(&v)[0];
    let n = unit([0, 1, 2].map(|i| v[f[0]][i] + v[f[1]][i] + v[f[2]][i]));
    // Turn face 0 to the viewer, one corner up; the roll unwinds to exactly that.
    let axis = unit(cross(n, [0.0, 0.0, 1.0]));
    let tilt = n[2].clamp(-1.0, 1.0).acos();
    let top = turn(v[f[0]], axis, tilt);
    let upright = std::f32::consts::FRAC_PI_2 - top[1].atan2(top[0]);
    let left = 1.0 - roll;
    let rotate = move |q: V3| {
        let q = turn(turn(q, axis, tilt), [0.0, 0.0, 1.0], upright + left * 9.0);
        turn(q, unit([0.35, 1.0, 0.15]), -left * 11.0)
    };

    // Rays when it lands.
    let land = ((t - ROLL_S * 0.92) / 0.5).clamp(0.0, 1.0);
    if land > 0.0 {
        for i in 0..20 {
            let a = i as f32 / 20.0 * std::f32::consts::TAU + 0.1;
            let (s, c) = a.sin_cos();
            let (r0, r1) = (r * (1.15 + 0.5 * land), r * (1.2 + 0.95 * ease_out(land)));
            p.line_segment(
                [center + egui::vec2(c, s) * r0, center + egui::vec2(c, s) * r1],
                Stroke::new(2.0_f32, GOLD.gamma_multiply((1.0 - land) * alpha)),
            );
        }
    }
    draw_die(p, center, r, &rotate, Some("20"), alpha);

    let text = ((t - 0.9) / 0.5).clamp(0.0, 1.0) * alpha;
    let y = floor + r * 0.62;
    p.text(
        egui::pos2(rect.center().x, y),
        Align2::CENTER_CENTER,
        "Mesh Viewer",
        FontId::proportional(r * 0.42),
        Color32::WHITE.gamma_multiply(text),
    );
    p.text(
        egui::pos2(rect.center().x, y + r * 0.42),
        Align2::CENTER_CENTER,
        "models  ·  miniatures  ·  maps",
        FontId::proportional(r * 0.16),
        GOLD.gamma_multiply(text),
    );
}

// ----- export ---------------------------------------------------------------

const LAYERS: usize = 30;
const LAYER_CYCLE_S: f32 = 7.0;

/// Outline of the die cut at height `z`, in order around the axis.
fn slice(v: &[V3], z: f32) -> Vec<[f32; 2]> {
    let mut pts: Vec<[f32; 2]> = Vec::new();
    for a in 0..12 {
        for b in a + 1..12 {
            if dot(v[a], v[b]) > 0.4 && (v[a][2] - z) * (v[b][2] - z) < 0.0 {
                let t = (z - v[a][2]) / (v[b][2] - v[a][2]);
                pts.push([v[a][0] + (v[b][0] - v[a][0]) * t, v[a][1] + (v[b][1] - v[a][1]) * t]);
            }
        }
    }
    let n = pts.len().max(1) as f32;
    let (cx, cy) = pts.iter().fold((0.0, 0.0), |(x, y), p| (x + p[0] / n, y + p[1] / n));
    pts.sort_by(|a, b| (a[1] - cy).atan2(a[0] - cx).total_cmp(&(b[1] - cy).atan2(b[0] - cx)));
    pts
}

/// A 3D printer building a die layer by layer. The layers repeat while work goes
/// on and do not measure progress; the caller shows the real count. `finished`:
/// seconds since everything was done.
pub fn draw_printer(p: &Painter, rect: Rect, t: f32, finished: Option<f32>) {
    p.rect_filled(rect, 8.0, INK);
    let p = p.with_clip_rect(rect);
    let s = (rect.height() * 0.30).min(rect.width() * 0.22);
    let origin = egui::pos2(rect.center().x, rect.bottom() - s * 0.62);

    if let Some(f) = finished {
        let c = egui::pos2(rect.center().x, rect.center().y);
        for i in 0..36 {
            // Sparks: fixed directions, thrown once.
            let a = i as f32 * 2.399963;
            let speed = 0.9 + 0.8 * ((i * 7 % 11) as f32 / 11.0);
            let life = (f / 1.4).clamp(0.0, 1.0);
            let d = egui::vec2(a.cos(), a.sin()) * s * (0.9 + speed * ease_out(life));
            let color = if i % 3 == 0 { EMBER } else { GOLD };
            p.circle_filled(c + d + egui::vec2(0.0, s * 0.5 * life * life), 3.0, color.gamma_multiply(1.0 - life));
        }
        let grow = 0.85 + 0.15 * ease_out(f / 0.4);
        let rotate = move |q: V3| turn(turn(q, [0.0, 1.0, 0.0], f * 0.8), [1.0, 0.0, 0.0], 0.35);
        draw_die(&p, c, s * grow, &rotate, None, 1.0);
        return;
    }

    // Oblique view from above: x right, y into the scene, z up.
    let at = |x: f32, y: f32, z: f32| egui::pos2(origin.x + (x - y * 0.45) * s, origin.y - (y * 0.38 + z) * s);
    // Build plate with a grid.
    let e = 1.45;
    p.add(Shape::convex_polygon(
        vec![at(-e, -e, 0.0), at(e, -e, 0.0), at(e, e, 0.0), at(-e, e, 0.0)],
        Color32::from_rgb(34, 38, 50),
        Stroke::new(1.5_f32, Color32::from_rgb(80, 90, 115)),
    ));
    for i in 1..8 {
        let g = -e + 2.0 * e * i as f32 / 8.0;
        let line = Stroke::new(1.0_f32, Color32::from_rgb(50, 56, 74));
        p.line_segment([at(g, -e, 0.0), at(g, e, 0.0)], line);
        p.line_segment([at(-e, g, 0.0), at(e, g, 0.0)], line);
    }

    let phase = (t / LAYER_CYCLE_S).fract() * 1.12; // the last tenth holds the complete die
    let pos = (phase.min(0.9999)) * LAYERS as f32;
    let (layer, along) = (pos as usize, pos.fract());
    let v: Vec<V3> = corners().into_iter().map(|q| turn(q, [1.0, 0.0, 0.0], 0.55)).collect();
    let zmax = v.iter().map(|q| q[2]).fold(0.0, f32::max);
    let height = |k: usize| -zmax + 2.0 * zmax * (k as f32 + 0.5) / LAYERS as f32;
    let outline = |k: usize| -> Vec<Pos2> {
        let z = height(k);
        slice(&v, z).into_iter().map(|q| at(q[0], q[1], z + zmax)).collect()
    };
    for k in 0..=layer.min(LAYERS - 1) {
        let current = k == layer && phase < 1.0;
        let pts = outline(k);
        if pts.len() < 3 {
            continue;
        }
        if !current {
            let shade = 0.35 + 0.65 * k as f32 / LAYERS as f32;
            let fill = mix(Color32::from_rgb(60, 16, 24), Color32::from_rgb(196, 44, 52), shade);
            p.add(Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, mix(fill, GOLD, 0.35))));
            continue;
        }
        // The nozzle runs around the outline of the layer in progress.
        let n = pts.len();
        let f = along * n as f32;
        let i = (f as usize).min(n - 1);
        let tip = pts[i].lerp(pts[(i + 1) % n], f - i as f32);
        let mut path = pts[..=i].to_vec();
        path.push(tip);
        p.add(Shape::line(path, Stroke::new(2.5_f32, EMBER)));
        draw_nozzle(&p, rect, tip, s);
    }
    if phase >= 1.0 {
        draw_nozzle(&p, rect, at(0.0, 0.0, 2.0 * zmax + 0.25), s);
    }
}

fn draw_nozzle(p: &Painter, rect: Rect, tip: Pos2, s: f32) {
    let w = s * 0.16;
    let steel = Color32::from_rgb(150, 158, 176);
    let rail_y = rect.top() + s * 0.16;
    let head = tip.y - w * 1.1;
    p.line_segment(
        [egui::pos2(rect.left(), rail_y), egui::pos2(rect.right(), rail_y)],
        Stroke::new(3.0_f32, Color32::from_rgb(70, 78, 98)),
    );
    p.line_segment([egui::pos2(tip.x, rail_y), egui::pos2(tip.x, head)], Stroke::new(w * 0.5, Color32::from_rgb(90, 98, 120)));
    p.rect_filled(Rect::from_center_size(egui::pos2(tip.x, rail_y), egui::vec2(w * 2.4, w)), 3.0, steel);
    p.rect_filled(
        Rect::from_min_max(egui::pos2(tip.x - w * 0.7, head - w * 1.1), egui::pos2(tip.x + w * 0.7, head)),
        2.0,
        steel,
    );
    p.add(Shape::convex_polygon(
        vec![egui::pos2(tip.x - w * 0.55, head), egui::pos2(tip.x + w * 0.55, head), tip],
        GOLD,
        Stroke::NONE,
    ));
    p.circle_filled(tip, 7.0, EMBER.gamma_multiply(0.35));
    p.circle_filled(tip, 3.0, Color32::from_rgb(255, 225, 170));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn die_is_an_icosahedron() {
        let v = corners();
        let f = faces(&v);
        assert_eq!((v.len(), f.len()), (12, 20));
        for i in 0..12 {
            assert_eq!(f.iter().filter(|t| t.contains(&i)).count(), 5);
        }
        assert!(slice(&v, 0.01).len() >= 6);
        assert!(slice(&v, 2.0).is_empty());
    }
}
