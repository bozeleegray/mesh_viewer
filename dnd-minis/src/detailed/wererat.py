"""Wererat (hybrid form), Medium, 25 mm base: a rat-headed lycanthrope creeping forward out of the
sewers on sewer cobbles, hunched low with the knees bent, a shortsword held up in guard in the right
fist and the clawed left hand raised and spread, snarling over a stolen wedge of cheese.

Built on two existing kits: the Gnoll's lean hunched humanoid body (`gnoll.lean_arm_ops`,
`raised_claw_hand`, `grip_hand`, `HairFur`) and the Giant Rat's head, ears and naked tail
(`rat.head_ops`, `ear_ops`, `head_surface_details`, `ScaledTail`).

Body: a narrow, wiry trunk leaning forward from the hips (a slighter, less humped build than the
Gnoll), round shoulders, a short thick neck carrying the head out in front; lean ropy arms; bent
digitigrade legs (thigh, hamstrings, forward knee, high hock) set down on long plantigrade rat feet
(a long sole, five splayed toes, the middle three longest, a claw on each). Short hair coat
(`HairFur`): close on the muzzle and feet, a little longer over the shoulders, nape and chest, lying
down the limbs.

Head (rat kit, scaled 1.3): a long tapering wedge to a pointed muzzle with puffy whisker pads and
staggered rows of whisker follicles, a rhinarium with nostril slits over a split upper lip lifted off
yellow chisel incisors (the lower jaw dropped in a snarl), small dark almond eyes in shallow sockets,
rounded cupped ears with rolled rims set high on the back of the skull.

Gear: ragged breeches cut down to a tattered kilt front and back (vertical folds, ragged hem), a
leather belt with a square buckle and a coin pouch at the left hip, a leather strap across the chest
from the right shoulder. Shortsword (`arms.longsword` at short-blade proportions): a fullered blade
angled up and forward in guard, a quilloned cross-guard, a wrapped grip and a wheel pommel; the right
hand's fingers wrap the grip with the thumb locked over the index finger toward the guard.

Tail: long, thick at the root and tapering strongly, with fine scale rings (staggered tiles on
resin); it drops behind the figure to the cobbles and lies on them round the figure's left side
toward the front.

Base (cobblestone, a sewer floor): a wedge of holed cheese with a gnawed corner at the front right,
a gnawed bone, scattered coins and pebbles.

Engraved HP 33 (SRD 5.1 Wererat).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.arms import longsword
from detailed.biped import lerp, limb_ops, rays_points, strap
from detailed.bugbear import Drape
from detailed.canine import _basis, _n, fur_pass
from detailed.gnoll import HairFur, grip_hand, lean_arm_ops, raised_claw_hand
from detailed.imp import _Cyl
from detailed.parts import bone_ops
from detailed.rat import ScaledTail, ear_ops, foot_ops as rat_foot_ops, head_ops as rat_head_ops
from detailed.rat import head_surface_details, transport_frames

META = {"name": "Wererat", "diam": 25.0, "size": "M", "height": 29.0, "color": (128, 112, 98)}
TAGS = {"category": "monster", "race": "wererat", "creature_type": "humanoid", "role": "skulker",
        "weapons": ["shortsword"], "gear": ["belt", "pouch", "cheese", "coins", "bone"], "armor": "none",
        "features": ["rat head", "snarl", "whiskers", "incisors", "fur", "claws", "tail", "digitigrade",
                     "lycanthrope", "ragged clothes"],
        "pose": "creeping, sword in guard"}
HEAD_TOP = None
S_HEAD = 1.3
INFO = {}


def _catmull(ctrl, per=8):
    ctrl = np.asarray(ctrl, float)
    c = np.vstack([ctrl[0] * 2 - ctrl[1], ctrl, ctrl[-1] * 2 - ctrl[-2]])
    pts = []
    for i in range(1, len(c) - 2):
        p0, p1, p2, p3 = c[i - 1], c[i], c[i + 1], c[i + 2]
        for t in np.linspace(0, 1, per, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(ctrl[-1])
    return np.asarray(pts)


def tail_ops(H, Z):
    """Naked scaly rat tail: out of the base of the spine, down behind the figure to the cobbles, then
    lying round the left side to the front. Returns ops for its own field."""
    ctrl = [(0.0, 3.4, Z(13.6)), (0.3, 5.4, Z(11.6)), (0.8, 7.0, Z(7.6)), (1.4, 8.3, H + 3.0),
            (2.6, 9.4, H + 1.05), (5.4, 9.2, H + 0.85), (8.2, 7.0, H + 0.75), (9.7, 3.8, H + 0.68),
            (10.0, 0.4, H + 0.62), (9.2, -3.0, H + 0.6), (7.6, -5.6, H + 0.62), (5.6, -7.2, H + 0.8)]
    pts = _catmull(ctrl)
    n = len(pts)
    seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    t = s / s[-1]
    pitch, amp = config.fdm_pick(0.4, 0.75), config.fdm_pick(0.05, 0.08)
    r_tip = config.r_haft(0.45) + amp
    # a rat's tail is thick and muscular where it leaves the rump and tapers steadily along its whole
    # length to a fine tip (no hose of even width): fast taper over the first third, then slower
    radii = r_tip + (1.5 - r_tip) * (1.0 - t) ** 2.2
    N = transport_frames(pts)
    tiles = 0 if config.FDM else 10
    ops = []
    for i0 in range(0, n - 1, 8):
        i1 = min(n, i0 + 9)
        ops.append(("add", ScaledTail(pts[i0:i1], radii[i0:i1], N[i0:i1 - 1], s[i0], pitch, amp, tiles), 0.0))
    return ops


def build(seed=4141):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.115))
    Z = lambda z: H + z  # noqa: E731
    g = H + 0.05
    ops, det = [], []
    lean = rot_matrix(26, 0, 0)
    # ---- wiry trunk leaning forward from the hips
    ops += [("add", Ellipsoid((0, 1.2, Z(13.6)), (2.5, 2.1, 2.2)), 0.0),  # narrow hips
            ("add", Ellipsoid((0, 0.1, Z(16.9)), (2.4, 1.9, 2.4), rot_matrix(18, 0, 0)), 1.3),  # waist
            ("add", Ellipsoid((0, -1.1, Z(20.2)), (3.1, 2.4, 2.8), lean), 1.4),  # chest
            ("add", Ellipsoid((0, 0.6, Z(21.6)), (3.2, 2.2, 2.3), lean), 1.4),  # rounded upper back
            ("add", Cone((0, -1.2, Z(22.0)), (0, -3.9, Z(24.4)), 1.95, 1.6), 0.9),  # short thick neck, thrust forward
            ("add", Ellipsoid((0, -0.9, Z(23.0)), (2.2, 1.8, 1.2), rot_matrix(-22, 0, 0)), 0.9)]  # trapezius
    for sx in (-1, 1):
        ops.append(("add", Sphere((sx * 3.4, -1.0, Z(21.9)), 1.35), 0.9))  # round shoulders
        ops.append(("add", Ellipsoid((sx * 1.4, -2.7, Z(20.4)), (1.35, 0.7, 1.1), rot_matrix(20, 0, sx * 12)), 0.7))  # pectorals
        ops.append(("add", Ellipsoid((sx * 1.9, -1.5, Z(17.4)), (0.85, 0.8, 1.7), rot_matrix(14, 0, sx * 8)), 0.7))  # ribcage
        ops.append(("add", Ellipsoid((sx * 1.6, 1.5, Z(20.6)), (1.2, 0.9, 2.1), rot_matrix(-20, 0, sx * 14)), 0.7))  # lats
    # ---- head: rat kit, nose lifted in a snarl, turned a little to its left
    hc = np.array([0.2, -5.3, Z(25.6)])
    hR = rot_matrix(-10, 0, 8)
    hb, hd, info = rat_head_ops(hc, hR, s=S_HEAD)
    ops += hb
    det += hd
    # ---- digitigrade legs on long rat feet; left foot leading, crouched
    legs = {1: [(2.2, 0.8, Z(12.8)), (2.9, -3.2, Z(8.2)), (3.0, -0.6, Z(3.4)), (3.0, -1.1, g + 0.9)],
            -1: [(-2.2, 1.5, Z(12.8)), (-2.9, -0.6, Z(7.8)), (-3.0, 4.0, Z(3.4)), (-3.0, 3.5, g + 0.9)]}
    feet = []
    for sx, J in legs.items():
        J = [np.array(j, float) for j in J]
        ops += limb_ops(J, [1.8, 1.2, 0.85, 0.75], k=0.6)
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.45), (1.7, 1.85, 2.6), _basis(J[1] - J[0], (0, -1, 0))), 0.8))  # thigh
        ops.append(("add", Ellipsoid(lerp(J[0], J[1], 0.55) + np.array([sx * 0.2, 0.8, 0]), (1.3, 1.2, 2.1), _basis(J[1] - J[0], (0, 1, 0))), 0.6))  # hamstrings
        ops.append(("add", Ellipsoid(lerp(J[1], J[2], 0.3) + np.array([0, 0.35, 0.2]), (1.05, 1.15, 1.8), _basis(J[2] - J[1], (0, 0, 1))), 0.6))  # calf
        ops.append(("add", Cone(lerp(J[1], J[2], 0.55) + np.array([0, 0.45, 0]), J[2] + np.array([0, 0.65, 0.1]), 0.5, 0.4), 0.3))  # hock tendon
        legs[sx] = J
        heel = np.array([J[3][0], J[3][1] + 0.4, g - 0.1])
        fwd = (0.12 * sx, -1.0, 0.0)
        ops.append(("add", Cone(J[3], heel + np.array([0, 0, 0.5]), 0.75, 0.55), 0.3))  # ankle to heel
        # long rat hind feet (about a third of the shank): the sole carries the weight of the crouch
        fb, fd = rat_foot_ops(heel, fwd, length=config.fdm_pick(4.9, 5.1), width=config.fdm_pick(2.0, 2.2))
        ops += fb
        det += fd
        feet.append((heel, _n(np.array(fwd))))
    # ---- arms: right fist round the shortsword in guard, left hand raised and clawing
    blade, grip = 6.6, 3.0
    bd = _n(np.array([-0.12, -0.55, 1.0]))  # blade direction: up and forward
    ax = -bd  # longsword(): from the point back toward the pommel
    r_grip = np.array([-4.9, -4.4, Z(16.6)])
    tip = r_grip + bd * (blade + 0.9 + grip / 2)
    o_r = _n(np.array([-1.0, 0.15, 0.0]) - ax * (np.array([-1.0, 0.15, 0.0]) @ ax))
    rg = config.r_haft(0.45)
    arms = {-1: [(-3.4, -1.0, Z(21.9)), (-5.6, -1.2, Z(17.8)), None],
            1: [(3.4, -1.0, Z(21.9)), (5.8, -2.6, Z(19.6)), (5.5, -4.9, Z(23.6))]}
    arms[-1][2] = r_grip + o_r * (rg + 0.8) + _n(np.array(arms[-1][1]) - r_grip) * 0.9
    for sx, J in arms.items():
        J = [np.array(j, float) for j in J]
        ops += lean_arm_ops(J, s=0.74)
        arms[sx] = J
    el, wr = arms[1][1], arms[1][2]
    fa = _n(wr - el)
    hb_, claws = raised_claw_hand(wr + fa * 0.9, fa, (-0.3, -1.0, -0.1), s=config.fdm_pick(1.05, 1.2), spread=1.3)
    det += hb_
    # ---- field
    f = field_from_ops(ops, h, pad=2.4)
    # ---- fur: short hair, lying back along the head and down the body and limbs
    HF = HairFur
    regions = [HF([(info["muzzle0"], info["muzzle1"], 1.2)], hR @ np.array([0, 1.0, 0.2]), 0.28, 0.55, 0.03, seed, strand=0.2, s_amp=0.035),
               HF([(hc, info["skull"], 2.4), (info["brow"], info["muzzle0"], 1.5)], hR @ np.array([0, 1.0, 0.15]), 0.32, 0.75, 0.05, seed + 1, strand=0.24, s_amp=0.05),
               HF([((0, -3.6, Z(24.2)), (0, 0.4, Z(22.8)), 2.2)], (0, 0.8, -0.6), 0.42, 1.0, 0.1, seed + 2, strand=0.28, s_amp=0.08),  # nape, shoulders
               HF([((0, 1.4, Z(21.0)), (0, 2.4, Z(15.0)), 2.2)], (0, 0.25, -1.0), 0.4, 0.95, 0.09, seed + 3, strand=0.28, s_amp=0.08),  # back
               HF([((0, -2.6, Z(21.4)), (0, -2.0, Z(16.8)), 2.2)], (0, -0.15, -1.0), 0.42, 1.0, 0.1, seed + 4, s_amp=0.08)]  # chest
    for sx in (-1, 1):
        S, E, W = arms[sx]
        regions.append(HF([(S, lerp(S, E, 0.5), 1.8)], (sx * 0.4, 0.2, -1.0), 0.38, 0.85, 0.07, seed + 8 + sx))  # shoulder
        regions.append(HF([(lerp(S, E, 0.4), E, 1.4)], E - S, 0.34, 0.75, 0.05, seed + 11 + sx, strand=0.25))  # upper arm
        regions.append(HF([(E, lerp(E, W, 0.85), 1.3)], _n(E - W) + np.array([0, 0, -0.7]), 0.32, 0.7, 0.05, seed + 14 + sx, strand=0.25))  # forearm
        Hp, K, A, Ft = legs[sx]
        regions.append(HF([(Hp, lerp(Hp, K, 0.9), 2.1)], (0, 0.2, -1.0), 0.38, 0.85, 0.06, seed + 17 + sx))  # thigh
        regions.append(HF([(K, A, 1.5)], (0, 0.35, -1.0), 0.3, 0.65, 0.05, seed + 20 + sx, strand=0.25))  # shank
        regions.append(HF([(A, Ft, 1.1)], _n(Ft - A), 0.26, 0.45, 0.03, seed + 23 + sx, strand=0.22, s_amp=0.04))  # hock
    body_fur = HF([], (0, 0.5, -1.0), 0.38, 0.85, 0.07, seed + 26)
    quiet = [(info["muzzle1"], info["nose"], 0.9), (info["jaw0"], info["jaw1"], 0.8)]
    quiet += [(hl, hl + fw * 4.0, 1.0) for hl, fw in feet]  # bare scaly soles and toes
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.9)
    for op, p, k in det + claws:
        f.apply(p, op, k)
    for op, p, k in ear_ops(info):
        f.apply(p, op, k)
    head_surface_details(f, info)
    # ---- tattered kilt (cut-down breeches) front and back under a leather belt
    th = config.fdm_pick(1.0, 1.4)
    for args in ((0.2, 2.1, 2.7, -1.5, -3.9, Z(15.0), Z(9.6), th, seed + 40, 2.2, 0.36, 0.6),
                 (-0.1, 2.3, 2.9, 3.0, 4.2, Z(14.8), Z(10.0), th, seed + 41, 2.4, 0.36, 2.0)):
        dr = Drape(*args[:9], lam=args[9], fold=args[10], phase=args[11])
        if config.FDM:
            rag0 = dr.rag
            dr.rag = lambda x, y, r0=rag0: 0.6 * r0(x * 0.6, y)
        f.add(dr, k=0.1)
    belt_c = np.array([0, 1.0, Z(14.7)])
    belt = rays_points(f, [(belt_c, (math.cos(a), math.sin(a), 0.0)) for a in np.radians(np.arange(0, 360, 12))], off=-0.05, t_max=7.0)
    strap(f, belt, 1.1, 0.45, closed=True, rivets=0)
    bk = f.surface_point(belt_c, (0.0, -1.0, 0.0))
    if bk is not None:  # square buckle with its pin
        Mb = _basis((0, -1.0, 0), (0, 0, 1))
        f.add(Box(bk + np.array([0, -0.1, 0]), (0.75, 0.75, 0.22), 0.1, Mb), k=0.05)
        f.sub(Box(bk + np.array([0, -0.35, 0]), (0.42, 0.42, 0.3), 0.06, Mb), k=0.03)
        f.add(Cone(bk + np.array([0, -0.25, 0.4]), bk + np.array([0, -0.25, -0.35]), config.r_feature(0.16)), k=0.03)
    pc = f.surface_point(belt_c, _n((1.0, -0.35, 0.0)))
    if pc is not None:  # coin pouch at the left hip, drawstring neck and flap
        o = _n((1.0, -0.35, 0.0))
        pb = pc + o * 0.7 + np.array([0, 0, -1.4])
        f.add(Ellipsoid(pb, (1.0, 0.9, 1.25), _basis(o, (0, 0, 1))), k=0.3)
        f.add(Cone(pb + np.array([0, 0, 1.0]), pc + o * 0.4 + np.array([0, 0, 0.1]), 0.55, 0.45), k=0.15)
        f.add(Ellipsoid(pb + np.array([0, 0, 1.05]), (0.75, 0.7, 0.3)), k=0.08)  # drawstring
    # ---- leather strap across the chest (right shoulder to left hip) and the back
    a0, a1 = np.array([-3.2, -1.2, Z(22.4)]), np.array([2.5, -0.6, Z(15.4)])
    strap(f, rays_points(f, [(lerp(a0, a1, t), _n((0, -1.0, 0.35))) for t in np.linspace(0, 1, 10)], off=0.0, t_max=6.0), 0.95, 0.42, rivets=0)
    b0, b1 = np.array([-3.0, 0.4, Z(22.8)]), np.array([2.4, 2.0, Z(15.2)])
    strap(f, rays_points(f, [(lerp(b0, b1, t), _n((0, 1.0, 0.25))) for t in np.linspace(0, 1, 10)], off=0.0, t_max=6.0), 0.95, 0.42, rivets=0)
    # ---- shortsword in the right fist
    _g, gc, _pc = longsword(f, tip, ax, (1.0, 0.25, 0.0), blade=blade, grip=grip)
    hops, hclaws = grip_hand(gc, ax, o_r, rg, thumb_end=-1)
    for op, p, k in hops + hclaws:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc + np.array([0, 0.4, 0]), (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- tail: own field, its root buried in the hips
    tf = field_from_ops(tail_ops(H, Z), config.vox(0.06), pad=0.4)
    tf.d = np.maximum(tf.d, (H - 0.6) - np.broadcast_to(tf.grid()[2], tf.d.shape)).astype(np.float32)
    # ---- ground: wedge of cheese, gnawed bone, coins, pebbles
    T = H + 0.15
    gops = []
    cc = np.array([-6.6, -5.6, T + 1.0])
    Rc = rot_matrix(0, 0, -30)
    gops.append(("add", Box(cc, (2.4, 1.6, 1.05), 0.15, Rc), 0.0))
    a = math.atan2(2.1, 4.8)  # sloped top: full height at the rind end, down to a thin edge at the point
    nw = np.array([math.sin(a), 0.0, math.cos(a)])
    Mw = np.stack([np.cross((0.0, 1.0, 0.0), nw), (0.0, 1.0, 0.0), nw], 1)
    gops.append(("sub", Box(cc + Rc @ (nw * 3.0 + np.array([0, 0, 0.12])), (4.0, 3.0, 3.0), 0.0, Rc @ Mw), 0.05))
    for q, r in (((-1.2, -1.6, 0.2), 0.5), ((0.3, -1.6, -0.4), 0.38), ((-1.6, 0.4, 1.05), 0.45), ((-2.4, -0.5, -0.2), 0.42),
                 ((0.6, 0.6, -0.2), 0.36), ((-0.6, 1.6, 0.1), 0.4)):
        gops.append(("sub", Sphere(cc + Rc @ np.array(q), r), 0.05))  # holes
    for q in ((-2.4, -1.6, 0.9), (-2.1, -1.6, 0.4), (-2.4, -1.25, 0.6)):
        gops.append(("sub", Sphere(cc + Rc @ np.array(q), 0.32), 0.04))  # tooth marks on the corner
    gops += bone_ops((-4.0, 7.6, T + 0.35), (0.6, 9.4, T + 0.4), r=0.5, knob=0.85)
    ct = config.fdm_pick(0.3, 0.36)
    up = np.array([0, 0, 1.0])
    for c, a in (((-2.2, -8.6), 0), ((-1.0, -9.7), 0), ((0.4, -8.8), 0), ((5.4, 4.0), 0), ((4.2, 6.6), 0), ((-8.6, 2.2), 0)):
        cv = np.array([c[0], c[1], T + ct + (0.25 if a else 0.0)])
        gops.append(("add", _Cyl(cv, _n(np.array([0.3, 0.1, 1.0])) if a else up, 0.62, ct, 0.06), 0.03))
    for (x, y, r) in [(-9.4, -2.0, 0.8), (-8.0, 5.6, 0.6), (6.6, -7.4, 0.7), (-1.6, 10.0, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H - 0.05), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    INFO["sword_tip"] = tip
    return base + gf.to_manifold() + tf.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wererat.py",
#  "items": [
#   {"id": "detail:wererat", "name": "Wererat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/wererat.jpg", "hp": 33, "armor_class": 12, "challenge": 2.0, "stat_block": "Wererat (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["caves", "feywild", "forest", "ruins", "sewer", "shadowfell", "urban"],
#     "features": ["claws", "digitigrade", "fur", "incisors", "lycanthrope", "ragged clothes", "rat head", "snarl", "tail", "whiskers"],
#     "gear": ["belt", "bone", "cheese", "coins", "pouch"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["creeping, sword in guard"],
#     "race": ["wererat"],
#     "role": ["skulker"],
#     "weapons": ["shortsword"]}}
#  ]}
# ///
