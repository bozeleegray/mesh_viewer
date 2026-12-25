"""Hyena, Medium, 25 mm base: a spotted hyena standing over a scavenged carcass, head carried low and
turned to its right, jaws open in its cackling call, the right fore paw planted on a gnawed femur.

Body (on the Wolf's realism kit, `wolf.py`): the hyena's sloping build, the shoulders standing well
above the hips. A deep, heavy chest and a high hump of withers over long forelegs; the back falls
away along a short loin to a low, narrow croup on short, bent hind legs (`wolf.hindleg_ops` with the
stifle and hock set low and the metatarsus slanted). Canine legs without joint balls on compact oval
paws (`wolf.paw_ops`) with arched toes and claws; massive shoulder blades and triceps tie the forelegs
into the chest, and a lean hamstring mass sits behind each short thigh. A thick, muscular neck
carries the head forward and down from the hump.

Head: the wolf's head kit (`wolf.head_ops`) shortened and widened into the hyena's blunt, heavy skull:
a negative muzzle stretch pulls the nose back so the muzzle is short and deep, a broad cranium with a
raised sagittal crest and bulging jaw muscles (temporalis and masseter) behind the eyes; nose leather
with comma nostrils, the jaws open about 30 degrees with a tongue, canines and incisors. Ears large,
upright and rounded (a short, thick blade widening to a broad round tip, with a shallow forward cup
and an inner ridge), set wide on the skull and pricked forward.

Limbs (realism pass): heavy forearms (an extensor belly in front, flexors behind, thick down to the
carpus) and a muscled gaskin over a broad flat hock, so the legs no longer read as stilts.

Coat: short close lock fur (`bugbear.LockFur`, `canine.fur_pass`), velvet on the muzzle, a short
bristly mane standing up along the crest of the neck and down the back to the loin; the spotted coat
as broad, very shallow, soft-edged dimples scattered over the neck, flanks, haunches and upper legs
(fewer and larger in FDM), so they read as markings rather than pits. A short tail, thin at the root, ending in a bushy dark tuft hanging to the hocks.

Base (earth): the scavenged remains: a gnawed femur under the right fore paw, a ribcage arc (spine
segment with five curved ribs) at the left rear, a split shin bone, pebbles and dry grass tufts.

Engraved HP 5 (SRD 5.1 Hyena).

Conventions: millimetres, Z up, the hyena faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur, first_hit
from detailed.canine import FlatCone, _n, fur_pass, surface_details
from detailed.death_dog import _bone
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Hyena", "diam": 25.0, "size": "M", "height": 15.0, "color": (176, 150, 112)}
TAGS = {"category": "monster", "race": "hyena", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["bones", "carcass", "pebbles"], "armor": "none",
        "features": ["spotted coat", "mane", "rounded ears", "open jaws", "claws", "tail tuft", "sloping back"],
        "pose": "standing over a carcass, paw on a bone, cackling"}
HEAD_TOP = None


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    S = {"g": g}
    S["head_c"] = np.array([-0.9, -6.6, g + 11.6])
    S["head_R"] = rot_matrix(22.0, 0.0, -16.0)
    # forelegs long (point of shoulder, elbow, carpus, paw); hind legs short and bent (hip, stifle, hock, paw)
    S["rf"] = [(-1.7, -4.0, g + 11.6), (-1.85, -2.7, g + 8.2), (-1.95, -4.4, g + 2.9), (-2.0, -4.9, g + 1.45)]
    S["lf"] = [(1.7, -4.0, g + 11.6), (1.85, -2.7, g + 8.2), (2.0, -3.3, g + 2.3), (2.05, -3.75, g + 0.85)]
    S["lh"] = [(1.45, 5.0, g + 9.9), (1.7, 3.4, g + 6.2), (1.7, 6.6, g + 3.1), (1.7, 6.0, g + 0.85)]
    S["rh"] = [(-1.45, 5.0, g + 9.9), (-1.7, 3.6, g + 6.1), (-1.75, 6.9, g + 3.0), (-1.75, 6.5, g + 0.85)]
    return S


def ear_ops(c, R, s=1.0):
    """Large, upright, rounded hyena ears set wide on the skull and pricked forward: a broad flat
    blade with a round tip (a wide FlatCone ending in a large radius), cupped forward with a rim left
    round the cup and an inner ridge."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 1.0, 0.5, 1.0))
        tip = P((sx * 1.5, 0.45, 2.3))
        opening = R @ _n((sx * 0.3, -1.0, 0.15))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.85, 1.15)
        ops.append(("add", FlatCone(b0, tip, 0.88 * s, 0.7 * s, t, side=side, rr=0.4 * t), 0.3 * s))
        ops.append(("add", FlatCone(tip + (b0 - tip) * 0.25, tip, 0.72 * s, 0.6 * s, t, side=side, rr=0.45 * t),
                    0.25 * s))  # broad round tip
        ops.append(("add", Ellipsoid(b0 + R @ np.array([0, 0.15, -0.2]) * s, np.array([0.7, 0.6, 0.5]) * s, R), 0.25 * s))
        cut = opening * (t * 0.5 + 0.22 * s)  # shallow cup: the blade keeps its thickness behind it
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.2 + cut, b0 + (tip - b0) * 0.8 + cut, 0.52 * s, 0.4 * s,
                                    0.6 * s, side=side), 0.2 * s))
        ax = _n(tip - b0)
        q0 = b0 + ax * 0.2 * s + opening * 0.12 * s
        ops += bezier_tube_ops(q0, q0 + ax * 0.5 * s + opening * 0.02 * s, q0 + ax * 0.95 * s,
                               config.r_feature(0.17), config.r_feature(0.14), n=5, k=0.05)  # inner ridge
    return ops


