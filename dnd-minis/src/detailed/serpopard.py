"""Serpopard, Large, 50 mm base: the long-necked leopard of ancient Egyptian and Mesopotamian art (the
Narmer Palette's leashed pair), with a leopard's spotted body, a serpentine neck and a round-eared head
like a lioness's. It stalks across a rocky ledge, the neck reared in an S and arched forward over its prey.
It has slipped its handler: a rope collar rides at the root of the neck and the snapped leash trails to
the ground.

Built on the Panther (`panther.py`: long, muscular cat body, shoulder blades standing up in the stalk,
the left forepaw lifted, a long tail swept round the base, the short feline head with almond eyes) in its
25 mm frame and scaled x1.9 onto the 50 mm base (as the Lion is).

Detail pass:
- Neck: one smooth spline from deep in the chest, tapering evenly through a full S to the skull, so the
  chest no longer ends in a ball under a straight post. Broad belly scutes run up the front of the neck.
- Head: rounded, cupped ears, the cheeks filled back into the skull, thin features clamped at the printed
  size (`lion._true_scale`), so the teeth, lids and whisker roots are crisp instead of 1.9 times too thick.
- Coat: leopard rosettes (broken raised rings) over the back and flanks, solid spots on the neck and
  limbs, rings toward the tail tip.
- Collar and snapped leash of two-strand rope; the end is frayed.
- Base: a broken cosmetic palette (shield-shaped slab, raised rim, the round grinding well) half sunk in
  the rock, beside the Panther's boulder, bone, grass tufts and pebbles.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Field, Func, Sphere, frame, rot_matrix, smax
from detailed import panther as pa
from detailed.biped import rope_ops
from detailed.canine import _n
from detailed.lion import _true_scale
from detailed.undead import Tube

SCALE = 1.9
META = {"name": "Serpopard", "diam": 50.0, "size": "L", "height": 38.0, "color": (190, 150, 90)}
TAGS = {"category": "monster", "race": "serpopard", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["rope collar", "snapped leash"], "armor": "none",
        "features": ["leopard rosettes", "serpentine neck", "feline head", "ringed tail"],
        "pose": "stalking, neck reared in an s-curve"}
HEAD_TOP = None
NECK = [(0, -1.6, 8.6), (0, -3.6, 9.3), (0, -5.5, 10.9), (-0.1, -6.1, 13.2), (-0.1, -5.1, 15.4), (0.0, -4.4, 17.5),
        (0.1, -5.2, 19.4), (0.2, -7.0, 20.2)]
NECK_R = [2.1, 2.0, 1.62, 1.3, 1.12, 1.02, 0.98, 1.0]


class _NoBase:
    def __add__(self, other):
        return other


def _neck(g):
    P, u = pa.catmull([(x, y, g + z) for x, y, z in NECK], n=90)
    return P, np.interp(u, np.linspace(0, 1, len(NECK_R)), NECK_R)


def _spot(p, n, along, r, h):
    """A low raised spot, longer along the coat."""
    n = _n(n)
    a = _n(np.asarray(along, float) - n * float(np.dot(along, n)))
    return Ellipsoid(p, (r, r * 1.3, h), np.stack([np.cross(a, n), a, n], 1))


def _grad(f, p):
    e = np.eye(3) * 0.15
    return _n(np.array([f.sample([p + q])[0] - f.sample([p - q])[0] for q in e]))


def _coat(f, g, seed):
    """Leopard markings raised on the finished body: rosettes on the trunk, spots on the neck and limbs, tail rings."""
    rng = np.random.default_rng(seed)
    hgt = config.fdm_pick(0.12, 0.18)
    dot = config.fdm_pick(0.22, 0.3)
    spine = [np.array([0, y, g + z]) for y, z in ((-3.0, 8.8), (-1.2, 8.7), (0.7, 8.7), (2.6, 8.9), (4.4, 8.9), (6.0, 8.7))]
    centres = []
    for _ in range(900):  # scatter rosettes at an even spacing over the back and flanks
        t = rng.uniform(0, len(spine) - 1.001)
        j = int(t)
        a = math.radians(rng.uniform(-112, 112))
        c = f.surface_point(spine[j] + (spine[j + 1] - spine[j]) * (t - j), (math.sin(a), 0, math.cos(a)), t_max=5.0)
        if c is not None and all(np.linalg.norm(c - q) > 1.55 for q, *_ in centres):
            centres.append((c, _grad(f, c), rng.uniform(0.46, 0.56), rng.uniform(0, 2 * math.pi), rng.integers(2, 4)))
    lift = np.zeros_like(f.d)
    for c, n, R, ph, nb in centres:  # flat-topped broken rings, pressed out of the skin so they follow the body
        w = f._window(c - 1.1, c + 1.1)
        if w is None:
            continue
        sl = tuple(slice(p, q) for p, q in zip(*w))
        x, y, z = f.grid(*w)
        dx, dy, dz = x - c[0], y - c[1], z - c[2]
        u, v, _ = frame(n)
        U, V = (dx * e[0] + dy * e[1] + dz * e[2] for e in (u, v))
        r, th = np.sqrt(U * U + V * V), np.arctan2(V, U)
        ring = np.clip((config.fdm_pick(0.2, 0.27) - np.abs(r - R * (1 + 0.12 * np.sin(2 * th + ph)))) / 0.09, 0, 1)
        gaps = np.clip((np.cos(nb * th + ph) + 0.8) / 0.25, 0, 1)
        lift[sl] = np.maximum(lift[sl], ring * gaps * (np.abs(dx * n[0] + dy * n[1] + dz * n[2]) < 0.9))
    f.d = (f.d - hgt * lift * (np.abs(f.d) < 0.6)).astype(np.float32)
    # solid spots: neck (back and sides), shoulders, thighs, forearms
    P, r = _neck(g)
    T = np.gradient(P, axis=0)
    for i in range(26, 86, 5):
        w = _n(T[i])
        back = _n(np.cross(w, (1.0, 0, 0)))
        if back[1] * 1.0 + back[2] < 0:
            back = -back
        for m in range(-2, 3):
            a = math.radians(48 * m + (24 if (i // 5) % 2 else 0))
            if abs(a) > math.radians(112):
                continue
            d = back * math.cos(a) + np.array([1.0, 0, 0]) * math.sin(a)
            c = f.surface_point(P[i], d, t_max=2.2)
            if c is not None:
                f.add(_spot(c, d, w, dot * rng.uniform(0.9, 1.25), hgt), k=0.05)
    S = pa.skeleton(g)
    for key, sx in (("rf", -1), ("lf", 1), ("rh", -1), ("lh", 1)):
        J = [np.asarray(q, float) for q in S[key]]
        for A, B, ts in ((J[0], J[1], (0.3, 0.6, 0.9)), (J[1], J[2], (0.3, 0.62))):
            for t in ts:
                for yaw in (-50, 0, 50):
                    d = np.array([sx * math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
                    c = f.surface_point(A + (B - A) * (t + rng.uniform(-0.08, 0.08)), d, t_max=3.2)
                    if c is not None and c[2] > g + 2.4 and abs(c[0]) > 1.2:
                        f.add(_spot(c, _grad(f, c), B - A, dot * rng.uniform(0.85, 1.15), hgt), k=0.05)
    # tail: saddles along the root, closed rings toward the tip
    tp, tu = pa.catmull([(x, y, g + z) for x, y, z in pa.TAIL])
    for q in (0.72, 0.79, 0.86, 0.925):
        i = int(q * (len(tp) - 1))
        ax = _n(tp[i + 1] - tp[i - 1])
        rad = max(f.sample([tp[i]])[0] * -1.0, 0.4)
        f.add(Tube([tp[i] - ax * 0.22, tp[i] + ax * 0.22], [rad + 0.12] * 2), k=0.15)


def _scutes(f, g):
    """Broad overlapping belly scutes up the front of the neck."""
    P, r = _neck(g)
    T = np.gradient(P, axis=0)
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    for q in np.arange(5.6, s[-1] - 1.0, config.fdm_pick(0.62, 0.85)):
        i = int(np.searchsorted(s, q))
        w = _n(T[i])
        front = -_n(np.cross(w, (1.0, 0, 0)))
        if front[1] * 1.0 + front[2] > 0:
            front = -front
        c = P[i] + front * (r[i] * 0.42)
        # a shallow lens across the throat, its upper edge tucked under the next one
        tilt = _n(w + front * 0.28)
        M = np.stack([np.array([1.0, 0, 0]), np.cross(tilt, (1.0, 0, 0)), tilt], 1)
        f.add(Ellipsoid(c, (r[i] * 0.8, r[i] * 0.7, 0.34), M), k=0.06)


def _ears(c, R):
    ops = []
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    for sx in (-1, 1):
        M = R @ rot_matrix(-12, sx * 28, sx * 24)
        o = P((sx * 1.02, 0.35, 1.05))
        t = config.fdm_pick(0.26, 0.36)
        ops.append(("add", Ellipsoid(o, (0.62, t, 0.72), M), 0.22))
        ops.append(("sub", Ellipsoid(o + M @ np.array([0, -t * 1.05, 0.08]), (0.4, t * 0.75, 0.46), M), 0.08))
    return ops


def _palette(H):
    """A broken cosmetic palette leaning out of the rock: a shield-shaped slab, raised rim, round grinding well."""
    c = np.array([12.6, -13.2, H + 1.9])
    n = _n(np.array([0.1, -0.72, 0.62]))  # the face looks out over the front edge
    v0 = _n(np.array([0.35, 0.55, 0.75]))
    v0 = _n(v0 - n * float(v0 @ n))
    M = np.stack([np.cross(v0, n), v0, n], 1)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        half = 3.4 - 0.05 * (v - 2.0) ** 2  # outline, narrowing to the foot
        side = np.maximum(np.abs(u) - half, np.abs(v) - 4.6)
        brk = 0.75 * v + 0.66 * u - 3.3 + 0.3 * np.sin(2.6 * (u - v))  # the snapped upper corner
        out = np.maximum(side, brk)
        slab = smax(out, np.abs(w) - 0.75, 0.2)
        r = np.sqrt(u * u + (v + 0.2) ** 2)
        well = smax(r - 1.25, 0.35 - w, 0.15)
        field_ = smax(np.maximum(side + 0.55, 1.85 - r), 0.5 - w, 0.12)  # sunk field inside the rim and round the well's ring
        return smax(smax(slab, -well, 0.1), -field_, 0.1) * 0.9
    f = Field(c - 6.2, c + 6.2, config.vox(0.1))
    f.add(Func(fn, c - 6.0, c + 6.0))
    for u, v in ((-2.0, 2.0), (2.0, 1.3), (-1.7, -2.6), (1.7, -2.6)):  # worn relief figures in the sunk field
        o = c + M @ np.array([u, v, 0.5])
        f.add(Ellipsoid(o, (0.42, 0.85, 0.28), M @ rot_matrix(0, 0, 20 * u)), k=0.1)
        f.add(Sphere(o + M @ np.array([0.1 * u, 1.0, 0]), 0.36), k=0.1)
    f.add(Ellipsoid((c[0], c[1] + 0.6, H), (4.4, 3.0, 1.0)), k=0.5)  # rock and silt banked against it
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    return f.to_manifold()


def _leash(g):
    """Collar and snapped leash, in the 25 mm frame."""
    r = config.fdm_pick(0.27, 0.34)
    P, rn = _neck(g)
    i = 34
    w = _n(np.gradient(P, axis=0)[i])
    x = np.array([1.0, 0, 0])
    y = np.cross(w, x)
    Rr = rn[i] + r * 0.55
    ring = [P[i] + (x * math.cos(a) + y * math.sin(a)) * Rr for a in np.linspace(0, 2 * math.pi, 33)]
    ops = rope_ops(ring, r)
    front = y if y[1] < 0 else -y
    k = P[i] + _n(front + x * 0.75) * (Rr + 0.2)
    ops.append(("add", Ellipsoid(k, (0.52, 0.5, 0.55)), 0.08))  # knot
    ops.append(("add", Tube([k, k + np.array([0.45, -0.25, 0.35]), k + np.array([0.75, -0.3, 0.05])], [r, r, r * 0.9]), 0.08))
    fall = pa.catmull([tuple(k), (k[0] + 0.45, k[1] - 0.7, g + 8.4), (k[0] + 1.3, k[1] - 0.9, g + 4.2), (3.4, -7.7, g + 0.9),
                       (4.6, -7.6, g + 0.25), (6.2, -6.2, g + 0.25), (6.3, -4.6, g + 0.25)], n=70)[0]
    ops += [("add", Tube(fall, [r * 0.62] * len(fall)), 0.05)] + rope_ops(fall, r)
    e, d = fall[-1], _n(fall[-1] - fall[-4])
    for a in (-38, 0, 38):  # frayed end
        dd = rot_matrix(0, 0, a) @ d
        ops.append(("add", Tube([e, e + dd * 0.55, e + dd * 1.05 + np.array([0, 0, -0.08])],
                                [config.r_feature(0.2), config.r_feature(0.17), config.r_feature(0.13)]), 0.08))
    return ops


def build(seed=6363):
    with _true_scale():
        fig, H50 = _figure(seed)
    base, _ = textured_base(50.0, "rocky", seed=seed)
    return base + _palette(H50) + fig


def _figure(seed):
    global HEAD_TOP
    _, H, _ = base_dims(25.0)
    _, H50, _ = base_dims(50.0)
    g = H + 0.15
    saved = pa.skeleton, pa.head_ops, pa.textured_base, pa.spine_noise
    hc = np.array([0.25, -8.1, g + 20.3])
    hR = rot_matrix(14.0, 0.0, 10.0)

    def skeleton(gg):
        S = saved[0](gg)
        S["head_c"], S["head_R"] = hc, hR
        return S

    def head_ops(c, R, s=1.0, jaw_open=30.0):
        body, det, _old, info = saved[1](c, R, s=s, jaw_open=24.0)
        body.append(("add", Ellipsoid(c + R @ np.array([0, 0.55, -0.4]), (1.4, 1.15, 0.95), R), 0.7))  # cheeks run back to the neck
        P, r = _neck(g)
        body.append(("add", Tube(P, r, exact=True), 0.9))
        body.append(("add", Ellipsoid((0, -4.45, g + 9.2), (1.7, 1.75, 2.3), rot_matrix(8, 0, 0)), 1.0))  # brisket, filled up into the neck
        body.append(("add", Ellipsoid((0, -3.9, g + 7.0), (1.6, 1.5, 1.6)), 1.0))  # and down between the forelegs
        return body, det, _ears(c, R), info

    def noise(f, amp, cell, sd, band_w=0.6):
        saved[3](f, amp, cell, sd, band_w=band_w)
        _scutes(f, g)
        _coat(f, g, sd)
        f.apply_ops(_leash(g))

    orig_meta = dict(pa.META)
    try:
        pa.skeleton, pa.head_ops, pa.spine_noise = skeleton, head_ops, noise
        pa.textured_base = lambda D, kind, seed=0: (_NoBase(), H)
        fig = pa.build(seed)
    finally:
        pa.skeleton, pa.head_ops, pa.textured_base, pa.spine_noise = saved
        pa.META.clear()
        pa.META.update(orig_meta)
    HEAD_TOP = float((hc[2] + 1.3 - H) * SCALE)
    return fig.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50)), H50


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/serpopard.py",
#  "items": [
#   {"id": "detail:serpopard", "name": "Serpopard", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/serpopard.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "hills"],
#     "features": ["feline head", "leopard rosettes", "ringed tail", "serpentine neck"],
#     "gear": ["rope collar", "snapped leash"],
#     "origin": ["egyptian", "mesopotamian"],
#     "pose": ["stalking, neck reared in an s-curve"],
#     "race": ["serpopard"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
