//! 3D side of the viewer: camera, per-part display state, overlays (grid,
//! axes, bounding box) and the render passes.

use crate::loader::LoadedModel;
use std::path::PathBuf;
use three_d::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Visibility {
    All,
    TransparentOnly,
    OpaqueOnly,
}

impl Visibility {
    pub fn label(self) -> &'static str {
        match self {
            Visibility::All => "All parts",
            Visibility::TransparentOnly => "Transparent only",
            Visibility::OpaqueOnly => "Opaque only",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenderMode {
    Shaded,
    ShadedEdges,
    Wireframe,
}

impl RenderMode {
    pub fn label(self) -> &'static str {
        match self {
            RenderMode::Shaded => "Shaded",
            RenderMode::ShadedEdges => "Shaded + edges",
            RenderMode::Wireframe => "Wireframe",
        }
    }
    pub fn next(self) -> RenderMode {
        match self {
            RenderMode::Shaded => RenderMode::ShadedEdges,
            RenderMode::ShadedEdges => RenderMode::Wireframe,
            RenderMode::Wireframe => RenderMode::Shaded,
        }
    }
}

/// Background of the 3D view that goes with the panels.
pub const DARK_BACKGROUND: [u8; 3] = [30, 25, 22];

/// Display settings that stay the same when another model is opened.
pub struct ViewSettings {
    /// X-ray: every part is drawn at most `xray_alpha` opaque.
    pub xray: bool,
    pub xray_alpha: f32,
    pub visibility: Visibility,
    pub render_mode: RenderMode,
    pub background: [u8; 3],
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_bbox: bool,
    pub light: f32,
    pub ambient: f32,
    /// Moves parts away from the model centre: 0 = assembled.
    pub explode: f32,
    /// When opening another model, keep the camera direction (only re-frame).
    pub keep_orientation: bool,
}

impl Default for ViewSettings {
    fn default() -> Self {
        ViewSettings {
            xray: false,
            xray_alpha: 0.35,
            visibility: Visibility::All,
            render_mode: RenderMode::Shaded,
            background: DARK_BACKGROUND,
            show_grid: true,
            show_axes: false,
            show_bbox: false,
            light: 2.2,
            ambient: 0.35,
            explode: 0.0,
            keep_orientation: true,
        }
    }
}

impl ViewSettings {
    pub fn is_dark(&self) -> bool {
        let [r, g, b] = self.background;
        (r as u32 + g as u32 + b as u32) < 3 * 128
    }
}

// ---------------------------------------------------------------------------
// Camera
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub enum ViewPreset {
    Iso,
    Front,
    Back,
    Left,
    Right,
    Top,
    Bottom,
}

impl ViewPreset {
    pub const ALL: [ViewPreset; 7] = [
        ViewPreset::Iso,
        ViewPreset::Front,
        ViewPreset::Back,
        ViewPreset::Left,
        ViewPreset::Right,
        ViewPreset::Top,
        ViewPreset::Bottom,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ViewPreset::Iso => "Iso",
            ViewPreset::Front => "Front",
            ViewPreset::Back => "Back",
            ViewPreset::Left => "Left",
            ViewPreset::Right => "Right",
            ViewPreset::Top => "Top",
            ViewPreset::Bottom => "Bottom",
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            ViewPreset::Iso => "0",
            ViewPreset::Front => "1",
            ViewPreset::Back => "2",
            ViewPreset::Left => "3",
            ViewPreset::Right => "4",
            ViewPreset::Top => "5",
            ViewPreset::Bottom => "6",
        }
    }
    /// (yaw, pitch) in degrees. Z is up; "front" looks along +Y.
    fn angles(self) -> (f32, f32) {
        match self {
            ViewPreset::Iso => (-50.0, 28.0),
            ViewPreset::Front => (-90.0, 0.0),
            ViewPreset::Back => (90.0, 0.0),
            ViewPreset::Left => (180.0, 0.0),
            ViewPreset::Right => (0.0, 0.0),
            ViewPreset::Top => (-90.0, 90.0),
            ViewPreset::Bottom => (-90.0, -90.0),
        }
    }
}

