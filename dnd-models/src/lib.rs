//! D&D models in Rust. One file per model in `src/models/`, shared parts in `src/kits/`; see README.md.
//!
//! ```text
//! cargo run --release -p dnd-models -- list
//! cargo run --release -p dnd-models -- build KEY [--draft] [--fdm] --out FILE
//! cargo run --release -p dnd-models -- export KEY ... --out FOLDER      (finish.rs)
//! cargo run --release -p dnd-models -- plan KEY --grid WxH ... --out FILE  (maps/plans.rs)
//! ```
//!
//! `build` is for the Python programs in dnd-minis/, which call it through `detailkit/rustmodel.py`; `export` writes the
//! STL files that Mesh Viewer creates. Mesh Viewer runs both as `--dnd-model`.
pub mod bases;
pub mod check;
pub mod finish;
pub mod geom;
pub mod heroes;
pub mod kits;
pub mod label;
pub mod maps;
pub mod mesh;
pub mod noise;
pub mod rng;
pub mod roster;
pub mod sdf;

pub mod models {
    include!(concat!(env!("OUT_DIR"), "/models.rs"));
}

pub use manifold_csg::Manifold;

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;
pub type Builder = fn(&Cfg) -> Result<Built>;

/// Build mode, as `detailkit/config.py`: quality and print target.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cfg {
    pub draft: bool,
    pub fdm: bool,
    /// Set by `before_scaling`: the factor by which the model is scaled up in the end.
    pub scaled: Option<f64>,
}

impl Cfg {
    /// Voxel edge (mm) for a print-quality value.
    pub fn vox(&self, h: f64) -> f64 {
        if self.draft { h * 2.5 } else { h }
    }
    /// Circular segments of a turned solid.
    pub fn seg(&self, n: usize) -> usize {
        if self.draft { (n / 4).max(16) } else { n }
    }
    /// Smallest feature (mm): 0.6 resin, 1.0 FDM.
    pub fn min_feature(&self) -> f64 {
        self.pick(0.6, 1.0)
    }
    /// For a model that is scaled up by `factor` in the end: `r_feature`, `r_haft` and `tip` let its parts be thinner by
    /// that factor, so that they come out at the minimum (`_true_scale` of `lion.py`).
    pub fn before_scaling(self, factor: f64) -> Cfg {
        Cfg { scaled: Some(factor), ..self }
    }
    /// Radius of a thin feature, at least the minimum of the print target.
    pub fn r_feature(&self, r: f64) -> f64 {
        r.max(self.min_feature() / 2.0 / self.scaled.unwrap_or(1.0))
    }
    /// Radius of a haft, tail or leg tip: at least 0.9 mm thick on resin, 1.0 mm on FDM.
    pub fn r_haft(&self, r: f64) -> f64 {
        r.max(self.pick(0.9, 1.0) / 2.0 / self.scaled.unwrap_or(1.0))
    }
    /// Radius of a tooth or claw point: free on resin, clamped on FDM.
    pub fn tip(&self, r: f64) -> f64 {
        if self.fdm { self.r_feature(r) } else { r }
    }
    /// Thickness of a plate or rib: unchanged on resin, at least m on FDM.
    pub fn fdm_min(&self, x: f64, m: f64) -> f64 {
        if self.fdm { x.max(m) } else { x }
    }
    pub fn pick(&self, resin: f64, fdm: f64) -> f64 {
        self.choose(resin, fdm)
    }
    /// `pick` for values that are not lengths, such as counts.
    pub fn choose<T>(&self, resin: T, fdm: T) -> T {
        if self.fdm { fdm } else { resin }
    }
}

