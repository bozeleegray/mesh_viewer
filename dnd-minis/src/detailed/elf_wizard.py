"""Elf Wizard (#21), Medium, 25 mm base: a slender elven wizard standing tall, a carved staff planted
beside the right foot in the right hand, the left hand held out, palm up and fingers spread, a glowing
orb floating above it on spiralling wisps of energy, the head turned to look at it.

Head: an elven face (high cheekbones, almond eyes under fine arched brows, a narrow straight nose, a
small mouth, a narrow, pointed chin), long leaf-shaped ears that sweep back out of the hair; long hair
falling from under the hat in strand groups, two groups over each shoulder down the chest and five down
the back. Hat: a wide, soft brim and a tall pointed crown that rises straight, then bends back and to
the side and droops at the tip, with soft creases on the inside of the bends, a hat band and a crescent
pin. Robe: a long robe with tubular folds that pool on the floor, a standing collar, an embroidered band
above the hem (a raised band following the folds with a running pattern of lozenges and dots between two
border lines), wide bell sleeves with turned cuffs and hanging drapes, a wide sash knotted at the left
hip with two long fringed tails. Staff: a gnarled shaft with knots (bulges with ringed scars), a carved
spiral band below the hand, five roots twisting up at the head to cradle a hexagonal crystal. Orb: a
sphere with swirling grooves, joined to the palm by three spiralling wisps. Pointed slippers peek out
under the hem. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips) refined
into a finer elven face: high cheekbones over soft hollows, a narrow pointed chin, a slim nose bridge,
finely arched brows; the long leaf ears kept (their inner fold no longer punches through). Hair: a
strand-clump scalp under the hat, locks behind the ears, and one curtain of hair from under the brim over
the nape and the back of the mantle, parted at the bottom into five rounded-pointed locks of different
lengths, with strand grooves and deeper partings; a single fine braid falls from behind the left ear over
the shoulder onto the mantle, tied off above a short tuft. The candle-drip strand tubes with blob ends are
gone. A shoulder mantle (open at the throat in a narrow V, longer at the back, a rolled, stitched hem,
drape grooves) replaces the standing collar, with the robe's rolled neckline in the V; the shoulders are no
longer ball joints. The balloon arms become bell sleeves (a sleeve cap, a bell whose underside hangs below
the forearm, diagonal drape folds, a hollow mouth with a rolled, stitched hem) with the thin wrist and hand
coming out of it. The tube robe becomes a robe with irregular folds of different widths, a bodice eased
over the chest with soft folds, gathers under the sash and a hem pooling on the floor, lifted over the
slippers; the embroidered band follows it (two raised borders, engraved lozenges and dots). Sash: shorter,
flat tails with a cut fringe (no hanging fringe tubes); a flap pouch with a toggle on the right hip and a
spell book hung on a strap at the back right. Hat: a thinner, more drooping brim with a rolled edge.
Staff: bark grooves on the upper shaft and a leather binding below the hand. Base: a cluster of three
quartz crystals on a stone and two fallen leaves. FDM leaves off the lids (kit), brows, hair and braid
grooves, mantle and sleeve stitches, bodice folds, robe gathers, band pattern, sash fringe, bark grooves
and leaf veins, makes the spell book a closed block, and thickens the brim (1.0 mm), hair, sleeve walls
and hems.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.biped import lerp
from detailed.canine import _basis, _n
from detailed.human import Diff, Inter, Plane, Union
from detailed.wizard_mentor import UP, Crystal
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Sphere

META = {"name": "Elf Wizard", "diam": 25.0, "size": "M", "height": 32.0, "color": (134, 130, 146)}
TAGS = {"category": "hero", "race": "elf", "creature_type": "humanoid", "role": "wizard", "weapons": ["staff"],
        "gear": ["orb", "crystal", "sash", "pouch", "spell book", "crystals", "leaves"], "armor": "none",
        "features": ["wizard hat", "long hair", "pointed ears", "robe", "mantle", "magic effect"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("elf_wizard", INFO)  # dnd-models/src/models/elf_wizard.rs


# used by other Python models

def face_ops(J, P):
    """Fine elven features over the naturalistic head: high cheekbones over hollow cheeks, a narrow pointed
    chin, a slim nose bridge, arched brows; and long leaf ears. Returns (face ops, ear ops)."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Sphere(P((0, -1.95, -2.08)), 0.36 * s), 0.3),  # narrow pointed chin
           ("add", Cone(P((0, -2.2, 0.25)), P((0, -2.5, -0.55)), 0.17 * s, 0.2 * s), 0.1)]  # slim, straight bridge
    for sx in (-1, 1):
        ops.append(("add", E((sx * 1.02, -1.62, -0.32), (0.5, 0.42, 0.26)), 0.22))  # high cheekbones
        ops.append(("sub", E((sx * 1.0, -2.0, -1.0), (0.3, 0.18, 0.32)), 0.25))  # soft hollow under the cheekbone
        if not config.FDM:  # finely arched brows
            br = [P((sx * x, -2.17 + 0.12 * x * x, 0.47 + 0.2 * math.sin(math.pi * min(x / 1.15, 1.0)))) for x in np.linspace(0.2, 1.15, 5)]
            for a_, b_ in zip(br[:-1], br[1:]):
                ops.append(("add", Cone(a_, b_, 0.085 * s), 0.04))
    ears = []
    for sx in (-1, 1):
        base = P((sx * 1.9, 0.2, -0.35))
        tip = P((sx * 2.95, 1.05, 0.3))
        mid = lerp(base, tip, 0.45) + J["Rh"] @ np.array([sx * 0.15, 0, 0.0]) * s
        nrm = _n(J["Rh"] @ np.array([sx * 1.0, -0.25, 0.1]))
        M = _basis(nrm, tip - base)  # columns: across, along, normal
        ears.append(("add", Ellipsoid(lerp(base, tip, 0.42), np.array([0.62 * s, 1.15 * s, config.fdm_pick(0.34, 0.5)]),
                                      np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), 0.15))
        ears.append(("add", Cone(base, mid, 0.5 * s, 0.42 * s), 0.12))
        ears.append(("add", Cone(mid, tip, 0.48 * s, rf(0.16)), 0.15))
        if not config.FDM:
            ears.append(("sub", Ellipsoid(lerp(base, mid, 0.55) + nrm * 0.36, np.array([0.28, 0.5, 0.1]) * s,
                                          np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), 0.08))  # inner fold
    return ops, ears


