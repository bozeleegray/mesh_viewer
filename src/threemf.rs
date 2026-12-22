//! 3MF loader.
//!
//! Supports:
//! * core spec meshes, components and build items with transforms
//! * colours (including alpha / transparency) from <basematerials displaycolor="#RRGGBBAA">
//!   and the Materials extension <m:colorgroup><m:color color="#RRGGBBAA">
//! * Production extension multi-file packages (p:path), as written by Bambu Studio,
//!   OrcaSlicer and others
//!
//! Not supported: textures, multiproperties, slicer-specific paint data.

use crate::model::{Scene, SceneBuilder, Transform, DEFAULT_COLOR};
use anyhow::{anyhow, bail, Context, Result};
use std::collections::HashMap;
use std::io::{Read, Seek};
use std::path::Path;
use std::str::FromStr;

struct Tri {
    v: [usize; 3],
    pid: Option<u32>,
    p1: Option<usize>,
}

struct MeshData {
    vertices: Vec<[f64; 3]>,
    triangles: Vec<Tri>,
}

struct Component {
    objectid: u32,
    transform: Transform,
    path: Option<String>,
}

struct Object3mf {
    name: String,
    pid: Option<u32>,
    pindex: Option<usize>,
    mesh: Option<MeshData>,
    components: Vec<Component>,
}

struct BuildItem {
    objectid: u32,
    transform: Transform,
    path: Option<String>,
}

#[derive(Default)]
struct ModelFile {
    objects: HashMap<u32, Object3mf>,
    /// Property groups (basematerials and colorgroups) by resource id.
    colors: HashMap<u32, Vec<[u8; 4]>>,
    build: Vec<BuildItem>,
}

pub fn load(path: &Path) -> Result<Scene> {
    let file = std::fs::File::open(path).with_context(|| format!("cannot open {}", path.display()))?;
    let mut zip = zip::ZipArchive::new(file).context("not a valid 3MF (zip) archive")?;

    let root_hint = find_root_model(&mut zip);

    // Parse every .model part in the package up front.
    let names: Vec<String> = zip.file_names().map(|s| s.to_string()).collect();
    let mut files: HashMap<String, ModelFile> = HashMap::new();
    for name in names {
        if !name.to_ascii_lowercase().ends_with(".model") {
            continue;
        }
        let mut xml = String::new();
        zip.by_name(&name)?
            .read_to_string(&mut xml)
            .with_context(|| format!("cannot read {name}"))?;
        let parsed = parse_model(&xml).with_context(|| format!("cannot parse {name}"))?;
        files.insert(normalize(&name), parsed);
    }
    if files.is_empty() {
        bail!("3MF package contains no .model file");
    }

    let root = match root_hint {
        Some(r) if files.contains_key(&r) => r,
        _ => {
            if files.contains_key("3D/3dmodel.model") {
                "3D/3dmodel.model".to_string()
            } else {
                files
                    .iter()
                    .find(|(_, f)| !f.build.is_empty())
                    .map(|(k, _)| k.clone())
                    .ok_or_else(|| anyhow!("cannot find the root model part"))?
            }
        }
    };

    let mut builder = SceneBuilder::new();
    let root_file = &files[&root];

    if root_file.build.is_empty() {
        // No build section: show every object of the root part in place.
        let mut ids: Vec<u32> = root_file.objects.keys().copied().collect();
        ids.sort();
        for id in ids {
            if let Err(e) = emit_object(&files, &root, id, Transform::IDENTITY, 0, &mut builder) {
                eprintln!("warning: object {id}: {e:#}");
            }
        }
    } else {
        for item in &root_file.build {
            let key = item
                .path
                .as_deref()
                .map(normalize)
                .unwrap_or_else(|| root.clone());
            if let Err(e) = emit_object(&files, &key, item.objectid, item.transform, 0, &mut builder) {
                eprintln!("warning: build item {}: {e:#}", item.objectid);
            }
        }
    }

    Ok(builder.finish())
}

fn emit_object(
    files: &HashMap<String, ModelFile>,
    file_key: &str,
    id: u32,
    xf: Transform,
    depth: usize,
    builder: &mut SceneBuilder,
) -> Result<()> {
    if depth > 32 {
        bail!("component nesting too deep (cycle?)");
    }
    let file = files
        .get(file_key)
        .ok_or_else(|| anyhow!("model part '{file_key}' not found"))?;
    let obj = file
        .objects
        .get(&id)
        .ok_or_else(|| anyhow!("object id {id} not found in '{file_key}'"))?;

    if let Some(mesh) = &obj.mesh {
        let world: Vec<[f32; 3]> = mesh
            .vertices
            .iter()
            .map(|v| {
                let p = xf.apply(*v);
                [p[0] as f32, p[1] as f32, p[2] as f32]
            })
            .collect();

        for t in &mesh.triangles {
            if t.v.iter().any(|&i| i >= world.len()) {
                continue;
            }
            let color = match t.pid.or(obj.pid) {
                Some(pid) => {
                    let idx = t.p1.or(obj.pindex).unwrap_or(0);
                    file.colors
                        .get(&pid)
                        .and_then(|group| group.get(idx))
                        .copied()
                        .unwrap_or(DEFAULT_COLOR)
                }
                None => DEFAULT_COLOR,
            };
            builder.push_triangle(&obj.name, color, [world[t.v[0]], world[t.v[1]], world[t.v[2]]]);
        }
    }

    for c in &obj.components {
        let key = c
            .path
            .as_deref()
            .map(normalize)
            .unwrap_or_else(|| file_key.to_string());
        emit_object(files, &key, c.objectid, c.transform.then(&xf), depth + 1, builder)?;
    }
    Ok(())
}