/// Orbit camera around `target`, Z up.
pub struct OrbitCamera {
    pub target: Vec3,
    /// Radians, around Z, measured from +X.
    pub yaw: f32,
    /// Radians, -90°..90°.
    pub pitch: f32,
    pub distance: f32,
    pub ortho: bool,
    pub fov_deg: f32,
    /// Size of the model, used for clip planes and zoom limits.
    pub radius: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        let (yaw, pitch) = ViewPreset::Iso.angles();
        OrbitCamera {
            target: vec3(0.0, 0.0, 0.0),
            yaw: yaw.to_radians(),
            pitch: pitch.to_radians(),
            distance: 5.0,
            ortho: false,
            fov_deg: 40.0,
            radius: 1.0,
        }
    }
}

impl OrbitCamera {
    fn eye_dir(&self) -> Vec3 {
        vec3(
            self.pitch.cos() * self.yaw.cos(),
            self.pitch.cos() * self.yaw.sin(),
            self.pitch.sin(),
        )
    }

    /// Screen "up", always perpendicular to the view direction (works for top/bottom views).
    fn up(&self) -> Vec3 {
        vec3(
            -self.pitch.sin() * self.yaw.cos(),
            -self.pitch.sin() * self.yaw.sin(),
            self.pitch.cos(),
        )
    }

    pub fn set_preset(&mut self, preset: ViewPreset) {
        let (yaw, pitch) = preset.angles();
        self.yaw = yaw.to_radians();
        self.pitch = pitch.to_radians();
    }

    /// Frames a bounding box, keeping the current direction.
    pub fn fit(&mut self, min: Vec3, max: Vec3, viewport: Viewport) {
        let center = (min + max) * 0.5;
        let radius = ((max - min).magnitude() * 0.5).max(1e-3);
        self.radius = radius;
        self.target = center;
        let half_fov = (self.fov_deg.to_radians() * 0.5).tan();
        let aspect = (viewport.width as f32 / viewport.height.max(1) as f32).max(0.1);
        let fit_v = radius / half_fov;
        let fit_h = radius / (half_fov * aspect);
        self.distance = fit_v.max(fit_h) * 1.1;
    }

    /// World units per physical pixel at the target's depth.
    fn units_per_pixel(&self, viewport: Viewport) -> f32 {
        2.0 * self.distance * (self.fov_deg.to_radians() * 0.5).tan() / viewport.height.max(1) as f32
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.008;
        self.pitch = (self.pitch + dy * 0.008).clamp(-89.99f32.to_radians(), 89.99f32.to_radians());
    }

    /// `dx`, `dy` in physical pixels, screen y down.
    pub fn pan(&mut self, dx: f32, dy: f32, viewport: Viewport) {
        let s = self.units_per_pixel(viewport);
        let up = self.up();
        let right = up.cross(self.eye_dir());
        self.target += (-right * dx + up * dy) * s;
    }

    /// Zooms by `factor` (<1 = closer), keeping the point under `pixel` fixed when given.
    pub fn zoom(&mut self, factor: f32, pixel: Option<PhysicalPoint>, camera: &Camera) {
        let new_distance = (self.distance * factor).clamp(self.radius * 0.005, self.radius * 200.0);
        let factor = new_distance / self.distance;
        if let Some(px) = pixel {
            let view_dir = camera.view_direction();
            let dir = camera.view_direction_at_pixel(px);
            let origin = camera.position_at_pixel(px);
            let denom = dir.dot(view_dir);
            if denom.abs() > 1e-6 {
                let t = (self.target - origin).dot(view_dir) / denom;
                let under_cursor = origin + dir * t;
                self.target += (under_cursor - self.target) * (1.0 - factor);
            }
        }
        self.distance = new_distance;
    }

