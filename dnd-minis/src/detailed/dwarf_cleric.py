"""Dwarf Cleric (#22), Medium, 25 mm base: a stout battle-priest in a broad stance, a flanged mace raised upright
beside the right shoulder, a heater shield with a hammer-and-anvil emblem held forward on the left forearm.

Head: a rounded riveted iron helm (brow band with rivets, no nasal bar) with a short curved horn on each
side (ridged, with a metal collar at the root) and a cheek guard hinged at the brow band beside each cheek,
so the whole face stays open. Face: a heavy brow ridge, deep-set eyes under bushy eyebrows, a big bulbous
nose, broad cheekbones; thick drooping moustache with hair grooves over a full beard (strand grooves down
the front) that parts into two braids running down the chest to the belt, each bound with a two-band metal
ring at two heights. Body: a mail hauberk (ring relief on the skirt and the upper sleeves) to the knee under
a plate breastplate with a raised central ridge and a holy symbol (a hammer in relief on a disc, hung on a
chain of small links round the neck); plate pauldrons of a dome and three lames, each with a rolled edge;
gauntlets with flared cuffs and lames over the back of the hand; a wide belt with a large buckle; heavy
boots with a reinforced toe cap and an instep strap.
Mace: a flanged mace (a wrapped haft, a pommel, a head of six radial flanges on a collared core and a top
spike). Shield: a heater shield, slightly bowed, with a rolled rim and a raised emblem of an anvil and a
hammer, held against the forearm. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostrils, lips, human ears)
with dwarven character: a broad, fleshy nose, a heavy brow and bushy strand-drawn brows. The noisy beard
becomes a flowing mass over the cheeks and jaw with strand grooves, a combed texture and a forked point,
under a parted, drooping moustache; two three-strand plaits run out to either side of the chest down to the
belt, each bound by a pair of metal rings. The blocky breastplate panels give way to a domed, barrel-chested
cuirass (front and back plates, a plackart over the belly, a rolled neck edge) with mail over the shoulders,
and a cleric's tabard hangs over it front and back from the neck to below the belt (raised cloth edges
widening to the hem, a hem bead, slanting drape folds, an anvil embroidered on the front skirt). The holy
symbol is now a domed medallion with a rolled rim, a hammer above an anvil in high relief and a bail, on a
chain of alternating links round the neck, hung below the beard between the plaits. Helm: four riveted
spangenhelm ridges and a finial boss on the skull, a nasal bar with a flared tip, thicker horns tapering to a
point. Plate greaves (rolled edges, a front ridge) and poleyns with fan wings over the knees above the heavy
boots. The mace leans further out from the horn: collars at the pommel and both ends of the head, six
bevelled flanges and a top spike. Base: a closed prayer book (boards, page block, clasp, a cross on the
cover) behind his right heel. FDM leaves off the beard and moustache grooves and texture, the brow line, the
helm-ridge rivets, the tabard folds and the book's page lines and cover cross, turns the chain into a 1 mm
cord and thickens the nasal bar, the tabard, the medallion relief and the flanges.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.biped import lerp, tube
from detailed.blacksmith import plait
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.goblin import texture
from detailed.human import surface_ring
from detailed.tailor import ridge_line
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere

META = {"name": "Dwarf Cleric", "diam": 25.0, "size": "M", "height": 23.0, "color": (138, 130, 120)}
TAGS = {"category": "hero", "race": "dwarf", "creature_type": "humanoid", "role": "cleric", "weapons": ["mace"],
        "gear": ["heater shield", "holy symbol", "chain", "belt", "tabard", "prayer book"], "armor": "mixed",
        "features": ["helm", "horns", "nasal", "moustache", "beard", "braids", "boots", "greaves"], "pose": "broad stance"}
INFO = {}


def build():
    return rustmodel.build("dwarf_cleric", INFO)  # dnd-models/src/models/dwarf_cleric.rs


# used by other figures
def face_features(f, J, P):
    """Dwarven features on the naturalistic head: broad fleshy nose, heavy brow, strand-drawn brows, cheeks."""
    hs, Rh = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    f.add(Cone(P((0, -2.2, 0.15)), P((0, -2.62, -0.7)), 0.24 * hs, 0.33 * hs), k=0.12)  # broad nose bridge
    f.add(Sphere(P((0, -2.66, -0.8)), 0.36 * hs), k=0.12)  # fleshy tip
    f.add(E((0, -1.98, 0.47), (1.32, 0.36, 0.28)), k=0.22)  # heavy brow
    for sx in (-1, 1):
        f.add(E((sx * 0.36, -2.42, -0.9), (0.26, 0.25, 0.2)), k=0.08)  # nostril wings
        f.add(E((sx * 1.05, -1.72, -0.62), (0.45, 0.38, 0.34)), k=0.3)  # cheeks
        for j in range(6):  # bushy brows: fine strands swept up and out
            x0 = 0.2 + 0.17 * j
            b0 = P((sx * x0, -2.24 + 0.04 * j, 0.42 + 0.02 * j))
            b1 = P((sx * (x0 + 0.4), -2.18 + 0.07 * j, 0.6 + 0.05 * j))
            f.add(Cone(b0, b1, rf(0.12 * hs), rf(0.08 * hs)), k=0.04)
    if not config.FDM:
        for sx in (-1, 1):  # a single line of concentration between the brows
            f.sub(Cone(P((sx * 0.12, -2.42, 0.36)), P((sx * 0.05, -2.42, 0.7)), 0.045 * hs), k=0.03)


def beard_and_plaits(f, J, P, z_end, spread, seed):
    """Flowing beard over the cheeks and jaw (strand grooves, combed texture), a parted drooping moustache, and
    two three-strand plaits from the beard's point down the chest to z_end, `spread` (mm) either side."""
    hs, Rh, Rc, s = J["hs"], J["Rh"], J["Rc"], J["s"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    fwd_c = Rc @ np.array([0, -1.0, 0])
    f.add(E((0, -1.55, -1.95), (1.75, 0.98, 1.05)), k=0.4)
    f.add(E((0, -1.8, -2.9), (1.5, 0.88, 1.2)), k=0.45)  # flowing down under the chin
    f.add(E((0, -1.8, -3.8), (1.15, 0.7, 0.9)), k=0.4)
    for sx in (-1, 1):
        f.add(E((sx * 1.32, -1.05, -1.35), (0.56, 0.82, 1.08)), k=0.35)  # over the cheeks, joining the sideburns
        f.add(E((sx * 1.62, -0.2, -0.6), (0.36, 0.56, 0.86)), k=0.3)  # sideburn
    for sx in (-1, 1):  # moustache drooping round the mouth into the beard
        a0, a1, a2 = P((sx * 0.08, -2.64, -1.2)), P((sx * 0.78, -2.5, -1.45)), P((sx * 1.05, -2.32, -2.25))
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), k=0.1)
        f.add(Cone(a1, a2, 0.27 * hs, rf(0.15 * hs)), k=0.08)
        if not config.FDM:
            for off in (-0.08, 0.1):
                f.sub(Cone(lerp(a0, a1, 0.2) + Rh @ np.array([0, -0.22, off]) * hs,
                           a2 + Rh @ np.array([0, -0.15, off]) * hs, 0.045 * hs), k=0.02)
    if not config.FDM:
        f.sub(Cone(P((0, -2.9, -1.05)), P((0, -2.88, -1.35)), 0.05 * hs), k=0.02)  # parting under the nose
        f.sub(Cone(P((0, -2.5, -3.5)), P((0, -2.35, -4.5)), 0.07 * hs), k=0.04)  # fork of the beard point
        rng = np.random.default_rng(seed + 11)
        for x in np.linspace(-1.8, 1.8, 19):  # strand grooves combed down the beard
            pts = []
            z0 = -1.55 if abs(x) < 0.65 else -0.9 - 0.35 * (1.8 - abs(x))
            for z in np.linspace(z0, -4.5, 10):
                xx = x * (1.0 - 0.45 * (z0 - z) / 3.2) + rng.uniform(-0.04, 0.04)
                q = f.surface_point(P((xx, -0.6, z)), Rh @ _n(np.array([xx * 0.35, -1.0, 0])), t_max=5.0)
                if q is not None:
                    pts.append(q)
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 0.9:
                    f.sub(Cone(a_, b_, 0.06), k=0.03)
        C = J["head"]

        def where(X):
            ql = (X - C) @ Rh / hs
            return (ql[:, 1] < -0.3) & (ql[:, 2] < -1.7) & (ql[:, 2] > -4.7) & (np.abs(ql[:, 0]) < 1.8 + 0.2 * (ql[:, 2] + 1.7))
        texture(f, where, 0.05, 0.12, seed + 6, stretch=(1.4, 1.4, 0.4), band=0.25)
    rb = config.fdm_pick(0.68, 0.8)
    fwd_h = _n(fwd_c * np.array([1, 1, 0]))
    side_h = _n(np.cross((0, 0, 1.0), fwd_h)) * -1.0  # +x side of the figure
    ends = []
    for sx in (-1, 1):
        start = np.array(P((sx * 0.85, -1.85, -3.3)))
        pts = [start]
        for t_ in np.linspace(0.25, 1.0, 5):
            z = start[2] + (z_end - start[2]) * t_
            o = np.array([J["chest"][0], J["chest"][1], z]) + side_h * sx * (0.9 + (spread - 0.9) * min(1.0, t_ * 1.6))
            q = f.surface_point(o, fwd_h, t_max=8.0)
            if q is not None and q[2] < pts[-1][2] - 0.05:
                pts.append(q + fwd_h * (rb * 0.6))
        plait(f, pts, rb, fwd_h, seed + sx)
        for z_band in (0.3, 0.8):  # two-band metal rings
            q = lerp(pts[0], pts[-1], z_band)
            ax = _n(pts[-1] - pts[0])
            for o_ in (-0.18, 0.18):
                f.add(Torus(q + ax * o_, ax, rb * 0.62, config.fdm_pick(0.18, 0.42)), k=0.04)
        f.add(Sphere(pts[-1] - _n(pts[-1] - pts[-2]) * 0.0 + np.array([0, 0, -0.25]), rb * 0.55), k=0.15)  # tuft
        ends.append(pts[-1])
    return ends


