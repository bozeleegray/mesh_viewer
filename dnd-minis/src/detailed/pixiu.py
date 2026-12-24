"""Pixiu, Medium, 25 mm base: the winged guardian beast of Chinese legend, with the head of a Chinese dragon on
the body of a lion, protruding eyes, sharp teeth, deer-like antlers (one on the male, the tianlu, who goes
out into the world to search for gold; two on the female, the bixie) and a split tail hanging low over its
rear. It has a voracious appetite for gold, silver and jewels alone, and brings its master money in its mouth.
Stone pixiu guarded the tombs of Han emperors. This is a tianlu guarding a tomb hoard: one antler, a cash
coin held in its jaws, wings spread, one forepaw set on a silver ingot among scattered coins.

Built on the Lion (`lion.py`) at its own Medium scale (the lion's 1.9x enlargement switched off), with:
- Head (`head_ops` here, in place of the lion's): a dragon's head with a long snout and bulbous nose, heavy
  swept brows, protruding eyes, fangs and rows of sharp teeth, a pair of curling whiskers and a beard; one
  branching antler rising from the crown; a square-holed coin held upright between the front teeth.
- Wings: the Gynosphinx's feathered wings (`myth_kit.wing_ops`), scaled down and raised from the shoulders.
- Tail: the lion's tail set to hang straight down behind the haunches, forked at the end into two tufts.
- Ground, added to the lion's rocky top: a silver ingot under the raised forepaw, another ingot, a stack and
  scatter of cash coins. The lion's boulder, bone and grass tufts stay.

FDM: wing feathers thickened more; no square holes cut through the coins.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed import lion
from detailed.canine import FlatCone, _n, _tip
from detailed.chuul import Cyl
from detailed.myth_kit import wing_ops
from detailed.nian import _Bounds
from detailed.parts import bezier_tube_ops

META = {"name": "Pixiu", "diam": 25.0, "size": "M", "height": 15.0, "color": (190, 160, 96)}
TAGS = {"category": "monster", "race": "pixiu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["bite", "claws"], "gear": ["coin"], "armor": "none",
        "features": ["dragon head", "single antler", "wings", "protruding eyes", "fangs", "forked tail", "gold"],
        "pose": "stalking, paw on a silver ingot, coin in its jaws"}
TAIL = [(0.0, 7.3, 8.5), (0.0, 8.3, 7.7), (0.0, 8.9, 6.4), (0.0, 9.1, 5.0), (0.0, 9.1, 3.9)]


def _ingot(ops, c, a, k=1.0):
    """A boat-shaped silver ingot: a hull with upturned ends and a domed centre."""
    iR = rot_matrix(0, 0, a)
    ops.append(("add", Ellipsoid(c, np.array([1.25, 0.75, 0.48]) * k, iR), 0.0))
    for e in (-1, 1):
        ops.append(("add", Ellipsoid(c + iR @ np.array([e * 1.0, 0, 0.42]) * k, np.array([0.42, 0.66, 0.34]) * k,
                                     iR @ rot_matrix(0, -e * 30, 0)), 0.25 * k))
    ops.append(("add", Ellipsoid(c + np.array([0, 0, 0.48]) * k, np.array([0.48, 0.44, 0.42]) * k), 0.15 * k))


def _coin(ops, c, R, r=0.85, t=None, hole=True):
    t = config.fdm_pick(0.32, 0.5) if t is None else t
    ax = R @ np.array([0, 0, 1.0])
    ops.append(("add", Cyl(c, c + ax * t, r, r), 0.03))
    if hole:
        ops.append(("sub", Box(c + ax * t * 0.5, (0.22, 0.22, t + 0.3), 0.03, R), 0.02))


def head_ops(c, R, s=1.0, jaw_open=24.0):
    """A Chinese dragon's head (local -Y forward, +X the figure's left) with one antler and a coin in its
    jaws. Returns (body ops, detail ops, ear, antler, wing and tail-fork ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf, rh = config.r_feature, config.r_haft
    body, det, late = [], [], []
    body += [("add", E((0, 0.3, 0.2), (1.25, 1.35, 1.1)), 0.0),  # cranium
             ("add", E((0, -0.6, 0.5), (1.0, 0.8, 0.62)), 0.4 * s),  # forehead
             ("add", E((0, -1.7, -0.1), (0.8, 1.3, 0.55)), 0.4 * s),  # long snout
             ("add", E((0, -2.75, 0.02), (0.74, 0.55, 0.5)), 0.3 * s)]  # bulbous end of the snout
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.0, -0.6, -0.3), (0.6, 0.9, 0.65)), 0.4 * s))  # cheeks
    body.append(("sub", E((0, -1.9, -0.68), (0.66, 1.5, 0.25), rot_matrix(jaw_open * 0.45, 0, 0)), 0.1 * s))  # gape
    piv = np.array([0, -0.3, -0.62])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))  # noqa: E731
    Rj = R @ Rj0
    body.append(("add", Ellipsoid(J((0, -1.5, -0.82)), np.array([0.7, 1.25, 0.32]) * s, Rj), 0.3 * s))  # lower jaw
    body.append(("add", Ellipsoid(J((0, -2.5, -0.82)), np.array([0.45, 0.42, 0.3]) * s, Rj), 0.2 * s))  # chin
    body.append(("add", Ellipsoid(J((0, -1.5, -0.62)), np.array([0.42, 0.95, 0.14]) * s, Rj), 0.08 * s))  # tongue
    # ---- details: nose, brows, protruding eyes, teeth, whiskers, beard
    for sx in (-1, 1):
        det.append(("add", Sphere(P((sx * 0.32, -3.0, 0.22)), 0.3 * s), 0.1 * s))  # nostril bulbs
        det.append(("sub", Sphere(P((sx * 0.34, -3.26, 0.2)), rf(0.1 * s)), 0.03 * s))
        det.append(("add", E((sx * 0.62, -1.05, 0.95), (0.5, 0.38, 0.24), rot_matrix(0, -sx * 18, 0)), 0.15 * s))  # swept brows
        ec = np.array([sx * 0.74, -1.0, 0.48])
        det.append(("add", Sphere(P(ec), 0.44 * s), 0.05 * s))  # protruding eyeball
        det.append(("add", E(ec + np.array([0, 0.05, 0.28]), (0.5, 0.36, 0.14), rot_matrix(0, -sx * 12, 0)), 0.06 * s))  # upper lid
        if not config.FDM:
            det.append(("sub", Sphere(P(ec + np.array([sx * 0.08, -0.42, 0.0])), 0.12 * s), 0.03 * s))  # pupil
        # fangs, upper and lower, and rows of sharp teeth
        det.append(("add", Cone(P((sx * 0.5, -2.55, -0.55)), P((sx * 0.48, -2.5, -1.25)), rf(0.18 * s), _tip(0.06 * s)), 0.04 * s))
        det.append(("add", Cone(J((sx * 0.42, -2.35, -0.7)), J((sx * 0.42, -2.4, -0.15)), rf(0.16 * s), _tip(0.06 * s)), 0.04 * s))
        for k in range(4):
            yk = -2.1 + 0.36 * k
            det.append(("add", Cone(P((sx * 0.62, yk, -0.58)), P((sx * 0.62, yk, -0.88)), rf(0.11 * s), _tip(0.05 * s)), 0.03 * s))
            det.append(("add", Cone(J((sx * 0.55, yk + 0.12, -0.7)), J((sx * 0.55, yk + 0.12, -0.45)), rf(0.1 * s), _tip(0.05 * s)), 0.03 * s))
        # whiskers: from the sides of the snout, curling back and down
        w0 = P((sx * 0.62, -2.55, -0.15))
        det += bezier_tube_ops(w0, P((sx * 1.4, -2.3, -0.45)), P((sx * 1.75, -1.4, -0.95)), rf(0.2 * s), rf(0.16 * s), n=7, k=0.05 * s)
        det.append(("add", Sphere(P((sx * 1.75, -1.4, -0.95)), rf(0.2 * s)), 0.04 * s))
    det.append(("add", Cone(J((0, -2.35, -1.05)), J((0, -1.75, -2.1)), 0.38 * s, rf(0.18 * s)), 0.15 * s))  # beard
    # the coin, held upright between the front teeth
    coin_c = P((0, -2.72, -0.72))
    cR = R @ rot_matrix(90, 0, 0)  # disc facing forward
    _coin(det, coin_c - (R @ np.array([0, 0.15, 0])), cR, r=0.72 * s, t=2 * rf(0.15 * s), hole=not config.FDM)
    # ears: small and pointed, swept back
    t = config.fdm_pick(0.6, 1.1)
    for sx in (-1, 1):
        b0, tip = P((sx * 1.0, 0.55, 0.75)), P((sx * 1.75, 1.35, 1.25))
        opening = R @ _n((sx * 0.5, -0.7, 0.4))
        late.append(("add", FlatCone(b0, tip, 0.5 * s, rf(0.2 * s), t, side=np.cross(opening, tip - b0), rr=0.3 * t), 0.2 * s))
    # one antler from the crown: a beam rising and sweeping back, two tines forward
    a0, a1, a2 = P((0, -0.25, 1.05)), P((0, 0.15, 2.9)), P((0, 1.5, 4.1))
    late += bezier_tube_ops(a0, a1, a2, 0.36 * s, rf(0.19 * s), n=12, k=0.15 * s)
    for tt, d, ln in ((0.38, (0, -0.65, 0.95), 1.35), (0.7, (0, -0.35, 1.0), 1.05)):
        q = (1 - tt) ** 2 * a0 + 2 * (1 - tt) * tt * a1 + tt * tt * a2
        late.append(("add", Cone(q, q + (R @ _n(d)) * ln * s, rf(0.24 * s), rf(0.16 * s)), 0.08 * s))
    body.append(("add", _Bounds(np.minimum(a0, a2) - 1.0, np.maximum(a1, a2) + 1.0), 0.0))
    # ---- wings, raised from the shoulders, and the fork of the tail (world positions of the lion's frame)
    g = C[2] - 8.2  # lion.skeleton: head_c z = g + 8.2
    grow = config.fdm_pick(0.3, 0.85)
    for sx in (-1, 1):
        root = np.array([sx * 1.35, -2.4, g + 10.2])
        wops = wing_ops(sx, root, rot_matrix(0, sx * 8, sx * 38), s=0.6, grow=grow)  # swept back, half raised
        late += wops
        wb = [p.bbox() for op, p, k in wops if op == "add"]
        body.append(("add", _Bounds(np.min([b[0] for b in wb], 0), np.max([b[1] for b in wb], 0)), 0.0))
        late.append(("add", Ellipsoid(root + np.array([sx * 0.2, 0.2, -0.3]), (0.75, 1.3, 0.75), rot_matrix(-20, 0, 0)), 0.4))  # wing root
    fork = np.array([0.0, 9.05, g + 4.9])
    for sx in (-1, 1):
        e = fork + np.array([sx * 0.85, 0.35, -1.7])
        late.append(("add", Cone(fork, e, rh(0.42), rh(0.36)), 0.2))
        late.append(("add", Ellipsoid(e + np.array([sx * 0.1, 0.1, -0.35]), (0.5, 0.45, 0.8), rot_matrix(0, sx * 18, 0)), 0.2))
        late.append(("add", Cone(e + np.array([sx * 0.15, 0.1, -0.9]), e + np.array([sx * 0.3, 0.15, -1.6]), 0.36, rh(0.12)), 0.15))
    info = {"eyes": [], "nose": P((0, -3.0, 0.1)), "skull": P((0, 0.6, 0.4)), "muzzle": P((0, -1.8, -0.2))}
    return body, det, late, info