    pub fn apply(&self, camera: &mut Camera, viewport: Viewport) {
        camera.set_viewport(viewport);
        let dir = self.eye_dir();
        if self.ortho {
            let height = 2.0 * self.distance * (self.fov_deg.to_radians() * 0.5).tan();
            // Place the eye well outside the model so nothing is clipped.
            let back = self.distance + self.radius * 4.0;
            camera.set_view(self.target + dir * back, self.target, self.up());
            camera.set_orthographic_projection(height, self.radius * 0.001, back + self.radius * 8.0);
        } else {
            camera.set_view(self.target + dir * self.distance, self.target, self.up());
            camera.set_perspective_projection(
                degrees(self.fov_deg),
                (self.distance * 0.01).min(self.radius * 0.05),
                self.distance + self.radius * 20.0,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Model on the GPU
// ---------------------------------------------------------------------------

pub struct PartView {
    pub name: String,
    /// Colour from the file.
    pub file_color: [u8; 4],
    /// Colour as currently shown (editable); alpha is the part's opacity.
    pub color: [u8; 4],
    pub visible: bool,
    /// Manual offset added on top of the explode offset.
    pub offset: Vec3,
    pub min: Vec3,
    pub max: Vec3,
    pub triangles: usize,
    pub mesh: Mesh,
    pub material: PhysicalMaterial,
}

impl PartView {
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
}

pub struct ModelView {
    pub path: PathBuf,
    pub parts: Vec<PartView>,
    pub min: Vec3,
    pub max: Vec3,
    pub triangles: usize,
    pub load_ms: u128,
    /// Set when colours, opacity or X-ray change, to rebuild materials.
    pub materials_dirty: bool,
}

impl ModelView {
    pub fn new(context: &Context, loaded: LoadedModel, settings: &ViewSettings) -> ModelView {
        let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = -min;
        let mut triangles = 0;
        let parts = loaded
            .parts
            .into_iter()
            .map(|p| {
                let pmin = vec3(p.min[0], p.min[1], p.min[2]);
                let pmax = vec3(p.max[0], p.max[1], p.max[2]);
                min = vec3(min.x.min(pmin.x), min.y.min(pmin.y), min.z.min(pmin.z));
                max = vec3(max.x.max(pmax.x), max.y.max(pmax.y), max.z.max(pmax.z));
                let tris = p.triangle_count();
                triangles += tris;
                let cpu = CpuMesh {
                    positions: Positions::F32(p.positions.iter().map(|v| vec3(v[0], v[1], v[2])).collect()),
                    normals: Some(p.normals.iter().map(|v| vec3(v[0], v[1], v[2])).collect()),
                    ..Default::default()
                };
                PartView {
                    name: p.name,
                    file_color: p.color,
                    color: p.color,
                    visible: true,
                    offset: Vec3::zero(),
                    min: pmin,
                    max: pmax,
                    triangles: tris,
                    mesh: Mesh::new(context, &cpu),
                    material: make_material(context, p.color, settings),
                }
            })
            .collect::<Vec<_>>();
        if parts.is_empty() {
            min = vec3(-1.0, -1.0, -1.0);
            max = vec3(1.0, 1.0, 1.0);
        }
        let mut model = ModelView {
            path: loaded.path,
            parts,
            min,
            max,
            triangles,
            load_ms: loaded.elapsed.as_millis(),
            materials_dirty: false,
        };
        model.update_transforms(settings);
        model
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    pub fn transparent_count(&self) -> usize {
        self.parts.iter().filter(|p| p.file_color[3] < 255).count()
    }

    fn part_translation(&self, part: &PartView, settings: &ViewSettings) -> Vec3 {
        (part.center() - self.center()) * settings.explode + part.offset
    }

    /// Applies explode and manual offsets to each part's mesh.
    pub fn update_transforms(&mut self, settings: &ViewSettings) {
        let shifts: Vec<Vec3> = self.parts.iter().map(|p| self.part_translation(p, settings)).collect();
        for (part, shift) in self.parts.iter_mut().zip(shifts) {
            part.mesh.set_transformation(Mat4::from_translation(shift));
        }
    }

    /// Bounding box of the visible parts as currently placed.
    pub fn visible_bounds(&self, settings: &ViewSettings) -> (Vec3, Vec3) {
        let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = -min;
        for p in self.parts.iter().filter(|p| is_shown(p, settings)) {
            let t = self.part_translation(p, settings);
            let (a, b) = (p.min + t, p.max + t);
            min = vec3(min.x.min(a.x), min.y.min(a.y), min.z.min(a.z));
            max = vec3(max.x.max(b.x), max.y.max(b.y), max.z.max(b.z));
        }
        if min.x > max.x {
            (self.min, self.max)
        } else {
            (min, max)
        }
    }

    pub fn rebuild_materials(&mut self, context: &Context, settings: &ViewSettings) {
        for p in self.parts.iter_mut() {
            p.material = make_material(context, p.color, settings);
        }
        self.materials_dirty = false;
    }
}

pub fn is_shown(p: &PartView, settings: &ViewSettings) -> bool {
    p.visible
        && match settings.visibility {
            Visibility::All => true,
            Visibility::TransparentOnly => p.color[3] < 255,
            Visibility::OpaqueOnly => p.color[3] == 255,
        }
}

fn effective_alpha(color: [u8; 4], settings: &ViewSettings) -> u8 {
    if settings.xray {
        let a = (settings.xray_alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
        color[3].min(a)
    } else {
        color[3]
    }
}

fn make_material(context: &Context, color: [u8; 4], settings: &ViewSettings) -> PhysicalMaterial {
    let alpha = effective_alpha(color, settings);
    let cpu = CpuMaterial {
        albedo: Srgba::new(color[0], color[1], color[2], alpha),
        roughness: 0.6,
        metallic: 0.0,
        ..Default::default()
    };
    let mut material = if alpha < 255 {
        // Blended, no depth writes: parts behind or inside stay visible.
        PhysicalMaterial::new_transparent(context, &cpu)
    } else {
        PhysicalMaterial::new_opaque(context, &cpu)
    };
    // Both sides, so the far wall of a clear shell shows and STLs with
    // inconsistent winding render correctly.
    material.render_states.cull = Cull::None;
    material
}

// ---------------------------------------------------------------------------
// Overlays
// ---------------------------------------------------------------------------

/// Builds a mesh that draws as 1-pixel lines when rendered with
/// `glPolygonMode(GL_LINE)`: each segment is a sliver triangle.
fn line_mesh(context: &Context, segments: &[(Vec3, Vec3)], sliver: f32) -> Mesh {
    let mut positions = Vec::with_capacity(segments.len() * 3);
    for &(a, b) in segments {
        let d = b - a;
        // Any direction not parallel to the segment.
        let side = if d.x.abs() < d.magnitude() * 0.9 { vec3(1.0, 0.0, 0.0) } else { vec3(0.0, 1.0, 0.0) };
        let off = d.cross(side).normalize() * sliver;
        positions.extend_from_slice(&[a, b, a + off]);
    }
    Mesh::new(
        context,
        &CpuMesh {
            positions: Positions::F32(positions),
            ..Default::default()
        },
    )
}

fn line_material(context: &Context, color: Srgba) -> ColorMaterial {
    let mut m = ColorMaterial::new_transparent(
        context,
        &CpuMaterial {
            albedo: color,
            ..Default::default()
        },
    );
    m.render_states.cull = Cull::None;
    m
}

/// Picks a "nice" grid spacing (1, 2 or 5 × 10^n) for a model of size `extent`.
pub fn nice_step(extent: f32) -> f32 {
    let raw = (extent / 8.0).max(1e-6);
    let pow = 10f32.powf(raw.log10().floor());
    let m = raw / pow;
    let nice = if m < 1.5 {
        1.0
    } else if m < 3.5 {
        2.0
    } else if m < 7.5 {
        5.0
    } else {
        10.0
    };
    nice * pow
}

pub struct Overlays {
    pub grid_minor: Gm<Mesh, ColorMaterial>,
    pub grid_major: Gm<Mesh, ColorMaterial>,
    pub bbox: Gm<Mesh, ColorMaterial>,
    pub axes: Axes,
    pub grid_step: f32,
    pub axis_length: f32,
}

impl Overlays {
    /// The grid follows the whole model (`min`/`max`); the size box follows
    /// the visible parts as placed (`bmin`/`bmax`).
    pub fn new(context: &Context, min: Vec3, max: Vec3, bmin: Vec3, bmax: Vec3, dark: bool) -> Overlays {
        let size = max - min;
        let extent = size.x.max(size.y).max(size.z * 0.5).max(1e-3);
        let step = nice_step(extent);
        let center = (min + max) * 0.5;
        let z = min.z;
        let n = ((extent * 0.8) / step).ceil() as i32 + 1;
        let cx = (center.x / step).round() * step;
        let cy = (center.y / step).round() * step;
        let half = n as f32 * step;
        let sliver = extent * 1e-5;

        let mut minor = Vec::new();
        let mut major = Vec::new();
        for i in -n..=n {
            let off = i as f32 * step;
            let gx = ((cx + off) / step).round() as i64;
            let gy = ((cy + off) / step).round() as i64;
            let sx = (vec3(cx + off, cy - half, z), vec3(cx + off, cy + half, z));
            let sy = (vec3(cx - half, cy + off, z), vec3(cx + half, cy + off, z));
            if gx % 5 == 0 { major.push(sx) } else { minor.push(sx) }
            if gy % 5 == 0 { major.push(sy) } else { minor.push(sy) }
        }

        let (min, max) = (bmin, bmax);
        let c = [
            vec3(min.x, min.y, min.z),
            vec3(max.x, min.y, min.z),
            vec3(max.x, max.y, min.z),
            vec3(min.x, max.y, min.z),
            vec3(min.x, min.y, max.z),
            vec3(max.x, min.y, max.z),
            vec3(max.x, max.y, max.z),
            vec3(min.x, max.y, max.z),
        ];
        let edges = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5), (5, 6), (6, 7), (7, 4), (0, 4), (1, 5), (2, 6), (3, 7)];
        let bbox_segments: Vec<(Vec3, Vec3)> = edges.iter().map(|&(a, b)| (c[a], c[b])).collect();

        let (minor_c, major_c, bbox_c) = if dark {
            (Srgba::new(255, 255, 255, 28), Srgba::new(255, 255, 255, 70), Srgba::new(255, 200, 60, 220))
        } else {
            (Srgba::new(0, 0, 0, 30), Srgba::new(0, 0, 0, 80), Srgba::new(200, 90, 0, 230))
        };

        let axis_length = extent * 0.35;
        Overlays {
            grid_minor: Gm::new(line_mesh(context, &minor, sliver), line_material(context, minor_c)),
            grid_major: Gm::new(line_mesh(context, &major, sliver), line_material(context, major_c)),
            bbox: Gm::new(line_mesh(context, &bbox_segments, sliver), line_material(context, bbox_c)),
            axes: Axes::new(context, axis_length * 0.02, axis_length),
            grid_step: step,
            axis_length,
        }
    }
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

fn polygon_mode(context: &Context, lines: bool) {
    use three_d::context::HasContext;
    // SAFETY: plain GL state change on the current context.
    unsafe {
        context.polygon_mode(
            three_d::context::FRONT_AND_BACK,
            if lines { three_d::context::LINE } else { three_d::context::FILL },
        );
    }
}

pub fn render_scene(
    context: &Context,
    target: &RenderTarget,
    camera: &Camera,
    model: Option<&ModelView>,
    overlays: Option<&Overlays>,
    settings: &ViewSettings,
    lights: &[&dyn Light],
) {
    let Some(model) = model else { return };
    let shown: Vec<&PartView> = model.parts.iter().filter(|p| is_shown(p, settings)).collect();
    let is_transparent = |p: &&PartView| effective_alpha(p.color, settings) < 255;

    if settings.render_mode == RenderMode::Wireframe {
        polygon_mode(context, true);
        for p in &shown {
            let m = line_material(context, Srgba::new(p.color[0], p.color[1], p.color[2], 255));
            target.render(camera, [Gm::new(&p.mesh, &m)], &[]);
        }
        polygon_mode(context, false);
    } else {
        // Opaque parts first, then the grid, then transparent parts (sorted back
        // to front by three-d), so the grid shows through clear parts.
        let opaque = shown.iter().filter(|p| !is_transparent(p)).map(|p| Gm::new(&p.mesh, &p.material));
        target.render(camera, opaque, lights);
    }

    if let Some(ov) = overlays {
        polygon_mode(context, true);
        if settings.show_grid {
            target.render(camera, [&ov.grid_minor, &ov.grid_major], &[]);
        }
        if settings.show_bbox {
            target.render(camera, [&ov.bbox], &[]);
        }
        polygon_mode(context, false);
        if settings.show_axes {
            target.render(camera, &ov.axes, &[]);
        }
    }

    if settings.render_mode != RenderMode::Wireframe {
        let transparent = shown.iter().filter(|p| is_transparent(p)).map(|p| Gm::new(&p.mesh, &p.material));
        target.render(camera, transparent, lights);
    }

    if settings.render_mode == RenderMode::ShadedEdges {
        let edge = if settings.is_dark() { Srgba::new(0, 0, 0, 150) } else { Srgba::new(20, 20, 20, 120) };
        let mut m = line_material(context, edge);
        m.render_states.depth_test = DepthTest::LessOrEqual;
        polygon_mode(context, true);
        target.render_with_material(&m, camera, shown.iter().map(|p| &p.mesh), &[]);
        polygon_mode(context, false);
    }
}
