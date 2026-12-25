"""Swarm of Bats, Medium, 25 mm base: a roost bursting off a cave stalagmite, bats streaming outward on
every side and one big bat leading them off the tip.

Detail pass:
- Bats: nine in place of six, each flying outward from the stone, so its spread wings face the viewer from
  every side (they were seen edge-on and read as sticks). Seven climb round the stone in a rising helix.
- Wings: upper arm, forearm, clawed thumb and three jointed fingers standing proud of a cupped membrane with
  a scalloped edge that runs down to the ankle; a tail membrane between the legs.
- Bodies: deep chest, tufted fur in overlapping rows with a ruff, cupped ears, brow, muzzle, nose leaf, eyes
  and a shrieking mouth with fangs (on FDM the mouth is shut).
- Stalagmite: flowstone tiers with drip flutes, a leaning tip and smaller stalagmites at its foot.
- Base (rocky): a guano mound, a skull and a dropped torch, with a bat crawling over the floor on its wrists.

The bats hold on by their hind feet and tail membrane, sunk in the stone, so the swarm is one printable piece.

Engraved HP 22 (SRD 5.1 Swarm of Bats).

Conventions: millimetres, Z up, x > 0 is the left side seen from the front (-Y).
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.giant_bat import Panel, chain_ops
from detailed.magma_mephit import crust_fn
from detailed.membrane import polyline
from detailed.parts import skull_ops

META = {"name": "Swarm of Bats", "diam": 25.0, "size": "M", "height": 26.0, "color": (134, 120, 112)}
TAGS = {"category": "monster", "race": "bat", "creature_type": "swarm", "role": "swarm",
        "weapons": ["bites"], "gear": ["torch"], "armor": "none",
        "features": ["swarm", "wings", "fangs", "fur", "stalagmite", "skull"], "pose": "bursting off a stalagmite"}
TOP = None

# angle round the stone (deg, -90 = front), height of the hold, climb angle (deg), roll, wing beat, scale
BATS = [(-112, 4.8, 44, 10, 24, 0.80), (20, 6.6, 54, -8, 32, 0.80), (150, 8.6, 46, 8, 26, 0.80),
        (-78, 11.2, 56, -12, 20, 0.82), (52, 13.0, 44, 10, 34, 0.80), (182, 15.0, 55, 10, 24, 0.80),
        (-48, 17.4, 48, -12, 28, 0.78)]
STONE = 21.0  # height of the stalagmite


# ------------------------------------------------------------------ bat
def bat_ops(c, R, s, beat, seed, fold=0.0):
    """One bat. c: chest centre; R: local-to-world rotation (local +Y forward, +Z the back, +X a wing);
    beat: wing lift (deg); fold 0..1 draws the wings in for the crawling bat. Thickness is not scaled."""
    L = Local(c, R, s)
    rf, rh = config.r_feature, config.r_haft
    rng = np.random.default_rng(seed)
    fdm = config.FDM
    ops = []
    add = lambda p, k=0.0: ops.append(("add", p, k))
    sub = lambda p, k=0.0: ops.append(("sub", p, k))

    # ---- wings first, so the fur lies over their roots
    t = config.fdm_pick(0.68, 1.1)
    hint = R @ np.array([0, 0, 1.0])
    tail = L.p((0, -3.0, -0.1))
    for sx in (-1, 1):
        sh = np.array([0.7, 0.6, 0.15])

        def w(x, y, z=0.0):
            """Wing point: x out along the wing, y forward, z above its plane; the outer wing lifts more."""
            x = x * (1 - 0.42 * fold)
            b = math.radians(beat) * (0.55 + 0.45 * min(1.0, x / 4.0))
            return L.p((sx * (sh[0] + x * math.cos(b) - z * math.sin(b)), sh[1] + y,
                        sh[2] + x * math.sin(b) + z * math.cos(b)))
        S0, el, wr = w(0, 0), w(1.35, -0.75, 0.1), w(2.7, 0.95)
        ank = L.p((sx * 0.75, -2.7, -0.25))
        d3 = [wr, w(4.5, 1.25, 0.1), w(6.1, 0.1, -0.25)]
        d4 = [wr, w(4.1, -0.7, 0.2), w(5.0, -2.45, -0.2)]
        d5 = [wr, w(2.95, -1.2, 0.2), w(3.1, -3.0, -0.15)]
        for A, B, sc, sag, nu, nv in ((d3, d4, 0.2, 0.25, 5, 4), (d4, d5, 0.2, 0.25, 5, 4)):
            ops += Panel(polyline(A), polyline(B), t, sc, sag * s, hint).slab_ops(nu, nv, k=0.0)
        # arm panel: from the elbow to the fifth finger on one side, down the flank to the ankle on the other
        ops += Panel(polyline([el, wr, d5[1], d5[2]]), polyline([el, S0, L.p((sx * 0.7, -1.2, -0.1)), ank]),
                     t, 0.1, 0.3 * s, hint).slab_ops(6, 5, k=0.0)
        ops += Panel(polyline([S0, w(1.4, 0.75), wr]), polyline([S0, el, wr]), t, 0, 0, hint,
                     closed=True).slab_ops(4, 2, k=0.0)
        ops += Panel(polyline([L.p((0, -1.4, 0)), tail]), polyline([L.p((0, -1.4, 0)), ank]), t, 0.12, 0,
                     hint).slab_ops(3, 2, k=0.0)
        ops += chain_ops([S0, el, wr], [0.55, 0.5, 0.5], 0.1)
        add(Sphere(wr, 0.55), 0.1)
        for d in (d3, d4, d5):
            ops += chain_ops(d, [0.47, 0.45, config.fdm_pick(0.36, 0.55)], 0.06)
            add(Sphere(d[1], config.fdm_pick(0.52, 0.62)), 0.08)  # knuckle
        th = w(3.0, 1.75, 0.35)
        add(Cone(wr, th, rf(0.34), rf(0.3)), 0.08)  # thumb
        # hind leg and foot
        ops += chain_ops([L.p((sx * 0.55, -1.3, -0.2)), L.p((sx * 1.05, -2.0, 0.0)), ank], [0.55, rh(0.45), rh(0.42)], 0.1)
        for a in (-0.35, 0.0, 0.35):
            add(Cone(ank, L.p((sx * (0.75 + a), -3.35, -0.35)), rf(0.28), rf(0.26)), 0.06)

    # ---- body
    add(L.ell((0, 0.25, 0.0), (1.05, 1.2, 1.0)), 0.25)  # chest
    add(L.ell((0, -1.0, -0.05), (0.8, 1.15, 0.75)), 0.4)  # belly
    # overlapping rows of fur tufts, lying back along the body
    for row, y in enumerate(np.linspace(1.25, -1.15, 6)):
        rx = 1.0 * math.sqrt(max(0.1, 1 - ((y + 0.25) / 2.35) ** 2))
        n = 10
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (row % 2) + rng.uniform(-0.12, 0.12)) / n
            u = np.array([math.cos(a), 0, math.sin(a)])
            if abs(u[0]) > 0.92 and y > -1.0:
                continue  # the wing roots
            p = u * rx * 0.97 + np.array([0, y, 0])
            q = u * (rx * 0.93 + 0.17) + np.array([0, y - 0.72 - rng.uniform(0, 0.15), 0])
            add(L.cone(p, q, 0.36, config.fdm_pick(0.27, 0.42) / s), 0.06)
    # ---- head, lifted against the line of flight
    hc = L.p((0, 1.85, 0.4))
    Rh = R @ rot_matrix(rng.uniform(-8, 6), 0, rng.uniform(-16, 16))
    H = Local(hc, Rh, s * 1.12)
    mm = lambda v: v / (s * 1.12)  # head-frame size of a feature v mm thick
    for i in range(12):  # ruff
        a = 2 * math.pi * (i + 0.5) / 12
        u = np.array([math.cos(a), 0, math.sin(a)])
        add(H.cone(u * 0.62 + (0, -0.35, 0), u * 1.02 + (0, -0.95, 0), 0.38, mm(config.fdm_pick(0.28, 0.42))), 0.06)
    add(H.ell((0, 0, 0.05), (0.92, 0.95, 0.85)), 0.1)
    add(H.ell((0, 0.8, -0.04), (0.55, 0.62, 0.48)), 0.2)  # muzzle
    if fdm:  # mouth shut: open jaws would fall under 1 mm
        add(H.ell((0, 0.5, -0.45), (0.5, 0.72, 0.42)), 0.12)
    else:
        add(H.ell((0, 0.45, -0.74), (0.46, 0.85, 0.32), rot_matrix(-20, 0, 0)), 0.15)  # dropped jaw
        sub(H.ell((0, 1.1, -0.53), (0.4, 0.75, 0.18), rot_matrix(-11, 0, 0)), 0.04)  # gape
        for sx in (-1, 1):
            add(H.cone((sx * 0.27, 1.02, -0.3), (sx * 0.25, 1.05, -0.68), 0.17, 0.1), 0.02)
    add(H.ell((0, 1.16, 0.16), (mm(0.3), mm(config.fdm_pick(0.29, 0.45)), 0.42), rot_matrix(38, 0, 0)), 0.12)  # nose leaf
    et = mm(config.fdm_pick(0.5, 0.75))  # half thickness of an ear
    for sx in (-1, 1):
        add(H.ell((sx * 0.46, 0.64, 0.52), (0.42, 0.34, 0.2), rot_matrix(0, -sx * 22, 0)), config.fdm_pick(0.08, 0.25))  # brow
        if not fdm:  # on FDM the socket would undercut the brow to a thin rim
            sub(H.sphere((sx * 0.56, 0.84, 0.2), 0.3), 0.06)  # socket
        add(H.sphere((sx * 0.52, 0.7, 0.2), 0.27), 0.0)  # eye
        Re = rot_matrix(-8, sx * 26, -sx * 22)
        ec = np.array([sx * 0.78, -0.12, 1.3])
        add(H.ell(ec, (0.62, et, 1.08), Re), 0.12)  # ear
        add(H.cone(ec + Re @ (0, 0, 0.6), ec + Re @ np.array([0, -0.05, 0.98]), 0.4, mm(config.fdm_pick(0.31, 0.55))), 0.1)
        sub(H.ell(ec + Re @ np.array([0, et + 0.02, 0.0]), (0.36, mm(0.26), 0.75), Re), 0.05)  # its cup
    return ops


def fly_frame(a, climb, roll):
    """Rotation of a bat flying outward at bearing a (deg) and climbing by `climb` (deg)."""
    a, e = math.radians(a), math.radians(climb)
    rad = np.array([math.cos(a), math.sin(a), 0.0])
    fwd = rad * math.cos(e) + np.array([0, 0, math.sin(e)])
    up = -rad * math.sin(e) + np.array([0, 0, math.cos(e)])
    return np.stack([np.cross(fwd, up), fwd, up], 1) @ rot_matrix(0, roll, 0)


# ------------------------------------------------------------------ stone
def axis(z):
    """Centre line of the stalagmite at height z above the base top."""
    return np.array([0.35 * math.sin(z * 0.3), 0.4 * math.sin(z * 0.22 + 0.6) - 0.2, 0.0])


def stone_r(z, h):
    return 0.75 + 2.0 * np.clip(1 - z / h, 0, 1) ** 0.8 + 2.2 * np.exp(-np.maximum(z, 0) / 1.3)


def stalagmite(x, y, H, h, s, seed):
    """Flowstone column of height h: rounded tiers, each lipping over the next, cut by drip flutes."""
    nz = Noise3(1.6, seed)
    lean = 1.0 if s == 1.0 else 0.0
    tier = 2.5 * (0.6 + 0.4 * s)

    def fn(X, Y, Z):
        z = Z - H
        ax = x + lean * 0.35 * np.sin(z * 0.3)
        ay = y + lean * (0.4 * np.sin(z * 0.22 + 0.6) - 0.2)
        dx, dy = X - ax, Y - ay
        rho = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        n = nz(X, Y, Z)
        ph = np.mod((z + 0.45 * n + 0.35 * np.sin(3 * th + seed)) / tier, 1.0)
        lip = np.where(ph < 0.22, ph / 0.22, (1 - ph) / 0.78)  # swells down each tier, then tucks under
        lip = np.sin(0.5 * math.pi * np.clip(lip, 0, 1))
        flute = np.abs(np.sin(5.5 * th + 1.2 * n + 0.8 * np.sin(z * 0.5)))
        r = s * stone_r(z, h) + s * 0.42 * lip * np.clip((h - z) / 3, 0.2, 1) + 0.24 * s * flute + 0.12 * n
        top = z - h
        return 0.7 * np.maximum(rho - r, 0.0) + 0.7 * np.minimum(rho - r, 0.0) if top.max() < 0 else \
            0.7 * np.where(top > 0, np.sqrt(np.maximum(rho, 0) ** 2 + top ** 2) - r, rho - r)
    m = 6.5 * s
    return Func(fn, (x - m, y - m, H - 0.7), (x + m, y + m, H + h + 1.6))


def torch_ops(a, b):
    """Dropped torch: a knotted stick with a cord-bound, charred head and a last lick of flame."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    ops = [("add", Cone(a, b, 0.5, 0.6), 0.1), ("add", Sphere(a + d * 1.6, 0.66), 0.2)]
    for i in range(4):
        ops.append(("add", Sphere(b + d * (0.2 + 0.5 * i), 0.95 - 0.06 * abs(i - 1)), 0.05))
    up = np.array([0, 0, 1.0])
    e = b + d * 1.5
    for off, hgt, r in ((0.0, 2.7, 0.85), (-0.9, 1.5, 0.7), (0.7, 1.3, 0.6)):
        p = e + d * off
        q = p + up * hgt * 0.55 - d * 0.35
        ops += [("add", Cone(p, q, r, r * 0.75), 0.3),
                ("add", Cone(q, p + up * hgt + d * 0.15, r * 0.75, config.fdm_pick(0.3, 0.5)), 0.2)]
    return ops


