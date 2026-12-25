"""Fenrir, Large, 50 mm base: the monstrous wolf of Norse mythology, son of Loki, bound by the gods with the
fetter Gleipnir, which the dwarves made from six impossible things, smooth and soft as a silken ribbon yet
unbreakable. When it was laid on him he bit off the hand of Tyr. He strains back against the fetter, a sword wedged upright
in his gaping jaws, hilt against the lower jaw and point against the palate, and the slaver running from his
mouth spreads into a stream across the ground (the river Ván).

Built here:
- A giant wolf on the dire-wolf canine kit (`dire_wolf.py`: legs, heavy snarling head, ears; `wolf.paw_ops`;
  directional lock fur), sat back on crouched hind legs with both forelegs braced, the head raised and the jaws
  forced wide.
- The sword gag: a straight double-edged sword, pommel and crossguard on the lower jaw, point in the palate.
- Gleipnir: a flat ribbon round the neck and round both forelegs, one taut strand running down to the ground,
  where it becomes the round cord Gelgja through the holed slab Gjöll and under the boulder Thviti.
- The river Ván: a strand of slaver from the lower jaw and a smooth meandering stream running off the base.
- Læðingr and Drómi, the two iron chains he broke before Gleipnir (from #945), lie burst on the ground, one
  on each side, each with a torn-open link beside its end. They are bedded into the ground so that no thin
  wedge of air is left under the links.

Base (rocky): the island Lyngvi, with the slab, the boulder, loose stones, the stream and the burst chains.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import rays_points, strap
from detailed.bugbear import LockFur, first_hit
from detailed.chain_devil import Link, chain
from detailed.canine import _n, fur_pass, surface_details
from detailed.dire_wolf import ear_ops, foreleg_ops, head_ops, hindleg_ops, lerp
from detailed.parts import bezier_tube_ops
from detailed.wolf import paw_ops

META = {"name": "Fenrir", "diam": 50.0, "size": "L", "height": 30.8, "color": (112, 104, 98)}
TAGS = {"category": "monster", "race": "fenrir", "creature_type": "monstrosity", "role": "bound world-wolf",
        "weapons": ["bite", "claws"], "gear": ["silk-ribbon fetter", "sword gag", "broken chains"], "armor": "none",
        "features": ["giant wolf", "silk-ribbon fetter", "sword in jaws", "slaver stream", "anchor stones", "burst chains"],
        "pose": "straining back against its fetter, jaws gagged open by a sword"}
HEAD_TOP = None
JAW = 56.0


def ribbon(f, a, b, normal, width, thick, k=0.05):
    """One flat segment of the fetter from a to b, its thickness along `normal`."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    t = (b - a) / L
    n = _n(np.asarray(normal, float) - t * np.dot(normal, t))
    M = np.stack([np.cross(n, t), n, t], 1)
    f.add(Box((a + b) / 2, (width / 2, thick / 2, L / 2 + 0.2), min(0.2, thick * 0.4), M), k=k)


