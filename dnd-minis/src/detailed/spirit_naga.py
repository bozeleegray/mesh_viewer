"""Spirit Naga, Large, 50 mm base: a great serpent with a cruel, human-like face, its body coiled in a
spiral and its forepart rearing high in a pronounced S-curve, the head striking forward, a fan of ribbed
crest fins flared behind the head, the mouth open to cast a spell, a necrotic orb floating at the tip of
its tail.

Body: a tapering tube along a spiral on the ground (`salamander.tail_curve`-style, a 1.4-turn coil) that
rises from the centre into a reared S-curve neck. Overlapping scales cover it (`_scales`, a displacement
round the body polyline), crossed by raised chevron bands every 5.5 mm; broad overlapping ventral scutes
run up the front of the reared part and a ridge of small dorsal spines down the back. Head (scaled 1.12):
a human-like face set in a serpent's head: arched, scowling brows over a high brow ridge, deep-set eyes
with slit pupils (resin), a long straight nose with flared nostrils, high cheekbones, nasolabial folds
cut into the cheeks, the upper lip drawn up on one side in a sneer, a pointed chin, the jaw dropped open
on two long fangs and a forked tongue; long hair hanging down the neck in clumped locks (a core and three
twisting strands each). Crest: a fan of seven ribbed fins round the back of the head, a thin webbed
membrane between the ribs with a minor ray in each panel, a fin spine at each rib tip. Tail tip raised,
holding a necrotic orb wreathed in a band and three spiralling wisps of energy.

Base (flagstone): a cracked altar stone clear of the coil, carved with runes on its front and topped by
a skull, and scattered bones.

Engraved HP 75 (SRD 5.1 Spirit Naga).

Conventions: millimetres, Z up, the naga faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Spirit Naga", "diam": 50.0, "size": "L", "height": 50.0, "color": (92, 104, 120)}
TAGS = {"category": "monster", "race": "naga", "creature_type": "monstrosity", "role": "spellcaster",
        "weapons": ["bite", "spells"], "gear": ["orb", "altar"], "armor": "none",
        "features": ["serpent body", "human face", "crest fins", "fangs", "coils"], "pose": "rearing from its coils"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _ss(x):
    x = np.clip(x, 0.0, 1.0)
    return x * x * (3.0 - 2.0 * x)


def _scales(f, pts, rads, amp, L0, ncol=16, sl=0.9, band=None):
    """Overlapping scales as a displacement of the surface band round the body polyline: rows of `ncol`
    scales, alternate rows offset by half a scale, each rising from its overlapped root to a curved free
    edge facing the tail. band = (period, half width, rise): smooth raised chevron bands across the back
    every `period` mm along the body, the scales flattened inside them. The relief fades on thin parts."""
    pts = np.asarray(pts, float)
    idx = np.nonzero(np.abs(f.d) < 0.6)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    seg = np.diff(pts, axis=0)
    ln = np.linalg.norm(seg, axis=1)
    cum = np.r_[0.0, np.cumsum(ln)]
    best = np.full(len(P), np.inf)
    L = np.zeros(len(P))
    si = np.zeros(len(P), int)
    rad = np.zeros_like(P)
    for i in range(len(seg)):
        t = np.clip(((P - pts[i]) @ seg[i]) / (ln[i] ** 2), 0.0, 1.0)
        v = P - (pts[i] + t[:, None] * seg[i])
        d = np.linalg.norm(v, axis=1)
        m = d < best
        best[m], L[m], si[m], rad[m] = d[m], cum[i] + t[m] * ln[i], i, v[m]
    rr = np.interp(L, cum, rads)
    w = _ss((rr + 0.4 - best) / 0.3) * _ss((L - L0) / 1.0) * _ss((cum[-1] - 0.6 - L) / 0.6) * np.clip(rr / 1.6, 0.0, 1.0)
    T = seg[si] / ln[si][:, None]
    S = np.cross(T, np.array([0.0, 0.0, 1.0]))
    S /= np.maximum(np.linalg.norm(S, axis=1), 1e-9)[:, None]
    U = np.cross(S, T)
    th = np.arctan2(np.einsum("ij,ij->i", rad, U), np.einsum("ij,ij->i", rad, S))
    a = L / sl
    row = np.floor(a)
    b = th / (2 * math.pi) * ncol + 0.5 * row
    fb = b - np.floor(b) - 0.5
    saw = a + 1.1 * fb * fb
    saw = saw - np.floor(saw)
    disp = amp * (0.45 - saw ** 1.3)
    if band is not None:
        per, half, rise = band
        ph = (L + 0.8 * rr * np.cos(th) ** 2) / per  # chevrons pointing to the head along the spine
        bnd = _ss((half - np.abs(ph - np.round(ph)) * per) / 0.2)
        disp = disp * (1.0 - 0.75 * bnd) - rise * bnd
    f.d[idx] = (f.d[idx] + w * disp).astype(np.float32)


def body_curve(Zf):
    """Centre line from the head down the reared S-neck to the coil, out along the spiral to the tail tip."""
    neck = [np.array([0.0, -12.0, Zf(28.0)]), np.array([-1.5, 4.0, Zf(25.5)]), np.array([2.0, -15.0, Zf(12.0)]),
            np.array([0.0, -6.0, Zf(3.2)])]
    pts = [_cubic(neck, t) for t in np.linspace(0, 1, 22)]
    rads = [2.2 + 1.3 * t for t in np.linspace(0, 1, 22)]
    n = 80
    for i in range(1, n + 1):
        u = i / n
        th = math.radians(-90 - 500 * u)
        r = 6.0 + 13.0 * u
        rt = 3.3 * (1 - u) + 0.7 * u
        z = Zf(rt * 0.92) if u < 0.9 else Zf(rt * 0.92 + (u - 0.9) * 40.0)  # the tip lifts off the floor
        pts.append(np.array([r * math.cos(th), r * math.sin(th), z]))
        rads.append(rt)
    return pts, rads


def build(seed=7575):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pts, rads = body_curve(Z)
    ops = []
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), 0.4))
    tip = pts[-1]
    # ---- the head: a serpent's skull with a human-like face, looking down and forward
    hc = pts[0] + np.array([0, -0.6, 0.8])
    Rh = rot_matrix(-8, 0, 0)
    sc = 1.12  # the head a little larger, to read at table distance
    P = lambda q: hc + Rh @ (np.asarray(q, float) * sc)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * sc, Rh)  # noqa: E731
    ops += [("add", E((0, 0.3, 0.3), (2.0, 2.4, 2.1)), 0.6),  # cranium
            ("add", E((0, -1.5, -0.6), (1.5, 1.4, 1.6)), 0.6),  # face
            ("add", E((0, -1.6, -2.2), (0.8, 0.8, 0.7)), 0.4)]  # pointed chin
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(40.0)), h)
    f.apply_ops(ops)
    # ---- overlapping scales over the whole body, crossed by raised chevron bands (markings)
    _scales(f, pts, rads, config.fdm_pick(0.22, 0.3), 3.0, band=(5.5, 0.8, config.fdm_pick(0.2, 0.24)))
    f.add(E((0, -2.5, 0.65), (1.4, 0.4, 0.35)), k=0.25)  # high brow
    f.add(Cone(P((0, -2.6, 0.4)), P((0, -3.25, -0.65)), rf(0.36), rf(0.42)), k=0.2)  # long straight nose
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.65, -2.65, 0.05)), 0.4), k=0.12)  # deep sockets
        f.add(Sphere(P((sx * 0.65, -2.45, 0.02)), 0.36), k=0.04)  # eyes
        if not config.FDM:
            f.sub(Cone(P((sx * 0.65, -2.84, 0.24)), P((sx * 0.65, -2.84, -0.2)), 0.11), k=0.02)  # slit pupils
        f.apply_ops(bezier_tube_ops(P((sx * 0.36, -2.8, 0.3)), P((sx * 0.66, -2.86, 0.86)), P((sx * 1.12, -2.4, 0.6)),
                                    rf(0.2), rf(0.15), n=6, k=0.06))  # arched brows, pinched low at the centre
        f.add(Sphere(P((sx * 0.24, -3.12, -0.62)), rf(0.22)), k=0.08)  # flared nostril wings
        f.add(E((sx * 1.05, -2.2, -0.45), (0.5, 0.45, 0.35)), k=0.2)  # high cheekbones
        f.add(Cone(P((sx * 0.4, -2.75, -1.25)), P((sx * 0.36, -2.8, -1.95)), rf(0.22), _tip(0.1)), k=0.03)  # fangs
    f.sub(E((0, -2.7, -1.6), (0.65, 0.45, 0.38)), k=0.1)  # open mouth
    f.sub(E((0.45, -2.95, -1.25), (0.3, 0.3, 0.24)), k=0.08)  # the sneer: the upper lip drawn up on one side
    fwd = Rh @ np.array([0, -1.0, 0])
    for sx, dz in ((1, 0.0), (-1, 0.15)):  # nasolabial folds cut into the cheeks, deeper on the sneering side
        prev = None
        for x_, z_ in ((0.36, -0.5), (0.58, -0.78), (0.7, -1.08), (0.74, -1.38)):
            tp = f.surface_point(P((sx * x_, -1.0, z_ + dz)), fwd, t_max=4.0)
            if tp is not None and prev is not None:
                f.sub(Cone(prev, tp, config.fdm_pick(0.15 if sx > 0 else 0.12, 0.25)), k=0.04)
            prev = tp
    f.apply_ops(bezier_tube_ops(P((0, -2.5, -1.7)), P((0, -3.5, -1.9)), P((0, -4.3, -1.6)), rf(0.24), rf(0.2), n=5, k=0.05))  # tongue
    for sx in (-1, 1):
        f.add(Cone(P((0, -4.3, -1.6)), P((sx * 0.35, -4.9, -1.4)), rf(0.2), _tip(0.1)), k=0.03)  # fork
    for j in range(9):  # long hair hanging down the neck in clumped locks: a full core and three twisting strands
        a = math.radians(-110 + 220 * j / 8)
        q0 = P((1.9 * math.sin(a), 0.4 + 1.6 * math.cos(a) * 0.4, 1.2))
        out = _n(np.array([math.sin(a) * 0.6, 0.6, 0.0]))
        lat = _n(np.cross(out, np.array([0, 0, 1.0])))
        ln = rng.uniform(5.5, 8.0)
        end = q0 + out * 1.3 + np.array([0, 0.6, -ln])
        f.apply_ops(bezier_tube_ops(q0, q0 + out * 1.9 + np.array([0, 0, -1.0]), q0 + out * 1.5 + np.array([0, 0.6, -ln * 0.8]),
                                    rf(0.7), rf(0.36), n=7, k=0.2))  # the clump's body
        for s_ in (-1, 0, 1):
            o = lat * 0.42 * s_
            f.apply_ops(bezier_tube_ops(q0 + o * 0.6, q0 + out * 2.0 + o + np.array([0, 0, -1.2]), end - o * 0.5 + out * 0.25 * s_,
                                        rf(0.42), rf(0.26), n=7, k=0.1))
    # ---- crest: a fan of ribbed fins round the back of the head, webbed between the ribs
    ribs = []
    for j in range(7):
        a = math.radians(-75 + 150 * j / 6)
        b = P((1.6 * math.sin(a), 1.0, 1.2 * math.cos(a) + 0.2))
        d = _n(Rh @ np.array([math.sin(a) * 0.9, 0.55, math.cos(a) * 0.9 + 0.25]))
        L = 5.2 - 1.6 * abs(math.sin(a))
        ribs.append((b, b + d * L))
        f.add(Cone(b, b + d * L, rf(0.45), rf(0.28)), k=0.15)
        f.add(Cone(b + d * (L - 0.2), b + d * (L + 1.4), rf(0.28), _tip(0.1)), k=0.05)  # fin spine
    for (a0, a1), (b0, b1) in zip(ribs[:-1], ribs[1:]):
        A = polyline([a0, a0 + (a1 - a0) * 0.5, a1])
        B = polyline([b0, b0 + (b1 - b0) * 0.5, b1])
        f.apply_ops(membrane_ops(A, B, config.fdm_pick(0.66, 0.7), nu=6, nv=2, scallop=0.25, sag=0.3, hint=(0, 1.0, 0)))
        mb, mt = (a0 + b0) / 2, (a1 + b1) / 2
        f.add(Cone(mb, mb + (mt - mb) * 0.8, rf(0.22), rf(0.16)), k=0.05)  # a minor ray
    # ---- belly scutes up the reared front, dorsal spines and diamond scale pits
    for i in range(3, 24):
        tg = _n(pts[i + 1] - pts[i - 1])
        belly = np.array([0, -1.0, 0.0]) - tg * (tg @ np.array([0, -1.0, 0.0]))
        if np.linalg.norm(belly) < 1e-3:
            continue
        belly = _n(belly)
        sd = _n(np.cross(tg, belly))
        for t_ in (0.0, 0.5):
            q = pts[i] + (pts[i + 1] - pts[i]) * t_
            r_ = rads[i] + (rads[i + 1] - rads[i]) * t_
            f.add(Ellipsoid(q + belly * r_ * 0.86, (r_ * 0.74, 0.4, 0.56), np.stack([sd, belly, tg], 1)), k=0.04)  # ventral scutes
    up = np.array([0, 0, 1.0])
    for i in range(4, len(pts) - 6, 3):
        tg = _n(pts[i + 1] - pts[i - 1])
        sd = np.cross(tg, up)
        dors = _n(np.cross(sd, tg)) if np.linalg.norm(sd) > 1e-3 else np.array([0, 1.0, 0])
        if i < 22:
            dors = _n(dors * 0.2 + np.array([0, 1.0, 0.1]))
        q = pts[i] + dors * rads[i] * 0.9
        f.add(Cone(q, q + _n(dors - tg * 0.4) * max(0.6, rads[i] * 0.35), rf(0.42), _tip(0.16)), k=0.1)
    # ---- the necrotic orb held in the curl of the raised tail tip
    oc = tip + np.array([0, 0, 1.9])
    f.add(Sphere(oc, 1.3), k=0.3)
    f.add(Torus(oc, _n(rng.normal(size=3)), 1.6, rf(0.28)), k=0.1)
    for j in range(3):  # wisps of energy spiralling round the orb and trailing upward
        a0 = 2 * math.pi * j / 3 + 0.5
        prev = None
        for i_, t_ in enumerate(np.linspace(0.0, 1.0, 13)):
            a = a0 + t_ * math.radians(230)
            rr_ = 1.15 + 0.9 * t_
            q = oc + np.array([rr_ * math.cos(a), rr_ * math.sin(a), -0.7 + 2.6 * t_ ** 1.3])
            if prev is not None:
                f.add(Cone(prev, q, rf(0.36 - 0.18 * (t_ - 1 / 12)), rf(0.36 - 0.18 * t_)), k=0.08)
            prev = q
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- a cracked altar inside the coil, bones
    ac = np.array([18.0, -6.4, Z(1.5)])
    Ra = rot_matrix(0, 0, -12)
    A_ = lambda u, v, w: ac + Ra @ np.array([u, v, w])  # noqa: E731  altar-local: u along the front, v back, w up
    gops = [("add", Box(ac, np.array([2.4, 1.5, 1.5]), 0.3, Ra), 0.0),
            ("add", Box(A_(0, 0, 1.65), np.array([2.7, 1.8, 0.3]), 0.15, Ra), 0.1),
            ("sub", Cone(A_(-2.8, -0.6, 1.95), A_(2.8, 0.7, 1.95), 0.22), 0.04)]  # the crack across the top
    glyphs = [[((0, -0.6), (0, 0.6)), ((0, 0.6), (0.3, 0.3)), ((0, 0.2), (0.3, -0.1))],
              [((-0.3, -0.6), (0, 0.6)), ((0, 0.6), (0.3, -0.6)), ((-0.15, 0), (0.15, 0))],
              [((0, -0.6), (0, 0.6)), ((-0.3, 0.3), (0.3, -0.3)), ((-0.3, -0.3), (0.3, 0.3))],
              [((-0.3, 0.6), (0.3, 0.6)), ((0.3, 0.6), (-0.3, -0.6)), ((-0.3, -0.6), (0.3, -0.6))]]
    gr = config.fdm_pick(0.15, 0.3)
    for gi, uc in enumerate((-1.65, -0.55, 0.55, 1.65)):  # carved runes across the front face
        for (u0, v0), (u1, v1) in glyphs[gi]:
            gops.append(("sub", Cone(A_(uc + u0, -1.52, v0), A_(uc + u1, -1.52, v1), gr), 0.03))
    gops += bone_ops((-3.0, 5.8, Z(0.45)), (0.4, 8.2, Z(0.45)), r=0.5, knob=0.8)
    gops += bone_ops((14.6, -13.0, Z(0.45)), (17.3, -11.6, Z(0.45)), r=0.45, knob=0.7)
    gops += skull_ops(tuple(A_(0.6, 0.2, 3.05)), yaw=-25, pitch=-5, scale=0.7)  # on the altar
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (crest excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spirit_naga.py",
#  "items": [
#   {"id": "detail:spirit_naga", "name": "Spirit Naga", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/spirit_naga.jpg", "hp": 75, "armor_class": 15, "challenge": 8.0, "stat_block": "Spirit Naga (SRD 5.1)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "desert", "forest", "jungle", "mountain", "ruins", "temple", "underdark"],
#     "features": ["coils", "crest fins", "fangs", "human face", "serpent body"],
#     "gear": ["altar", "orb"],
#     "immunity": ["poison"],
#     "pose": ["rearing from its coils"],
#     "race": ["naga"],
#     "role": ["spellcaster"],
#     "weapons": ["bite", "spells"]}}
#  ]}
# ///