def build(seed=3121):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rock = crust_fn(seed, amp=0.2, crack=0.06, cell=1.0)
    f = Field((-R_top - 0.2, -R_top - 0.2, H - 0.7), (R_top + 0.2, R_top + 0.2, H + 32.0), h)
    # ---- cave floor
    ops = [("add", stalagmite(0, 0, H, STONE, 1.0, seed), 0.0),
           ("add", stalagmite(4.7, 5.2, H, 5.0, 0.5, seed + 1), 0.3),
           ("add", stalagmite(-5.6, 3.4, H, 3.4, 0.42, seed + 2), 0.3),
           ("add", Displace(Ellipsoid((-1.6, 7.6, H + 0.2), (2.6, 1.9, 1.1)), rock, 0.25), 0.4)]  # guano
    rng = np.random.default_rng(seed)
    for _ in range(14):  # droppings and pebbles
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(6.0, 10.3)
        q = rng.uniform(0.35, 0.7)
        ops.append(("add", Displace(Ellipsoid((r * math.cos(a), r * math.sin(a), H + 0.2), (q * 1.25, q, q * 0.8)),
                                    rock, 0.1), 0.12))
    ops += skull_ops(np.array([6.3, -6.4, H + 1.0]), yaw=30.0, pitch=-10.0, scale=0.72)
    ops += torch_ops((-9.2, -2.6, H + 0.6), (-6.6, -5.6, H + 0.75))
    f.apply_ops(ops)
    # ---- the swarm
    for j, (a, z, climb, roll, beat, s) in enumerate(BATS):
        M = fly_frame(a, climb, roll)
        rad = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        hold = axis(z) + rad * (float(stone_r(z, STONE)) + 0.25) + np.array([0, 0, H + z])
        f.apply_ops(bat_ops(hold + M[:, 1] * 2.75 * s, M, s, beat, seed + 10 * j))
    M = fly_frame(-82, 58, -6)  # the leader, off the tip
    f.apply_ops(bat_ops(axis(STONE) + np.array([0, 0, H + STONE + 0.3]) + M[:, 1] * 2.7, M, 1.0, 26, seed + 200))
    # a bat crawling over the floor on its wrists
    M = fly_frame(-70, 14, 0)
    f.apply_ops(bat_ops(np.array([0.6, -7.2, H + 1.35]), M, 0.72, -12, seed + 300, fold=0.7))
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - Z).astype(np.float32)
    rho = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, rho - (R_top - 0.25)).astype(np.float32)
    m = f.to_manifold()
    if config.QUALITY == "print":
        m = m.simplify(0.008)  # merges the flat faces: a third of the triangles, under 0.01 mm off
    TOP = float(m.bounding_box()[5] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the swarm above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_bats.py",
#  "items": [
#   {"id": "detail:swarm_of_bats", "name": "Swarm of Bats", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/swarm_of_bats.jpg", "hp": 22, "armor_class": 12, "challenge": 0.25, "stat_block": "Swarm of Bats (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["swarm"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "hills", "jungle", "mountain", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["fangs", "fur", "skull", "stalagmite", "swarm", "wings"],
#     "gear": ["torch"],
#     "pose": ["bursting off a stalagmite"],
#     "race": ["bat"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bites"]}}
#  ]}
# ///
