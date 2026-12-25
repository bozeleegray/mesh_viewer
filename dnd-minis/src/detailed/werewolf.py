"""Werewolf (hybrid form), Medium, 25 mm base: a wolf-headed lycanthrope rearing up on a forest
floor, taller and heavier than the Wererat, the trunk leaning only a little forward, both clawed
hands raised and spread to strike, howling-snarl jaws open, a broken iron manacle still on each
wrist.

Built on existing kits: the Wererat's hybrid body layout and digitigrade legs (`wererat.py`), the
Gnoll's lean arms and raised claw hands (`gnoll.lean_arm_ops`, `raised_claw_hand`, `HairFur`), and
the Wolf's snarling wedge head, ears and paws (`wolf.head_ops`, `ear_ops`, `paw_ops`,
`canine.surface_details`).

Body: a deep barrel chest and heavy round shoulders over a narrow waist (a predator's wedge), a
humped mane of long lock clumps (`bugbear.LockFur` tiers) over the nape, the shoulders and down the
spine, a chest bib; realism-kit muscles under the fur (deltoids, biceps and triceps on the lean arms,
abdominal plates and serratus on the barrel chest); bent digitigrade legs
(thigh, hamstrings, forward knee, high hock) set down on broad wolf hind paws with four toes,
claws and the heel lifted. Fur (`HairFur`): long on the mane and bib, medium on the back and upper
arms and thighs, close on the muzzle, hands and paws.

Head (wolf kit, scaled 1.35, on a thick neck with a cheek ruff fanning back into the mane): long wedge, flat forehead dropping in a stop to the muzzle bridge,
nose leather, the upper lip curled off long canines and the jaw dropped in a snarl, almond eyes
under brow ridges, tall pointed ears laid back.

Gear: the rags of torn breeches as a tattered kilt front and back, split up the left thigh, with loose
thread fringes on the hem (resin), under a rope belt whose hanging ends are knotted; broken iron
manacles on both wrists (a riveted cuff with a hinge knuckle, a lock plate with a keyhole (resin) and a
dangling broken chain link, a second sprung link on the left). Tail: a bushy brush
hanging behind, curving out to the figure's left.

Base (rocky forest floor): a split, gnawed bone, a fallen branch with twigs, a torn shirt scrap, claw
gouges raked into a patch of earth, pebbles.

Engraved HP 58 (SRD 5.1 Werewolf).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, frame, rot_matrix
from detailed.biped import lerp, limb_ops, rays_points, strap
from detailed.bugbear import Drape, LockFur
from detailed.canine import _basis, _n, fur_pass, surface_details
from detailed.gnoll import HairFur, lean_arm_ops, raised_claw_hand
from detailed.parts import bezier_tube_ops, bone_ops
from detailed.wolf import ear_ops as wolf_ear_ops, head_ops as wolf_head_ops, paw_ops

META = {"name": "Werewolf", "diam": 25.0, "size": "M", "height": 32.0, "color": (118, 110, 104)}
TAGS = {"category": "monster", "race": "werewolf", "creature_type": "humanoid", "role": "brute",
        "weapons": ["claws"], "gear": ["manacles", "rope belt", "bone", "branch"], "armor": "none",
        "features": ["wolf head", "snarl", "fangs", "fur", "mane", "claws", "tail", "digitigrade",
                     "lycanthrope", "ragged clothes"],
        "pose": "rearing, both claws raised"}
HEAD_TOP = None
S_HEAD = 1.35


def manacle(f, wr, el, seed=0, links=1):
    """Riveted iron cuff round the wrist, a little up the forearm from wr, with a broken chain link."""
    ax = _n(np.asarray(wr, float) - np.asarray(el, float))
    c = np.asarray(wr, float) - ax * 1.0
    u, v, _w = frame(ax)
    rc = config.fdm_pick(0.32, 0.55)
    pts = [c + 1.15 * (math.cos(a) * u + math.sin(a) * v) for a in np.linspace(0, 2 * math.pi, 25)]
    for p0, p1 in zip(pts[:-1], pts[1:]):
        f.add(Cone(p0 - ax * 0.35, p1 - ax * 0.35, rc), k=0.1)
        f.add(Cone(p0 + ax * 0.35, p1 + ax * 0.35, rc), k=0.1)
    for a in np.linspace(0, 2 * math.pi, 6, endpoint=False)[1:-1]:
        f.add(Sphere(c + 1.45 * (math.cos(a) * u + math.sin(a) * v), config.fdm_pick(0.22, 0.35)), k=0.05)
    # hinge knuckle on one side: a barrel along the arm, split in three leaves, with a pin head
    hp = c + 1.45 * u
    f.add(Cone(hp - ax * 0.55, hp + ax * 0.55, config.fdm_pick(0.34, 0.45)), k=0.05)
    for e in (-1, 1):
        f.sub(Cone(hp + ax * (e * 0.2) - u * 0.6, hp + ax * (e * 0.2) + u * 0.6, config.fdm_pick(0.05, 0.08)), k=0.01)
        f.add(Sphere(hp + ax * e * 0.62, config.fdm_pick(0.2, 0.3)), k=0.03)
    # the lock plate opposite, with a keyhole
    lp = c - 1.45 * u
    f.add(Box(lp, np.array([0.3, 0.55, 0.62]), 0.1, np.stack([u, v, ax], 1)), k=0.05)
    if not config.FDM:
        f.sub(Sphere(lp - u * 0.32 + ax * 0.12, 0.13), k=0.01)
        f.sub(Cone(lp - u * 0.32 + ax * 0.12, lp - u * 0.32 - ax * 0.2, 0.07), k=0.01)
    # one broken oval link hanging from the bottom of the cuff
    down = np.array([0, 0, -1.0]) - ax * (-ax[2])
    down = _n(down) if np.linalg.norm(down) > 1e-6 else -v
    top = c + down * 1.4
    side = _n(np.cross(down, ax))
    lr = config.fdm_pick(0.3, 0.55)
    q = [top + down * (0.7 - 0.7 * math.cos(a)) + side * 0.45 * math.sin(a) for a in np.linspace(0, 1.75 * math.pi, 12)]
    for p0, p1 in zip(q[:-1], q[1:]):
        f.add(Cone(p0, p1, lr), k=0.05)
    if links > 1:  # a second link through the first, sprung open where it broke from the chain
        top2 = top + down * 1.25
        q = [top2 + down * (0.7 - 0.7 * math.cos(a)) + ax * 0.45 * math.sin(a) for a in np.linspace(0.25 * math.pi, 1.6 * math.pi, 11)]
        for p0, p1 in zip(q[:-1], q[1:]):
            f.add(Cone(p0, p1, lr), k=0.05)


def build(seed=5151):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.115))
    Z = lambda z: H + z  # noqa: E731
    g = H + 0.05
    ops, det = [], []
    lean = rot_matrix(14, 0, 0)
    # ---- heavy wedge trunk: barrel chest, round shoulders, narrow waist, humped mane
    ops += [("add", Ellipsoid((0, 1.0, Z(14.6)), (2.6, 2.1, 2.3)), 0.0),  # hips
            ("add", Ellipsoid((0, 0.2, Z(17.8)), (2.5, 2.0, 2.4), rot_matrix(10, 0, 0)), 1.3),  # waist
            ("add", Ellipsoid((0, -0.8, Z(21.4)), (3.7, 2.8, 3.1), lean), 1.4),  # barrel chest
            ("add", Ellipsoid((0, 0.6, Z(22.8)), (3.6, 2.4, 2.6), lean), 1.4),  # upper back
            ("add", Ellipsoid((0, 0.4, Z(24.6)), (2.8, 2.4, 1.8), rot_matrix(-15, 0, 0)), 1.2),  # mane hump
            ("add", Cone((0, -0.8, Z(23.6)), (0, -3.0, Z(26.6)), 2.5, 2.1), 0.9)]  # thick neck
    for sx in (-1, 1):
        ops.append(("add", Sphere((sx * 4.0, -0.6, Z(23.2)), 1.7), 1.0))  # round shoulders
        ops.append(("add", Ellipsoid((sx * 2.2, 0.6, Z(25.0)), (1.8, 1.6, 1.0), rot_matrix(-20, 0, sx * 25)), 0.8))  # trapezius
        ops.append(("add", Ellipsoid((sx * 1.7, -2.6, Z(21.8)), (1.6, 0.8, 1.3), rot_matrix(15, 0, sx * 12)), 0.7))  # pectorals
        ops.append(("add", Ellipsoid((sx * 2.0, -1.2, Z(18.4)), (0.9, 0.8, 1.7), rot_matrix(10, 0, sx * 8)), 0.7))  # ribs
        ops.append(("add", Ellipsoid((sx * 1.9, 1.6, Z(21.6)), (1.4, 1.0, 2.3), rot_matrix(-15, 0, sx * 14)), 0.7))  # lats
    # ---- head: wolf kit, jaws open, lifted and turned a little to its right
    hc = np.array([-0.3, -3.8, Z(28.0)])
    hR = rot_matrix(-18, 0, -3)
    hb, hd, info = wolf_head_ops(hc, hR, s=S_HEAD, jaw_open=32.0)
    ops += hb
    det += hd
    for sx in (-1, 1):  # cheek ruff: a fan of fur off the back of the jaw, blending into the mane
        ops.append(("add", Ellipsoid(hc + hR @ (np.array([sx * 1.5, 0.9, -0.9]) * S_HEAD), np.array([1.1, 1.2, 1.3]) * S_HEAD, hR @ rot_matrix(20, 0, sx * 25)), 0.8))
    # realism-kit muscle masses under the fur: abdominal plates and serratus on the barrel chest
    for row, z in enumerate((19.2, 17.9, 16.7)):
        for sx in (-1, 1):
            ops.append(("add", Ellipsoid((sx * 0.62, -1.75 + 0.12 * row, Z(z)), (0.6, 0.42, 0.55), rot_matrix(12, 0, 0)), 0.35))
    for sx in (-1, 1):
        for j, z in enumerate((21.0, 20.0, 19.0)):
            ops.append(("add", Ellipsoid((sx * (3.05 - 0.25 * j), -1.3 + 0.2 * j, Z(z)), (0.45, 0.7, 0.38), rot_matrix(0, sx * 35, sx * 15)), 0.35))
    # ---- digitigrade legs on wolf hind paws; right foot leading
    legs = {1: [(2.3, 1.4, Z(13.8)), (3.0, -1.2, Z(8.8)), (3.1, 3.4, Z(3.6)), (3.1, 2.6, g + 1.3)],
            -1: [(-2.3, 0.8, Z(13.8)), (-3.0, -3.4, Z(9.0)), (-3.1, -0.8, Z(3.8)), (-3.1, -1.4, g + 1.3)]}
    feet = []
    for sx, J in legs.items():
        J = [np.array(j, float) for j in J]
        ops += limb_ops(J, [2.0, 1.3, 0.9, 0.8], k=0.6)
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.35) + np.array([sx * 0.3, 0.6, 0.4]), (2.2, 2.2, 3.0), _basis(J[1] - J[0], (0, -1, 0))), 0.9))  # quad / haunch
        ops.append(("add", Sphere(J[1] + np.array([0, 0.9, 0.2]), 1.35), 0.5))  # hock
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45), (1.9, 2.0, 2.8), _basis(J[1] - J[0], (0, -1, 0))), 0.8))  # thigh
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.55) + np.array([sx * 0.2, 0.8, 0]), (1.4, 1.3, 2.2), _basis(J[1] - J[0], (0, 1, 0))), 0.6))
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.3) + np.array([0, 0.35, 0.2]), (1.15, 1.25, 1.9), _basis(J[2] - J[1], (0, 0, 1))), 0.6))  # calf
        ops.append(("add", Cone(lerp(J[1], J[2], 0.55) + np.array([0, 0.5, 0]), J[2] + np.array([0, 0.7, 0.1]), 0.55, 0.42), 0.3))
        legs[sx] = J
        c = np.array([J[3][0], J[3][1] - 0.7, g - 0.1])
        b, d = paw_ops(c, (0.1 * sx, -1.0, 0.0), (0, 0, 1), s=1.3, front=False, side=sx, pads=False)
        ops += b
        det += d
        feet.append((c, np.array([0.1 * sx, -1.0, 0.0])))
    # ---- arms: both raised and clawing, the right higher
    arms = {-1: [(-4.0, -0.6, Z(23.2)), (-7.0, -1.0, Z(21.0)), (-8.0, -2.8, Z(24.8))],
            1: [(4.0, -0.6, Z(23.2)), (6.6, -2.2, Z(19.8)), (6.0, -5.2, Z(22.6))]}
    claws_all = []
    for sx, J in arms.items():
        J = [np.array(j, float) for j in J]
        ops += lean_arm_ops(J, s=0.86)
        arms[sx] = J
        S_, E_ = J[0], J[1]
        ua = _n(E_ - S_)
        ops.append(("add", Ellipsoid(lerp(S_, E_, 0.18) + np.array([0, 0, 0.3]), (1.45, 1.35, 1.6), _basis(ua, (0, -1, 0))), 0.6))  # deltoid capping the shoulder
        ops.append(("add", Ellipsoid(lerp(S_, E_, 0.55) + np.array([0, -0.55, 0.1]), (0.75, 0.7, 1.15), _basis(ua, (0, -1, 0))), 0.45))  # biceps
        ops.append(("add", Ellipsoid(lerp(S_, E_, 0.5) + np.array([0, 0.6, 0.0]), (0.8, 0.75, 1.3), _basis(ua, (0, 1, 0))), 0.45))  # triceps
        el, wr = J[1], J[2]
        fa = _n(wr - el)
        hb_, claws = raised_claw_hand(wr + fa * 0.9, fa, (-0.3 * sx, -1.0, -0.1), s=config.fdm_pick(1.15, 1.3), spread=1.35)
        det += hb_
        claws_all += claws
    # ---- tail: bushy brush hanging behind, swinging out to the left
    tail = [(0, 2.8, Z(14.2)), (0.6, 5.0, Z(12.0)), (1.8, 6.6, Z(8.4)), (3.0, 7.2, Z(5.0))]
    ops += bezier_tube_ops(tail[0], (0.2, 4.2, Z(13.6)), tail[1], 0.9, 1.35, n=6, k=0.4)
    ops += bezier_tube_ops(tail[1], (1.2, 6.0, Z(10.4)), tail[2], 1.35, 1.45, n=6, k=0.3)
    ops += bezier_tube_ops(tail[2], (2.4, 7.0, Z(6.6)), tail[3], 1.45, config.r_haft(0.6), n=6, k=0.3)
    # ---- field
    f = field_from_ops(ops, h, pad=2.4)
    HF = HairFur
    regions = [HF([(info["muzzle0"], info["muzzle1"], 1.0)], hR @ np.array([0, 1.0, 0.2]), 0.26, 0.5, 0.03, seed, strand=0.2, s_amp=0.035),
               HF([(hc, info["skull"], 2.0), (info["brow"], info["muzzle0"], 1.3)], hR @ np.array([0, 1.0, 0.15]), 0.32, 0.75, 0.06, seed + 1, strand=0.24, s_amp=0.05),
               LockFur([((0, -2.4, Z(26.4)), (0, 1.0, Z(23.6)), 3.4), ((0, 1.4, Z(23.0)), (0, 2.3, Z(18.0)), 1.9)],
                       (0, 0.75, -0.65), 0.7, 1.8, config.fdm_pick(0.34, 0.28), seed + 2),  # mane: long lock clumps over the nape and down the spine
               LockFur([((sx * 2.6, 0.0, Z(25.0)), (sx * 4.4, -0.4, Z(22.4)), 1.7) for sx in (-1, 1)], (0, 0.3, -1.0), 0.6, 1.4, config.fdm_pick(0.26, 0.22), seed + 30),  # over the shoulders
               LockFur([(hc + hR @ (np.array([sx * 1.5, 0.9, -0.9]) * S_HEAD), hc + hR @ (np.array([sx * 1.7, 2.0, -1.3]) * S_HEAD), 1.4) for sx in (-1, 1)],
                       hR @ np.array([0, 0.8, -0.5]), 0.5, 1.1, config.fdm_pick(0.22, 0.18), seed + 31),  # cheek ruff
               HF([((0, -2.8, Z(23.4)), (0, -2.6, Z(18.6)), 2.4)], (0, -0.15, -1.0), 0.5, 1.4, 0.18, seed + 4, strand=0.3, s_amp=0.11),  # bib
               HF([((0, 1.6, Z(21.6)), (0, 2.2, Z(15.6)), 2.4)], (0, 0.25, -1.0), 0.42, 1.0, 0.1, seed + 3, strand=0.28, s_amp=0.08),  # back
               HF([(np.asarray(tail[0]), np.asarray(tail[3]), 1.8)], (0.25, 0.4, -0.9), 0.5, 1.4, 0.18, seed + 5, strand=0.3, s_amp=0.1)]  # tail
    for sx in (-1, 1):
        S, E, W = arms[sx]
        regions.append(HF([(S, lerp(S, E, 0.5), 2.0)], (sx * 0.4, 0.2, -1.0), 0.45, 1.1, 0.12, seed + 8 + sx))
        regions.append(HF([(lerp(S, E, 0.4), E, 1.5)], E - S, 0.36, 0.85, 0.07, seed + 11 + sx, strand=0.25))
        regions.append(HF([(E, lerp(E, W, 0.85), 1.3)], _n(E - W) + np.array([0, 0, -0.7]), 0.32, 0.75, 0.06, seed + 14 + sx, strand=0.25))
        Hp, K, A, Ft = legs[sx]
        regions.append(HF([(Hp, lerp(Hp, K, 0.9), 2.3)], (0, 0.2, -1.0), 0.42, 1.0, 0.09, seed + 17 + sx))
        regions.append(HF([(K, A, 1.6)], (0, 0.35, -1.0), 0.32, 0.75, 0.06, seed + 20 + sx, strand=0.25))
        regions.append(HF([(A, Ft, 1.2)], _n(Ft - A), 0.26, 0.45, 0.03, seed + 23 + sx, strand=0.22, s_amp=0.04))
    body_fur = HF([], (0, 0.5, -1.0), 0.4, 0.9, 0.08, seed + 26)
    quiet = [(info["muzzle1"], info["nose"], 0.9), (info["jaw0"], info["jaw1"], 0.8)]
    quiet += [(c, c + fw * 2.0, 1.1) for c, fw in feet]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.9)
    for op, p, k in det + claws_all:
        f.apply(p, op, k)
    for op, p, k in wolf_ear_ops(hc, hR, s=S_HEAD):
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- tattered breeches as a kilt front and back under a rope belt
    th = config.fdm_pick(1.0, 1.4)
    for args in ((0.2, 2.3, 2.9, -1.6, -4.1, Z(15.8), Z(10.4), th, seed + 40, 2.2, 0.38, 0.6),
                 (-0.1, 2.5, 3.1, 3.0, 4.3, Z(15.6), Z(10.8), th, seed + 41, 2.4, 0.38, 2.0)):
        dr = Drape(*args[:9], lam=args[9], fold=args[10], phase=args[11])
        if config.FDM:
            rag0 = dr.rag
            dr.rag = lambda x, y, r0=rag0: 0.6 * r0(x * 0.6, y)
        f.add(dr, k=0.1)
    # a split torn up the front over the left thigh, and loose threads on the hem (resin)
    f.sub(Cone((1.5, -3.6, Z(10.0)), (1.2, -2.6, Z(13.4)), 0.05, config.fdm_pick(0.32, 0.45)), k=0.08)
    if not config.FDM:
        rng = np.random.default_rng(seed + 44)
        for x in np.linspace(-2.4, 2.6, 11):
            y0 = -1.6 + (-4.1 + 1.6) * 0.98
            hit = f.surface_point(np.array([x, y0 + 1.4, Z(10.9)]), (0, -1.0, -0.05))
            if hit is not None and hit[1] < -2.5:
                ln = rng.uniform(0.6, 1.2)
                f.add(Cone(hit + np.array([0, 0.25, 0.1]), hit + np.array([rng.uniform(-0.2, 0.2), 0.1, -ln]), 0.17, 0.12), k=0.05)
    belt_c = np.array([0, 0.9, Z(15.6)])
    belt = rays_points(f, [(belt_c, (math.cos(a), math.sin(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=-0.05, t_max=7.0)
    strap(f, belt, config.fdm_pick(0.9, 1.2), config.fdm_pick(0.55, 0.9), closed=True, rivets=0)
    for i in range(0, len(belt) if not config.FDM else 0, 2):  # rope twist (resin only)
        f.sub(Sphere(belt[i][0] + belt[i][1] * 0.55, config.fdm_pick(0.2, 0.25)), k=0.05)
    knot = f.surface_point(belt_c, _n((0.6, -1.0, 0.0)))
    if knot is not None:
        f.add(Sphere(knot + _n((0.6, -1.0, 0.0)) * 0.3, 0.6), k=0.15)
        for dx in (-0.3, 0.3):
            f.add(Cone(knot + np.array([dx, -0.4, -0.2]), knot + np.array([dx * 2, -0.6, -2.2]), config.r_haft(0.28)), k=0.1)
            f.add(Sphere(knot + np.array([dx * 2, -0.6, -2.2]), config.r_haft(0.28) * 1.2), k=0.05)  # knotted rope end
    # ---- broken manacles
    for sx in (-1, 1):
        manacle(f, arms[sx][2], arms[sx][1], seed + sx, links=2 if sx > 0 else 1)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc + np.array([0, 0.4, 0]), (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: split gnawed bone, fallen branch with twigs, pebbles
    T = H + 0.15
    gops = []
    gops += bone_ops((-8.6, 3.0, T + 0.4), (-4.4, 7.6, T + 0.45), r=0.55, knob=0.9)
    gops.append(("sub", Cone((-6.6, 5.2, T + 1.2), (-5.4, 6.4, T + 1.2), 0.35), 0.05))  # split along the shaft
    br = [(3.4, -9.4, T + 0.5), (6.2, -6.6, T + 0.55), (8.6, -2.4, T + 0.5)]
    gops += bezier_tube_ops(br[0], br[1], br[2], config.r_haft(0.75), config.r_haft(0.5), n=7, k=0.2)
    for p0, p1 in (((5.4, -7.6, T + 0.5), (4.6, -5.0, T + 0.6)), ((7.4, -4.6, T + 0.5), (9.4, -5.6, T + 0.55))):
        gops.append(("add", Cone(p0, p1, config.r_haft(0.4), config.r_haft(0.3)), 0.1))
    for (x, y, r) in [(-9.4, -3.0, 0.9), (-7.2, -7.4, 0.6), (8.4, 4.6, 0.75), (2.0, 9.6, 0.6), (-2.6, 9.8, 0.5)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.05), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    # a torn shirt scrap dropped on the ground, rumpled, with a ragged edge
    for i, (x, y, rx, ry) in enumerate(((-6.4, -4.6, 1.9, 1.3), (-5.0, -5.8, 1.3, 1.0), (-7.4, -6.0, 1.0, 0.8))):
        gops.append(("add", Ellipsoid((x, y, T - 0.05), (rx, ry, 0.42 + 0.08 * i), rot_matrix(0, 0, 30 + 25 * i)), 0.3))
    for x, y in ((-6.0, -4.4), (-5.4, -5.6), (-7.0, -5.2)):
        gops.append(("add", Cone((x - 0.8, y + 0.3, T + 0.32), (x + 0.7, y - 0.4, T + 0.32), 0.17), 0.15))  # rumple
    gops.append(("sub", Cone((-4.6, -4.2, T + 0.6), (-4.0, -5.4, T + 0.6), 0.35), 0.1))  # torn edge
    # claw gouges raked into a raised patch of earth beside the right foot
    gops.append(("add", Ellipsoid((5.6, 2.0, H - 0.05), (2.2, 1.6, 0.6), rot_matrix(0, 0, -25)), 0.4))
    for j in range(3):
        o = np.array([4.6 + 0.55 * j, 0.9 + 0.2 * j, H + 0.62])
        gops.append(("sub", Cone(o, o + np.array([1.2, 2.0, -0.05]), config.fdm_pick(0.13, 0.18)), 0.06))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/werewolf.py",
#  "items": [
#   {"id": "detail:werewolf", "name": "Werewolf", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/werewolf.jpg", "hp": 58, "armor_class": 11, "challenge": 3.0, "stat_block": "Werewolf (SRD 5.1)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "hills"],
#     "features": ["claws", "digitigrade", "fangs", "fur", "lycanthrope", "mane", "ragged clothes", "snarl", "tail", "wolf head"],
#     "gear": ["bone", "branch", "manacles", "rope belt"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing, both claws raised"],
#     "race": ["werewolf"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
