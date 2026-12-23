"""Core CSG helpers for the procedural D&D miniature generator.

Units are millimeters. Z is up. Figures face -Y (the front of a mini looks
toward -Y). A character's right hand is therefore on the -X side.
"""
import math
import os

import numpy as np
import quality
from manifold3d import CrossSection, Manifold, OpType

SEG = 28  # default circular segments


# ---------------------------------------------------------------- primitives
def sph(p, r, seg=None):
    seg = quality.seg(28) if seg is None else quality.seg(seg)
    return Manifold.sphere(r, seg).translate(tuple(map(float, p)))


def ell(p, r3, seg=None):
    seg = quality.seg(28) if seg is None else quality.seg(seg)
    return Manifold.sphere(1.0, seg).scale(tuple(map(float, r3))).translate(tuple(map(float, p)))


def cap(a, b, ra, rb=None, seg=None):
    """Capsule / tapered capsule between points a and b."""
    seg = 20 if seg is None else seg  # sph applies quality.seg
    rb = ra if rb is None else rb
    return Manifold.batch_hull([sph(a, ra, seg), sph(b, rb, seg)])


def chain(pts, rs, seg=None):
    """Smooth tube through points; rs is a scalar or a list (one radius per point)."""
    seg = 20 if seg is None else seg  # cap -> sph applies quality.seg
    if np.isscalar(rs):
        rs = [rs] * len(pts)
    return U([cap(pts[i], pts[i + 1], rs[i], rs[i + 1], seg) for i in range(len(pts) - 1)])


def _orient(z_dir):
    d = np.asarray(z_dir, float)
    L = np.linalg.norm(d)
    d = d / L
    theta = math.degrees(math.acos(max(-1.0, min(1.0, d[2]))))
    phi = math.degrees(math.atan2(d[1], d[0]))
    return (0.0, theta, phi)


def place(m, at, z_dir=(0, 0, 1), spin=0.0):
    """Move a part built along +Z at the origin so its +Z follows z_dir, then translate."""
    return m.rotate((0.0, 0.0, float(spin))).rotate(_orient(z_dir)).translate(tuple(map(float, at)))


def rod(a, b, r, seg=None, r2=None):
    seg = quality.seg(16) if seg is None else quality.seg(seg)
    a = np.asarray(a, float)
    b = np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    c = Manifold.cylinder(L, r, r if r2 is None else r2, seg)
    return place(c, a, b - a)


def box(center, size, rot=(0, 0, 0)):
    return Manifold.cube(tuple(map(float, size)), True).rotate(tuple(map(float, rot))).translate(tuple(map(float, center)))


def boxc(xmin, xmax, ymin, ymax, zmin, zmax):
    """Axis-aligned box from extents."""
    return box(((xmin + xmax) / 2, (ymin + ymax) / 2, (zmin + zmax) / 2),
               (xmax - xmin, ymax - ymin, zmax - zmin))


def cyl(p, r, h, seg=None, r2=None, scale_xy=(1, 1)):
    seg = quality.seg(28) if seg is None else quality.seg(seg)
    c = Manifold.cylinder(h, r, r if r2 is None else r2, seg)
    if scale_xy != (1, 1):
        c = c.scale((scale_xy[0], scale_xy[1], 1))
    return c.translate(tuple(map(float, p)))


def extrude(pts2d, h):
    """Extrude a 2D polygon (list of (x, y)) along +Z by h."""
    pts = [(float(x), float(y)) for x, y in pts2d]
    area = sum(pts[i][0] * pts[(i + 1) % len(pts)][1] - pts[(i + 1) % len(pts)][0] * pts[i][1]
               for i in range(len(pts)))
    if area < 0:
        pts = pts[::-1]  # CrossSection needs counter-clockwise outlines
    return Manifold.extrude(CrossSection([pts]), float(h))


def extrude_xz(pts2d, thickness, y=0.0):
    """Polygon given in the XZ plane (x, z), thickness centered on y."""
    m = extrude(pts2d, thickness)  # polygon in XY, extruded along Z
    m = m.rotate((90.0, 0.0, 0.0))  # XY->XZ; extrusion now along -Y
    return m.translate((0.0, y + thickness / 2.0, 0.0))


def extrude_yz(pts2d, thickness, x=0.0):
    """Polygon given in the YZ plane (y, z), thickness centered on x."""
    m = extrude_xz(pts2d, thickness)  # (y,z) treated as (x,z)
    m = m.rotate((0.0, 0.0, 90.0))  # x->y
    return m.translate((x, 0.0, 0.0))


def revolve(profile_rz, seg=None):
    """Revolve a profile of (r, z) points around the Z axis."""
    seg = quality.seg(28) if seg is None else quality.seg(seg)
    cs = CrossSection([[(float(r), float(z)) for r, z in profile_rz]])
    return Manifold.revolve(cs, seg)


def hull(*parts):
    return Manifold.batch_hull([p for p in parts if p is not None])


def U(parts):
    parts = [p for p in parts if p is not None and not p.is_empty()]
    if not parts:
        return Manifold()
    if len(parts) == 1:
        return parts[0]
    return Manifold.batch_boolean(parts, OpType.Add)


def D(a, parts):
    parts = [p for p in parts if p is not None and not p.is_empty()]
    if not parts:
        return a
    return a - U(parts)


def mirror_x(m):
    return m.mirror((1.0, 0.0, 0.0))


def sym(m):
    """Union of a part and its mirror across the YZ plane."""
    return m + mirror_x(m)


def bolt_shape(h=10.0, w=4.0):
    """Lightning-bolt outline in 2D (x, y), roughly h tall, base at y=0."""
    s = h / 10.0
    pts = [(0.4, 0), (w * 0.55, 4.6), (w * 0.12, 4.9), (w * 0.62, 10), (-w * 0.35, 4.3),
           (w * 0.05, 4.0), (-w * 0.35, 0.8)]
    return [(x, y * s) for x, y in pts]


# ---------------------------------------------------------------- bases
BASES = {"T": 20.0, "S": 25.0, "M": 25.0, "L": 50.0, "H": 75.0}


def base(size="M", h=None, seg=None):
    seg = quality.seg(72) if seg is None else quality.seg(seg)
    d = BASES[size] if isinstance(size, str) else float(size)
    h = h if h is not None else (3.0 if d <= 25 else 3.5)
    b = Manifold.cylinder(h, d / 2, d / 2 - 0.8, seg)
    return b, h


def on_base(model, size="M", rot_z=0.0, texture=None, name=None):
    from bases import make_base
    b, top = make_base(size, texture, name)
    m = model.rotate((0, 0, rot_z)) if rot_z else model
    # tiny offset so figure and base surfaces never coincide exactly (coplanar contact -> non-manifold STL)
    return b + m.translate((0.00113, 0.00071, top - 0.3137))


# ---------------------------------------------------------------- export
def to_trimesh(m):
    import trimesh
    mesh = m.to_mesh()
    v = np.asarray(mesh.vert_properties)[:, :3]
    f = np.asarray(mesh.tri_verts)
    return trimesh.Trimesh(vertices=v, faces=f, process=False)


def save_stl(m, path):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    tm = to_trimesh(m)
    tm.export(path)
    return tm


def stats(m):
    lo, hi = np.array(m.bounding_box()[:3]), np.array(m.bounding_box()[3:])
    return {"size": tuple(np.round(hi - lo, 1)), "tris": m.num_tri(), "volume_cm3": round(m.volume() / 1000.0, 2),
            "genus": m.genus(), "status": str(m.status())}
