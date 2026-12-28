"""Hunter (#49), Medium, 25 mm base: a village hunter stalking forward, left foot leading, a strung
shortbow held low in the left hand with an arrow nocked and the right hand at the string.

Deep hood with the face visible inside it (brow, eyes, short beard); a fur mantle over the shoulders
with directional fur clumps, a ragged hem and an antler-tine toggle at the throat. Leather jerkin with
laced front, stitched side seams and a split skirt; belt with a buckle and a knife in a sheath; laced
archer's bracer on the bow arm; trousers and turned-down boots. Back quiver (mouth over the right
shoulder) with crude arrows, on a strap crossing the chest. A brace of two rabbits hangs by their hind
feet from the right hip. Earth (forest floor) base with a fern.

Realism pass: a weathered face (open eyes under a heavy brow, crow's feet, nasolabial folds) with a
scar through the left eyebrow and a combed, grooved beard; a pheasant tail feather tucked into the
left side of the hood. Shins cross-gartered over the trousers above the boots, three horn toggles on
each boot shaft, a sewn leather patch on the forward knee, a cut-leather fringe round the hem of the
split skirt, a centre-back seam and yoke stitching on the jerkin. On the belt: an ox-horn hunting
horn with brass bands, mouthpiece and carrying cord (left rear), a fox tail hanging at the back, and
a flap pouch with a toggle (right rear). Base: a line of cloven deer slots pressed into the earth, a
fallen forked twig and a mossy stone.

Conventions: millimetres, Z up, the hunter faces -Y, x > 0 is its left side.
"""
import math
import numpy as np

from detailkit import rustmodel
from detailkit import config
from detailkit.sdf import Box, Cone, Sphere
from detailed.canine import _basis, _n
from detailed.human import add_strap, sleeve_folds, surface_ring

META = {"name": "Hunter", "diam": 25.0, "size": "M", "height": 31.0, "color": (146, 132, 108)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "hunter",
        "weapons": ["shortbow", "knife"], "gear": ["quiver", "arrows", "rabbits", "bracer", "hunting horn", "pouch", "fox tail"],
        "armor": "leather", "features": ["hood", "beard", "fur", "boots", "feather", "scar", "fringe"], "pose": "stalking"}
INFO = {}

# used by other figures


def jerkin_details(f, J):
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    wc = J["pelvis"] + Rp @ (np.array([0, 0, 1.35]) * s)
    belt = surface_ring(f, wc, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4 * s, n=40, out=0.12)
    add_strap(f, belt, wc, 0.8 * s, config.fdm_min(0.4 * s, 1.0), k=0.1)
    fp = Rp @ np.array([0, -1.0, 0])
    upp = Rp @ np.array([0, 0, 1.0])
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        Mb = _basis(fp, upp)[:, [0, 2, 1]]
        f.add(Box(front + fp * 0.25 * s, np.array([0.55 * s, config.fdm_min(0.22 * s, 0.5), 0.5 * s]), 0.12 * s, Mb), k=0.08)
        f.sub(Box(front + fp * 0.45 * s, np.array([0.32, 0.2, 0.28]) * s, 0.06 * s, Mb), k=0.04)
    # knife in a sheath on the left hip, angled forward
    a = math.radians(70)
    d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
    q = f.surface_point(wc - upp * 0.3 * s, d, t_max=8.0)
    if q is not None:
        ax = _n(-upp + fp * 0.35)
        c = q + d * 0.45 * s
        f.add(Box(c + ax * 1.2 * s, np.array([0.42 * s, config.fdm_min(0.3 * s, 0.55), 1.45 * s]), 0.2 * s, _basis(ax, d)[:, [0, 1, 2]]), k=0.08)
        f.add(Cone(c - ax * 0.3 * s, c - ax * 1.6 * s, config.r_haft(0.3 * s)), k=0.05)  # handle
        f.add(Sphere(c - ax * 1.7 * s, config.r_feature(0.36 * s)), k=0.04)
        f.add(Cone(c - ax * 0.2 * s - fp * 0.0, c - ax * 0.35 * s, 0.52 * s), k=0.04)  # guard collar
    # laced front
    pts = []
    for z in (-2.2, -1.4, -0.6, 0.2):
        q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0, z]) * s), fwd_c, t_max=6.0)
        if q is not None:
            pts.append(q)
    for a_, b_ in zip(pts[:-1], pts[1:]):
        sd = Rc @ np.array([0.36, 0, 0]) * s
        f.add(Cone(a_ - sd, b_ + sd, config.r_feature(0.13 * s)), k=0.04)
        f.add(Cone(a_ + sd, b_ - sd, config.r_feature(0.13 * s)), k=0.04)
    for sx in (-1, 1):  # front edges of the jerkin
        pts = []
        for z in np.linspace(-3.4, 1.2, 8):
            q = f.surface_point(J["chest"] + Rc @ (np.array([sx * 0.7 * (1 - 0.1 * z), 0, z]) * s), fwd_c, t_max=6.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            f.add(Cone(a_, b_, config.r_feature(0.16 * s)), k=0.1)
    for sx in (-1, 1):  # stitched side seams
        for z in np.linspace(-2.4, 1.0, 8):
            q = f.surface_point(J["chest"] + Rc @ (np.array([0, 0.2, z]) * s), Rc @ np.array([sx, 0.15, 0]), t_max=6.0)
            if q is not None:
                f.sub(Sphere(q, 0.1 * s), k=0.03)
    for sx in (-1, 1):
        sleeve_folds(f, J[("elbow", sx)], J[("sh", sx)], 0.98 * s, n=2, s=s, side=J[("wrist", sx)] - J[("elbow", sx)])
        sleeve_folds(f, J[("knee", sx)], J[("hip", sx)], 1.2 * s, n=2, s=s, side=J[("ankle", sx)] - J[("knee", sx)])
    # archer's bracer on the bow (left) forearm, laced on the inside; a plain cuff on the right
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        a_, b_ = wr + (el - wr) * 0.06, wr + (el - wr) * (0.7 if sx == 1 else 0.3)
        f.add(Cone(a_, b_, 0.88 * s, 1.0 * s), k=0.06)
        u, v, _w = (_basis(b_ - a_, (0, 0, 1))[:, i] for i in range(3))
        if sx == 1:
            for t in np.linspace(0.15, 0.85, 5):
                c0 = a_ + (b_ - a_) * t
                f.add(Cone(c0 - v * 0.95 * s - u * 0.3 * s, c0 - v * 0.95 * s + u * 0.3 * s, config.r_feature(0.1 * s)), k=0.03)
        for t in (0.02, 0.98):
            f.add(Cone(a_ + (b_ - a_) * (t - 0.02), a_ + (b_ - a_) * (t + 0.02), (0.94 + 0.12 * t) * s), k=0.04)


def build():
    return rustmodel.build("hunter", INFO)  # dnd-models/src/models/hunter.rs


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hunter.py",
#  "items": [
#   {"id": "detail:hunter", "name": "Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/hunter.jpg", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "feather", "fringe", "fur", "hood", "scar"],
#     "gear": ["arrows", "bracer", "fox tail", "hunting horn", "pouch", "quiver", "rabbits"],
#     "pose": ["stalking"],
#     "race": ["human"],
#     "role": ["hunter"],
#     "weapons": ["knife", "shortbow"]}}
#  ]}
# ///