# ------------------------------------------------------------------ build
def build(seed=4421):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- trunk: deep heavy chest and high withers, the back falling to a low, narrow croup
    ops += [("add", Ellipsoid((0, -1.6, g + 11.7), (2.25, 3.7, 3.15), rot_matrix(-12, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.2, g + 10.0), (1.6, 2.0, 2.0)), 0.9),  # brisket between the elbows
            ("add", Ellipsoid((0, -4.3, g + 11.3), (1.5, 1.2, 1.6)), 0.7),  # point of the chest
            ("add", Ellipsoid((0, -2.3, g + 14.4), (1.55, 2.5, 1.15), rot_matrix(-10, 0, 0)), 0.8),  # withers hump
            ("add", Ellipsoid((0, 1.6, g + 11.2), (1.95, 2.0, 2.15), rot_matrix(24, 0, 0)), 0.9),  # rear ribs
            ("add", Ellipsoid((0, 3.2, g + 11.4), (1.55, 2.3, 1.55), rot_matrix(-14, 0, 0)), 0.9),  # short loin, falling
            ("add", Ellipsoid((0, 5.3, g + 10.4), (1.6, 1.9, 1.7), rot_matrix(-22, 0, 0)), 0.8)]  # low narrow croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.5, -2.6, g + 12.5), (0.95, 2.0, 2.8), rot_matrix(-22, 0, 0)), 0.7))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.3, 4.9, g + 8.9), (0.9, 1.9, 2.1), rot_matrix(24, 0, 0)), 0.8))  # short thigh
    # ---- neck: thick and muscular, forward and down from the hump to the nape
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.4, 0.0])
    root = np.array([0, -3.4, g + 13.4])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, 0, 0.6]), nape, 2.15, 1.55, n=7, k=0.7)
    ops.append(("add", Ellipsoid(lerp(root, nape, 0.45) + np.array([0, 0, -1.0]), (1.55, 1.5, 1.5)), 0.8))  # throat
    ops.append(("add", Ellipsoid((0, -4.6, g + 11.6), (1.45, 1.15, 1.4)), 0.7))  # chest bib
    # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    for key in ("lh", "rh"):  # hamstring mass behind each short thigh
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, hp[0])
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.4) + np.array([sx * 0.1, 0.7, -0.1]), (0.85, 0.85, 1.8),
                                     rot_matrix(-30, 0, 0)), 0.55))
    for key in ("rf", "lf"):  # heavy triceps
        sh, el = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, sh[0])
        ops.append(("add", Ellipsoid(lerp(sh, el, 0.35) + np.array([sx * 0.3, 0.45, 0.0]), (0.8, 1.15, 1.7),
                                     rot_matrix(-12, 0, 0)), 0.55))
    for key in ("rf", "lf"):  # heavy forearm: extensor belly in front, flexors behind, thick to the carpus
        el, wr = np.asarray(S[key][1], float), np.asarray(S[key][2], float)
        ax = _n(wr - el)
        fwd = _n(np.cross((1, 0, 0), ax))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", Ellipsoid(lerp(el, wr, 0.3) + fwd * 0.2, (0.95, 0.95, 1.9),
                                     rot_matrix(math.degrees(math.atan2(ax[1], -ax[2])), 0, 0)), 0.5))
        ops.append(("add", Cone(lerp(el, wr, 0.2) - fwd * 0.35, lerp(el, wr, 0.8) - fwd * 0.2, 0.7, 0.5), 0.45))
        ops.append(("add", Cone(lerp(el, wr, 0.7), wr, 0.66, 0.6), 0.3))  # cannon, not a stilt
    for key in ("lh", "rh"):  # gaskin and hock: muscled second thigh, a broad flat hock
        st, hk = np.asarray(S[key][1], float), np.asarray(S[key][2], float)
        ops.append(("add", Ellipsoid(lerp(st, hk, 0.35) + np.array([0, 0.3, 0.0]), (0.85, 1.0, 1.4),
                                     rot_matrix(math.degrees(math.atan2(hk[1] - st[1], st[2] - hk[2])), 0, 0)), 0.5))
        ops.append(("add", Ellipsoid(hk + np.array([0, 0.1, 0.1]), (0.62, 0.7, 0.62)), 0.35))
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        if key == "rf":  # planted on top of the femur
            c = np.array([foot[0], foot[1] - 0.2, foot[2] - 0.95])
        else:
            c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, _n((0.1 * np.sign(foot[0]), -1.0, 0.0)), (0, 0, 1), s=1.0, front=front, side=side)
        ops += b
        det += d
    # ---- short tail ending in a bushy tuft at the hocks
    tail = [(0, 6.9, g + 10.9), (0.15, 8.0, g + 9.2), (0.35, 8.4, g + 6.4), (0.5, 8.5, g + 4.0)]
    ops += bezier_tube_ops(tail[0], (0.05, 7.7, g + 10.4), tail[1], 0.72, 0.55, n=6, k=0.25)
    ops += bezier_tube_ops(tail[1], (0.25, 8.35, g + 7.9), tail[2], 0.55, config.r_haft(0.6), n=6, k=0.25)
    ops += bezier_tube_ops(tail[2], (0.45, 8.6, g + 5.0), tail[3], 0.95, config.r_haft(0.55), n=6, k=0.35)  # tuft
    ops.append(("add", Ellipsoid(lerp(tail[2], tail[3], 0.4), (0.95, 0.9, 1.5)), 0.4))
    # ---- head: short, deep blunt muzzle, broad skull with a sagittal crest and jaw muscles
    hb, hd, info = head_ops(hc, hR, s=1.0, w=1.05, mh=1.08, jaw_open=30.0, stretch=-0.2)
    ops += hb
    det += hd
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, 0.3, 1.25)), (0.4, 1.7, 0.6), hR), 0.5))  # sagittal crest
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 1.15, 0.2, 0.55)), (0.75, 1.3, 0.9), hR), 0.5))  # temporalis
        ops.append(("add", Ellipsoid(P((sx * 1.25, -1.0, -1.05)), (0.7, 1.0, 0.85), hR), 0.45))  # masseter
    f = field_from_ops(ops, h, pad=1.4)
    # ---- fur: short and close, a bristly mane up the neck crest and down the back
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.0) for k in Jn]
    mane = [(nape + np.array([0, 0, 1.2]), np.array([0, -2.6, g + 15.3]), 0.9),
            (np.array([0, -2.6, g + 15.3]), np.array([0, 2.6, g + 13.0]), 0.75)]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.1)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
        LockFur([(hc, info["skull"], 1.7), (info["brow"], info["muzzle0"], 1.0)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05, seed + 1),
        LockFur([(root, nape, 2.0)], (0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),  # neck
        LockFur(mane, (0, 0.35, 0.94), 0.3, 1.0, config.fdm_pick(0.22, 0.12), seed + 3),  # mane: up
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),  # lower legs: close
        LockFur([(np.asarray(tail[2]), np.asarray(tail[3]), 1.2)], (0.05, 0.1, -1.0), 0.3, 1.2, 0.18, seed + 5),  # tuft
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6)
    quiet = [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.65)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    # mane: a ridge of erect locks, raised along the crest of the neck and back (after the fur pass)
    mops = []
    for (a, b, _r) in mane:
        for t in np.linspace(0, 1, 9)[:-1]:
            p = lerp(a, b, t + rng.uniform(-0.03, 0.03))
            top = first_hit(f, p + np.array([0, 0, 2.5]), np.array([0, 0, -1.0]), t_max=5.0)
            if top is None:
                continue
            for sx in (-0.25, 0.25):
                q0 = top + np.array([sx, 0, -0.15])
                tip = q0 + np.array([sx * 0.5, rng.uniform(0.2, 0.5), config.fdm_pick(0.85, 0.7)])
                mops.append(("add", Cone(q0, tip, config.r_feature(0.32), config.r_feature(0.16)), 0.12))
    for op, p, k in mops:
        f.apply(p, op, k)
    # ---- spotted coat: shallow round dimples over neck, flanks, haunches and upper legs
    # broad and very shallow, with a soft edge, so they read as coat markings and not as pits
    n_spots, rs, dep = (55, 0.6, 0.09) if config.FDM else (90, 0.55, 0.06)
    spine = [np.array([0, -4.0, g + 12.6]), np.array([0, 0.0, g + 12.0]), np.array([0, 4.8, g + 10.3])]
    placed = []
    tries = 0
    while len(placed) < n_spots and tries < 2000:
        tries += 1
        sxx = rng.choice((-1.0, 1.0))
        u = rng.uniform(0, 1)
        c = lerp(spine[0], spine[1], u * 2) if u < 0.5 else lerp(spine[1], spine[2], u * 2 - 1)
        el = rng.uniform(-70, 55)  # angle above/below horizontal
        d = _n((sxx * math.cos(math.radians(el)), rng.uniform(-0.35, 0.35), math.sin(math.radians(el))))
        p = first_hit(f, c + d * 0.5, d, t_max=5.0)
        if p is None or p[2] < g + 5.5:
            continue
        if any(np.linalg.norm(p - q) < rs * 2.4 for q in placed):
            continue
        placed.append(p)
        f.sub(Sphere(p + d * (rs - dep), rs), k=0.12)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- ears last, so no fur lands on them
    for op, p, k in ear_ops(hc, hR):
        f.apply(p, op, k)
    # keep everything above the ground plane and inside the base
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(np.array([0, -2.4, g + 13.0]), (0, 0, 1))  # top of the withers hump (mane)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: the scavenged carcass, pebbles and dry grass
    gops = []
    rf_paw = np.array(S["rf"][-1], float)
    _bone(gops, (rf_paw[0] - 2.4, rf_paw[1] - 1.2, H + 0.42), (rf_paw[0] + 2.8, rf_paw[1] + 0.6, H + 0.42), 0.46)  # femur
    _bone(gops, (5.6, -6.6, H + 0.25), (7.8, -3.9, H + 0.25), 0.26)  # split shin bone
    gops.append(("sub", Cone((7.3, -4.5, H + 0.6), (8.2, -3.4, H + 0.6), 0.22), 0.04))
    # ribcage arc at the left rear: a spine segment with five curved ribs
    sp0, sp1 = np.array([5.2, 6.4, H + 0.45]), np.array([8.4, 1.6, H + 0.45])
    gops.append(("add", Cone(sp0, sp1, config.r_feature(0.38)), 0.05))
    for k in range(5):
        a = lerp(sp0, sp1, 0.12 + 0.19 * k)
        side = _n(np.cross(sp1 - sp0, (0, 0, 1)))  # toward the centre of the base
        rl = 2.0 - 0.18 * abs(k - 1.5)  # longest ribs mid-chest
        pts = [a + side * rl * (1 - math.cos(t)) * 0.9 + np.array([0, 0, rl * math.sin(t) * 0.85])
               for t in np.linspace(0.0, 2.0, 7)]  # arching up and over, curling back toward the ground
        for q0, q1 in zip(pts[:-1], pts[1:]):
            gops.append(("add", Cone(q0, q1, config.r_feature(0.22)), 0.04))
        gops.append(("add", Sphere(a + np.array([0, 0, 0.3]), config.r_feature(0.34)), 0.05))  # vertebra
    for c, r in (((-6.8, 6.6), 0.55), ((-8.4, -2.4), 0.45), ((2.6, 9.6), 0.5), ((0.4, -10.4), 0.42)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    for cx, cy in ((-8.2, 2.4), (6.6, -8.0), (-3.6, 9.4)):
        for _ in range(8):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(25, 55)
            ln = rng.uniform(1.0, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            mid = p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2
            gops += bezier_tube_ops(p0, mid, p0 + d * ln, config.r_feature(0.3), config.r_feature(0.2), n=4, k=0.05)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gX, gY, _ = ground.grid()  # grass tufts stay inside the base rim
    ground.d = np.maximum(ground.d, np.sqrt(gX ** 2 + gY ** 2) - (R_top - 0.45)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Top of the withers hump above the base top (the hyena's highest point; the head is carried low)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hyena.py",
#  "items": [
#   {"id": "detail:hyena", "name": "Hyena", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/hyena.jpg", "hp": 5, "armor_class": 11, "challenge": 0.0, "stat_block": "Hyena (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "ruins", "shadowfell"],
#     "features": ["claws", "mane", "open jaws", "rounded ears", "sloping back", "spotted coat", "tail tuft"],
#     "gear": ["bones", "carcass", "pebbles"],
#     "pose": ["standing over a carcass, paw on a bone, cackling"],
#     "race": ["hyena"],
#     "role": ["animal"]}}
#  ]}
# ///