def build(seed=2071):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    h = config.vox(0.14)
    g = H + 0.2
    SH, SL, SHL, SP = 1.85, 2.3, 2.25, 2.05
    ops, det = [], []
    # ---- torso: the weight thrown back, the croup low, the back rising steeply to the withers
    ops += [("add", Ellipsoid((0, -2.6, g + 17.6), (5.0, 7.4, 6.4), rot_matrix(20, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -6.0, g + 15.8), (3.5, 3.8, 4.4)), 1.8),  # brisket
            ("add", Ellipsoid((0, -7.8, g + 18.4), (3.1, 2.6, 3.2)), 1.4),  # point of the chest
            ("add", Ellipsoid((0, -3.8, g + 22.6), (3.4, 4.6, 2.5), rot_matrix(20, 0, 0)), 1.6),  # withers
            ("add", Ellipsoid((0, 4.0, g + 15.8), (3.7, 4.4, 4.0), rot_matrix(30, 0, 0)), 1.8),  # tuck
            ("add", Ellipsoid((0, 9.4, g + 13.6), (3.9, 4.4, 4.0), rot_matrix(20, 0, 0)), 1.8)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 3.7, -4.8, g + 19.4), (2.3, 3.7, 4.9), rot_matrix(-20, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 3.3, 8.6, g + 11.6), (2.3, 4.4, 4.6), rot_matrix(45, 0, 0)), 1.6))  # thighs
    # ---- neck raised, the head pulled forward and up against the collar
    n0, n1 = np.array([0, -5.8, g + 20.6]), np.array([0.0, -9.6, g + 26.6])
    ops.append(("add", Cone(n0, n1, 4.3, 3.4), 1.4))
    ops.append(("add", Ellipsoid((0, -7.2, g + 23.4), (5.0, 4.0, 4.8), rot_matrix(-30, 0, 0)), 1.6))  # ruff mass
    ops.append(("add", Ellipsoid((0, -8.0, g + 18.8), (3.4, 2.5, 3.6)), 1.6))  # chest bib
    # ---- legs: forelegs braced far out in front, hind legs folded under
    legs = {}
    for sx, key in ((-1, "rf"), (1, "lf")):
        dy = -0.8 if sx > 0 else 0.0
        legs[key] = [(sx * 3.7, -6.0, g + 17.0), (sx * 3.9, -6.9 + dy * 0.3, g + 11.6),
                     (sx * 3.9, -12.4 + dy, g + 4.2), (sx * 3.9, -13.9 + dy, g + 1.7)]
    for sx, key in ((1, "lh"), (-1, "rh")):
        dy = 0.0 if sx > 0 else 1.0
        legs[key] = [(sx * 3.3, 10.0, g + 12.8), (sx * 4.6, 4.2 + dy, g + 8.6),
                     (sx * 4.2, 13.8 + dy, g + 4.6), (sx * 4.2, 11.6 + dy, g + 1.7)]
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    for key, J in legs.items():
        front = key[1] == "f"
        c = (J[3][0], J[3][1] - 0.7, g - 0.12)
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=SP, front=front, side=1 if key[0] == "l" else -1, pads=False)
        ops += b
        det += d
    # ---- tail: low behind, the brush lying out along the ground
    tail = [(0, 11.6, g + 14.6), (0.6, 16.0, g + 12.4), (1.6, 18.0, g + 7.6), (3.4, 19.4, g + 3.0)]
    ops += bezier_tube_ops(tail[0], (0.2, 14.2, g + 14.8), tail[1], 1.5, 2.1, n=8, k=1.0)
    ops += bezier_tube_ops(tail[1], (1.0, 18.0, g + 11.0), tail[2], 2.2, 2.4, n=7, k=0.5)
    ops += bezier_tube_ops(tail[2], (2.2, 18.3, g + 4.0), tail[3], 2.4, config.r_haft(0.85), n=7, k=0.5)
    # ---- head: raised, nose lifted, jaws forced wide
    hc = np.array([0.0, -11.2, g + 27.4])
    hR = rot_matrix(-13.0, 0.0, 0.0)
    hb, hd, info = head_ops(hc, hR, SH, jaw_open=JAW)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=3.0)
    # ---- fur
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.9) for k in legs]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.5) for k in legs]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 2.0)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),
        LockFur([(hc, info["skull"], 3.0), (info["brow"], info["muzzle0"], 1.9)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.8, 0.1, seed + 1),
        LockFur([(n0, n1, 5.4)], (0, 0.7, -0.7), 0.85, 2.6, 0.42, seed + 2),  # neck ruff
        LockFur([((0, -8.4, g + 21.0), (0, -7.6, g + 15.8), 3.4)], (0, 0.25, -0.97), 0.8, 2.2, 0.36, seed + 3),  # bib
        LockFur([(hc + hR @ (np.array([sx * 1.45, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.55, 1.3, -1.05]) * SH), 1.7)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.7, 1.9, 0.32, seed + 10),  # cheek ruff
        LockFur(UF, (0, 0.3, -1.0), 0.6, 1.4, 0.2, seed + 5),
        LockFur(LF, (0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        LockFur([(np.asarray(tail[0]), np.asarray(tail[1]), 2.8), (np.asarray(tail[1]), np.asarray(tail[3]), 2.8)],
                (0.2, 0.4, -0.9), 0.85, 2.4, 0.4, seed + 8),
    ]
    body_fur = LockFur([], (0, 0.85, -0.55), 0.7, 1.7, 0.24, seed + 9)
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.4), (info["muzzle0"], info["muzzle1"], 0.9)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # raised hackles along the nape and shoulders
    rng = np.random.default_rng(seed)
    for i, y in enumerate(np.linspace(-6.0, 4.0, 9)):
        for sx in ((-0.75, 0.0, 0.75) if i % 2 else (-0.4, 0.4)):
            top = first_hit(f, np.array([sx, y, g + (21.0 if y < -2 else 17.0)]), (0, 0.25, 1.0), t_max=13.0)
            if top is None:
                continue
            ln = 2.6 - 0.12 * i + rng.uniform(-0.3, 0.3)
            mid = top + np.array([sx * 0.3, 0.5 * ln, 0.35 * ln])
            tip = mid + np.array([sx * 0.2, 0.55 * ln, 0.0])
            f.add(Cone(top - np.array([0, 0, 0.6]), mid, 0.85, config.fdm_pick(0.42, 0.55)), k=0.4)
            f.add(Cone(mid, tip, config.fdm_pick(0.42, 0.55), rf(0.15)), k=0.15)
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    # ---- Gleipnir: a collar ribbon behind the head
    tw, tt = 1.6, config.fdm_pick(0.6, 1.0)
    cc = lerp(n0, n1, 0.36)
    axis = _n(n1 - n0)
    u, v, _w = frame(axis)
    collar = rays_points(f, [(cc, math.cos(a) * u + math.sin(a) * v) for a in np.linspace(0, 2 * math.pi, 44, endpoint=False)],
                         off=0.15, t_max=11.0)
    strap(f, collar, tw, tt, closed=True, k=0.05)
    # ---- a loop round both forelegs just above the paws: a stadium hugging the two legs
    zl = g + 4.6
    cen = {}
    for k in ("rf", "lf"):
        J = Jn[k]
        t = (J[1][2] - zl) / (J[1][2] - J[2][2])
        cen[k] = J[1] + (J[2] - J[1]) * min(t, 1.0)
    rl = 1.75
    loop = []
    for k, a0, a1 in (("lf", -90, 90), ("rf", 90, 270)):
        for a in np.radians(np.linspace(a0, a1, 9)):
            loop.append(cen[k] + np.array([rl * math.cos(a), rl * math.sin(a), 0.0]))
    for p, q in zip(loop, loop[1:] + loop[:1]):
        d = q - p
        ribbon(f, p, q, np.array([d[1], -d[0], 0.0]), tw, config.fdm_pick(0.6, 1.0))
    # ---- the sword gag: hilt on the lower jaw, point in the palate
    P = lambda q: hc + SH * (hR @ np.asarray(q, float))
    lo_hit = first_hit(f, P((0, -2.45, -1.9)), hR @ _n((0, -0.15, -1.0)), t_max=1.0)
    ja = info["jaw0"]
    jb = info["jaw1"]
    lower = lerp(ja, jb, 0.8)  # centre line of the lower jaw near its tip
    foot = first_hit(f, lower, (0, -0.35, 1.0), t_max=6.0)
    foot = lo_hit if foot is None else foot
    mouth_mid = P((0, -3.35, -1.9))
    tip = first_hit_up(f, mouth_mid, P((0, -3.55, -0.5)))
    ax = _n(tip - foot)
    foot = foot - ax * 0.15
    tip = tip + ax * 0.35
    L = float(np.linalg.norm(tip - foot))
    side = _n(np.cross(ax, (0, 1.0, 0)))
    if side[0] < 0:
        side = -side
    flat = np.cross(side, ax)
    Ms = np.stack([side, flat, ax], 1)
    guard = foot + ax * min(1.7, L * 0.34)
    f.add(Sphere(foot + ax * 0.3, config.fdm_pick(0.7, 0.8)), k=0.08)  # pommel
    f.add(Cone(foot + ax * 0.3, guard, config.fdm_pick(0.42, 0.55)), k=0.05)  # grip
    f.add(Box(guard, (config.fdm_pick(1.5, 1.6), config.fdm_pick(0.4, 0.55), config.fdm_pick(0.3, 0.5)), 0.15, Ms), k=0.04)  # crossguard
    bt = max(0.3, config.r_feature(0.2))
    end = tip - ax * 1.0
    f.add(Box((guard + end) / 2, (config.fdm_pick(0.55, 0.65), bt, np.linalg.norm(end - guard) / 2), 0.15, Ms), k=0.03)  # blade
    f.add(Cone(end - ax * 0.2, tip, config.fdm_pick(0.5, 0.6), rf(0.18)), k=0.05)  # point
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc + np.array([0, 0, 1.0]), (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()

    # ---- the fetter strand, slaver, stones and stream
    slab_c = np.array([-8.6, -17.2, H + 0.5])
    Rs = rot_matrix(0, 0, -28)
    boulder_c = np.array([-14.4, -12.6, H + 1.7])
    hole = slab_c + np.array([0.0, 0.0, 1.0])
    start = min((p for p, _nn in collar), key=lambda p: p[0] - 0.3 * p[2] * 0 + 0.0)  # rightmost point of the collar
    n1_, n2_ = Noise3(1.6, seed + 3), Noise3(1.5, seed + 4)
    gops = [("add", Box(slab_c, (4.5, 3.0, 1.0), 0.45, Rs), 0.0),
            ("sub", Cone(hole + np.array([0, 0, 2.0]), hole - np.array([0, 0, 2.6]), 1.15), 0.15),
            ("add", Displace(Ellipsoid(boulder_c, (3.0, 2.9, 3.4), rot_matrix(8, -10, 20)),
                             lambda X, Y, Z: 0.55 * n1_(X, Y, Z) - 0.2 * np.abs(n2_(X * 1.8, Y * 1.8, Z * 1.8)), 0.8), 0.1)]
    for (x, y, rx, ry, rz) in [(14.5, -6.0, 2.2, 1.9, 1.6), (-16.0, 6.0, 2.4, 2.0, 1.7), (13.0, 14.0, 2.0, 1.7, 1.4),
                               (-11.0, 17.0, 1.5, 1.3, 1.0), (17.5, 3.0, 1.2, 1.1, 0.9)]:
        nn = Noise3(1.5, abs(int(x * 7 + y)) + 3)
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.3), (rx, ry, rz)),
                                     lambda X, Y, Z, nn=nn: 0.45 * nn(X, Y, Z), 0.6), 0.2))
    gr = field_from_ops(gops, config.vox(0.12), pad=1.0)
    gr.d = np.maximum(gr.d, (H - 0.7) - np.broadcast_to(gr.grid()[2], gr.d.shape)).astype(np.float32)
    ground = gr.to_manifold()
    # Gleipnir's strand, taut and sagging only slightly; near the slab it is the round cord Gelgja
    enter = hole + np.array([0.0, 0.0, 1.6])
    ctl = (start + enter) / 2 + np.array([-0.6, 0.0, -0.8])
    path = [(1 - t) ** 2 * start + 2 * t * (1 - t) * ctl + t * t * enter for t in np.linspace(0, 1, 13)]
    sf = Field(np.minimum(np.min(path, 0), (-17, -20, H - 0.7)) - 2, np.maximum(np.max(path, 0), (-6, -10, H + 2)) + 2, config.vox(0.12))
    for p, q in zip(path[:-1], path[1:]):
        ribbon(sf, p, q, (-0.6, -0.8, 0.3), tw, tt)
    rc = config.fdm_pick(0.45, 0.55)
    sf.add(Sphere(enter, rc + 0.25), k=0.3)
    sf.add(Cone(enter, hole - np.array([0, 0, 1.2]), rc + 0.1), k=0.2)  # down through the hole, fast in the rock
    out = [hole + np.array([0, 0, -0.2]), np.array([-10.4, -15.6, H + 1.9]), np.array([-12.2, -14.2, H + 0.7]),
           np.array([-14.6, -12.4, H + 0.6]), np.array([-17.6, -10.4, H + 0.45]), np.array([-19.2, -8.4, H + 0.3])]
    for p, q in zip(out[:-1], out[1:]):
        sf.add(Cone(p, q, rc), k=0.1)
    strand = sf.to_manifold()
    # slaver from the lower jaw to the ground
    drip0 = lerp(ja, jb, 0.93) + np.array([0.9, 0.0, -0.2])
    land = np.array([2.0, drip0[1] - 0.6, H + 0.45])
    r0, r1 = config.fdm_pick(0.5, 0.6), config.fdm_pick(0.35, 0.5)
    drip = []  # a slack, ropy string: it sways as it falls
    for t in np.linspace(0, 1, 25):
        sway = math.sin(2.5 * math.pi * t) * math.sin(math.pi * t)
        drip.append(lerp(drip0, land, t) + np.array([0.7 * sway, -1.1 * math.sin(math.pi * t), 0.0]))
    sl = [("add", Cone(a_, b_, r0 + (r1 - r0) * i / 24, r0 + (r1 - r0) * (i + 1) / 24), 0.15)
          for i, (a_, b_) in enumerate(zip(drip[:-1], drip[1:]))]
    sl.append(("add", Sphere(drip0, 0.75), 0.4))
    sl.append(("add", Ellipsoid(land, (1.6, 1.6, 0.6)), 0.6))
    sl.append(("add", Ellipsoid(drip[17], (0.55, 0.55, 0.85)), 0.3))  # a drop running down it
    slaver = field_from_ops(sl, config.vox(0.1), pad=0.6).to_manifold()
    # the river Ván: a smooth, slightly raised stream meandering to the rim
    way = [land[:2], (3.8, -18.6), (8.0, -17.4), (10.0, -13.6), (9.4, -9.0), (12.0, -5.0), (15.8, -3.0),
           (17.4, 1.0), (18.6, 5.5), (22.0, 9.0), (26.0, 10.0)]
    pts = []
    for i in range(len(way) - 1):
        p0, p1, p2, p3 = (np.asarray(way[max(0, min(len(way) - 1, i + j))], float) for j in (-1, 0, 1, 2))
        for t in np.linspace(0, 1, 7)[:-1]:
            pts.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    wf = Field((-2, -23, H - 0.8), (24.5, 14, H + 1.2), config.vox(0.12))
    X, Y, Z = wf.grid()
    X2, Y2 = X[:, :, 0], Y[:, :, 0]
    d2 = np.full(X2.shape, 1e9)
    for i, (a, b) in enumerate(zip(pts[:-1], pts[1:])):
        ab = b - a
        t = np.clip(((X2 - a[0]) * ab[0] + (Y2 - a[1]) * ab[1]) / max(float(ab @ ab), 1e-9), 0, 1)
        w = 1.1 + 0.45 * min(1.0, i / 25.0)
        d2 = np.minimum(d2, np.hypot(X2 - a[0] - ab[0] * t, Y2 - a[1] - ab[1] * t) - w)
    d2 = np.maximum(d2, np.hypot(X2, Y2) - (R_top - 0.1))
    # smooth surface, rounded shoulders, a faint flow line down the middle
    surf = H + 0.75 - 0.35 * np.clip(1.0 + d2 / 0.45, 0.0, 1.0) ** 2 - 0.08 * (np.abs(d2 + 0.65) < 0.18)
    d = np.maximum(d2[:, :, None], np.maximum(Z - surf[:, :, None], (H - 0.6) - Z))
    wf.d = np.broadcast_to(d, wf.d.shape).astype(np.float32).copy()
    river = wf.to_manifold()
    # Drómi (right, x < 0) and Læðingr (left, x > 0): heavy iron chains lying slack, each with a burst link
    cf = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 5.0), config.vox(0.11))
    size = config.fdm_pick(2.0, 2.2)
    wire = rf(0.2) * size
    zc = H + wire * 0.45  # bedded into the ground
    for cpts, burst in (([(-9.0, -3.0), (-12.0, 2.0), (-11.5, 8.0), (-8.0, 13.0)], (-13.0, -6.5)),
                        ([(8.0, 6.5), (10.0, 10.5), (9.5, 16.5), (7.5, 20.0)], (13.0, 8.0))):
        CP = [np.array([x, y, zc]) for x, y in cpts]
        chain(cf, CP, size=size, k=0.03)
        b = np.array([burst[0], burst[1], zc])
        lk = Link(b, _n(CP[0] - b), np.array([0, 0, 1.0]), (wire + config.fdm_pick(0.22, 0.26)) * size,
                  config.fdm_pick(0.42, 0.5) * size, wire)
        cf.add(lk, k=0.0)
        cf.sub(Sphere(b + _n(CP[0] - b) * (lk.hl + lk.r), 0.9 * size * 0.5), k=0.05)  # torn open toward the chain
    cf.d = np.maximum(cf.d, (H - 0.6) - np.broadcast_to(cf.grid()[2], cf.d.shape)).astype(np.float32)
    chains = cf.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground + river + strand + slaver + chains + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        out = max(parts, key=lambda q: q.volume())
    return out


def first_hit_up(f, start, goal):
    """The palate: the surface met going from inside the open mouth up toward the upper jaw."""
    d = _n(goal - start)
    ts = np.arange(0.0, 7.0, f.h * 0.5)
    vals = f.sample(start + ts[:, None] * d)
    idx = np.nonzero((vals[:-1] > 0) & (vals[1:] <= 0))[0]
    return start + ts[idx[0] + 1] * d if len(idx) else goal


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fenrir.py",
#  "items": [
#   {"id": "detail:fenrir", "name": "Fenrir", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.8, "preview": "dnd-minis/previews/detail/fenrir.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "mountain"],
#     "features": ["anchor stones", "burst chains", "giant wolf", "silk-ribbon fetter", "slaver stream", "sword in jaws"],
#     "gear": ["broken chains", "silk-ribbon fetter", "sword gag"],
#     "origin": ["norse"],
#     "pose": ["straining back against its fetter, jaws gagged open by a sword"],
#     "race": ["fenrir"],
#     "role": ["bound world-wolf"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