def hat_ops(J, P):
    """Wide soft brim, tall crown that bends back and to the side, creases, band, crescent pin."""
    s, R = J["hs"], J["Rh"]
    up = R @ np.array([0, 0, 1.0])
    base = P((0, 0.3, 1.4))
    rf = config.r_feature
    ops = []
    Rb, tb = 3.6 * s, config.fdm_pick(0.66, 1.0)  # thinner sheet, a rolled edge carries the rim
    rb = config.fdm_pick(0.34, 0.55)
    u, v = R @ np.array([1.0, 0, 0]), R @ np.array([0, 1.0, 0])

    def brim(X, Y, Z):
        dx, dy, dz = X - base[0], Y - base[1], Z - base[2]
        lu = dx * u[0] + dy * u[1] + dz * u[2]
        lv = dx * v[0] + dy * v[1] + dz * v[2]
        lz = dx * up[0] + dy * up[1] + dz * up[2]
        r = np.sqrt(lu * lu + lv * lv)
        th = np.arctan2(lu, -lv)
        rr = np.maximum(r - 1.8 * s, 0)
        droop = (0.17 + 0.07 * np.cos(2 * th) + 0.05 * np.sin(3 * th + 0.9) - 0.07 * np.cos(th)) * rr ** 1.5
        hz = -droop + 0.06 * np.sin(5 * th + 0.4) * rr
        rim = Rb * (1 + 0.03 * np.sin(4 * th + 0.5) + 0.015 * np.sin(7 * th))
        d_sheet = np.abs(lz - hz) / 1.3 - tb / 2
        d_r = r - rim
        q = 0.3 * tb
        q0, q1 = d_sheet + q, d_r + q
        d = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - q
        bead = np.sqrt((r - rim + rb * 0.9) ** 2 + ((lz - hz) / 1.2) ** 2) - rb  # rolled edge
        return np.minimum(d, bead)
    e = Rb + 2.5
    ops.append(("add", Func(brim, base - e, base + e), 0.15))
    pts, rs = [], []
    L = 11.0
    for t in np.r_[0.0, 0.3, 0.5, np.linspace(0.58, 1, 8)]:
        kink = max(t - 0.5, 0.0) / 0.5
        bend = R @ np.array([-1.8 * kink ** 1.5, 3.6 * kink ** 1.3, 0.0])
        sag = -up * 3.6 * kink ** 2.4
        pts.append(base + up * (L * t) + bend + sag)
        rs.append(max(2.15 * s * (1 - t) ** 1.05, rf(0.32)))
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05))
    ops.append(("add", Sphere(pts[-1], rf(0.36)), 0.15))
    for i, j in ((3, 0.2), (5, 0.9), (7, 0.4)):
        ax = _n(pts[i + 1] - pts[i - 1])
        M = _basis(ax, R @ np.array([0, -1.0, 0]))
        ring = []
        for a in np.linspace(-1.0, 1.0, 7):
            dirv = math.cos(a) * -M[:, 1] + math.sin(a) * M[:, 0]
            ring.append(pts[i] + ax * 0.12 * math.cos(2 * a + j) + dirv * rs[i] * 0.97)
        for a_, b_ in zip(ring[:-1], ring[1:]):
            ops.append(("sub", Cone(a_, b_, 0.11 + 0.03 * j), 0.12))
    ops.append(("add", Cone(base + up * 0.4, base + up * 1.05, rs[0] * 0.98 + 0.22, rs[0] * 0.95 + 0.22), 0.08))  # band
    # crescent pin on the band, front left
    fwd = R @ np.array([0, -1.0, 0])
    side = R @ np.array([1.0, 0, 0])
    pc = base + up * 0.72 + _n(fwd + side * 0.6) * (rs[0] + 0.3)
    nrm = _n(fwd + side * 0.6)
    M = _basis(nrm, up)
    cres = [pc + (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * 0.55 for a in np.linspace(0.6, 2 * math.pi - 0.6, 9)]
    for i in range(len(cres) - 1):
        w = 0.16 + 0.12 * math.sin(math.pi * (i + 0.5) / (len(cres) - 1))
        ops.append(("add", Cone(cres[i], cres[i + 1], rf(w)), 0.05))
    return ops, pts[-1]


def mantle(J):
    """Shoulder mantle, open at the throat in a narrow V, longer at the back (no hood: the hair falls over it)."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ np.array([0, 0, 1.0])
    fwd = Rc @ np.array([0, -1.0, 0])
    outer = Union([E((0, 0.2, 1.55), (5.2, 3.1, 2.4)), E((0, 1.3, 0.1), (4.2, 2.5, 2.85))], k=0.8 * s)
    m = Inter(outer, Plane(Pc((0, 0, 0.1)), -_n(up - fwd * 0.42)), 0.12)
    v = Cone(Pc((0, -3.6, -1.2)), Pc((0, -2.7, 2.6)), 0.15 * s, 0.75 * s)
    return Diff(m, v, 0.2 * s), Pc, up, fwd


def pouch(f, q, n, up, s):
    """Flap pouch hung on the sash at surface point q (normal n)."""
    rf = config.r_feature
    M = _basis(n, up)  # columns: side, up, out
    c = q + n * 0.55 - up * 1.3
    f.add(Ellipsoid(c, np.array([0.95, 1.1, 0.6]) * s, np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), k=0.2)
    f.add(Box(c + n * 0.35 + up * 0.45, (1.0 * s, 0.55 * s, config.fdm_pick(0.3, 0.5)), 0.25,
              np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), k=0.12)  # flap
    f.add(Cone(c + n * 0.7 - up * 0.05 - M[:, 0] * 0.35, c + n * 0.7 - up * 0.05 + M[:, 0] * 0.35, rf(0.2)), k=0.04)  # toggle
    f.add(Cone(q + n * 0.15, c + up * 0.8 + n * 0.25, config.fdm_pick(0.3, 0.45)), k=0.1)  # loop over the sash


def base_props(f, H, seed):
    """Three quartz crystals in a cluster and two fallen leaves."""
    rf = config.r_feature
    cc = np.array([6.6, 5.6, H - 0.15])
    f.add(Ellipsoid(cc + UP * 0.1, (1.5, 1.2, 0.5)), k=0.2)  # rock they grow from
    for d, ln, r in (((0.1, 0.0, 1.0), 2.4, 0.62), ((0.6, 0.35, 0.75), 1.6, 0.48), ((-0.55, -0.2, 0.8), 1.3, 0.45)):
        dd = _n(d)
        f.add(Crystal(cc + UP * 0.3 + dd * 0.25, dd, config.fdm_pick(r, max(r, 0.6)), ln * 0.75, ln, alpha=30, spin=12), k=0.03)
    for (x, y, yaw, sz) in ((5.2, -8.0, 30, 1.0), (7.4, -6.2, -50, 0.8)):
        fw = np.array([math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
        c = np.array([x, y, H + 0.05])
        lt = config.fdm_pick(0.7, 0.9)
        f.add(Ellipsoid(c + UP * (lt * 0.4), np.array([0.85 * sz, 1.7 * sz, lt / 2]), np.stack([np.cross(fw, UP), fw, UP], 1)), k=0.1)
        f.add(Cone(c - fw * 1.6 * sz + UP * 0.2, c - fw * 2.3 * sz + UP * 0.25, rf(0.15)), k=0.03)  # stalk
        if not config.FDM:
            f.sub(Cone(c - fw * 1.5 * sz + UP * lt * 0.85, c + fw * 1.5 * sz + UP * lt * 0.85, 0.06), k=0.02)  # midrib
            for t_ in (-0.8, -0.2, 0.4):
                for sg in (-1, 1):
                    q0 = c + fw * t_ * sz + UP * lt * 0.85
                    f.sub(Cone(q0, q0 + (fw * 0.45 + np.cross(fw, UP) * sg * 0.6) * sz, 0.045), k=0.02)


def measure_height(m):
    """Crown of the skull above the base top (the hat and the staff rise well above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elf_wizard.py",
#  "items": [
#   {"id": "detail:elf_wizard", "name": "Elf Wizard", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/elf_wizard.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["long hair", "magic effect", "mantle", "pointed ears", "robe", "wizard hat"],
#     "gear": ["crystal", "crystals", "leaves", "orb", "pouch", "sash", "spell book"],
#     "pose": ["standing"],
#     "race": ["elf"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}}
#  ]}
# ///
