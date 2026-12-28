"""Human Druid (#46), Medium, 25 mm base: a calm, weathered druid standing weight-on-one-leg, a gnarled
staff in his right hand (the head splits into four roots clutching a crystal), a seedling growing from
his open left palm, and a raven perched on his left shoulder.

Head: a weathered face of about forty (cheekbones, straight nose, crow's feet, brow tufts), a short
trimmed beard of strand tubes along the jaw; swept-back hair with two braids hanging from behind the
ears over the collarbones (alternating lobes, wooden and bone beads, tassels) and a third down the back.
Robe: homespun, ending mid-shin with an uneven hem and a split up the left front; bare shins and feet.
Rope belt with a knot and frayed ends, a leather pouch and an herb bundle on the left hip. A short mantle
over the shoulders, hood down and rolled on the back, covered in overlapping leaves in four rows with
feathers along the bottom row, fastened at the throat by a wooden toggle. Earth base.

Realism pass: torso extras (trapezius, neck), muscled arms, legs and a naturalistic head with ears from the
bandit kit (detailed/bandit_kit.py), as on the Human Monk; the old nose, cheekbone and eye edits are dropped.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.human import Blade, Diff, Inter, Plane, Union
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Human Druid", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 128, 108)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "druid", "weapons": ["staff"],
        "gear": ["crystal", "seedling", "raven", "pouch", "herb bundle", "rope"], "armor": "none",
        "features": ["beard", "braids", "robe", "barefoot"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("human_druid", INFO)  # dnd-models/src/models/human_druid.rs


# used by other figures
UP = np.array([0.0, 0.0, 1.0])


def rotz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def rotx(deg):
    a = math.radians(deg)
    return np.array([[1.0, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])


fm_ = lambda x, m=1.1: max(x, m) if config.FDM else x


def long_ell(c, long_dir, thin_hint, rl, rw, rt):
    """Ellipsoid with its long radius rl along long_dir, thin radius rt along thin_hint, width rw."""
    return Ellipsoid(c, (rw, rt, rl), _basis(long_dir, thin_hint))


def mantle_prim(J):
    """Short shoulder mantle: a rounded shell over the shoulders to mid-upper-arm and mid-back, open at
    the throat. Returns the prim."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ UP
    fwd = Rc @ np.array([0, -1.0, 0])
    parts = [E((0, 0.3, 1.9), (4.6, 2.5, 1.95)), E((0, 0.2, -0.2), (3.85, 2.7, 2.75)), E((0, 0.8, 0.8), (3.0, 2.2, 2.7))]
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        parts.append(Cone(sh + np.array([0, 0, 0.2]), lerp(sh, el, 0.55), 2.0 * s, 1.7 * s))
    outer = Union(parts, k=0.5 * s)
    m = Inter(outer, Plane(Pc((0, 0, -0.5)), _n(-up + fwd * 0.22)), 0.5 * s)
    v = Cone(Pc((0, -3.7, -1.2)), Pc((0, -2.4, 3.0)), 0.6 * s, 1.2 * s)
    return Diff(m, v, 0.25 * s)


def hem_z(J, y_local):
    """Local-chest z of the mantle hem at local y."""
    return -0.5 - 0.22 * y_local


def raven(f, J, seed):
    """Upright raven (about 6 mm) on the left shoulder, facing forward-left."""
    sh = J[("sh", 1)]
    q = f.surface_point(sh + np.array([0.3, 0.0, 0.0]), UP, t_max=8.0)
    if q is None:
        return
    rf = config.r_feature
    th = fm_(0.5, 1.25)
    rv = _n((0.45, -0.85, 0.0))
    side = np.cross(rv, UP)
    side = side if side[0] > 0 else -side
    bd = _n(rv * math.cos(math.radians(55)) + UP * math.sin(math.radians(55)))
    bc = q + bd * 1.05
    MB = _basis(bd, rv)  # columns: side, forward-ish, along the body
    f.add(Ellipsoid(bc, (0.95, 1.0, 1.5), MB), k=0.2)  # body
    hc = bc + bd * 1.6 + rv * 0.15
    f.add(Sphere(hc, 0.85), k=0.25)  # head
    bdh = _n(rv * 0.97 + UP * -0.05)
    f.add(Sphere(hc + bdh * 0.2 + UP * 0.5, 0.5), k=0.3)  # forehead bump
    a0 = hc + bdh * 0.6
    f.add(Cone(a0, a0 + bdh * 1.3 + UP * -0.4, 0.4, rf(0.15)), k=0.1)  # thick hooked beak
    f.add(Cone(a0 + UP * -0.15, a0 + bdh * 0.9 + UP * -0.38, 0.3, rf(0.12)), k=0.08)
    for sx in (-1, 1):
        e = hc + _n(side * sx * 0.9 + bdh * 0.45 + UP * 0.2) * 0.85
        f.add(Sphere(e, 0.16), k=0.03)  # eyes
        f.sub(Sphere(e + _n(e - hc) * 0.2, 0.2), k=0.03)
    for dx in (-0.25, 0.0, 0.25):  # throat feathers
        f.add(Sphere(hc - UP * 0.6 + bdh * 0.4 + side * dx, 0.24), k=0.12)
    # folded wings: three overlapping flat feather layers per side, pointing back and down
    for sx in (-1, 1):
        sdv = side * sx
        for i, ln in enumerate((1.6, 2.0, 2.4)):
            root = bc + bd * (0.7 - 0.35 * i) + sdv * (0.78 + 0.1 * i)
            dw = _n(-bd * 1.0 + sdv * 0.12 - rv * 0.1 * i)
            nw = _n(sdv - dw * (sdv @ dw))
            pts = [root, root + dw * ln * 0.5, root + dw * ln]
            f.add(Blade(pts, config.fdm_pick([0.35, 0.38, 0.12], [0.55, 0.6, 0.45]), th, nw), k=0.1)
    # tail: three overlapping flat feathers fanning slightly, resting on the mantle
    tdir0 = _n(-rv * 1.0 + UP * -0.45)
    for ang in (-10, 0, 10):
        d_ = rotz(ang) @ tdir0
        root = bc - bd * 1.25 + UP * 0.1
        nt = _n(UP - d_ * (UP @ d_))
        f.add(Blade([root, root + d_ * 0.9, root + d_ * 1.8], config.fdm_pick([0.28, 0.4, 0.2], [0.55, 0.6, 0.5]), th, nt), k=0.12)
    # feet gripping the mantle
    for sx in (-1, 1):
        top = bc - bd * 1.0 + side * sx * 0.45
        p = f.surface_point(top - UP * 3.0, UP, t_max=6.0)
        if p is None:
            continue
        nn = grad(f, p)
        f.add(Cone(top, p + nn * 0.05, rf(0.2), rf(0.2)), k=0.1)
        for ang in (-35, 0, 35):
            d = rotz(ang) @ rv
            d = _n(d - nn * (d @ nn))
            f.add(Cone(p + nn * 0.08, p + d * 0.75 + nn * 0.02, rf(0.2), rf(0.17)), k=0.1)
        d = _n(-rv - nn * (-rv @ nn))
        f.add(Cone(p + nn * 0.08, p + d * 0.5, rf(0.2), rf(0.17)), k=0.1)
    return bc, hc


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/druid.py",
#  "items": [
#   {"id": "detail:human_druid", "name": "Human Druid", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/human_druid.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "beard", "braids", "robe"],
#     "gear": ["crystal", "herb bundle", "pouch", "raven", "rope", "seedling"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["druid"],
#     "weapons": ["staff"]}}
#  ]}
# ///
