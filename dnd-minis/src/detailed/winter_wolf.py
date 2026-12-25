"""Winter Wolf, Large, 50 mm base: a huge, shaggy, frost-white wolf of the frozen north stalking over a
snowfield, its breath a billowing cone of freezing mist pouring from its jaws and spreading over the snow,
icicles hanging thick from its ruff, jaw and belly, its eyes glowing ice, the snow around it crusted with
jagged ice and the bones of an earlier kill.

Body: the Wolf (`wolf.build(body_only=True)`: its torso, legs, paws, tail, head, ears and its full
directional lock fur), with a longer, shaggier winter coat and a bigger ruff and mane (its `coat` and
`ruff` multipliers), built in the 25 mm frame and scaled x1.9 onto the 50 mm base, like the Androsphinx.
Eyes: the sockets deepened into the skull, with a bead of glowing ice set in each. The upper fangs are
enlarged. Frost: large icicles hanging off the ruff, bib, jaw and belly fur, with frost clumping the fur
tips. The freezing breath is a billowing cone of mist (a `Func` cone flaring as it falls, churned by noise,
wound with soft swirls and studded with frost crystals) pouring from the jaws onto the snow, where it
pools and throws out frost spears.

Base: a layer of wind-crusted snow over the base, trodden with paw prints, with soft drifts, jagged ice
shards, frozen ribs and the skull of a kill.

Engraved HP 75 (SRD 5.1 Winter Wolf).

Conventions: millimetres, Z up, the wolf faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed import wolf
from detailed.canine import _n
from detailed.parts import bone_ops, rib_ops, skull_ops

SCALE = 1.9
META = {"name": "Winter Wolf", "diam": 50.0, "size": "L", "height": 34.0, "color": (226, 232, 238)}
TAGS = {"category": "monster", "race": "winter wolf", "creature_type": "monstrosity", "role": "hunter",
        "weapons": ["bite", "cold breath"], "gear": [], "armor": "none",
        "features": ["shaggy fur", "icicles", "frost breath", "fangs"], "pose": "stalking, breathing frost"}
TOP = None


def build(seed=1075):
    global TOP
    D = META["diam"]
    R, H50, R_top = base_dims(D)
    R25, H25, _ = base_dims(25.0)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    body = wolf.build(seed=21, body_only=True, coat=config.fdm_pick(1.45, 1.3), ruff=1.3).scale((SCALE, SCALE, SCALE)).translate((0.0, 0.0, H50 - SCALE * H25))  # shaggy winter coat, big mane
    S = wolf.skeleton(H25)
    W = lambda p: np.array([p[0] * SCALE, p[1] * SCALE, (p[2] - H25) * SCALE + H50])  # noqa: E731  25 mm frame -> 50 mm
    hc = W(S["head_c"])
    hR = S["head_R"]
    TOP = float(wolf.HEAD_TOP * SCALE) if wolf.HEAD_TOP is not None else None
    st = lambda q: np.array([q[0], q[1] + 0.16 * min(0.0, q[1] + 1.5), q[2]])  # noqa: E731  the Wolf head's muzzle stretch
    HP = lambda q: W(S["head_c"] + hR @ st(np.asarray(q, float)))  # noqa: E731  a Wolf-head point, in the 50 mm frame
    g = S["g"]
    # ---- ice-glow eyes: the sockets deepened into the skull, a bright, bulging bead of ice set in each
    sk = []
    for sx in (-1, 1):
        sk.append(("add", Sphere(HP((sx * 0.3, -1.05, 0.32)), 0.62), 0.0))
    socket = field_from_ops(sk, config.vox(0.1), pad=0.4).to_manifold()
    body = body - socket
    # ---- the freezing breath: a billowing cone of mist pouring from the jaws, swirling, studded with frost
    # crystals, spreading across the snow where it lands
    mouth = HP((0, -4.3, -1.25))
    land = np.array([mouth[0] + 2.0, mouth[1] + 7.5, H50 + 0.4])  # falling back under the jaws, clear of the rim
    ax = land - mouth
    L = float(np.linalg.norm(ax))
    axn = ax / L
    r0, r1 = 1.0, 5.2

    def cone_fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.stack([X - mouth[0], Y - mouth[1], Z - mouth[2]], -1)
        t = d @ axn
        u = np.clip(t / L, 0.0, 1.0)
        rad = np.sqrt(np.maximum((d * d).sum(-1) - t * t, 0.0))
        rc = r0 + (r1 - r0) * u ** 1.4  # billowing out as it falls
        return np.maximum((rad - rc) * 0.95, np.maximum(-t - 0.6, t - L - 0.6))
    lo = np.minimum(mouth, land) - r1 - 1.5
    hi = np.maximum(mouth, land) + r1 + 1.5
    ops = [("add", Func(cone_fn, lo, hi), 0.0),
           ("add", Ellipsoid(land + np.array([0, 0, 0.2]), (6.5, 5.5, 1.3)), 1.4)]  # the mist pooling across the snow
    frost = Field(np.maximum(lo - 2.5, [-R_top, -R_top, H50 - 0.7]), np.minimum(hi + 2.5, [R_top, R_top, H50 + 60]), config.vox(0.14))
    frost.apply_ops(ops)
    band = np.nonzero(np.abs(frost.d) < 0.9)
    Pk = frost.lo + frost.h * np.stack(band, 1).astype(np.float64)
    nb, nb2 = Noise3(2.6, seed + 4), Noise3(1.1, seed + 5)
    frost.d[band] = (frost.d[band] + 0.55 * nb(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.2 * nb2(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)  # billows
    sd_ = _n(np.cross(axn, (0, 0, 1.0)))
    su_ = np.cross(axn, sd_)
    for ph in (0.0, 2.1, 4.2):  # swirls winding down round the cone
        pts = []
        for u in np.linspace(0.05, 0.95, 16):
            a = ph + 2 * math.pi * 1.3 * u
            rc = r0 + (r1 - r0) * u ** 1.4
            pts.append(mouth + axn * L * u + (sd_ * math.cos(a) + su_ * math.sin(a)) * rc * 0.92)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            frost.add(Cone(q0, q1, 0.55, 0.55), k=0.45)  # a soft rolled swirl in the vapour
    crng = np.random.default_rng(seed + 6)
    for _ in range(16):  # frost crystals: hexagonal spikes standing out of the mist
        u = crng.uniform(0.15, 1.0)
        a = crng.uniform(0, 2 * math.pi)
        rc = r0 + (r1 - r0) * u ** 1.4
        dv = sd_ * math.cos(a) + su_ * math.sin(a)
        q = mouth + axn * L * u + dv * rc * 0.9
        out = _n(dv + crng.normal(size=3) * 0.3)
        frost.add(Cone(q, q + out * crng.uniform(1.2, 2.2), 0.5, rf(0.34)), k=0.06)
    for j in range(12):  # radial frost spears spreading over the snow from the landing pool
        a = 2 * math.pi * j / 12 + crng.uniform(-0.15, 0.15)
        q = land + np.array([5.0 * math.cos(a), 4.2 * math.sin(a), -0.2])
        frost.add(Cone(q, q + np.array([1.8 * math.cos(a), 1.6 * math.sin(a), 0.9]), config.fdm_pick(0.55, 0.7), rf(0.34)), k=0.1)
    # ---- icicles: larger and many more, off the ruff, the jaw, the bib and the belly fur, with frost
    # clumping the fur tips they hang from
    anchors = [W((sx * 1.6, -4.6, g + 12.6)) for sx in (-1, 1)] + [W((0.0, -5.2, g + 11.0)), W((0.6, -5.0, g + 11.6)), W((-0.6, -5.0, g + 11.6))]
    anchors += [W((sx * 1.4, -3.2, g + 13.0)) for sx in (-1, 1)] + [W((sx * 2.2, -4.0, g + 12.0)) for sx in (-1, 1)]
    anchors += [W((sx * 0.7, y, g + 8.4)) for sx in (-1, 1) for y in (-2.2, -0.6, 1.0)]  # belly fur
    anchors += [HP((sx * 0.7, -2.6, -1.9)) for sx in (-1, 1)]  # jaw
    for a in anchors:
        for j in range(4):
            q = a + np.array([crng.uniform(-1.0, 1.0), crng.uniform(-0.8, 0.8), crng.uniform(-1.0, -0.2)])
            ln = crng.uniform(2.4, 4.4)
            frost.add(Sphere(q + np.array([0, 0, 0.9]), 0.85), k=0.2)  # frost clump at the fur tip
            frost.add(Cone(q + np.array([0, 0, 1.0]), q - np.array([0, 0, ln]), 0.95, rf(0.36)), k=0.12)
    # ---- the glowing ice eyes and enlarged fangs
    for sx in (-1, 1):
        frost.add(Sphere(HP((sx * 0.3, -1.12, 0.32)), 0.46), k=0.04)
        frost.add(Cone(HP((sx * 0.45, -4.1, -0.85)), HP((sx * 0.42, -4.3, -2.1)), 0.55, rf(0.32)), k=0.06)  # upper fang
    Xf, Yf, Zf = frost.grid()
    frost.d = np.maximum(frost.d, (H50 - 0.3) - np.broadcast_to(Zf, frost.d.shape)).astype(np.float32)
    frost.d = np.maximum(frost.d, np.sqrt(np.broadcast_to(Xf, frost.d.shape) ** 2 + np.broadcast_to(Yf, frost.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    m_frost = frost.to_manifold()
    keep = None
    for p in m_frost.decompose():
        keep = p if keep is None else keep + p
    # ---- snowfield: drifts, jagged ice shards, the bones of a kill
    # a layer of snow over the whole base, its surface wind-crusted, with the wolf's paw prints trodden in
    def snow_fn(X, Y, Z):
        r_ = np.sqrt(X * X + Y * Y)
        return Z - (H50 - 0.2 + 0.75 * np.clip((R_top - 1.0 - r_) / 2.0, 0.0, 1.0))  # tapering into the rim
    gops = [("add", Func(snow_fn, (-R_top, -R_top, H50 - 0.6), (R_top, R_top, H50 + 1.2)), 0.0)]
    for c, r in (((-14.0, 10.0), 4.6), ((15.0, 12.0), 4.0), ((16.0, -10.0), 3.4), ((-15.0, -12.0), 3.6)):
        gops.append(("add", Ellipsoid((c[0], c[1], H50 - 0.6), (r * 1.4, r, 1.8)), 0.8))
    for _ in range(4):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(12.0, 20.0)
        cc = np.array([r * math.cos(a), r * math.sin(a), H50 - 0.4])
        for j in range(3):
            d = _n(np.array([rng.normal() * 0.5, rng.normal() * 0.5, 1.0]))
            ln = rng.uniform(2.4, 4.4)
            gops += [("add", Cone(cc, cc + d * ln * 0.7, 0.9, 0.75), 0.1), ("add", Cone(cc + d * ln * 0.7, cc + d * ln, 0.75, rf(0.34)), 0.05)]
    kc = np.array([-12.0, 16.0, H50 + 0.2])
    Rr = rot_matrix(90, 0, 20)
    for j in range(4):
        gops += rib_ops(kc + rot_matrix(0, 0, 20) @ np.array([1.3 * j, 0, -1.4]), Rr, 2.8, 0.2, 2.9, r=0.5)
    gops += skull_ops(np.array([-18.0, 4.0, H50 + 1.4]), yaw=60.0, pitch=-10.0, scale=1.3)
    gops += bone_ops(np.array([6.0, 18.0, H50 + 0.5]), np.array([11.0, 15.0, H50 + 0.5]), r=0.6, knob=1.0)
    prng = np.random.default_rng(seed + 8)
    for j, (x, y, yaw) in enumerate(((5.5, 14.0, 10), (2.6, 17.5, 8), (6.8, 19.5, 12), (-6.0, 13.0, -5), (-8.2, 17.0, -8))):  # paw prints
        Rp_ = rot_matrix(0, 0, yaw)
        c = np.array([x, y, H50 + 0.6])
        gops.append(("sub", Ellipsoid(c, (0.95, 1.15, 0.5), Rp_), 0.1))  # heel pad
        for k_ in range(4):
            a = math.radians(-54 + 36 * k_)
            gops.append(("sub", Ellipsoid(c + Rp_ @ np.array([1.45 * math.sin(a), -1.4 - 0.4 * math.cos(a), 0]), (0.42, 0.5, 0.45), Rp_), 0.06))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    band = np.abs(ground.d) < 0.4  # wind crust: a fine rippled, pitted frost texture over the snow
    Xb, Yb, Zb = (np.broadcast_to(A_, ground.d.shape)[band] for A_ in (Xg, Yg, Zg))
    ncr = Noise3(0.9, seed + 10)
    ground.d[band] = (ground.d[band] + 0.08 * ncr(Xb, Yb, Zb) + 0.05 * np.sin(1.6 * Xb + 0.7 * Yb + 2.0 * ncr(Xb * 0.3, Yb * 0.3, Zb))).astype(np.float32)
    ground.d = np.maximum(ground.d, (H50 - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)  # (under the snow layer)
    out = base + ground.to_manifold() + body
    if keep is not None:
        out = out + keep
    parts = out.decompose()
    if len(parts) > 1:  # drop any frost crumb that does not touch the wolf or the ground
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/winter_wolf.py",
#  "items": [
#   {"id": "detail:winter_wolf", "name": "Winter Wolf", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/winter_wolf.jpg", "hp": 75, "armor_class": 13, "challenge": 3.0, "stat_block": "Winter Wolf (SRD 5.1)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["cold", "piercing"],
#     "environment": ["arctic"],
#     "features": ["fangs", "frost breath", "icicles", "shaggy fur"],
#     "immunity": ["cold"],
#     "pose": ["stalking, breathing frost"],
#     "race": ["winter wolf"],
#     "role": ["hunter"],
#     "weapons": ["bite", "cold breath"]}}
#  ]}
# ///