/// A finished model. A figure is one solid with its base (z = 0 is the underside, not engraved): `solid.into()`.
/// A building is one or more named pieces in assembled position. `info`: numbers for the Python side, such as the
/// height of the crown.
pub struct Built {
    pub pieces: Vec<(&'static str, Manifold)>,
    pub info: Vec<(&'static str, f64)>,
}

impl From<Manifold> for Built {
    fn from(solid: Manifold) -> Self {
        Built { pieces: vec![("", solid)], info: Vec::new() }
    }
}

/// The one solid of a figure with its numbers for the Python side.
pub fn figure(solid: Manifold, info: &[(&'static str, f64)]) -> Result<Built> {
    Ok(Built { info: info.to_vec(), ..solid.into() })
}

/// Whether this program contains the model.
pub fn has(key: &str) -> bool {
    if let Some(figure) = key.strip_prefix(roster::PREFIX) {
        return roster::has(figure);
    }
    match key.strip_prefix(heroes::PREFIX) {
        Some(hero) => heroes::find(hero).is_some(),
        None => models::MODELS.iter().any(|(k, _)| *k == key),
    }
}

pub fn build(key: &str, cfg: &Cfg) -> Result<Built> {
    if let Some(figure) = key.strip_prefix(roster::PREFIX) {
        return roster::build(figure, cfg);
    }
    let model = models::MODELS.iter().find(|(k, _)| *k == key);
    let hero = key.strip_prefix(heroes::PREFIX).and_then(heroes::find);
    let b = match (hero, model) {
        (Some((race, class)), _) => heroes::build(race, class, cfg)?,
        (_, Some((_, f))) => f(cfg)?,
        _ => return Err(format!("no Rust model \"{key}\" in this program; a newer Mesh Viewer may have it").into()),
    };
    for (name, m) in &b.pieces {
        m.status()?;
        if m.num_tri() == 0 {
            return Err(format!("{key}: empty solid {name}").into());
        }
    }
    Ok(b)
}

/// The command line. Returns the exit code.
pub fn run(args: impl Iterator<Item = String>) -> i32 {
    match command(args.collect()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("dnd-models: {e}");
            1
        }
    }
}

fn command(args: Vec<String>) -> Result<i32> {
    const USAGE: &str = "usage: list | build KEY [--draft] [--fdm] --out FILE | export KEY ... --out FOLDER | plan KEY --grid WxH ... --out FILE";
    let mut it = args.into_iter();
    match it.next().as_deref() {
        Some("list") => {
            models::MODELS.iter().for_each(|(k, _)| println!("{k}"));
            heroes::keys().for_each(|k| println!("{k}"));
            Ok(0)
        }
        Some("export") => {
            no_cloud()?;
            finish::command(it)
        }
        Some("plan") => {
            no_cloud()?;
            maps::plans::command(it)
        }
        Some("build") => {
            no_cloud()?;
            let (mut key, mut out, mut cfg) = (None, None, Cfg::default());
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--draft" => cfg.draft = true,
                    "--fdm" => cfg.fdm = true,
                    "--out" => out = it.next(),
                    _ if key.is_none() && !a.starts_with('-') => key = Some(a),
                    _ => return Err(USAGE.into()),
                }
            }
            let (key, out) = key.zip(out).ok_or(USAGE)?;
            let b = build(&key, &cfg)?;
            mesh::write(&b.pieces, out.as_ref())?;
            let info: Vec<String> = b.info.iter().map(|(k, v)| format!("{k:?}: {v}")).collect();
            println!("{{{}}}", info.join(", ")); // read by rustmodel.py
            Ok(0)
        }
        _ => Err(USAGE.into()),
    }
}

fn no_cloud() -> Result<()> {
    if std::env::var("CLAUDE_CODE_REMOTE").is_ok_and(|v| v == "true") {
        return Err("models are not built in Claude cloud sessions; see \"No builds in the cloud\" in CLAUDE.md".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::v;

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() < tol, "{a} is not {b}");
    }

    /// Reference values: `np.random.default_rng` of NumPy.
    #[test]
    fn random_numbers_match_numpy() {
        let mut r = rng::Rng::new(4814);
        for x in [0.50485507, 0.51551746, 0.31423433] {
            close(r.unit(), x, 1e-8);
        }
        // 200,000 draws reach every branch of the ziggurat; one wrong draw would shift all that follow.
        let mut r = rng::Rng::new(7);
        let x: Vec<f64> = (0..200_000).map(|_| r.normal(0.0, 1.0)).collect();
        close(x[2], -0.27413786, 1e-8);
        close(x.iter().sum(), 190.85261457580395, 1e-6);
        close(x.iter().copied().fold(0.0, f64::min), -4.502222241099144, 1e-12);
        // Single choices share one 64-bit word in pairs, across the draws between them.
        let mut r = rng::Rng::new(4552);
        for (x, a, b) in [(0.76761974, 0, 2), (0.12332538, 2, 0), (0.70308581, 2, 0), (0.71354975, 2, 1)] {
            close(r.unit(), x, 1e-8);
            assert_eq!((r.choice(&[0, 1, 2, 3]), r.choice(&[0, 1, 2])), (a, b));
        }
        // Draws without repetition: from many numbers by shuffling, from few by Floyd's method.
        for (n, size, first, sum, next) in [
            (20_000, 6000, [15072, 6594, 6178], 60_269_566, 0.20223500337931244),
            (9000, 50, [4002, 3065, 7712], 245_105, 0.3612640590141576),
            (12, 12, [3, 5, 2], 66, 0.2784256121007733),
            (400_000, 6000, [300_761, 327_082, 52_133], 1_208_291_579, 0.3337278016233596),
        ] {
            let mut r = rng::Rng::new(7);
            let x = r.sample(n, size);
            assert_eq!((&x[..3], x.iter().sum::<usize>()), (&first[..], sum));
            close(r.unit(), next, 1e-15);
        }
    }

    /// Reference values: `Noise3`, `Noise2` and `heightfield` of the Python sources.
    #[test]
    fn noise_and_bases_match_python() {
        close(noise::Noise3::new(0.55, 3).at(v(1.234, -5.1, 7.7)), 0.27945414, 1e-6);
        close(noise::Noise2::new(0.8, 3).at(1.234, -5.1), 0.07704636, 1e-6);
        use bases::Style::*;
        for (style, want) in [
            (Flagstone, [0.40439847, 0.2495359, 0.31254439]),
            (Cobblestone, [0.45073935, 0.07241704, 0.13216276]),
            (Rocky, [0.22269, 0.1070466, 0.32002115]),
            (Earth, [0.27323952, 0.16729602, 0.09114641]),
        ] {
            let f = bases::heightfield(style, 5);
            for ((x, y), w) in [(1.3, 2.1), (-4.2, -6.6), (7.7, 0.4)].into_iter().zip(want) {
                close(f(x, y), w, 1e-6);
            }
        }
    }

    /// Reference values: `scipy.interpolate.PchipInterpolator` and `Noise3(1.0, 71, n=96)`.
    #[test]
    fn pchip_matches_scipy() {
        use kits::human::Pchip;
        let x = [6.8, 8.0, 9.3, 10.4, 12.0, 13.2, 14.6, 15.7, 16.6];
        let at = [6.8, 7.3, 9.0, 11.7, 13.3, 16.2, 16.6];
        for (y, want) in [
            ([3.6, 3.7, 3.1, 2.85, 3.2, 3.4, 3.25, 2.1, 1.2], [3.6, 3.680150462962963, 3.2346700344340595, 3.1304714349224745, 3.399145967161947, 1.595354690086988, 1.2]),
            ([2.7, 2.65, 2.5, 2.25, 1.7, 1.35, 1.15, 0.85, 0.5], [2.7, 2.687517507971892, 2.544456787338099, 1.8006619168728044, 1.3316612154349963, 0.6685660955665416, 0.5]),
        ] {
            let f = Pchip::new(x.to_vec(), y.to_vec());
            at.into_iter().zip(want).for_each(|(a, w)| close(f.at(a), w, 1e-12));
        }
        // a turn and an overshooting end
        let f = Pchip::new(vec![0.0, 1.0, 3.0, 4.0], vec![0.0, 5.0, 4.0, 4.5]);
        [(0.3, 2.0845), (2.0, 4.5), (3.5, 4.145833333333334)].into_iter().for_each(|(a, w)| close(f.at(a), w, 1e-12));
        close(noise::Noise3::with_size(1.0, 71, 96).at(v(1.234, -5.1, 107.7)), 0.24475552141666412, 1e-6);
    }

    #[test]
    fn mesher_closes_every_cube_case() {
        let mut r = rng::Rng::new(1);
        for _ in 0..50 {
            let mut f = sdf::Field::new(v(0.0, 0.0, 0.0), v(7.0, 7.0, 7.0), 1.0);
            f.d.iter_mut().for_each(|d| *d = r.uniform(-1.0, 1.0) as f32); // noise: ambiguous faces everywhere
            let (verts, tris) = f.triangles();
            let mut edges = std::collections::HashMap::new();
            for t in tris.chunks(3) {
                for i in 0..3 {
                    *edges.entry((t[i], t[(i + 1) % 3])).or_insert(0) += 1;
                }
            }
            assert!(edges.iter().all(|(&(a, b), &n)| n == 1 && edges.get(&(b, a)) == Some(&1)));
            assert!(Manifold::from_mesh_f32(&verts, 3, &tris).unwrap().volume() > 0.0);
        }
    }

    #[test]
    fn sphere_has_its_volume_and_hollows_are_filled() {
        let ops = [sdf::add(sdf::Sphere(v(0.0, 0.0, 0.0), 5.0), 0.0), sdf::sub(sdf::Sphere(v(0.0, 0.0, 0.0), 2.0), 0.0)];
        let mut f = sdf::Field::from_ops(&ops, 0.2, 0.5);
        assert_eq!(f.fill_voids(), 1);
        close(f.to_solid().unwrap().volume(), 523.6, 2.0);
        close(f.surface_point(v(0.0, 0.0, 0.0), v(1.0, 2.0, 0.0), 9.0).unwrap().len(), 5.0, 0.02);
    }

    #[test]
    fn blur_keeps_a_constant_and_the_sum_of_a_spike() {
        let mut f = sdf::Field::new(v(0.0, 0.0, 0.0), v(8.0, 8.0, 8.0), 1.0);
        f.d.fill(2.5);
        f.blur(1.3);
        assert!(f.d.iter().all(|&d| (d - 2.5).abs() < 1e-6));
        f.d.fill(0.0);
        f.d[4 * 81 + 4 * 9 + 1] = 100.0; // near an edge: the mirror gives back what leaves the grid
        f.blur(1.3);
        close(f.d.iter().map(|&d| f64::from(d)).sum(), 100.0, 1e-3);
    }

    /// Every model builds for resin and FDM; a figure is one solid standing on z = 0. Slow without --release.
    /// Builds every fourth model from number `part` on, at draft, for resin and FDM.
    fn models_build(part: usize) {
        for (key, _) in models::MODELS.iter().skip(part).step_by(4) {
            for fdm in [false, true] {
                let b = build(key, &Cfg { draft: true, fdm, ..Cfg::default() }).unwrap_or_else(|e| panic!("{key}: {e}"));
                if let [("", m)] = &b.pieces[..] {
                    assert_eq!(m.decompose().len(), 1, "{key}: loose parts");
                    close(m.bounding_box().unwrap().min()[2], 0.0, 1e-3);
                }
            }
        }
    }

    #[test]
    fn heroes_are_every_race_with_every_class() {
        let keys: std::collections::BTreeSet<String> = heroes::keys().collect();
        assert_eq!(keys.len(), heroes::races::ALL.len() * heroes::classes::ALL.len());
        assert!(keys.iter().all(|k| has(k)));
        let of = |key| heroes::find(key).map(|(race, class)| (race.key, class.key));
        assert_eq!(of("half_elf_wizard"), Some(("half_elf", "wizard")));
        assert_eq!((of("half_elf"), of("wizard"), of("elf_blacksmith")), (None, None, None));
        // the name of a hero can be that of another figure
        assert!(has("elf_wizard") && has("hero-elf_wizard") && !has("water_genasi_bard"));
    }

    /// Every race and every class at least once.
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn heroes_build() {
        for (i, race) in heroes::races::ALL.iter().enumerate() {
            let class = heroes::classes::ALL[i % heroes::classes::ALL.len()];
            let key = format!("{}{}_{}", heroes::PREFIX, race.key, class.key);
            let b = build(&key, &Cfg { draft: true, fdm: i % 2 == 1, ..Cfg::default() }).unwrap_or_else(|e| panic!("{key}: {e}"));
            assert_eq!(b.pieces[0].1.decompose().len(), 1, "{key}: loose parts");
            close(b.pieces[0].1.bounding_box().unwrap().min()[2], 0.0, 1e-3);
        }
    }

    // four tests, so that they run at the same time
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn every_model_builds_1_of_4() {
        models_build(0);
    }
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn every_model_builds_2_of_4() {
        models_build(1);
    }
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn every_model_builds_3_of_4() {
        models_build(2);
    }
    #[test]
    #[cfg_attr(cloud, ignore = "no model builds in Claude cloud sessions")]
    fn every_model_builds_4_of_4() {
        models_build(3);
    }
}