def cuirass(f, J):
    """Barrel-chested cuirass (front and back plates): a smooth shell over the chest, a sculpted plackart
    over the belly, a raised medial ridge, a rolled neck edge. Returns the neck-edge Z."""
    s, Rc = J["s"], J["Rc"]
    rf = config.r_feature
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    shell = Ellipsoid(Pc((0, 0.05, 0.05)), np.array([3.75, 3.0, 2.75]) * s, Rc)
    f.add(Ellipsoid(Pc((0, 0.45, 2.0)), np.array([2.7, 1.7, 1.1]) * s, Rc), k=0.8)  # trapezius: shoulders slope from the neck
    f.add(shell, k=0.5)  # domed over the top so the shoulders round into the neck
    f.add(Ellipsoid(Pc((0, -0.45, -1.9)), np.array([3.45, 2.55, 1.7]) * s, Rc), k=0.6)  # plackart over the belly
    ring = surface_ring(f, Pc((0, 0, 2.05)), up_c, Rc @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.05, t_max=8.0)
    if len(ring) > 6:
        tube(f, ring + [ring[0]], rf(0.26), k=0.06)  # rolled neck edge
    return float(Pc((0, 0, 2.35))[2])


def greaves(f, J, sx, s):
    """Plate greave over the shin (a shell grown round the leg with a raised front ridge and a rolled top) and
    a poleyn with a fan wing over the knee."""
    rf = config.r_feature
    kn, an = J[("knee", sx)], J[("ankle", sx)]
    ax = _n(kn - an)
    fd = J[("toe", sx)]
    fd = _n(np.array([fd[0], fd[1], 0.0]))
    fd = _n(fd - ax * (fd @ ax))
    L = float(np.linalg.norm(kn - an))
    def rad_at(t):
        c = an + ax * L * t
        q = f.surface_point(c, fd, t_max=4.0)
        return 0.9 * s if q is None else float(np.linalg.norm(q - c))
    r0, r1 = rad_at(0.35), rad_at(0.8)
    a, b = an + ax * L * 0.3, an + ax * L * 0.9
    tg = config.fdm_pick(0.35, 0.5)
    f.add(Cone(a, b, r0 + tg, r1 + tg), k=0.25)
    f.add(Torus(b - ax * 0.05, ax, r1 + tg - 0.05, rf(0.16)), k=0.05)  # rolled top edge
    f.add(Torus(a + ax * 0.05, ax, r0 + tg - 0.05, rf(0.16)), k=0.05)
    pts = []
    for t in np.linspace(0.32, 0.88, 7):
        q = f.surface_point(an + ax * L * t, fd, t_max=4.0)
        if q is not None:
            pts.append(q)
    if len(pts) > 2:
        ridge_line(f, pts, rf(0.18), k=0.05)
    pc = kn + fd * 0.85 * s
    Mk = _basis(fd, ax)
    f.add(Ellipsoid(pc, np.array([0.95, 1.0, 0.62]) * s, Mk), k=0.15)  # poleyn cop
    side = _n(np.cross(ax, fd)) * -sx
    f.add(Ellipsoid(pc + side * 0.75 * s - fd * 0.25 * s, np.array([0.7, 0.75, 0.3]) * s, _basis(_n(fd + side), ax)), k=0.12)  # fan wing


