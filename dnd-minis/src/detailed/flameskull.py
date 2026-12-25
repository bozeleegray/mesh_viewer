"""Flameskull, Tiny (on a 25 mm base): the burning skull of a dead wizard hovering over the flagstones
of its crypt, jaw dropped in a cackle, a pinpoint of light burning deep in each orbit, wreathed in a
mane of flame that streams up and back off the cranium. Beneath it a twisting column of fire pours
down from the base of the skull to a burning pool on the floor and holds it aloft, with two smaller
licks spiralling round the column. Around it lies what is left of its study: a broken tomb slab, an
open spellbook with fanned pages, two half-melted candle stubs with wax runs and a scatter of bones.

Skull: the anatomical skull from the undead kit (`undead.skull_ops`) at scale 1.25, tilted back and
turned toward its left; a few cracks across the cranium and a chipped brow. Flames: tapering,
flickering Bezier tongues (`hell_hound.flame_tongue`) rooted over the cranium, temples and the back
of the jaw, longest over the crown and swept back by the skull's motion.

Detail pass: square-edged tooth crowns over the kit's rounded teeth; long licks rising and sweeping
back off the back of the cap; the column braided from three thick strands with thin flicker ridges
between them; a fan of pages lifting off the open spellbook; teardrop flames on the candle wicks; the
tilted slab wedged on rubble so it is no bare overhang.

Base (flagstone): the crypt floor.

The Flameskull has no SRD stat block, so the base carries the name only.

Conventions: millimetres, Z up, the skull faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n
from detailed.hell_hound import flame_tongue
from detailed.parts import bezier_tube_ops, bone_ops
from detailed.undead import skull_ops

META = {"name": "Flameskull", "diam": 25.0, "size": "S", "height": 20.0, "color": (196, 184, 160)}
TAGS = {"category": "monster", "race": "flameskull", "creature_type": "undead", "role": "spellcaster",
        "weapons": ["fire ray"], "gear": ["spellbook", "candles", "bones", "tomb slab"], "armor": "none",
        "features": ["skull", "flames", "glowing eyes", "open jaw", "floating"],
        "pose": "hovering on a column of fire, cackling"}
HEAD_TOP = None


def lick(ops, p0, d0, length, r0, rng, curl=(0, 1.0, 0.3), fork=True, n=9):
    """A licking flame: a thick root sweeping into an S-curve and tapering fast to a sharp tip, with
    an optional side fork splitting off two-thirds of the way up."""
    p0 = np.asarray(p0, float)
    d0 = _n(d0)
    cu = _n(curl)
    cr = np.cross(d0, cu)
    side = _n(cr) if np.linalg.norm(cr) > 1e-3 else np.array([1.0, 0, 0])
    wob = rng.uniform(0.15, 0.35) * (1 if rng.uniform() < 0.5 else -1)
    ctrl = [p0, p0 + d0 * length * 0.35 + side * wob * length * 0.5,
            p0 + _n(d0 * 0.6 + cu * 0.4) * length * 0.7 - side * wob * length * 0.3,
            p0 + _n(d0 * 0.35 + cu * 0.65) * length]
    ts = np.linspace(0, 1, n)
    pts = [(1 - t) ** 3 * ctrl[0] + 3 * (1 - t) ** 2 * t * ctrl[1] + 3 * (1 - t) * t * t * ctrl[2] + t ** 3 * ctrl[3]
           for t in ts]
    tip = config.r_feature(0.14)
    rs = [max(tip, r0 * (1 - t) ** 1.4 + tip * t) for t in ts]
    for i in range(n - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12 if i else 0.35))
    if fork and length > 2.2:
        j = int(n * 0.55)
        fd = _n((pts[j + 1] - pts[j]) + side * (0.9 if wob < 0 else -0.9))
        lick(ops, pts[j], fd, length * 0.4, rs[j] * 0.9, rng, curl=curl, fork=False, n=6)


def build(seed=909):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.25
    sc = np.array([0.3, -0.6, H + 12.2])  # cranium centre
    sR = rot_matrix(-16.0, 0.0, 14.0)  # chin up, turned to its left
    P = lambda q: sc + s * (sR @ np.asarray(q, float))  # noqa: E731
    ops, sinfo = skull_ops(sc, sR, s=s, jaw_open=24.0)
    f = field_from_ops(ops, h, pad=3.5)
    # cracks across the cranium and a chipped brow
    for a, b, c in (((0.4, -1.2, 1.9), (0.9, 0.2, 2.1), (1.5, 1.0, 1.4)),
                    ((-0.6, 0.6, 2.0), (-1.3, 1.2, 1.4), (-1.8, 1.0, 0.6))):
        pa, pb, pc = P(a), P(b), P(c)
        f.sub(Cone(pa, pb, 0.11), k=0.03)
        f.sub(Cone(pb, pc, 0.11), k=0.03)
    f.sub(Sphere(P((1.2, -2.2, 0.15)), 0.32), k=0.08)
    # crisp teeth: square-edged crowns over the kit's rounded ones, each turned to the line of the arch,
    # so the cackling jaw reads sharp at this scale
    hinge = np.array([0.0, -0.05, -1.2])
    ja = math.radians(24.0)
    Rj = np.array([[1, 0, 0], [0, math.cos(ja), -math.sin(ja)], [0, math.sin(ja), math.cos(ja)]])
    J = lambda q: hinge + Rj @ (np.asarray(q, float) - hinge)  # noqa: E731
    for i in range(8):
        a = math.radians(-60 + i * (120 / 7))
        q = np.array([0.92 * math.sin(a), -1.62 - 0.88 * math.cos(a), -2.12])
        f.add(Box(P(q), np.array([0.17, 0.13, config.fdm_pick(0.26, 0.3)]) * s, 0.03, sR @ rot_matrix(0, 0, -math.degrees(a))), k=0.02)
        a = math.radians(-58 + i * (116 / 7))
        q = J((0.82 * math.sin(a), -1.55 - 0.8 * math.cos(a), -2.16))
        f.add(Box(P(q), np.array([0.16, 0.12, config.fdm_pick(0.24, 0.28)]) * s, 0.03, sR @ Rj @ rot_matrix(0, 0, -math.degrees(a))), k=0.02)
    # pinpoints of light deep in the orbits
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.8, -1.45, -0.38)), P((sx * 0.82, -1.78, -0.38)), rf(0.3), rf(0.24)), k=0.08)  # rooted in the orbit
    # ---- flames: a cap of fire hugging the back and crown, with licks streaming up and back off it
    fops = []
    back = sR @ _n((0, 1.0, 0.35))
    fops.append(("add", Ellipsoid(P((0, 0.9, 0.5)), np.array([2.05, 2.0, 2.0]) * s, sR), 0.0))
    for i in range(16):
        th = rng.uniform(-1.3, 1.3)  # around the cranium, side to side
        ph = rng.uniform(0.0, 1.2)  # front-to-back over the top
        q = np.array([2.0 * math.sin(th), -0.8 + 2.4 * ph, 2.1 * math.cos(th) * (1.0 - 0.2 * ph)])
        root = P(q * 0.92)
        nrm = _n(sR @ q)
        up = _n(nrm * 0.5 + np.array([0, 0, 1.0]) * 0.8 + back * 0.3)
        ln = (2.6 + 3.0 * math.cos(th) * (0.5 + 0.5 * ph)) * rng.uniform(0.7, 1.1)
        lick(fops, root, up, ln, rf(0.95), rng, curl=back + np.array([0, 0, 0.5]))
    cap_c = P((0, 0.9, 0.5))
    for i in range(14):  # licks covering the back of the cap, streaming up and back
        a = rng.uniform(-1.3, 1.3)
        b = rng.uniform(-0.9, 0.5)
        q = np.array([math.sin(a) * math.cos(b), math.cos(a) * math.cos(b), math.sin(b)])  # local, toward +Y
        dn = _n(sR @ q)
        root = cap_c + dn * 1.9 * s
        # long licks swept hard back off the back of the cap, so the back view reads as fire
        lick(fops, root, _n(dn * 0.4 + back * 0.3 + np.array([0, 0, 1.0])), rng.uniform(3.6, 5.4), rf(0.9), rng,
             curl=back * 0.9 + np.array([0, 0, 0.7]))
    for sx in (-1, 1):  # licks off the temples and the back of the jaw
        for q in ((sx * 1.95, 0.0, -0.4), (sx * 1.6, 0.8, -1.5)):
            lick(fops, P(q), _n(sR @ np.array([sx * 0.8, 0.6, 0.6])), rng.uniform(1.8, 2.6), rf(0.7), rng,
                 curl=back + np.array([0, 0, 0.7]))
    # ---- the column of fire holding it up, from under the skull to a burning pool on the floor
    top = P((0, 0.6, -1.6))
    bot = np.array([0.6, 1.4, H + 0.3])
    mid = 0.5 * (top + bot) + np.array([-0.9, 0.6, 0.0])
    fops += bezier_tube_ops(top, mid, bot + np.array([0, 0, 1.0]), 0.95, 1.6, n=12, k=0.5)
    fops.append(("add", Ellipsoid(bot + np.array([0, 0, 0.35]), (3.0, 2.6, 0.7)), 0.7))  # pool of fire
    for i in range(3):  # three braided strands twisting round the column, giving it a twisted profile
        a0 = 2 * math.pi * i / 3
        pts = []
        for u in np.linspace(0.02, 0.95, 26):
            c = (1 - u) ** 2 * top + 2 * (1 - u) * u * mid + u * u * (bot + np.array([0, 0, 1.0]))
            tg = _n(2 * (1 - u) * (mid - top) + 2 * u * (bot + np.array([0, 0, 1.0]) - mid))
            uu, vv, _w = frame(tg)
            a = a0 + 4.4 * u
            pts.append(c + (math.cos(a) * uu + math.sin(a) * vv) * (0.85 + 0.5 * u))
        for j, (q0, q1) in enumerate(zip(pts[:-1], pts[1:])):
            r_ = 0.62 + 0.3 * j / len(pts)
            fops.append(("add", Cone(q0, q1, r_, r_ + 0.3 / len(pts)), 0.35))
    for i in range(5):  # flicker ridges: thin flames running up the column between the strands
        a0 = 2 * math.pi * i / 5 + 0.3
        pts = []
        for u in np.linspace(0.25, 0.85, 12):
            c = (1 - u) ** 2 * top + 2 * (1 - u) * u * mid + u * u * (bot + np.array([0, 0, 1.0]))
            tg = _n(2 * (1 - u) * (mid - top) + 2 * u * (bot + np.array([0, 0, 1.0]) - mid))
            uu, vv, _w = frame(tg)
            a = a0 - 1.2 * u + 0.25 * math.sin(9 * u + i)
            pts.append(c + (math.cos(a) * uu + math.sin(a) * vv) * (1.05 + 0.45 * u))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            fops.append(("add", Cone(q0, q1, rf(0.34)), 0.25))
    for u in (0.3, 0.45, 0.6, 0.75):  # tongues peeling up off the column
        c = (1 - u) ** 2 * top + 2 * (1 - u) * u * mid + u * u * (bot + np.array([0, 0, 1.0]))
        a = rng.uniform(0, 2 * math.pi)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        lick(fops, c + d * 1.1, d * 0.6 + np.array([0, 0, 1.0]), rng.uniform(1.6, 2.4), rf(0.6), rng,
             curl=(d[0] * 0.5, d[1] * 0.5, 1.0), fork=False)
    for k in range(7):  # tongues licking up off the pool
        a = 2 * math.pi * k / 7 + rng.uniform(-0.2, 0.2)
        q0 = bot + np.array([math.cos(a) * 2.2, math.sin(a) * 1.8, 0.4])
        lick(fops, q0, (math.cos(a) * 0.3, math.sin(a) * 0.3, 1.0), rng.uniform(1.6, 2.6), rf(0.7), rng,
             curl=(math.cos(a) * 0.4, math.sin(a) * 0.4, 1.0), fork=False)
    fire = field_from_ops(fops, h, pad=0.8)
    for fl in (f, fire):
        X, Y, Z = fl.grid()
        fl.d = np.maximum(fl.d, (H - 0.6) - np.broadcast_to(Z, fl.d.shape)).astype(np.float32)
        fl.d = np.maximum(fl.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(sc + np.array([0, 0, 0.0]), (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold() + fire.to_manifold()
    # ---- crypt floor dressing
    gops = []
    # broken tomb slab: two pieces, one tilted up on the other's edge
    gops.append(("add", Box((-6.0, 4.6, H + 0.35), (3.0, 2.2, 0.5), 0.15, rot_matrix(0, 0, 18)), 0.0))
    gops.append(("add", Box((-5.4, 7.6, H + 1.0), (2.2, 1.1, 0.45), 0.15, rot_matrix(-22, 0, 14)), 0.0))
    for x, y in ((-6.6, 8.0), (-4.0, 8.6)):  # rubble wedged under the raised edge, so the slab is not a bare overhang
        gops.append(("add", Ellipsoid((x, y, H + 0.45), (0.9, 0.7, 0.75), rot_matrix(0, 0, 30)), 0.25))
    gops.append(("sub", Cone((-8.6, 3.8, H + 0.85), (-4.0, 5.4, H + 0.85), 0.14), 0.03))  # carved border line
    gops.append(("sub", Cone((-8.0, 5.6, H + 0.85), (-3.4, 7.1, H + 0.85), 0.14), 0.03))
    # open spellbook in front of the skull: two covers in a shallow V, a thick page block on each, ruled
    bc = np.array([4.4, -6.4, H + 0.15])
    bR = rot_matrix(0, 0, -24)
    for sx in (-1, 1):
        cR = bR @ rot_matrix(0, sx * 7, 0)
        gops.append(("add", Box(bc + bR @ np.array([sx * 1.75, 0, 0.35]), (1.75, 2.3, 0.22), 0.1, cR), 0.0))  # cover
        gops.append(("add", Box(bc + bR @ np.array([sx * 1.6, 0, 0.8]), (1.5, 2.05, 0.35), 0.25, cR), 0.15))  # pages
        for j in range(4):  # text lines
            y = -1.3 + 0.85 * j
            gops.append(("sub", Box(bc + bR @ np.array([sx * 1.7, y, 1.15 + sx * 0.0]), (1.0, 0.07, 0.12), 0.0, cR), 0.02))
    gops.append(("add", Cone(bc + bR @ np.array([0, -2.3, 0.45]), bc + bR @ np.array([0, 2.3, 0.45]), 0.38), 0.05))  # spine
    for j, ang in enumerate((28, 52, 76)):  # a fan of pages lifting off the right-hand block, turning in the heat
        pR = bR @ rot_matrix(0, -ang, 0)
        gops.append(("add", Box(bc + bR @ np.array([0.15, 0, 1.15]) + pR @ np.array([1.35, 0, 0]),
                                (1.3, 1.95 - 0.1 * j, config.fdm_pick(0.3, 0.52)), 0.14, pR), 0.06))
    # candle stubs with wax runs and a puddle
    for cx, cy, ht in ((-7.8, -3.6, 2.4), (7.6, 2.4, 1.6)):
        c0 = np.array([cx, cy, H])
        gops.append(("add", Ellipsoid(c0 + np.array([0, 0, 0.1]), (1.3, 1.1, 0.3)), 0.2))  # wax puddle
        gops.append(("add", Cone(c0, c0 + np.array([0, 0, ht]), 0.7, 0.62), 0.2))
        for a in (0.4, 2.3, 4.4):
            gops += bezier_tube_ops(c0 + np.array([0.62 * math.cos(a), 0.62 * math.sin(a), ht - 0.1]),
                                    c0 + np.array([0.75 * math.cos(a), 0.75 * math.sin(a), ht * 0.6]),
                                    c0 + np.array([0.85 * math.cos(a), 0.85 * math.sin(a), 0.3]),
                                    rf(0.24), rf(0.32), n=5, k=0.12)
        gops.append(("add", Cone(c0 + np.array([0, 0, ht]), c0 + np.array([0.05, 0, ht + 0.5]), rf(0.16)), 0.05))  # wick
        fl0 = c0 + np.array([0.05, 0, ht + 0.95])  # the candle flame: a teardrop on the wick, leaning in the draught
        gops.append(("add", Ellipsoid(fl0, (0.42, 0.38, 0.6)), 0.15))
        gops.append(("add", Cone(fl0 + np.array([0, 0, 0.2]), fl0 + np.array([-0.25, 0.1, 1.2]), config.fdm_pick(0.36, 0.5), config.fdm_pick(rf(0.16), 0.5)), 0.2))
    # scattered bones: a long bone, a rib and a jaw fragment
    gops += bone_ops((2.2, 6.8, H + 0.35), (7.2, 5.6, H + 0.35), r=0.38, knob=0.7)
    gops += bezier_tube_ops((-3.0, -8.6, H + 0.25), (-1.2, -9.6, H + 0.7), (0.6, -9.0, H + 0.25),
                            rf(0.32), rf(0.24), n=7, k=0.05)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the cranium above the base top (flames excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flameskull.py",
#  "items": [
#   {"id": "detail:flameskull", "name": "Flameskull", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/flameskull.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["flames", "floating", "glowing eyes", "open jaw", "skull"],
#     "gear": ["bones", "candles", "spellbook", "tomb slab"],
#     "pose": ["hovering on a column of fire, cackling"],
#     "race": ["flameskull"],
#     "role": ["spellcaster"],
#     "weapons": ["fire ray"]}}
#  ]}
# ///