def _skeleton_factory(orig):
    def skeleton(g):
        S = orig(g)
        S["head_R"] = rot_matrix(-12.0, 0.0, 8.0)  # head up a little, the coin shown
        return S
    return skeleton


def _scene_factory(tb):
    def scene(D, kind, seed=0):
        from detailkit.bases import base_dims
        R, H, R_top = base_dims(D)
        rng = np.random.default_rng(seed + 5)
        ops = []
        _ingot(ops, np.array([2.05, -4.75, H + 0.75]), 12, k=1.15)  # under the raised forepaw
        _ingot(ops, np.array([6.6, -1.4, H + 0.55]), -40, k=0.95)
        for j in range(5):  # a stack of coins
            _coin(ops, np.array([6.4 + rng.uniform(-0.1, 0.1), -6.0 + rng.uniform(-0.1, 0.1), H + j * config.fdm_pick(0.34, 0.5)]),
                  rot_matrix(0, 0, rng.uniform(0, 90)), hole=j == 4 and not config.FDM)
        for (x, y, a) in ((4.4, -8.4, 20), (8.2, -4.2, 65), (0.2, -9.4, 5), (7.6, 2.6, 40), (-2.4, -9.0, 75),
                          (3.6, 8.6, 12)):
            tilt = rot_matrix(rng.uniform(-8, 8), rng.uniform(-8, 8), a)
            _coin(ops, np.array([x, y, H - 0.05]), tilt, hole=not config.FDM)
        gf = field_from_ops(ops, config.vox(0.07), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        Xg, Yg, _ = gf.grid()
        gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
        b, info = tb(D, kind, seed=seed)
        return b + gf.to_manifold(), info
    return scene


def build(seed=8888):
    orig = (lion.head_ops, lion.skeleton, lion.textured_base, lion.TAIL, lion.SCALE, dict(lion.META))
    try:
        lion.head_ops = head_ops
        lion.skeleton = _skeleton_factory(orig[1])
        lion.textured_base = _scene_factory(orig[2])
        lion.TAIL = TAIL
        lion.SCALE = 1.0
        lion.META.update(META)
        m = lion.build(seed)
    finally:
        lion.head_ops, lion.skeleton, lion.textured_base, lion.TAIL, lion.SCALE = orig[:5]
        lion.META.clear()
        lion.META.update(orig[5])
    parts = m.decompose()
    if len(parts) > 1:
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the shoulders above the base top (wings and antler excluded)."""
    return lion.TOP