def prayer_book(f, c, ang, H):
    """Closed prayer book lying on the flagstones: boards, a page block, a strap and a clasp."""
    M = _basis((0, 0, 1.0), (math.cos(ang), math.sin(ang), 0.0))  # columns: side, fwd, up
    a, b, u = M[:, 0], M[:, 1], M[:, 2]
    c = np.array([c[0], c[1], H])
    tb = config.fdm_pick(0.28, 0.45)
    hp = config.fdm_pick(0.42, 0.5)
    f.add(Box(c + u * (tb / 2), (1.55, 1.12, tb / 2), 0.08, M), k=0.08)  # lower board
    f.add(Box(c + u * (tb + hp / 2) + a * 0.02, (1.45, 1.02, hp / 2), 0.04, M), k=0.02)  # page block
    f.add(Box(c + u * (1.5 * tb + hp), (1.55, 1.12, tb / 2), 0.08, M), k=0.04)  # upper board
    f.add(Cone(c - a * 1.55 - b * 1.12 + u * (tb + hp / 2), c - a * 1.55 + b * 1.12 + u * (tb + hp / 2), tb + hp / 2), k=0.06)  # rounded spine
    if not config.FDM:
        for z in np.linspace(tb + 0.1, tb + hp - 0.1, 3):  # page lines on the fore-edge
            f.sub(Box(c + a * 1.47 + u * z, (0.06, 0.95, 0.025), 0.01, M), k=0.0)
    f.add(Box(c + a * 1.35 + u * (tb + hp / 2), (0.32, 0.3, tb + hp / 2 + 0.06), 0.06, M), k=0.03)  # clasp
    if not config.FDM:
        f.add(Box(c + u * (2 * tb + hp) - a * 0.2, (0.5, 0.5, 0.06), 0.03, M), k=0.03)  # cross on the cover
        f.add(Box(c + u * (2 * tb + hp) - a * 0.2, (0.16, 0.85, 0.06), 0.03, M), k=0.03)


def measure_height(m):
    """Crown of the skull above the base top (the horns and the mace rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dwarf_cleric.py",
#  "items": [
#   {"id": "detail:dwarf_cleric", "name": "Dwarf Cleric", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/dwarf_cleric.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "braids", "greaves", "helm", "horns", "moustache", "nasal"],
#     "gear": ["belt", "chain", "heater shield", "holy symbol", "prayer book", "tabard"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["cleric"],
#     "weapons": ["mace"]}}
#  ]}
# ///
