"""Cadejo, Large, 50 mm base: the night spirit of Central American and Mexican (Latin American) folklore, a
huge, shaggy black dog that wanders isolated roads at night. The black cadejo is described as a large
black dog with red eyes like embers that drags heavy chains; Costa Rican versions add goat legs and
jaguar teeth, and its footsteps sound like a goat's. Here it stalks along a lonely road, head low and
jaws parted, a heavy chain hanging from its neck and trailing behind it in the dust.

Body on the Cù-sìth's frame (`cu_sith.py`): the Dire Wolf's legs and regional lock fur (`dire_wolf.py`)
and the Wolf's long head (`wolf.py`), with the coat shaggy all over (thick, very long black fur).

Built here:
- Head: lowered and thrust forward, the jaws open; long upper fangs (the jaguar teeth) and domed eyes
  standing proud of the sockets (to paint as embers).
- Goat hooves in place of paws: a cloven hoof of two claws with a cleft between them and two dewclaws
  behind, on a slender pastern.
- The chain: a loop of heavy links round the neck, sunk into the ruff; a length of chain hangs from it
  outside the left foreleg to the ground and trails back along the road.
- The tail: thick and shaggy, hanging low behind.
- Ground (earth base): the road, with two cart ruts, cloven goat prints behind the hound, a roadside
  wooden cross on a cairn of stones (in a Costa Rican tale the cross drives the cadejo away) and a dropped
  bottle (in Guatemala and El Salvador the white cadejo guards drunkards on the road).

FDM: shallower lock tiers in the fur, a heavier chain wire, and the chain and bottle sunk a little
deeper into the ground.

Folklore spirit (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import _n, _tip, fur_pass, surface_details
from detailed.chain_devil import Link
from detailed.dire_wolf import foreleg_ops, hindleg_ops, lerp
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops
from detailed.wolf import ear_ops, head_ops

META = {"name": "Cadejo", "diam": 50.0, "size": "L", "height": 30.0, "color": (62, 62, 68)}
TAGS = {"category": "monster", "race": "cadejo", "creature_type": "fiend", "role": "night spirit",
        "weapons": ["bite"], "gear": ["chain"], "armor": "none",
        "features": ["giant dog", "shaggy coat", "ember eyes", "goat hooves", "fangs", "chain", "fur", "road", "cross"],
        "pose": "stalking, head low, jaws parted"}
HEAD_TOP = None


def _chain(f, pts, r, hl, wire, k=0.03, start=0):
    """Interlocked oval links (`chain_devil.Link`) along a polyline, each turned at right angles to the last."""
    pitch = 2.0 * (hl + r - wire) * 0.92
    P = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = np.r_[0, np.cumsum(seg)]
    n = max(2, int(L[-1] / pitch))
    for i in range(n + 1):
        u = L[-1] * i / n
        j = min(np.searchsorted(L, u, side="right") - 1, len(P) - 2)
        t = (u - L[j]) / max(seg[j], 1e-9)
        c = P[j] + (P[j + 1] - P[j]) * t
        tg = _n(P[j + 1] - P[j])
        side = _n(np.cross(tg, (0, 0, 1))) if abs(tg[2]) < 0.95 else np.array([1.0, 0, 0])
        if (i + start) % 2:
            side = np.cross(tg, side)
        f.add(Link(c, tg, side, r, hl, wire), k=k)


def hoof_ops(e, g, s=1.3):
    """Cloven goat hoof under the pastern end e (ground at g): body ops (the pastern) and detail ops (the
    two claws, the cleft between them and the dewclaws behind)."""
    e = np.asarray(e, float)
    x, y = e[0], e[1]
    body = [("add", Cone(e, (x, y - 0.35 * s, g + 1.35 * s), 0.62 * s, 0.7 * s), 0.3)]
    det = [("add", Ellipsoid((x, y - 0.3 * s, g + 1.3 * s), (1.0 * s, 0.95 * s, 0.32 * s)), 0.25)]  # coronet
    for cx in (-1, 1):
        det.append(("add", Ellipsoid((x + cx * 0.5 * s, y - 0.7 * s, g + 0.7 * s), (0.55 * s, 1.05 * s, 0.82 * s),
                                     rot_matrix(-18, 0, cx * 4)), 0.12))  # claw
        det.append(("add", Cone((x + cx * 0.45 * s, y - 0.9 * s, g + 0.65 * s), (x + cx * 0.36 * s, y - 1.75 * s, g + 0.22 * s),
                                0.48 * s, 0.22 * s), 0.12))  # the toe of the claw
        det.append(("add", Cone((x + cx * 0.42 * s, y + 0.55 * s, g + 1.6 * s), (x + cx * 0.48 * s, y + 0.95 * s, g + 1.0 * s),
                                0.26 * s, config.r_feature(0.14 * s)), 0.05))  # dewclaw
    det.append(("sub", Box((x, y - 1.25 * s, g + 0.6 * s), (0.08 * s, 0.85 * s, 0.75 * s), 0.02), 0.04))  # cleft
    return body, det


def build(seed=1803):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.2
    SH = 2.15  # head scale relative to the wolf kit
    SL = 2.35  # forelegs
    SHL = 2.3  # hind legs
    rf = config.r_feature
    ops, det = [], []
    # ---- torso (the Cù-sìth's), the back level and the forehand a little lowered for the stalk
    ops += [("add", Ellipsoid((0, -3.0, g + 19.2), (4.7, 7.4, 6.4), rot_matrix(-3, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -6.4, g + 15.4), (3.4, 3.8, 4.4)), 1.8),  # deep brisket
            ("add", Ellipsoid((0, -9.2, g + 18.4), (3.0, 2.5, 3.1)), 1.4),  # point of the chest
            ("add", Ellipsoid((0, -5.0, g + 24.2), (3.4, 4.4, 2.6)), 1.6),  # withers
            ("add", Ellipsoid((0, 3.4, g + 20.0), (3.8, 4.0, 4.0), rot_matrix(12, 0, 0)), 1.8),  # last ribs
            ("add", Ellipsoid((0, 7.0, g + 20.6), (3.2, 4.4, 3.0), rot_matrix(-4, 0, 0)), 1.8),  # loin
            ("add", Ellipsoid((0, 11.0, g + 19.8), (3.7, 4.0, 3.7), rot_matrix(-12, 0, 0)), 1.8),  # croup
            ("sub", Ellipsoid((0, 6.0, g + 13.0), (6.5, 3.6, 3.6), rot_matrix(-14, 0, 0)), 1.4)]  # tuck-up
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 3.6, -5.2, g + 20.2), (2.2, 3.7, 5.0), rot_matrix(-18, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 2.9, 10.0, g + 16.6), (2.3, 4.4, 4.8), rot_matrix(26, 0, 0)), 1.8))  # thighs
    # ---- neck: thrust forward and a little down, carrying the head low
    neck0, neck1 = np.array([0, -7.8, g + 21.4]), np.array([0, -11.4, g + 20.6])
    ops.append(("add", Cone(neck0, neck1, 4.0, 3.3), 1.4))
    ops.append(("add", Ellipsoid((0, -9.4, g + 22.6), (4.6, 3.9, 4.6), rot_matrix(-10, 0, 0)), 1.6))  # ruff
    ops.append(("add", Ellipsoid((0, -10.4, g + 18.6), (3.3, 2.6, 3.4)), 1.6))  # chest bib
    # ---- legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    legs = {
        "rf": [(-3.6, -7.4, g + 17.6), (-3.8, -6.6, g + 11.8), (-3.9, -8.0, g + 4.4), (-4.0, -8.8, g + 2.0)],
        "lf": [(3.6, -7.4, g + 17.6), (3.8, -7.6, g + 11.8), (3.9, -10.0, g + 4.6), (4.0, -11.0, g + 2.0)],
        "lh": [(3.2, 11.2, g + 18.4), (3.6, 6.4, g + 11.8), (3.5, 13.4, g + 6.2), (3.4, 13.0, g + 2.0)],
        "rh": [(-3.2, 11.2, g + 18.4), (-3.6, 7.0, g + 11.6), (-3.5, 14.4, g + 6.0), (-3.4, 14.2, g + 2.0)],
    }
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    for key in legs:
        hb, hd = hoof_ops(legs[key][3], g)
        ops += hb
        det += hd
    # ---- tail: thick and shaggy, hanging low behind
    tail = [(0, 13.8, g + 20.6), (0.2, 16.4, g + 18.6), (0.8, 17.8, g + 14.6), (1.6, 17.8, g + 10.4), (2.4, 16.6, g + 7.4)]
    ctrl = [(0, 15.6, g + 20.4), (0.5, 17.6, g + 16.8), (1.2, 18.4, g + 12.4), (2.1, 17.6, g + 8.6)]
    rad = [2.0, 2.1, 1.9, 1.6, 1.25]
    for i in range(4):
        ops += bezier_tube_ops(tail[i], ctrl[i], tail[i + 1], rad[i], rad[i + 1], n=7, k=0.6 if i else 1.0)
    # ---- head: low and thrust forward, turned a little to its right, the jaws parted
    hc = np.array([0.0, -12.6, g + 21.0])
    hR = rot_matrix(14.0, 0.0, -8.0)
    jaw = 26.0
    hb, hd, info = head_ops(hc, hR, s=SH, jaw_open=jaw)
    ops += hb
    det += hd
    mh = 0.92
    st = lambda q: np.array([q[0], q[1] + 0.16 * min(0.0, q[1] + 1.5), q[2]])  # noqa: E731  (wolf.head_ops stretch)
    P = lambda q: hc + SH * (hR @ st(np.asarray(q, float)))  # noqa: E731
    for sx in (-1, 1):  # long upper fangs: the jaguar teeth
        det.append(("add", Cone(P((sx * 0.5 * mh, -4.05, -0.8)), P((sx * 0.46 * mh, -4.22, -2.05)), rf(0.32 * SH),
                                _tip(0.08 * SH)), 0.05 * SH))
    f = field_from_ops(ops, h, pad=2.6)
    # ---- fur: thick and very long all over, directional locks graded by region
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.9) for k in ("rf", "lf")] + \
         [(lerp(Jn[k][1], Jn[k][2], 0.55), Jn[k][3], 1.8) for k in ("lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.4) for k in ("rf", "lf")] + \
         [(Jn[k][1], lerp(Jn[k][1], Jn[k][2], 0.45), 2.3) for k in ("lh", "rh")]
    T = [np.asarray(q, float) for q in tail]
    fa = config.fdm_pick(1.0, 0.8)  # FDM: shallower lock tiers
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.9)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),  # muzzle: short
        LockFur([(hc, info["skull"], 3.0), (info["brow"], info["muzzle0"], 1.9)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.85, 0.1, seed + 1),
        LockFur([(neck0, neck1, 5.4)], (0, 0.75, -0.65), 0.9, 2.4, 0.42, seed + 2),  # shaggy ruff
        LockFur([((0, -11.2, g + 20.4), (0, -10.4, g + 15.8), 3.3)], (0, 0.25, -0.97), 0.85, 2.3, 0.38, seed + 3),  # chest bib
        LockFur([(hc + hR @ (np.array([sx * 1.25, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.35, 1.3, -1.05]) * SH), 1.7)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.65, 1.7, 0.3, seed + 10),  # cheek tufts
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 1.5) for k in ("rf", "lf")] +
                [((sx * 2.9, 13.0, g + 17.0), (sx * 3.4, 10.2, g + 11.0), 1.9) for sx in (-1, 1)],
                (0, 0.25, -1.0), 0.75, 2.2, 0.34, seed + 11),  # feathering and breeches
        LockFur([((0, -5.0, g + 24.8), (0, 9.0, g + 23.6), 3.4)], (0, 0.6, -0.8), 0.82, 2.0, 0.32, seed + 9),  # shaggy saddle
        LockFur([((sx * 4.2, -3.0, g + 18.6), (sx * 3.6, 5.0, g + 19.0), 3.0) for sx in (-1, 1)], (0, 0.3, -0.95), 0.8, 2.1, 0.34, seed + 12),  # flanks hang down
        LockFur(UF, (0, 0.3, -1.0), 0.62, 1.5, 0.22, seed + 5),
        LockFur(LF, (0, 0.15, -1.0), 0.4, 0.7, 0.07, seed + 6),
        LockFur([((sx * 2.9, 10.0, g + 18.6), (sx * 3.5, 7.8, g + 12.2), 3.2) for sx in (-1, 1)], (0, 0.45, -0.9), 0.7, 1.7, 0.26, seed + 7),
        LockFur([(T[0], T[2], 2.8), (T[2], T[4], 2.4)], (0.1, 0.2, -0.95), 0.75, 1.9, 0.32, seed + 8),  # tail: locks hang down
    ]
    body_fur = LockFur([], (0, 0.9, -0.4), 0.76, 1.8, 0.26, seed + 9)
    for r_ in regions + [body_fur]:
        r_.amp *= fa
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.6), (info["muzzle0"], info["muzzle1"], 0.9)]
    quiet += [(Jn[k][3], (Jn[k][3][0], Jn[k][3][1] - 1.2, g), 1.7) for k in legs]  # hooves stay smooth
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    for o, d in info["eyes"]:  # domed eyes standing proud of the sockets: the embers
        p = f.surface_point(o, d)
        if p is not None:
            n = _n(d)
            f.add(Sphere(p - n * 0.2 * SH, 0.4 * SH), k=0.05)
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    # ---- the chain: a loop round the neck, sunk into the ruff, and a length hanging and trailing behind
    wire = config.fdm_pick(0.42, 0.62)
    lr, lhl = wire + config.fdm_pick(0.42, 0.45), config.fdm_pick(0.75, 0.8)
    nc = lerp(neck0, neck1, 0.5) + np.array([0, 0, 0.6])
    na = _n(neck1 - neck0 + np.array([0, 0, 2.2]))
    u = _n(np.cross(na, (1.0, 0, 0)))
    if u[2] > 0:
        u = -u
    v = np.cross(na, u)
    rr = 4.9
    loop = [nc + rr * (u * math.cos(a) + v * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 33)]
    _chain(f, loop, lr, lhl, wire)
    hang0 = nc + rr * (u * math.cos(0.9) + v * math.sin(0.9))
    if hang0[0] < 0:
        hang0 = nc + rr * (u * math.cos(-0.9) + v * math.sin(-0.9))
    gz = g + wire * 0.55
    drop = [hang0, hang0 + np.array([1.3, -1.0, -4.0]), np.array([6.3, -12.4, g + 9.0]), np.array([6.8, -12.6, g + 4.0]),
            np.array([7.0, -11.6, gz + 0.5]), np.array([7.8, -8.6, gz]), np.array([8.6, -1.0, gz]), np.array([8.6, 6.0, gz]),
            np.array([7.4, 12.6, gz]), np.array([4.8, 18.0, gz])]
    _chain(f, drop, lr, lhl, wire, start=1)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: the roadside cross on its cairn, and the dropped bottle
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.22 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    cx_, cy_ = -16.2, 11.6
    cR = rot_matrix(3.0, -5.0, 20.0)  # leaning a little
    cb = np.array([cx_, cy_, H])
    gops = [("add", Box(cb + cR @ np.array([0, 0, 6.6]), (0.75, 0.6, 6.6), 0.18, cR), 0.05),  # upright
            ("add", Box(cb + cR @ np.array([0, -0.05, 9.4]), (3.0, 0.55, 0.62), 0.16, cR), 0.05),  # crossbar
            ("add", Box(cb + cR @ np.array([0, -0.62, 9.4]), (0.85, 0.12, 0.85), 0.08, cR), 0.05)]  # the lashing plate
    for i, (dx, dy, r_) in enumerate(((-1.6, 0.4, 1.4), (1.5, 0.2, 1.3), (0.2, -1.5, 1.2), (0.0, 1.6, 1.25), (-0.3, 0.1, 1.1))):
        z_ = H + (1.5 if i == 4 else 0.3)
        gops.append(("add", Displace(Ellipsoid((cx_ + dx, cy_ + dy, z_), (r_, r_ * 0.85, r_ * 0.75)), crag(Noise3(1.6, seed + i)), 0.45), 0.15))
    bc = np.array([-7.4, -16.0, H + 0.6])
    bd = _n((0.85, -0.5, 0.0))
    gops += [("add", Cone(bc - bd * 2.0, bc + bd * 1.0, 1.0, 1.0), 0.25),  # body
             ("add", Cone(bc + bd * 1.0, bc + bd * 2.1, 1.0, 0.42), 0.3),  # shoulder
             ("add", Cone(bc + bd * 2.1, bc + bd * 3.3, 0.42, 0.42), 0.05),  # neck
             ("add", Torus(bc + bd * 3.2, bd, 0.42, rf(0.14)), 0.03),  # lip
             ("add", Cone(bc + bd * 3.3, bc + bd * 3.9, 0.34, 0.36), 0.03)]  # cork
    for (x, y, ax, ay, az) in [(16.4, 9.0, 1.6, 1.3, 1.0), (14.6, -14.4, 1.3, 1.1, 0.9), (-17.0, -8.0, 1.2, 1.0, 0.8)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.3), (ax, ay, az)), crag(Noise3(1.5, abs(int(x * 7 + y)) + 3)), 0.5), 0.3))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.8)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    # cart ruts down the road and cloven goat prints behind the hound
    cut = []
    rd = rot_matrix(0, 0, 20.0)  # the road runs a little across the base
    for x in (-11.6, 11.6):
        half = math.sqrt(max((R_top - 2.8) ** 2 - x * x, 1.0))
        cut.append(("add", Box(rd @ np.array([x, 0.0, 0.0]) + np.array([0, 0, H + 0.1]), (0.95, half, 0.42), 0.38, rd), 0.15))
    for (x, y, a) in ((-1.6, 20.0, 4), (1.8, 17.4, -6), (-2.2, 15.0, 2)):
        for cx in (-1, 1):
            q = np.array([x, y, H + 0.12]) + rot_matrix(0, 0, a) @ np.array([cx * 0.5, 0, 0])
            cut.append(("add", Ellipsoid(q, (0.42, 0.85, 0.32), rot_matrix(0, 0, a + cx * 6)), 0.05))
    ruts = field_from_ops(cut, config.vox(0.08), pad=0.4)
    out = base - ruts.to_manifold() + ground.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cadejo.py",
#  "items": [
#   {"id": "detail:cadejo", "name": "Cadejo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/cadejo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["grassland", "hills"],
#     "features": ["chain", "cross", "ember eyes", "fangs", "fur", "giant dog", "goat hooves", "road", "shaggy coat"],
#     "gear": ["chain"],
#     "origin": ["latin american"],
#     "pose": ["stalking, head low, jaws parted"],
#     "race": ["cadejo"],
#     "role": ["night spirit"],
#     "weapons": ["bite"]}}
#  ]}
# ///
