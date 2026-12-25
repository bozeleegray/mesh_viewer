"""Nothic, Medium, 25 mm base: an aberration of the Underdark, once a scholar, warped by a secret that was never
meant to be read. One huge lidded eye fills its face. It crouches over a grimoire left open on a broken stone
plinth, its left claws spread on the page, and has just looked up: the right hand is raised, talons open.

Head: a bulbous skull hung low in front of the hunched shoulders; the eye in heavy wrinkled lids, with a raised
iris ring, radial iris grooves (resin) and a sunken pupil; under it a wide lipless mouth of crooked fangs.
Body: starved ribs, a hollow belly, a spine of knobs, and a crest of curved quills from the brow down the back.
Limbs: overlong stringy arms with the ghoul's knuckled hands (`ghoul._hand`), and bent legs on the balls of
long three-toed feet. Warty hide.

Base (flagstone): the plinth and the open book with written lines, a rolled scroll, a candle stub in its wax on a
closed book, and broken stones.

No SRD stat block, so the base is engraved with the name only. Size (Medium) and habitat are from the stat block
summary at https://www.aidedd.org/monster/nothic; the pose and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.undead import Tube, spline

META = {"name": "Nothic", "diam": 25.0, "size": "M", "height": 24.0, "color": (122, 116, 142)}
TAGS = {"category": "monster", "race": "nothic", "creature_type": "aberration", "role": "lore seeker",
        "weapons": ["claws", "gaze"], "gear": ["grimoire", "scroll", "candle"], "armor": "none",
        "features": ["single huge eye", "quill crest", "fanged mouth", "long arms", "gaunt", "warty hide"],
        "pose": "crouched over an open grimoire, one clawed hand raised"}
HEAD_TOP = None


def _taper(r0, r1, n=16):
    """Radii of a quill or claw: full for most of its length, drawn to a blunt point at the end."""
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** 1.7


def _limb(a, b, ra, rb, side, belly=0.35):
    """Stringy limb segment a-b: a bone line, two muscle bellies either side of it and a tendon to the far joint."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    s = _n(np.asarray(side, float) - ax * float(np.dot(side, ax)))
    ops = [("add", Cone(a, b, ra, rb), 0.45)]
    for sg, w in ((1, 1.0), (-1, 0.8)):
        q = [a + s * sg * ra * 0.3, a + (b - a) * 0.35 + s * sg * ra * (0.45 + belly * w), a + (b - a) * 0.72 + s * sg * rb * 0.55, b + s * sg * rb * 0.35]
        ops.append(("add", Tube(spline(q, 6), np.interp(np.linspace(0, 1, 19), [0, 0.35, 0.75, 1], [ra * 0.55, ra * 0.72, rb * 0.55, rb * 0.5])), 0.12))
    return ops


def _foot(hock, ball, fwd):
    """Long foot from the raised heel to the ball, with three knuckled, clawed toes."""
    fp = config.fdm_pick
    f = _n([fwd[0], fwd[1], 0])
    sd = np.array([-f[1], f[0], 0.0])
    up = np.array([0, 0, 1.0])
    ops = [("add", Cone(hock, ball, 0.8, 0.85), 0.3), ("add", Sphere(hock - f * 0.35 + up * 0.1, 0.72), 0.25),
           ("add", Ellipsoid(ball, (1.35, 1.15, 0.8), np.stack([sd, f, up], 1)), 0.35)]
    for a in (-1, 0, 1):
        d = _n(f + sd * a * 0.48)
        p0 = ball + sd * a * 0.7
        k, e = p0 + d * 1.25 + up * 0.35, p0 + d * 2.25 - up * 0.1
        ops += [("add", Cone(hock * 0.35 + ball * 0.65 + up * 0.5, k, fp(0.26, 0.45), fp(0.4, 0.5)), 0.12),
                ("add", Cone(p0, k, 0.62, 0.58), 0.12), ("add", Cone(k, e, 0.58, 0.5), 0.08)]
        c = [e + up * 0.05, e + d * 0.65 + up * 0.15, e + d * 1.2 - up * 0.1, e + d * 1.5 - up * 0.45]
        ops.append(("add", Tube(spline(c, 5), _taper(fp(0.48, 0.56), _tip(0.25))), 0.05))
    return ops


