"""Qilin, Large, 50 mm base: the auspicious chimera of Chinese legend that walks without crushing a blade of
grass. It has a horse-like body sheathed in dragon scales, branching antlers, a dragon's whiskered and
bearded face, flames licking from its mane, fetlocks and tail tuft, and it steps out across swirling
cloud scrolls with one fore hoof raised.

Body on the Horse kit (`horse.horse_ops`, as for the Nightmare and the Kelpie).
- Scales: overlapping rounded scales carved over the neck, barrel and shoulders in offset rows.
- Head: the horse head with a dragon's brow ridges, long trailing whiskers from the muzzle, a pointed
  goatee beard, and a pair of branching, three-tined antlers swept back from the poll.
- Fire: flame licks along the crest of the neck (`flameskull.lick`), a forelock flame, flames
  flaring back from every fetlock, and a long ox-like tail ending in a flame tuft.

Base (rocky): swirling auspicious cloud scrolls (spiral-curled cloud lobes) under the hooves, rising
around the legs, and a single tuft of untrampled grass under the raised hoof.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops
from detailed.canine import _n
from detailed.flameskull import lick
from detailed.folk import Torus
from detailed.horse import horse_ops
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube

META = {"name": "Qilin", "diam": 50.0, "size": "L", "height": 30.0, "color": (196, 162, 84)}
TAGS = {"category": "monster", "race": "qilin", "creature_type": "celestial", "role": "omen",
        "weapons": ["antlers", "hooves", "fire"], "gear": [], "armor": "none",
        "features": ["antlers", "scales", "whiskers", "flames", "clouds"], "pose": "stepping, fore hoof raised"}
HEAD_TOP = None


def build(seed=7171):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.112)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.25
    y0 = 1.4
    g = H + 0.4
    ops, info = horse_ops(g, raise_fore=1, head_pitch=50.0, neck_up=1.1, s=s, y0=y0)
    hR, poll = info["head_R"], info["poll"]
    # brow ridges on the head
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(poll + hR @ np.array([sx * 1.1, -1.4, -0.4]) * s, np.array([0.45, 1.0, 0.35]) * s, hR), 0.3))
    f = field_from_ops(ops, h, pad=7.0)
    # ---- scales: offset rows of rounded scales carved over the neck, barrel and shoulders
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    sc = 1.0 / config.fdm_pick(1.9, 1.7)
    v = Zb * sc
    row = np.floor(v)
    u = (Yb + np.abs(Xb) * 0.3) * sc + 0.5 * (row % 2)
    fu, fv = u - np.floor(u) - 0.5, v - row - 0.25
    scale_d = np.clip(np.sqrt(fu ** 2 + (fv * 1.2) ** 2), 0, 0.6)
    region = (Zb > g + 10.5 * s) & (Yb > y0 - 13.5 * s) & (Yb < y0 + 10.5 * s)
    region &= ~((Yb < y0 - 11.5 * s) & (Zb > g + 22.0 * s))  # not on the head
    disp = 0.03 * Noise3(0.5, seed)(Xb, Yb, Zb) + np.where(region, config.fdm_pick(0.2, 0.15) * scale_d ** 2 * 2.5, 0.0)
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for e in info["eyes"]:
        f.add(Sphere(e + (e - poll) * 0.02, rf(0.5)), k=0.06)
    fops = []
    # ---- antlers: two branching beams swept back from the poll
    up_h, fwd_h = hR @ np.array([0, 0, 1.0]), hR @ np.array([0, -1.0, 0])
    for sx in (-1, 1):
        sd = hR @ np.array([sx * 1.0, 0, 0])
        b0 = poll + sd * 0.9 * s + up_h * 0.3
        b1 = b0 + (up_h * 2.2 - fwd_h * 1.4 + sd * 0.9) * s
        b2 = b1 + (up_h * 1.6 - fwd_h * 2.2 + sd * 0.6) * s
        b3 = b2 + (up_h * 0.6 - fwd_h * 1.6 + sd * 0.2) * s
        fops.append(("add", Tube([b0, b1, b2, b3], [0.55, 0.48, 0.4, rf(0.28)]), 0.15))
        for a, d in ((b1, up_h * 1.7 + fwd_h * 0.6 + sd * 0.3), (b2, up_h * 1.4 + fwd_h * 0.3 + sd * 0.4)):
            fops.append(("add", Cone(a, a + d * s, 0.42, rf(0.26)), 0.1))  # tines
    # ---- whiskers and beard
    mz = info["muzzle"]
    for sx in (-1, 1):
        sd = hR @ np.array([sx * 1.0, 0, 0])
        w0 = mz + sd * 0.8 * s + up_h * 0.2 * s
        fops.append(("add", Tube([w0, w0 + sd * 0.8 + fwd_h * 1.2 - up_h * 0.3, w0 + sd * 1.4 + fwd_h * 1.8 - up_h * 1.6,
                                  w0 + sd * 1.7 + fwd_h * 1.5 - up_h * 2.8], [rf(0.4), rf(0.36), rf(0.32), rf(0.3)]), 0.08))
    ch = mz - up_h * 0.5 * s + fwd_h * 0.4 * s
    fops.append(("add", Cone(ch, ch - up_h * 3.4 + fwd_h * 0.8, 0.75, rf(0.3)), 0.25))  # goatee
    # ---- flames: along the crest, forelock, fetlocks, tail tuft
    crest = info["crest"]
    for i, c in enumerate(crest):
        t = i / (len(crest) - 1)
        back = _n(np.array([0, 1.0, 0.45 + 0.35 * t]))
        lick(fops, c + np.array([0, 0, -0.2]), back, rng.uniform(3.4, 4.6) * (1.1 - 0.3 * t), rf(0.9), rng,
             curl=(0.3 * (1 if i % 2 else -1), 1.0, 0.3), fork=i % 2 == 0, n=8)
    lick(fops, poll + np.array([0, 0.3, 0.6]), (0, -0.2, 1.0), 2.8, rf(0.8), rng, curl=(0, 1.0, 0.6), fork=False, n=7)
    for key, hc in info["hooves"].items():
        raised = key == ("fore", 1)
        base_p = hc + np.array([0, 0.6 * s, 1.6 * s]) if not raised else hc + np.array([0, 0.8, 0.9])
        for sx in (-0.5, 0.5):
            lick(fops, base_p + np.array([sx, 0.3, 0]), (sx * 0.4, 1.0, 0.7), rng.uniform(3.0, 3.6), rf(0.75), rng,
                 curl=(0, 1.0, 0.6), fork=False, n=6)
    tr = info["tail_root"]
    ctrl = [tr, tr + np.array([0, 2.0, -1.0]) * s, tr + np.array([0.6, 2.8, -4.6]) * s, tr + np.array([1.4, 3.6, -7.0]) * s]
    fops += bezier_tube_ops(ctrl[0], ctrl[1], ctrl[2], 0.75 * s, 0.5 * s, n=7, k=0.2)
    fops += bezier_tube_ops(ctrl[2], (ctrl[2] + ctrl[3]) / 2 + np.array([0, 0.3, 0]), ctrl[3], 0.5 * s, 0.45 * s, n=5, k=0.15)
    for j in range(5):
        d = _n(np.array([rng.uniform(-0.5, 0.5), 0.6, rng.uniform(-0.3, 0.8)]))
        lick(fops, ctrl[3], d, rng.uniform(3.5, 4.5), rf(0.85), rng, curl=(0, 0.4, 1.0), fork=j == 2, n=6)
    for op, p, k in fops:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(poll[2] + 1.5 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cloud scrolls under the hooves
    gops = []
    cn = Noise3(0.6, seed + 3)
    lobes = []
    for key, hc in info["hooves"].items():
        if key == ("fore", 1):
            continue
        lobes.append((hc[0] + (1.4 if hc[0] > 0 else -1.4), hc[1] + 0.6, 1.6))
    lobes += [(-11.0, -9.0, 2.2), (11.5, 6.5, 2.4), (-13.0, 8.0, 2.0), (7.0, -14.0, 1.8), (0.0, 16.0, 1.9)]
    for (x, y, r) in lobes:
        c = np.array([x, y, H + r * 0.55])
        gops.append(("add", Displace(Ellipsoid(c, (r * 1.3, r * 1.2, r * 0.75)), lambda X, Y, Z: 0.12 * cn(X, Y, Z), 0.15), 0.6))
        for k_, (dx, dy) in enumerate(((r * 1.0, 0.4), (-r * 0.8, -0.5))):  # side puffs
            gops.append(("add", Sphere(c + np.array([dx, dy, -r * 0.2]), r * 0.62), 0.5))
        # curled spiral scroll on the side of each lobe
        for t in np.linspace(0.0, 2.4 * math.pi, 16):
            rr = r * 0.2 + r * 0.2 * t
            qx, qy = rr * math.cos(t), rr * math.sin(t) * 0.8 - r * 0.2
            qz = r * 0.75 * math.sqrt(max(0.0, 1 - (qx / (r * 1.3)) ** 2 - (qy / (r * 1.2)) ** 2)) - 0.12
            q = c + np.array([qx, qy, qz])
            gops.append(("add", Sphere(q, rf(0.45)), 0.08))
    # untrampled grass under the raised hoof
    hr = info["hooves"][("fore", 1)]
    for j in range(7):
        a = 2 * math.pi * j / 7
        p0 = np.array([hr[0] + math.cos(a) * 0.5, hr[1] + math.sin(a) * 0.5, H - 0.2])
        gops += bezier_tube_ops(p0, p0 + np.array([0, 0, 1.0]), p0 + np.array([math.cos(a) * 0.6, math.sin(a) * 0.6, 1.8]),
                                rf(0.3), rf(0.2), n=4, k=0.05)
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the poll above the base top."""
    return HEAD_TOP
