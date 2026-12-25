"""Harpy, Medium, 25 mm base: a vulture-winged woman perched on a crag, head thrown back in her luring
song, wings half raised and mantled over her prey, talons hooked over the lip of the rock.

Body: a lean woman's torso leaning forward from the hips over the crag (collarbones, shoulder blades, a
narrow waist), feathered from the breast down: overlapping, shingled contour feathers (broad rounded
teardrops lying flat, rooted high and lapping downward) over the chest, belly, hips and the thick
feathered thighs, like a bird's breast. Shoulders, neck, face and upper back are bare.

Wings in place of arms: a muscled humerus raised out and back from each shoulder to the elbow, the
forearm rising to a high wrist; eight long primaries fanning from the hand (the outermost shorter, as on
a vulture), eight secondaries hanging from the forearm and four tertials from the upper arm, each a
flat tapering feather with a raised shaft, shingled over the next; two rows of covert feathers over the
roots on both faces. At each wrist a small three-fingered hand juts from the leading edge, its fingers
ending in hooked claws.

Legs: bird legs crouched on the rock: feathered thighs, a bare scaly tarsus running forward and down
from the backward hock, three long forward toes gripping the top of the crag and curling over its front
lip so the talons hook into the rock face, and a hind toe braced behind. A fan of seven tail feathers
spreads from the rump over the back of the rock.

Head: tipped back and turned to her right, mouth open in song (`human.head_ops` face: brow, nose,
eyes, lips), a wild mane of long hair in loose strands sweeping back from a centre parting over the
shoulders and down the back, two locks falling forward over the collarbones.

Base (rocky): the crag (a rounded block with a fractured top, chips and a crack), a human skull at its
foot, a femur, a broken rib, two moulted feathers and pebbles. Engraved HP 38 (SRD 5.1 Harpy).

Conventions: millimetres, Z up, the harpy faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import FlatCone, _tip
from detailed.human import head_ops
from detailed.kobold import catmull
from detailed.undead import Tube
from detailed.undead import skull_ops as anat_skull_ops

META = {"name": "Harpy", "diam": 25.0, "size": "M", "height": 26.0, "color": (138, 118, 100)}
TAGS = {"category": "monster", "race": "harpy", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": ["rock", "skull", "bones", "feathers"], "armor": "none",
        "features": ["wings", "feathers", "talons", "claws", "long hair", "tail feathers", "bird legs",
                     "singing"],
        "pose": "perched, wings raised, singing"}

INFO = {}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _grad(f, p):
    p = np.asarray(p, float)
    o = np.eye(3) * f.h
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def _bump(u, c, w):
    return math.exp(-((u - c) / w) ** 2)


def _seam(ops, pts, rfun, k=0.06):
    """One Tube primitive along pts with radius rfun(u), u the normalised arc length."""
    pts = np.asarray(pts, float)
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    u = L / L[-1]
    ops.add(Tube(pts, [float(rfun(x)) for x in u]), k)


def _feather(ops, root, d, L, w, nrm, t, k=0.03, cut=None):
    """Flight feather: a flat vane from root along d (length L, max half width w) in the plane with
    normal nrm, narrow at the quill, widest past the middle, tapering to a rounded point; a raised shaft
    on the upper face (resin)."""
    d = _n(d - nrm * (d @ nrm))
    side = np.cross(nrm, d)
    a, m, b = root, root + d * L * 0.6, root + d * L
    ops.add(FlatCone(a, m, _rf(0.45 * w), _rf(w), t, side=side, rr=0.3 * t), k)
    ops.add(FlatCone(m, b, _rf(w), _rf(0.3), t, side=side, rr=0.3 * t), k * 0.7)
    if not config.FDM:
        ops.add(Cone(a + d * 0.3 * L + nrm * t * 0.45, b - d * 0.12 * L + nrm * t * 0.45, 0.09, 0.07), 0.02)


def _plate(ops, p, nrm, flow, length, w_root, w_tip, t, lift=0.05, sink=0.28, k=0.03):
    """Contour feather lying on the surface at p, its free end lifted along flow (shingled)."""
    flow = flow - nrm * np.dot(flow, nrm)
    if np.linalg.norm(flow) < 1e-3:
        return
    flow = _n(flow)
    side = np.cross(nrm, flow)
    a = p - flow * length * 0.3 - nrm * sink
    b = p + flow * length * 0.7 + nrm * lift
    ops.add(FlatCone(a, b, _rf(w_root), _rf(w_tip), t, side=side, rr=0.22 * t), k)


def _wing(sx, sh, T):
    """Raised, half-spread feathered wing from shoulder sh. Returns (bone ops, feather ops, info)."""
    el = sh + np.array([sx * 2.3, 2.1, 1.0])
    wr = el + np.array([sx * 2.5, -0.7, 2.6])
    h = _n(wr - el)
    s = np.array([sx * 0.45, 1.0, -0.55])
    s = _n(s - h * (s @ h))
    nrm = _n(np.cross(h, s))
    if nrm[1] > 0:  # upper face toward the front/out
        nrm = -nrm
    hand_tip = wr + h * 1.5
    bones = OpList()
    arm = catmull([sh, 0.5 * (sh + el) + np.array([0, 0, 0.35]), el, 0.5 * (el + wr) + np.array([sx * 0.1, 0, 0.1]),
                   wr, hand_tip], 6)

    def arm_r(u):
        r = 1.05 - 0.5 * u
        return max(config.r_haft(0.45), r + 0.15 * _bump(u, 0.18, 0.12) + 0.1 * _bump(u, 0.42, 0.06)
                   + 0.08 * _bump(u, 0.75, 0.06))
    _seam(bones, arm, arm_r, 0.35)
    # small clawed hand jutting forward from the leading edge at the wrist
    fwd = _n(np.array([sx * 0.1, -1.0, -0.25]) - h * (np.array([sx * 0.1, -1.0, -0.25]) @ h))
    palm = wr + fwd * 0.45 + h * 0.15
    bones.add(Ellipsoid(palm, (0.5, 0.55, 0.42), np.stack([np.cross(fwd, h), fwd, h], 1)), 0.2)
    for j in (-1, 0, 1):
        dj = _n(fwd + h * 0.32 * j)
        p0 = palm + dj * 0.3
        p1 = p0 + dj * 0.75 - nrm * 0.05
        p2 = p1 + dj * 0.55 + np.array([0, 0, -0.35])
        p3 = p2 + dj * 0.2 + np.array([0, 0, -0.5])
        line = catmull([p0, p1, p2, p3], 4)
        _seam(bones, line, lambda u: _rf(0.42 - 0.06 * u) if u < 0.65 else
              _rf(0.38) + (_rf(0.3) - _rf(0.38)) * (u - 0.65) / 0.35, 0.06)
    feathers = OpList()
    # primaries: roots along the hand, fanning from along the hand toward the trailing edge
    Lp = [5.0, 6.0, 6.5, 6.4, 6.1, 5.6, 5.1, 4.7]
    for i in range(8):
        a = math.radians(-14 + 15.5 * i + 2.5 * math.sin(i * 2.3))   # fanned, slightly irregular
        d = _n(math.cos(a) * h + math.sin(a) * s + nrm * (0.05 * (i - 3.5)))
        root = hand_tip - h * (0.2 * i) + nrm * (0.13 * i - 0.5)
        _feather(feathers, root, d, Lp[i] * (1 + 0.06 * math.sin(i * 1.7)), 0.62 + 0.03 * i, nrm, T)
    # secondaries along the forearm, tertials along the humerus
    for i in range(8):
        u = (i + 0.5) / 8
        root = wr + (el - wr) * u + nrm * (0.55 + 0.06 * i - 1.0)
        d = _n(s + h * (0.35 * (1 - u)))
        _feather(feathers, root, d, 4.2 - 0.6 * u, 0.7, nrm, T)
    for i in range(4):
        u = (i + 0.5) / 4
        root = el + (sh - el) * u * 0.85 + nrm * (0.0 + 0.05 * i - 0.4)
        d = _n(s - h * 0.15 * u)
        _feather(feathers, root, d, 3.6 - 0.6 * u, 0.72, nrm, T)
    # covert rows over the roots, both faces
    coverts = OpList()
    for row, (off, L, w) in enumerate(((0.35, 2.1, 0.5), (0.1, 1.4, 0.42))):
        for i in range(12):
            u = (i + 0.5) / 12
            p = wr + (el - wr) * u if u < 0.999 else el
            if i >= 9:
                p = el + (sh - el) * ((i - 8.5) / 4)
            d = _n(s + h * 0.3 * (1 - u))
            for face in (1, -1):
                q = p + d * off + nrm * face * (0.55 + 0.15 * row)
                _plate(coverts, q, nrm * face, d, L, w * 0.7, w, T, lift=0.03, sink=0.25)
        for i in range(4):  # over the primary roots on the hand
            q0 = hand_tip - h * (0.45 * i + 0.2)
            d = _n(h * (1 - 0.25 * i) + s * 0.25 * i)
            for face in (1, -1):
                _plate(coverts, q0 + nrm * face * (0.55 + 0.15 * row), nrm * face, d, L * 0.9, w * 0.7, w, T,
                       lift=0.03, sink=0.25)
    return bones.ops, feathers.ops, coverts.ops, dict(el=el, wr=wr, tip=hand_tip, h=h, s=s, nrm=nrm)


def _leg(ops, sx, hip, T_top, rng):
    """Feathered thigh mass, bare scaly tarsus forward and down to three gripping front toes curling over
    the front lip of the crag (top at T_top, front face at y = -2.75) and a hind toe."""
    rh = config.r_haft
    hock = np.array([sx * 2.15, 1.55, T_top + 1.6])
    ankle = np.array([sx * 2.25, -0.65, T_top + 0.55])
    ops.add(Ellipsoid(0.5 * (hip + hock) + np.array([sx * 0.2, -0.4, 0.4]), (1.6, 2.2, 1.55),
                      rot_matrix(-10, 0, sx * 8)), 0.6)                                  # thigh "trousers"
    tp = catmull([hip + (hock - hip) * 0.6, hock, hock + (ankle - hock) * 0.5, ankle], 5)
    _seam(ops, tp, lambda u: rh(0.72 - 0.12 * u) + 0.1 * _bump(u, 0.3, 0.1) + 0.08 * _bump(u, 1.0, 0.08), 0.2)
    toes = []
    for j, dx in ((-1, -0.62), (0, 0.0), (1, 0.62)):
        x0 = ankle[0] + sx * dx * 0.3
        x1 = ankle[0] + dx * 1.15
        pts = [ankle,
               np.array([x0 + (x1 - x0) * 0.5, -1.55, T_top + 0.42]),
               np.array([x1, -2.45, T_top + 0.35]),
               np.array([x1, -3.02, T_top - 0.1]),
               np.array([x1, -3.15, T_top - 0.75]),
               np.array([x1, -2.45, T_top - 1.45])]
        toes.append(pts)
    toes.append([ankle, ankle + np.array([sx * 0.1, 0.8, -0.3]), ankle + np.array([sx * 0.15, 1.55, -0.45]),
                 ankle + np.array([sx * 0.15, 1.9, -0.95])])
    for pts in toes:
        line = catmull(pts, 5)
        n = len(pts)

        def toe_r(u, n=n):
            if u < 0.68:
                return rh(0.5 - 0.1 * u) + sum(0.05 * _bump(u, k / (n - 1), 0.05) for k in range(1, n - 2))
            return rh(0.44) + (_tip(0.1) - rh(0.44)) * ((u - 0.68) / 0.32) ** 0.9
        _seam(ops, line, toe_r, 0.07)
        for p in pts[1:-2]:
            ops.add(Ellipsoid(p - np.array([0, 0, 0.18]), (0.42, 0.42, 0.26)), 0.1)     # digital pad
    return hock, ankle


def build(seed=313):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.09, 0.1))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.5), h)
    n1, n2 = Noise3(0.9, seed + 1), Noise3(1.6, seed + 2)
    fine = not config.FDM
    T = config.fdm_pick(0.72, 1.05)      # feather plate thickness
    S = config.fdm_pick(1.0, 1.2)        # contour feather size factor
    T_top = H + 4.8                      # top of the crag

    def skin(X, Y, Z_):
        return 0.015 * n1(X, Y, Z_)

    lean = rot_matrix(16, 0, -6)
    pc = np.array([0.0, 0.85, T_top + 3.6])
    tor = lambda q: pc + lean @ np.asarray(q, float)  # noqa: E731
    up_t = lean @ np.array([0, 0, 1.0])

    # --------------------------------------------------------------- torso, neck, head
    ops = OpList()
    ops.add(Ellipsoid(tor((0, 0.2, 0)), (2.35, 2.15, 1.9), lean), 0.0)                       # hips
    ops.add(Displace(Ellipsoid(tor((0, -0.05, 2.5)), (1.7, 1.3, 1.85), lean), skin, 0.03), 1.0)  # waist
    ops.add(Displace(Ellipsoid(tor((0, 0.05, 4.85)), (2.1, 1.45, 2.0), lean), skin, 0.03), 1.1)  # rib cage
    ops.add(Ellipsoid(tor((0, 0.45, 5.8)), (2.1, 1.05, 1.6), lean), 0.8)                     # upper back
    sh = {sx: tor((sx * 2.45, 0.35, 6.45)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.add(Displace(Sphere(sh[sx], 0.95), skin, 0.03), 0.7)                             # deltoid
        ops.add(Ellipsoid(tor((sx * 0.95, -1.15, 5.0)), (0.95, 0.62, 0.8), lean), 0.5)      # bust (under feathers)
        ops.add(Ellipsoid(tor((sx * 1.25, 1.35, 5.9)), (0.85, 0.3, 1.05), lean @ rot_matrix(-8, 0, sx * 10)), 0.4)  # shoulder blades
        ops.add(Cone(tor((sx * 0.35, -1.0, 7.05)), tor((sx * 2.3, -0.2, 6.95)), 0.26), 0.3)   # collarbones
    hR = rot_matrix(-16, 0, -14)
    hc = tor((0, -0.55, 9.55)) + np.array([0, 0, 0.1])
    neck0 = tor((0, 0.2, 6.6))
    neck1 = hc + hR @ np.array([0, 0.3, -1.6]) * 0.86
    ops.add(Displace(Cone(neck0, neck1, 1.05, 0.82), skin, 0.03), 0.55)
    J = {"hs": 0.86, "head": hc, "Rh": hR}
    hb, hdet, P = head_ops(J, ears=False, hair="none", jaw=0.88)
    for op, p, k in hb:
        ops.ops.append((op, p, k))
    hips = {sx: tor((sx * 1.55, 0.3, -0.4)) for sx in (-1, 1)}
    legs = {sx: _leg(ops, sx, hips[sx], T_top, rng) for sx in (-1, 1)}
    f.apply_ops(ops.ops)
    # face details, then the singing mouth opened through the lips
    f.apply_ops(hdet)
    f.sub(Ellipsoid(P((0, -2.3, -1.55)), np.array([0.36, 0.5, 0.3]) * 0.86, hR), k=0.06)
    if fine:
        for sx in (-1, 1):
            f.sub(Ellipsoid(P((sx * 0.6, -2.0, 0.42)), (0.32, 0.12, 0.06), hR @ rot_matrix(0, sx * 12, 0)), k=0.05)  # brow crease, raised in song

    # --------------------------------------------------------------- shingled contour feathers: breast, belly, hips, thighs
    ops = OpList()
    down_t = -up_t
    back = np.array([0, 1.0, 0])
    for zi, zl in enumerate(np.arange(-1.6, 5.75, 0.7 * S)):
        o = tor((0, 0.15, zl))
        nring = 24
        for j in range(nring):
            a = 2 * math.pi * (j + 0.5 * (zi % 2)) / nring + rng.uniform(-0.05, 0.05)
            d = lean @ np.array([math.sin(a), -math.cos(a), 0.0])
            if zl > 4.4 and d @ lean @ np.array([0, 1.0, 0]) > 0.2:
                continue   # bare upper back between the wings
            p = f.surface_point(o, d, 6.0)
            if p is None or p[2] < T_top + 0.3:
                continue
            nrm = _grad(f, p)
            flow = _n(down_t * 0.9 + back * 0.25 + rng.normal(0, 0.05, 3))
            sc = rng.uniform(0.9, 1.1) * S
            L = 1.4 * sc if zl < 5.2 else 1.15 * sc
            _plate(ops, p, nrm, flow, L, 0.34 * sc, 0.9 * sc, T)
    for sx in (-1, 1):
        hock, _ankle = legs[sx]
        c = 0.5 * (hips[sx] + hock) + np.array([sx * 0.2, -0.4, 0.4])
        for zi, z in enumerate(np.arange(hock[2] + 0.4, hips[sx][2] + 0.6, 0.75 * S)):
            for j in range(12):
                a = 2 * math.pi * (j + 0.5 * (zi % 2)) / 12
                d = np.array([math.sin(a), -math.cos(a), 0.0])
                p = f.surface_point(np.array([c[0], c[1], z]), d, 4.0)
                if p is None or p[2] < T_top + 0.35:
                    continue
                _plate(ops, p, _grad(f, p), np.array([0, 0.2, -1.0]), 1.35 * S, 0.32 * S, 0.82 * S, T)
    f.apply_ops(ops.ops)
    # neckline: a row of slightly longer, pointed feathers across the breast, tips down
    ops = OpList()
    for j in range(15):
        a = math.radians(-95 + 190 * j / 14)
        d = lean @ np.array([math.sin(a), -math.cos(a), 0.0])
        p = f.surface_point(tor((0, 0.1, 5.9)), d, 5.0)
        if p is None:
            continue
        nrm = _grad(f, p)
        fl = _n(down_t - nrm * (down_t @ nrm))
        side = np.cross(nrm, fl)
        a0, a1, a2 = p - nrm * 0.25, p + fl * 0.9 * S + nrm * 0.08, p + fl * 1.7 * S + nrm * 0.12
        ops.add(FlatCone(a0, a1, _rf(0.3 * S), _rf(0.48 * S), T, side=side, rr=0.22 * T), 0.03)
        ops.add(FlatCone(a1, a2, _rf(0.48 * S), _rf(0.3), T, side=side, rr=0.22 * T), 0.02)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- tail fan over the back of the crag
    ops = OpList()
    root = tor((0, 1.9, -0.6))
    tnrm = _n(np.array([0, 0.35, 1.0]))
    for i in range(7):
        a = math.radians(-36 + 12 * i)
        d = _n(np.array([math.sin(a), math.cos(a), -0.42]))
        L = 5.4 - 0.25 * abs(i - 3)
        _feather(ops, root + tnrm * (0.12 * abs(i - 3) - 0.3) - d * 0.5, d, L, 0.68, tnrm, T)
    for i in range(5):   # upper tail coverts
        a = math.radians(-28 + 14 * i)
        d = _n(np.array([math.sin(a), math.cos(a), -0.35]))
        _plate(ops, root + tnrm * 0.55 + d * 0.3, tnrm, d, 2.2 * S, 0.35 * S, 0.65 * S, T, lift=0.06)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- wings
    wing_info = {}
    for sx in (-1, 1):
        bones, feathers, coverts, wi = _wing(sx, sh[sx], T)
        f.apply_ops(bones)
        f.apply_ops(feathers)
        f.apply_ops(coverts)
        wing_info[sx] = wi

    # --------------------------------------------------------------- hair: a centre-parted mane swept back
    ops = OpList()
    hX, hY, hZ = hR[:, 0], hR[:, 1], hR[:, 2]
    ops.add(Ellipsoid(P((0, 0.4, 0.5)), np.array([2.05, 2.3, 2.1]) * 0.86, hR), 0.3)          # hair mass on the skull
    f.apply_ops(ops.ops)
    ops = OpList()
    strands = 0
    for i in range(config.fdm_pick(40, 26)):
        side = -1 if i % 2 else 1
        az = math.radians(side * rng.uniform(12, 115))            # from the parting round to the nape
        el = math.radians(rng.uniform(5, 60))
        dl = np.array([math.sin(az) * math.cos(el), math.cos(az) * math.cos(el) * 0.6 + 0.4, math.sin(el)])
        dl = _n(dl)
        d = hR @ dl
        q = f.surface_point(hc, d, 5.0)
        if q is None:
            continue
        xs = side * rng.uniform(0.1, 1.5)
        zt = rng.uniform(2.4, 4.2)
        p1 = q + d * 0.2 + hY * 0.6
        p2 = tor((xs * 0.6, 1.25, 7.6)) + hX * side * 0.2
        p3 = tor((xs, 1.45, 5.6))
        p4 = tor((xs * 1.1 + rng.uniform(-0.3, 0.3), 0.95, zt))
        line = catmull([q - d * 0.2, p1, p2, p3, p4], 5)
        _seam(ops, line, lambda u: _rf(0.5 - 0.22 * u) if u < 0.85 else max(_rf(0.3), _rf(0.5 - 0.22 * 0.85) * (1 - (u - 0.85) * 2.5) + 0.1),
              0.18)
        strands += 1
    # two locks falling forward over the collarbones
    for sx in (-1, 1):
        q = f.surface_point(hc, hR @ _n(np.array([sx * 0.85, -0.25, 0.45])), 5.0)
        if q is None:
            continue
        cb = tor((sx * 1.5, -0.95, 6.8))
        line = catmull([q - hR @ np.array([0, 0, 0.2]), q + hX * sx * 0.5 - hZ * 1.2,
                        cb + np.array([sx * 0.1, -0.35, 1.0]), cb + np.array([0, -0.45, -0.6]),
                        cb + np.array([sx * 0.1, -0.3, -1.6])], 5)
        _seam(ops, line, lambda u: _rf(0.55 - 0.2 * u), 0.12)
    f.apply_ops(ops.ops)
    if fine:  # strand grooves over the crown from the parting
        ops = OpList()
        for sx in (-1, 1):
            for k in range(5):
                a0 = f.surface_point(hc, hR @ _n(np.array([sx * 0.08, -0.55 + 0.1 * k, 1.0])), 5.0)
                a1 = f.surface_point(hc, hR @ _n(np.array([sx * 1.0, 0.1 + 0.15 * k, 0.35])), 5.0)
                if a0 is not None and a1 is not None:
                    mid = f.surface_point(hc, _n(0.5 * (a0 + a1) - hc), 5.0)
                    if mid is not None:
                        ops.sub(Cone(a0, mid, 0.07), 0.03)
                        ops.sub(Cone(mid, a1, 0.07), 0.03)
        f.apply_ops(ops.ops)

    # --------------------------------------------------------------- tarsus scutes
    if fine:
        ops = OpList()
        for sx in (-1, 1):
            hock, ankle = legs[sx]
            ax = _n(ankle - hock)
            fwd = _n(np.array([0, -1.0, 0.3]) - ax * (np.array([0, -1.0, 0.3]) @ ax))
            sd = np.cross(ax, fwd)
            for t in np.linspace(0.2, 0.85, 6):
                o = hock + (ankle - hock) * t
                ring = [p for p in (f.surface_point(o, _n(fwd * math.cos(a) + sd * math.sin(a)), 2.0)
                                    for a in np.linspace(-1.3, 1.3, 9)) if p is not None]
                for p0, p1 in zip(ring[:-1], ring[1:]):
                    ops.sub(Cone(p0, p1, 0.09), 0.03)
        f.apply_ops(ops.ops)

    # --------------------------------------------------------------- clip, mesh the figure
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    Xg, Yg, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.25)).astype(np.float32)
    INFO["strands"] = strands
    INFO["wing_tip_r"] = max(float(np.hypot(*(wing_info[sx]["tip"][:2]))) for sx in (-1, 1))
    fig = f.to_manifold()

    # --------------------------------------------------------------- crag, skull, bones, moulted feathers, pebbles
    g = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, T_top + 1.0), config.vox(0.1))
    gops = OpList()
    crag_R = rot_matrix(0, 2, -6)
    rock = lambda X, Y, Z: 0.3 * n2(X, Y, Z) + 0.08 * n1(X, Y, Z)  # noqa: E731
    gops.add(Displace(Box(np.array([0.1, 0.7, H + 2.0]), (4.1, 3.35, 2.8), 0.7, crag_R), rock, 0.35), 0.0)
    gops.add(Displace(Box(np.array([-3.1, 2.9, H + 1.3]), (2.3, 2.0, 1.9), 0.5, rot_matrix(8, -12, 34)), rock, 0.3), 0.35)
    gops.add(Displace(Box(np.array([3.5, 2.4, H + 0.9]), (1.7, 1.6, 1.4), 0.45, rot_matrix(-10, 14, -22)), rock, 0.3), 0.3)
    gops.add(Displace(Box(np.array([1.8, -3.6, H + 0.5]), (1.2, 0.9, 0.8), 0.35, rot_matrix(6, 10, 50)), rock, 0.25), 0.25)
    for c, e, rz in (((-6.6, 1.0), (1.0, 0.8, 0.6), 20), ((6.8, 4.4), (0.9, 0.7, 0.55), -35), ((-1.6, 6.4), (0.8, 0.7, 0.5), 60)):
        gops.add(Displace(Box(np.array([c[0], c[1], H + 0.2]), e, 0.25, rot_matrix(rz * 0.3, -rz * 0.2, rz)), rock, 0.2), 0.15)
    gops.sub(Box(np.array([2.6, -2.2, T_top + 0.25]), (1.0, 1.4, 0.7), 0.2, rot_matrix(20, -25, 30)), 0.1)  # fractured corner
    if fine:
        crack = [np.array(p) for p in ((-1.0, -2.85, T_top - 0.4), (-0.6, -2.95, H + 3.0), (-1.2, -2.9, H + 1.6),
                                        (-0.8, -2.8, H + 0.3))]
        for p0, p1 in zip(crack[:-1], crack[1:]):
            gops.sub(Cone(p0, p1, 0.13), 0.03)
    g.apply_ops(gops.ops)
    gops = OpList()
    sk_c = np.array([-5.2, -5.6, H + 2.05])
    sk, _ = anat_skull_ops(sk_c, rot_matrix(6, 0, -38), s=0.95, jaw_open=0.0, teeth=False)
    gops.ops += list(sk)
    # femur and a broken rib
    fa, fb = np.array([3.4, -6.6, H + 0.45]), np.array([7.6, -3.6, H + 0.45])
    gops.add(Cone(fa, fb, 0.5, 0.45), 0.05)
    for c, dd in ((fa, _n(fa - fb)), (fb, _n(fb - fa))):
        side = _n(np.cross(dd, (0, 0, 1)))
        gops.add(Sphere(c + side * 0.35, 0.55), 0.15)
        gops.add(Sphere(c - side * 0.35, 0.5), 0.15)
    rib = catmull([np.array([-7.8, 2.0, H + 0.3]), np.array([-8.6, 0.2, H + 0.9]), np.array([-7.9, -1.6, H + 0.4])], 5)
    _seam(gops, rib, lambda u: config.r_haft(0.4), 0.06)
    # two moulted feathers lying on the ground
    for c, yaw, L in (((5.6, 6.6), 30, 4.2), ((-1.5, -8.6), -70, 3.6)):
        d = np.array([math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.05])
        _feather(gops, np.array([c[0], c[1], H + 0.3]) - d * L / 2, d, L, 0.62, np.array([0, 0, 1.0]),
                 config.fdm_pick(0.55, 1.0))
    for (x, y, r) in [(8.8, 2.8, 0.6), (-2.4, 9.4, 0.55), (6.8, -6.8, 0.5), (1.8, 9.0, 0.6), (-9.2, -3.6, 0.5),
                      (-6.4, 6.6, 0.65), (9.0, -1.0, 0.45)]:
        gops.add(Displace(Ellipsoid((x, y, H + 0.05), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, x * 17)),
                          lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    g.apply_ops(gops.ops)
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(g.grid()[2], g.d.shape)).astype(np.float32)
    Xg, Yg, _ = g.grid()
    g.d = np.maximum(g.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.25)).astype(np.float32)
    ground = g.to_manifold()

    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground + fig
    INFO["top"] = float(out.bounding_box()[5] - H)
    return out


def measure_height(m):
    return INFO.get("top")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t, INFO)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/harpy.py",
#  "items": [
#   {"id": "detail:harpy", "name": "Harpy", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/harpy.jpg", "hp": 38, "armor_class": 11, "challenge": 1.0, "stat_block": "Harpy (SRD 5.1)", "engraved": "HP 38",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "slashing"],
#     "environment": ["arctic", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp"],
#     "features": ["bird legs", "claws", "feathers", "long hair", "singing", "tail feathers", "talons", "wings"],
#     "gear": ["bones", "feathers", "rock", "skull"],
#     "origin": ["greek", "roman"],
#     "pose": ["perched, wings raised, singing"],
#     "race": ["harpy"],
#     "role": ["monster"]}}
#  ]}
# ///