def build(seed=1147):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.105))
    fp = config.fdm_pick
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_b - 1.0, -R_b - 1.5, H - 0.7), (R_b + 0.5, R_b + 1.5, H + 29.0), h)
    # ---- trunk: pelvis, hollow belly, ribcage, hunched shoulders
    pel, chest = P(0, 4.4, 8.6), P(0, 1.2, 14.6)
    Mc = rot_matrix(38, 0, 0)
    C = Local(chest, Mc)
    ops = [("add", Ellipsoid(pel, (2.7, 2.1, 2.0), rot_matrix(25, 0, 0)), 0.0),
           ("add", Cone(pel + [0, -0.2, 0.8], chest + [0, 0.6, -1.5], 1.75, 2.0), 0.8),
           ("add", C.ell((0, 0, 0), (3.5, 2.75, 3.9)), 0.8),
           ("add", C.ell((0, 0.9, 2.5), (3.9, 1.9, 1.8)), 0.8)]
    for sx in (-1, 1):
        ops.append(("add", C.ell((sx * 1.7, 2.0, 0.6), (1.35, 0.75, 2.1), rot_matrix(0, sx * 14, 0)), 0.35))  # shoulder blade
        ops.append(("add", Cone(C.p((0.5 * sx, -2.0, 2.7)), C.p((sx * 3.7, -0.2, 2.8)), 0.5, 0.5), 0.2))  # collarbone
        for i in range(5):  # ribs
            z = 1.6 - 1.15 * i
            w = math.sqrt(max(1 - (z / 4.1) ** 2, 0.05))
            q = [C.p((sx * 3.5 * w * math.sin(a), -2.7 * w * math.cos(a), z - 0.35 * math.cos(a))) for a in np.linspace(0.3, 2.2, 10)]
            ops.append(("add", Tube(q, [fp(0.34, 0.45)] * 10), 0.12))
    # ---- legs
    for hip, knee, hock, ball, fwd in (
            (P(-1.9, 4.2, 8.2), P(-5.6, -0.2, 8.4), P(-5.2, 3.9, 3.7), P(-5.5, 0.9, 0.95), (-0.25, -1)),
            (P(1.9, 4.4, 8.2), P(5.9, 1.4, 8.8), P(5.5, 6.3, 4.1), P(5.9, 3.7, 0.95), (0.35, -1))):
        side = np.array([0, -0.3, 1.0])
        ops += _limb(hip, knee, 1.75, 1.05, side, 0.05)
        ops.append(("add", Sphere(knee + [0, -0.15, 0.1], 1.02), 0.5))
        ops += _limb(knee, hock, 1.05, 0.7, (0, 1, 0.6), 0.5)
        ops += _foot(hock, ball, fwd)
    # ---- arms: left down on the page, right raised
    hn = OpList()
    book = P(4.7, -6.6, 4.3)
    arms = {1: (C.p((3.9, 0.3, 2.7)), P(9.0, 0.5, 12.2), book + [0.9, 2.2, 2.7]),
            -1: (C.p((-3.9, 0.3, 2.7)), P(-9.4, 0.8, 12.6), P(-8.3, -5.0, 17.0))}
    for sx, (sh, el, wr) in arms.items():
        ops.append(("add", Sphere(sh, 1.55), 0.6))
        ops += _limb(sh, el, 1.2, 0.85, (0, -0.5, 1))
        ops.append(("add", Sphere(el, 0.98), 0.2))
        ops += _limb(el, wr, 1.0, 0.66, (sx, 0, 0.4), 0.5)
    _hand(hn, arms[1][2], np.array([-0.25, -0.72, -0.72]), np.array([0, 0.5, -1.0]), s=1.5, spread=17, curl=14, talon=1.0)
    _hand(hn, arms[-1][2], np.array([0.05, -0.45, 1.0]), np.array([0.3, -1.0, -0.2]), s=1.55, spread=17, curl=20, talon=1.05)
    # ---- head
    hc = P(0.0, -4.0, 18.3)
    Mh = rot_matrix(4, 0, -9)
    K = Local(hc, Mh)
    ops += [("add", Cone(C.p((0, 0.2, 3.0)), K.p((0, 1.6, -0.3)), 2.2, 2.0), 0.8),
            ("add", K.ell((0, 0.6, 0.7), (3.9, 3.7, 3.7)), 0.7),
            ("add", K.ell((0, -0.9, -2.5), (3.2, 2.5, 1.35)), 0.7),
            ("add", K.ell((0, -0.6, -3.9), (2.85, 2.5, 0.95)), 0.4)]
    f.apply_ops(ops)
    for op, p, k in hn.ops:
        f.apply(p, op, k)
    # mouth: a wide curved slot with fangs from both jaws
    f.sub(K.ell((0, -2.4, -3.2), (2.75, 1.9, 0.62), rot_matrix(0, 0, 0)), k=0.15)
    nt = fp(9, 6)
    for row, z0, dz in ((0, -2.45, -1), (1, -3.95, 1)):
        for j in range(nt - row):
            a = (j - (nt - row - 1) / 2) / ((nt - 1) / 2) * 1.02
            ln = (1.05 if (j + row) % 2 else 0.75)
            b = np.array([2.55 * math.sin(a), -0.75 - 2.05 * math.cos(a), z0])
            f.add(K.cone(b, b + [0.08 * (-1) ** j, -0.12, dz * ln], fp(0.44, 0.54), _tip(0.28)), k=0.06)
    # ---- hide: spine knobs, warts, skin noise
    rng = np.random.default_rng(seed)
    for t in np.linspace(0.0, 1.0, 9):
        q = pel * (1 - t) + C.p((0, 0, 3.2)) * t
        s = f.surface_point(q, (0, 1.0, 0.75), t_max=6.0)
        if s is not None:
            f.add(Ellipsoid(s - _n([0, 1, 0.75]) * 0.2, (0.8, 0.6, 0.5), rot_matrix(-35, 0, 0)), k=0.4)
    for _ in range(fp(60, 26)):
        head = rng.random() < 0.5
        d = _n(rng.normal(size=3) + ([0, 0.5, 0.3] if head else [0, 0.8, 0]))
        s = f.surface_point(hc if head else chest, d, t_max=5.0)
        if s is not None and not (head and (Mh.T @ d)[1] < -0.45):
            q = rng.uniform(0.3, 0.55)
            f.add(Sphere(s - d * q * 0.45, q), k=0.2)
    skin, fine = Noise3(1.3, seed), Noise3(0.6, seed + 1)
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    f.d[band] += (0.08 * skin(Xb, Yb, Zb) + 0.05 * fine(Xb, Yb, Zb)).astype(np.float32)
    # ---- the eye, over the hide so that it stays smooth
    er, ec = 2.75, K.p((0, -2.05, 0.75))
    fw = _n(Mh @ np.array([0, -1.0, -0.04]))
    u = _n(np.cross(fw, (0, 0, 1.0)))
    v = np.cross(u, fw)
    f.add(Sphere(ec, er), k=0.03)
    # lids: a shell over the eyeball with an almond opening, a thick rim and wrinkles following it
    top, bot, half = 0.80, 0.66, 1.18  # opening half angles (radians): up, down, sideways
    arch = lambda p: np.maximum(1 - (p / half) ** 2, 0.0) ** 0.75  # noqa: E731

    def lids(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X - ec[0], Y - ec[1], Z - ec[2])
        a, b, c = (X * w[0] + Y * w[1] + Z * w[2] for w in (u, v, fw))
        r = np.sqrt(a * a + b * b + c * c) + 1e-6
        phi, th = np.arctan2(a, c), np.arcsin(np.clip(b / r, -1, 1))
        return np.maximum(r - (er + 0.42), (np.where(th > 0, top, bot) * arch(phi) - np.abs(th)) * er * 0.8)

    f.add(Func(lids, ec - er - 0.6, ec + er + 0.6), k=0.12)
    for sg, m0 in ((1, top), (-1, bot)):
        for off, rad, lift, w in ((0.05, 0.42, 0.28, 1.0), (0.34, 0.3, 0.36, 0.95), (0.58, 0.26, 0.34, 0.8)):
            q = []
            for ph in np.linspace(-half * w, half * w, 21):
                t = sg * (m0 * arch(ph) + off * (0.35 + 0.65 * arch(ph / w)))
                q.append(ec + (er + lift) * (u * math.sin(ph) * math.cos(t) + v * math.sin(t) + fw * math.cos(ph) * math.cos(t)))
            f.add(Tube(q, [rad] * 21), k=0.16)
    ir = 1.42
    dep = math.sqrt(er ** 2 - ir ** 2)
    f.add(Torus(ec + fw * dep, fw, ir, fp(0.2, 0.34)), k=0.1)
    if not config.FDM:
        for j in range(16):
            a = 2 * math.pi * j / 16
            e = u * math.cos(a) + v * math.sin(a)
            f.sub(Cone(ec + fw * (er * 0.985) + e * 0.75, ec + fw * (dep + 0.18) + e * 1.12, 0.11), k=0.04)
    f.sub(Ellipsoid(ec + fw * er, np.array([fp(0.5, 0.55), 0.95, 0.55]), np.stack([u, v, fw], 1)), k=0.06)
    # ---- quill crest from the brow over the crown and down the back
    crest = []
    for i, a in enumerate(np.radians([62, 84, 106, 128])):
        for x in ((-0.45, 0.0, 0.45) if i % 2 == 0 else (-0.24, 0.24)):
            d = Mh @ _n([x * 1.35, -math.cos(a), math.sin(a)])
            crest.append((hc + Mh @ np.array([0, 0.6, 0.7]), d, 3.5 - 0.25 * i - 1.5 * abs(x)))
    for t, ln in ((3.0, 3.5), (1.6, 3.3), (0.1, 3.0), (-1.5, 2.5), (-3.2, 1.9)):
        for x in (-0.3, 0.3):
            crest.append((C.p((0, 0, t)), Mc @ _n([x, 1, 0.15]), ln))
    for o, d, ln in crest:
        s = f.surface_point(o, d, t_max=6.0)
        if s is None:
            continue
        bend = np.array([0, 0.45, -0.12]) if d[2] > 0.5 else np.array([0, 0.1, -0.35])
        q = [s - d * 0.4, s + d * ln * 0.4, s + d * ln * 0.75 + bend * ln * 0.25, s + d * ln + bend * ln * 0.62]
        f.add(Tube(spline(q, 5), _taper(fp(0.62, 0.74), _tip(0.27))), k=0.15)
    # ---- plinth, grimoire and litter
    st = Noise3(1.5, seed + 5)
    rough = lambda X, Y, Z: 0.22 * st(X, Y, Z)  # noqa: E731
    g = []
    Mb = rot_matrix(16, 0, 12)
    B = Local(book, Mb)
    g += [("add", Displace(Box(P(4.7, -6.3, 0.4), (2.8, 2.3, 0.9), 0.2, rot_matrix(0, 0, 12)), rough, 0.25), 0.0),
          ("add", Displace(Box(P(4.7, -6.2, 2.2), (2.2, 1.8, 1.6), 0.2, rot_matrix(0, 0, 8)), rough, 0.25), 0.1),
          ("add", B.box((0, 0, -0.55), (3.1, 2.1, 0.36), 0.15), 0.1)]  # the cover
    for sx in (-1, 1):  # two swelling blocks of pages
        g.append(("add", B.box((sx * 1.42, 0, 0.0), (1.42, 1.85, 0.42), 0.18, rot_matrix(0, sx * 7, 0)), 0.03))
        for j in range(fp(6, 0)):
            y = 1.35 - 0.54 * j
            z = 0.42
            g.append(("sub", B.cone((sx * 0.5, y, z + 0.1), (sx * (2.4 - 0.4 * ((j * 7) % 3 == 0)), y, z - 0.14), 0.13), 0.03))
    g.append(("sub", B.cone((0, -2.2, 0.55), (0, 2.2, 0.55), 0.24), 0.08))
    s0, s1 = P(-3.6, -8.6, 0.75), P(0.2, -9.3, 0.75)  # rolled scroll with a loose end
    g += [("add", Cone(s0, s1, 0.72), 0.0), ("add", Box((s0 + s1) / 2 + [0.25, 1.05, -0.45], (1.6, 1.1, fp(0.4, 0.5)), 0.1, rot_matrix(0, 0, -10)), 0.15)]
    ax = _n(s1 - s0)
    for e, sg in ((s0, -1), (s1, 1)):
        g += [("sub", Box(e + ax * sg * 1.0, (1.0, 1.0, 1.0), 0.0, np.stack([ax, np.cross((0, 0, 1.0), ax), (0, 0, 1.0)], 1)), 0.08),
              ("sub", Sphere(e, 0.28), 0.05)]
    cb = P(-4.7, 7.1, 0.7)  # closed book, candle stub in a puddle of wax
    Mk = rot_matrix(0, 0, 35)
    g += [("add", Box(cb, (1.9, 1.45, 0.75), 0.12, Mk), 0.0),
          ("sub", Box(cb + Mk @ np.array([1.9, 0, 0.0]), (0.22, 1.7, 0.38), 0.05, Mk), 0.05),
          ("add", Ellipsoid(cb + [0, 0, 0.8], (1.15, 1.0, 0.4)), 0.15), ("add", Cone(cb + [0, 0, 0.8], cb + [0, 0, 3.2], 0.72, 0.68), 0.15)]
    for a, dz in ((0.3, 1.2), (2.2, 1.9), (4.1, 1.5)):
        e = np.array([math.cos(a), math.sin(a), 0]) * 0.66
        g.append(("add", Cone(cb + e + [0, 0, 3.3], cb + e + [0, 0, dz], fp(0.24, 0.36), fp(0.32, 0.42)), 0.08))
    g.append(("add", Cone(cb + [0, 0, 3.4], cb + [0.1, 0, 4.5], fp(0.3, 0.52), _tip(0.2)), 0.08))
    for x, y, q in ((8.9, -1.6, 0.9), (9.6, -0.2, 0.6), (0.4, 9.2, 1.0), (2.2, 9.6, 0.6), (-9.7, -3.2, 0.8), (-0.4, -5.4, 0.55)):
        g.append(("add", Displace(Box(P(x, y, 0.25), (q, q * 0.8, q * 0.7), 0.15, rot_matrix(12, 9, 47 * x)), rough, 0.25), 0.08))
    f.apply_ops(g)
    X, Y, Z = f.grid()
    Zf = np.broadcast_to(Z, f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    HEAD_TOP = float(K.p((0, 0.6, 4.4))[2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the quills, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nothic.py",
#  "items": [
#   {"id": "detail:nothic", "name": "Nothic", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nothic.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["fanged mouth", "gaunt", "long arms", "quill crest", "single huge eye", "warty hide"],
#     "gear": ["candle", "grimoire", "scroll"],
#     "pose": ["crouched over an open grimoire, one clawed hand raised"],
#     "race": ["nothic"],
#     "role": ["lore seeker"],
#     "weapons": ["claws", "gaze"]}}
#  ]}
# ///
