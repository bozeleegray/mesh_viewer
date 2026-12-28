"""Underdark Cavern City (#99): shared set kit.

The buildings of the set are Rust models; their kit is dnd-models/src/kits/underdark.rs. Here is what Python buildings of
other sets still use:

  turn, polar, lathe, ball, rock    placement, turned and round parts; mesh an op list as rock.
  crystal, crescent                 hexagonal crystal; carved crescent moon (face-local relief).
  table, stool, bed, chest          furnishings.
  filled                            fills the sealed voids of the pieces of every building in a table.

Angles for things on round walls: degrees about the wall axis, 0 = front (-Y), positive towards +X.
Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
import trimesh
from manifold3d import Error, Manifold, Mesh, CrossSection

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import field_from_ops
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, pointed_shape

PH = 2.0               # ground plate top


# ------------------------------------------------------------------ placement
def turn(m, x, y, ang):
    """Place a solid built at the front (-Y side) of the origin onto a round wall about (x, y)."""
    return m.rotate((0, 0, ang)).translate((x, y, 0))


def polar(x, y, r, ang):
    a = math.radians(ang)
    return x + r * math.sin(a), y - r * math.cos(a)


def lathe(prof, x=0.0, y=0.0, z=0.0, seg=32):
    return Manifold.revolve(CrossSection([prof]), config.seg(seg)).translate((x, y, z))


def ball(x, y, z, r, s=(1, 1, 1), seg=20):
    return Manifold.sphere(r, config.seg(seg)).scale(s).translate((x, y, z))


def rock(ops, h=0.3):
    """Mesh an op list [(op, prim, k), ...]."""
    return field_from_ops(ops, config.vox(h), pad=0.8).to_manifold()


# ------------------------------------------------------------------ growths
def crystal(x, y, z, r, h, tilt=0.0, ang=0.0, twist=0.0):
    r = max(r, fdm_pick(0.5, 0.65))
    m = U([cyl(0, 0, -1.2, r * 0.82, 1.2 + h * 0.7, 6, r2=r), cyl(0, 0, h * 0.7 - 0.01, r, h * 0.3, 6, r2=r * 0.12)])
    return m.rotate((0, 0, twist)).rotate((tilt, 0, 0)).rotate((0, 0, ang)).translate((x, y, z))


# ------------------------------------------------------------------ motifs (face-local, u along x, relief from y0 to y1)
def crescent(r, y0, y1, open_ang=90.0):
    """Crescent moon of radius r centred on (0, 0), horns towards open_ang (90 = up), tips blunted."""
    m = cyl_y(0, 0, r, y0, y1, config.seg(48)) - cyl_y(r * 0.45, 0, r * 0.62, y0 - 1, y1 + 1, config.seg(48))
    m = m - box(r * fdm_pick(0.6, 0.4), 2 * r, y0 - 2, y1 + 2, -2 * r, 2 * r)
    return m.rotate((0, -open_ang, 0))


def table(x, y, z, r=4.6, h=8.5):
    """Round pedestal table carved like a stalagmite, laid with a plate, a cup and a loaf."""
    top = fdm_min(1.2, 1.3)
    prof = [(0, -0.3), (2.6, -0.3), (1.6, 1.6), (1.4, h - top - r + 1.4), (r, h - top), (r, h), (0, h)]
    return U([lathe(prof, x, y, z, 40), lathe([(0, 0), (1.4, 0), (1.7, 0.7), (0, 0.7)], x - r * 0.35, y, z + h - 0.05),
              lathe([(0, 0), (0.6, 0), (0.8, 1.6), (0, 1.6)], x + r * 0.45, y - r * 0.35, z + h - 0.05),
              ball(x + r * 0.35, y + r * 0.4, z + h + 0.3, 1.2, (1.3, 0.8, 0.7))])


def stool(x, y, z, h=5.0, r=2.1):
    return lathe([(0, -0.3), (r * 0.75, -0.3), (r * 0.5, 1.0), (r * 0.5, h - r * 0.5 - 0.7), (r, h - 0.7), (r, h - 0.2), (r * 0.7, h), (0, h)], x, y, z)


def bed(x, y, z, w=9.0, l=17.0, ang=0.0):
    """Carved stone bed: pointed headboard with a crescent, mattress, bolster and a turned-back blanket.
    Local frame: length along Y, head at +Y."""
    hb = pointed_shape(0, z - 0.3, w + 1.2, 10.8, l / 2 - 1.4, l / 2) - pointed_shape(0, z + 4.4, w - 3.0, (w - 3.0) * 0.87 + 0.4, l / 2 - 2, l / 2 - 0.9)
    out = [hb, crescent(1.5, l / 2 - 1.4, l / 2 - 0.5).translate((0, 0, z + 6.5)),
           box(-w / 2, w / 2, -l / 2, l / 2 - 0.5, z - 0.3, z + 3.2),
           Manifold.batch_hull([box(-w / 2 + 0.5, w / 2 - 0.5, -l / 2 + 0.9, l / 2 - 1, z + 3.1, z + 4.0), box(-w / 2 + 1.2, w / 2 - 1.2, -l / 2 + 1.6, l / 2 - 1, z + 4.6, z + 4.7)]),
           cyl_x(l / 2 - 3.2, z + 5.0, 1.3, -w / 2 + 1.2, w / 2 - 1.2, config.seg(24)),
           box(-w / 2 - 0.25, w / 2 + 0.25, -l / 2 + 0.6, l * 0.12, z + 1.6, z + 4.4),
           Manifold.batch_hull([box(-w / 2 - 0.25, w / 2 + 0.25, -l / 2 + 0.6, l * 0.12, z + 4.3, z + 4.4), box(-w / 2 + 0.7, w / 2 - 0.7, -l / 2 + 1.4, l * 0.12, z + 5.1, z + 5.2)]),
           cyl_x(l * 0.12, z + 4.7, 0.75, -w / 2, w / 2, 16), box(-w / 2 - 0.5, w / 2 + 0.5, -l / 2 - 0.5, -l / 2 + 1.0, z - 0.3, z + 4.6)]
    g = [cyl_y(s * w * q, z + 5.25, 0.3, -l / 2 + 1.2, l * 0.08, 8) for s in (-1, 1) for q in (0.12, 0.3)]
    return turn(D(U(out), g), x, y, ang)


def chest(x, y, z, ang=0.0, w=7.0, d=4.4, h=3.6):
    """Coffered chest with a rounded lid, straps and a lock plate; front towards local -Y."""
    lid = (cyl_x(0, z + h, d / 2, -w / 2, w / 2, config.seg(32)) ^ box(-w, w, -d, d, z + h - 0.1, z + h + d * 0.4))
    b = U([box(-w / 2, w / 2, -d / 2, d / 2, z - 0.3, z + h), lid])
    b = D(b, [box(-w, w, -d, -d / 2 + 0.3, z + h - 0.2, z + h + 0.15)])
    sw = fdm_min(0.8, 1.1)
    band = U([cyl_x(0, z + h, d / 2 + 0.35, -w, w, config.seg(32)) ^ box(-w, w, -d, d, z + h - 0.1, z + h + d * 0.4 + 0.3),
              box(-w, w, -d / 2 - 0.35, d / 2 + 0.35, z - 0.3, z + h)])
    out = [b] + [band ^ box(q - sw / 2, q + sw / 2, -9, 9, z - 1, z + 20) for q in (-w * 0.32, w * 0.32)]
    out.append(box(-0.8, 0.8, -d / 2 - 0.6, 0, z + h - 1.4, z + h + 0.8))
    return turn(U(out), x, y, ang)


# ------------------------------------------------------------------ registration
def filled(table):
    """Wrap every builder of a BUILDINGS table so that sealed voids inside its pieces are filled: on a resin printer
    they would trap liquid."""
    def fill(m):
        w = m.to_mesh()
        t = trimesh.Trimesh(w.vert_properties[:, :3], w.tri_verts, process=False)
        lab = trimesh.graph.connected_component_labels(t.face_adjacency, node_count=len(t.faces))
        vol = np.bincount(lab, np.einsum("ij,ij->i", t.triangles[:, 0], np.cross(t.triangles[:, 1], t.triangles[:, 2])))
        if (vol > 0).all():
            return m
        r = Manifold(Mesh(vert_properties=w.vert_properties[:, :3], tri_verts=w.tri_verts[(vol > 0)[lab]]))
        return r if r.status() == Error.NoError else m

    def wrap(f):
        @functools.wraps(f)
        def g(*a, **k):
            return {n: fill(m) for n, m in f(*a, **k).items()}
        return g
    return {key: (title, size, wrap(f)) for key, (title, size, f) in table.items()}