fn parse_model(xml: &str) -> Result<ModelFile> {
    let doc = roxmltree::Document::parse(xml)?;
    let mut mf = ModelFile::default();

    for node in doc.descendants().filter(|n| n.is_element()) {
        match node.tag_name().name() {
            "basematerials" => {
                if let Some(id) = attr_parse::<u32>(node, "id") {
                    let colors = node
                        .children()
                        .filter(|n| n.is_element() && n.tag_name().name() == "base")
                        .map(|n| {
                            attr(n, "displaycolor")
                                .and_then(|c| parse_color(&c))
                                .unwrap_or(DEFAULT_COLOR)
                        })
                        .collect();
                    mf.colors.insert(id, colors);
                }
            }
            "colorgroup" => {
                if let Some(id) = attr_parse::<u32>(node, "id") {
                    let colors = node
                        .children()
                        .filter(|n| n.is_element() && n.tag_name().name() == "color")
                        .map(|n| {
                            attr(n, "color")
                                .and_then(|c| parse_color(&c))
                                .unwrap_or(DEFAULT_COLOR)
                        })
                        .collect();
                    mf.colors.insert(id, colors);
                }
            }
            "object" => {
                let id = match attr_parse::<u32>(node, "id") {
                    Some(id) => id,
                    None => continue,
                };
                let name = attr(node, "name")
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format!("object {id}"));
                let mut obj = Object3mf {
                    name,
                    pid: attr_parse(node, "pid"),
                    pindex: attr_parse(node, "pindex"),
                    mesh: None,
                    components: Vec::new(),
                };
                for child in node.children().filter(|n| n.is_element()) {
                    match child.tag_name().name() {
                        "mesh" => obj.mesh = Some(parse_mesh(child)),
                        "components" => {
                            for comp in child
                                .children()
                                .filter(|n| n.is_element() && n.tag_name().name() == "component")
                            {
                                if let Some(objectid) = attr_parse::<u32>(comp, "objectid") {
                                    obj.components.push(Component {
                                        objectid,
                                        transform: attr(comp, "transform")
                                            .and_then(|t| Transform::parse(&t))
                                            .unwrap_or(Transform::IDENTITY),
                                        path: attr(comp, "path"),
                                    });
                                }
                            }
                        }
                        _ => {}
                    }
                }
                mf.objects.insert(id, obj);
            }
            "item" => {
                let in_build = node
                    .parent_element()
                    .map(|p| p.tag_name().name() == "build")
                    .unwrap_or(false);
                if !in_build {
                    continue;
                }
                if let Some(objectid) = attr_parse::<u32>(node, "objectid") {
                    mf.build.push(BuildItem {
                        objectid,
                        transform: attr(node, "transform")
                            .and_then(|t| Transform::parse(&t))
                            .unwrap_or(Transform::IDENTITY),
                        path: attr(node, "path"),
                    });
                }
            }
            _ => {}
        }
    }
    Ok(mf)
}

fn parse_mesh(mesh: roxmltree::Node) -> MeshData {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for n in mesh.descendants().filter(|n| n.is_element()) {
        match n.tag_name().name() {
            "vertex" => {
                let x = attr_parse::<f64>(n, "x").unwrap_or(0.0);
                let y = attr_parse::<f64>(n, "y").unwrap_or(0.0);
                let z = attr_parse::<f64>(n, "z").unwrap_or(0.0);
                vertices.push([x, y, z]);
            }
            "triangle" => {
                if let (Some(v1), Some(v2), Some(v3)) = (
                    attr_parse::<usize>(n, "v1"),
                    attr_parse::<usize>(n, "v2"),
                    attr_parse::<usize>(n, "v3"),
                ) {
                    triangles.push(Tri {
                        v: [v1, v2, v3],
                        pid: attr_parse(n, "pid"),
                        p1: attr_parse(n, "p1"),
                    });
                }
            }
            _ => {}
        }
    }
    MeshData { vertices, triangles }
}

/// Finds the root model part from _rels/.rels.
fn find_root_model<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> Option<String> {
    let mut s = String::new();
    zip.by_name("_rels/.rels").ok()?.read_to_string(&mut s).ok()?;
    let doc = roxmltree::Document::parse(&s).ok()?;
    let found = doc
        .descendants()
        .filter(|n| n.is_element() && n.tag_name().name() == "Relationship")
        .find(|n| {
            attr(*n, "Type")
                .map(|t| t.ends_with("/3dmodel"))
                .unwrap_or(false)
        })
        .and_then(|n| attr(n, "Target"))
        .map(|t| normalize(&t));
    found
}

/// Attribute lookup by local name, ignoring any namespace prefix (e.g. "p:path" -> "path").
fn attr(node: roxmltree::Node, local: &str) -> Option<String> {
    node.attributes()
        .find(|a| a.name() == local)
        .map(|a| a.value().to_string())
}

fn attr_parse<T: FromStr>(node: roxmltree::Node, local: &str) -> Option<T> {
    node.attributes()
        .find(|a| a.name() == local)
        .and_then(|a| a.value().trim().parse::<T>().ok())
}

fn normalize(p: &str) -> String {
    p.trim().trim_start_matches('/').replace('\\', "/")
}

/// Parses "#RRGGBB" or "#RRGGBBAA".
fn parse_color(s: &str) -> Option<[u8; 4]> {
    let s = s.trim().trim_start_matches('#');
    let h = |i: usize| -> Option<u8> { u8::from_str_radix(s.get(i..i + 2)?, 16).ok() };
    match s.len() {
        6 => Some([h(0)?, h(2)?, h(4)?, 255]),
        8 => Some([h(0)?, h(2)?, h(4)?, h(6)?]),
        _ => None,
    }
}
