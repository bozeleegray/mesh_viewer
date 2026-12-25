"""Mastiff, Medium, 25 mm base: a heavy mastiff standing guard on a flagged yard, head low and thrust
forward, hackles up, jaws parted in a growl, all four paws planted.

Built on the Jackal/Hyena wolf-kit body (`wolf.py`), made massive: a deep barrel chest, a broad level
back, thick short legs on large round paws (`wolf.paw_ops`), a thick short neck with a loose dewlap and
a broad, deep head (`wolf.head_ops`) with a short square muzzle, heavy jowls, brow wrinkles and folded
drop ears hanging beside the cheeks. A thick tail carried low. Short close lock fur (`bugbear.LockFur`,
`canine.fur_pass`) with raised hackles along the neck and shoulders.

Base (earth): a chewed leather strap, a gnawed bone and pebbles.

Realism pass (#695): mastiff proportions instead of the wolf kit's: the trunk sits 1.3 mm lower and
broader, the brisket reaching down to the elbows, the legs shorter and heavy (straight-boned forearms and
broad wrists, muscled gaskins and hocks) on bigger round paws with their claws and pads at a readable
size. The drop ears were built for an unscaled head; they are now sized to it, each a thick rounded flap
rooted high on the skull with a rolled fold where it breaks forward, hanging flat beside the cheek. Head:
pendulous flews hanging below the lower jaw line, a broad square front to the muzzle, and three deep
wrinkles across the brow and stop (resin). The hackles rake back along the crest instead of standing
straight up. The tail tapers from a thick root to the hock with no club of fur at the end. A studded
leather collar follows the neck fur (two bands, studs, a D-ring under the throat); the round "strap" on
the ground is now a flat, torn leather leash with a buckle and a frayed, bitten end.

Engraved HP 5 (SRD 5.1 Mastiff).

Conventions: millimetres, Z up, the mastiff faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur, first_hit
from detailed.canine import FlatCone, _n, fur_pass, surface_details
from detailed.death_dog import _bone
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube
from detailed.wolf import foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Mastiff", "diam": 25.0, "size": "M", "height": 15.0, "color": (150, 112, 74)}
TAGS = {"category": "monster", "race": "mastiff", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["bones", "pebbles", "collar", "leash"], "armor": "none",
        "features": ["drop ears", "heavy jowls", "dewlap", "hackles", "short muzzle", "claws"],
        "pose": "standing guard, head low, growling"}
HEAD_TOP = None


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    S = {"g": g}
    S["head_c"] = np.array([-0.5, -7.2, g + 8.7])
    S["head_R"] = rot_matrix(14.0, 0.0, -10.0)
    S["rf"] = [(-1.8, -3.6, g + 8.5), (-1.95, -3.0, g + 5.6), (-2.0, -3.9, g + 2.3), (-2.05, -4.3, g + 1.2)]
    S["lf"] = [(1.8, -3.6, g + 8.5), (1.95, -3.0, g + 5.6), (2.0, -3.9, g + 2.3), (2.05, -4.3, g + 1.2)]
    S["lh"] = [(1.7, 4.3, g + 8.1), (2.05, 3.2, g + 5.3), (2.0, 5.3, g + 2.8), (2.0, 4.9, g + 0.9)]
    S["rh"] = [(-1.7, 4.3, g + 8.1), (-2.05, 3.0, g + 5.2), (-2.0, 5.1, g + 2.7), (-2.0, 4.7, g + 0.9)]
    return S


def ear_ops(c, R, s=1.0):
    """Folded drop ears: a thick, rounded triangular flap rooted high on the side of the skull, a rolled fold
    where it breaks forward over the root, then hanging flat beside the cheek to below the eye, rounded at
    the tip and held a little off the cheek so the edge casts a line."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    fwd = R @ np.array([0.0, -1.0, 0.0])
    t = config.fdm_pick(0.8, 1.1)
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 1.2, 0.55, 1.25))
        fold = P((sx * 1.75, 0.2, 1.0))
        tip = P((sx * 2.1, -0.7, -0.95))
        ops.append(("add", FlatCone(b0, fold, 0.95 * s, 0.98 * s, t, side=np.cross(fwd, fold - b0), rr=0.3 * t), 0.25 * s))
        ops.append(("add", FlatCone(fold, tip, 1.0 * s, 0.5 * s, t, side=np.cross(fwd, tip - fold), rr=0.3 * t), 0.15 * s))
        ops.append(("add", Ellipsoid(fold + R @ np.array([sx * 0.05, 0.0, 0.08]) * s, np.array([0.42, 0.95, 0.4]) * s, R), 0.2 * s))  # rolled fold
        ops.append(("add", Ellipsoid(b0 + R @ np.array([sx * 0.1, 0.1, -0.1]) * s, np.array([0.7, 0.6, 0.45]) * s, R), 0.25 * s))  # root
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
    # ---- trunk: narrow chest, level back, tucked-up waist
    B = g - 1.3  # the trunk sits 1.3 mm lower than on the wolf kit: shorter legs, a deeper chest
    ops += [("add", Ellipsoid((0, -2.2, B + 10.4), (2.6, 3.2, 3.05), rot_matrix(-8, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.3, B + 8.9), (2.05, 1.9, 2.1)), 0.8),  # brisket, down to the elbows
            ("add", Ellipsoid((0, -4.1, B + 10.2), (1.95, 1.25, 1.8)), 0.7),  # broad point of the chest
            ("add", Ellipsoid((0, 0.6, B + 10.5), (2.35, 2.3, 2.2), rot_matrix(6, 0, 0)), 0.9),  # rear ribs
            ("add", Ellipsoid((0, 2.5, B + 10.4), (2.1, 1.7, 1.95)), 0.9),  # loin: only a slight tuck-up
            ("add", Ellipsoid((0, 4.2, B + 10.3), (2.2, 1.8, 2.05)), 0.8)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.45, -2.8, B + 11.3), (1.05, 1.8, 2.4), rot_matrix(-20, 0, 0)), 0.7))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.3, 4.2, B + 8.8), (1.1, 1.85, 2.1), rot_matrix(20, 0, 0)), 0.8))  # thigh
    # ---- neck: thick and muscular, forward and down from the hump to the nape
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.4, 0.0])
    root = np.array([0, -3.4, B + 11.6])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, 0, 0.5]), nape, 2.5, 2.0, n=7, k=0.7)
    ops.append(("add", Ellipsoid(lerp(root, nape, 0.45) + np.array([0, 0, -1.0]), (1.75, 1.6, 1.5)), 0.8))  # throat and dewlap
        # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    for key in ("lh", "rh"):  # hamstring mass behind each short thigh
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, hp[0])
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.4) + np.array([sx * 0.1, 0.7, -0.1]), (0.95, 0.95, 1.8),
                                     rot_matrix(-30, 0, 0)), 0.55))
    for key in ("rf", "lf"):  # thick, straight-boned forearms and heavy wrists
        el, wr, pw = (np.asarray(p, float) for p in S[key][1:])
        ops.append(("add", Cone(el, wr, 0.98, 0.72), 0.35))
        ops.append(("add", Cone(wr, pw, 0.72, 0.68), 0.2))
    for key in ("lh", "rh"):  # muscled gaskin and a broad hock
        st, hk, pw = (np.asarray(p, float) for p in S[key][1:])
        ops.append(("add", Cone(st, hk, 0.95, 0.62), 0.35))
        ops.append(("add", Cone(hk, pw, 0.62, 0.6), 0.2))
    for key in ("rf", "lf"):  # heavy triceps
        sh, el = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, sh[0])
        ops.append(("add", Ellipsoid(lerp(sh, el, 0.35) + np.array([sx * 0.3, 0.45, 0.0]), (0.85, 1.1, 1.8),
                                     rot_matrix(-12, 0, 0)), 0.55))
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        if False:
            pass
        else:
            c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, _n((0.12 * np.sign(foot[0]), -1.0, 0.0)), (0, 0, 1), s=1.32 if front else 1.25,
                       front=front, side=side)  # big, round, well-knuckled paws
        ops += b
        det += d
    # ---- thick tail carried low, tapering
    tail = [(0, 5.9, B + 9.7), (0.2, 7.1, B + 8.1), (0.45, 7.8, B + 6.0), (0.6, 8.0, B + 4.0)]
    ops += bezier_tube_ops(tail[0], (0.1, 6.7, B + 9.3), tail[1], 0.95, 0.72, n=6, k=0.3)
    ops += bezier_tube_ops(tail[1], (0.35, 7.6, B + 7.1), tail[2], 0.72, 0.55, n=6, k=0.2)
    ops += bezier_tube_ops(tail[2], (0.55, 8.0, B + 5.0), tail[3], 0.55, config.r_haft(0.4), n=6, k=0.15)
    # ---- head: short, deep blunt muzzle, broad skull with a sagittal crest and jaw muscles
    hb, hd, info = head_ops(hc, hR, s=1.12, w=1.15, mh=1.15, jaw_open=24.0, stretch=-0.25)
    ops += hb
    det += hd
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, 0.3, 1.25)), (0.4, 1.5, 0.5), hR), 0.5))  # sagittal crest
    for sx in (-1, 1):  # heavy jowls, brow ridges, and pendulous flews hanging below the lower jaw line
        ops.append(("add", Ellipsoid(P((sx * 1.25, -1.9, -0.95)), (0.85, 1.35, 1.0), hR), 0.5))
        ops.append(("add", Ellipsoid(P((sx * 0.75, -0.7, 0.85)), (0.6, 0.9, 0.35), hR), 0.4))
        ops.append(("add", Ellipsoid(P((sx * 0.95, -3.3, -1.45)), (0.5, 1.05, 0.72), hR @ rot_matrix(-8, 0, 0)), 0.35))
    ops.append(("add", Ellipsoid(P((0, -3.6, -0.75)), (1.0, 0.65, 0.68), hR), 0.45))  # broad, square muzzle behind the nose
    if not config.FDM:  # deep wrinkles across the brow and the stop
        for k, (y, z, w) in enumerate(((-1.25, 1.05, 0.75), (-1.65, 0.95, 0.65), (-2.05, 0.72, 0.55))):
            det.append(("sub", Cone(P((-w, y, z)), P((w, y - 0.08, z)), 0.08), 0.05))
    f = field_from_ops(ops, h, pad=1.4)
    # ---- fur: short and close, a bristly mane up the neck crest and down the back
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.0) for k in Jn]
    mane = [(nape + np.array([0, 0, 1.2]), np.array([0, -2.6, B + 13.0]), 0.8),
            (np.array([0, -2.6, B + 13.0]), np.array([0, 0.6, B + 12.6]), 0.6)]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.1)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
        LockFur([(hc, info["skull"], 1.7), (info["brow"], info["muzzle0"], 1.0)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05, seed + 1),
        LockFur([(root, nape, 2.0)], (0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),  # neck
        LockFur(mane, (0, 0.35, 0.94), 0.3, 1.0, config.fdm_pick(0.22, 0.12), seed + 3),  # mane: up
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),  # lower legs: close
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
                # hackles stand up but rake back along the crest, the way raised hair lies over the withers
                tip = q0 + np.array([sx * 0.4, rng.uniform(0.6, 0.9), config.fdm_pick(0.6, 0.55)])
                mops.append(("add", Cone(q0, tip, config.r_feature(0.32), config.r_feature(0.16)), 0.12))
    for op, p, k in mops:
        f.apply(p, op, k)
    # ---- spotted coat: shallow round dimples over neck, flanks, haunches and upper legs
    n_spots, rs, dep = (0, 0.36, 0.13) if config.FDM else (0, 0.3, 0.1)
    spine = [np.array([0, -4.0, B + 12.6]), np.array([0, 0.0, B + 12.0]), np.array([0, 4.8, B + 10.3])]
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
        f.sub(Sphere(p + d * (rs - dep), rs), k=0.05)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- studded leather collar round the neck: a flat band following the fur surface, with studs and a ring
    ax = _n(nape - root)
    cc = lerp(root, nape, 0.6)
    u0 = _n(np.cross(ax, (1.0, 0, 0)))
    u1 = np.cross(ax, u0)
    band = {o: [] for o in (-0.28, 0.28)}
    studs = []
    for i in range(36):
        a = 2 * math.pi * i / 36
        d = math.cos(a) * u0 + math.sin(a) * u1
        for o in band:
            q = first_hit(f, cc + ax * o, d, t_max=5.0)
            band[o].append((q if q is not None else cc + ax * o + d * 2.2) + d * 0.08)
        if i % 4 == 2:
            studs.append((band[-0.28][-1] + band[0.28][-1]) / 2 + d * 0.28)
    for o, pts in band.items():
        f.add(Tube(pts + [pts[0]], [config.r_feature(0.3)] * (len(pts) + 1)), k=0.12)
    for q in studs:
        f.add(Sphere(q, config.r_feature(0.24)), k=0.05)
    lo = min((q for q in band[0.28]), key=lambda q: q[2])  # D-ring hanging under the throat
    ring = [lo + np.array([0.55 * math.sin(t), 0.12 * math.sin(t), -0.55 * (1 - math.cos(t)) - 0.1]) for t in np.linspace(0, 2 * math.pi, 13)]
    f.add(Tube(ring, [config.r_feature(0.26)] * len(ring)), k=0.05)
    # ---- ears last, so no fur lands on them
    for op, p, k in ear_ops(hc, hR, s=1.12):
        f.apply(p, op, k)
    # keep everything above the ground plane and inside the base
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(np.array([0, -2.6, B + 12.6]), (0, 0, 1))  # top of the withers
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: the scavenged carcass, pebbles and dry grass
    gops = []
    rf_paw = np.array(S["rf"][-1], float)
    _bone(gops, (rf_paw[0] - 6.0, rf_paw[1] - 2.4, H + 0.35), (rf_paw[0] - 2.8, rf_paw[1] - 5.0, H + 0.35), 0.42)  # gnawed bone
    # torn leather leash: a flat strap lying in a loose S with a buckle at one end and a frayed, bitten end
    st = config.fdm_min(0.36, 0.6)
    strap = [np.array([4.0, -6.0, H + 0.15]), np.array([6.6, -3.4, H + 0.15]), np.array([6.0, 0.4, H + 0.15])]
    ts = np.linspace(0, 1, 14)
    sp = [(1 - t) ** 2 * strap[0] + 2 * (1 - t) * t * strap[1] + t * t * strap[2] for t in ts]
    for i in range(len(sp) - 1):
        a, b = sp[i], sp[i + 1]
        dd = b - a
        ang = math.degrees(math.atan2(dd[1], dd[0]))
        gops.append(("add", Box((a + b) / 2 + np.array([0, 0, 0.04 * math.sin(i)]), (np.linalg.norm(dd) / 2 + 0.05, 0.48, st / 2),
                                0.08, rot_matrix(0, 0, ang)), 0.05))
    d0 = _n(sp[1] - sp[0])
    n0 = np.array([-d0[1], d0[0], 0.0])
    bk = sp[0] - d0 * 0.45 + np.array([0, 0, 0.12])  # buckle frame and tongue
    corners = [bk + n0 * 0.7 + d0 * 0.4, bk - n0 * 0.7 + d0 * 0.4, bk - n0 * 0.7 - d0 * 0.4, bk + n0 * 0.7 - d0 * 0.4]
    gops.append(("add", Tube(corners + [corners[0]], [config.r_feature(0.22)] * 5), 0.03))
    gops.append(("add", Cone(bk - d0 * 0.35, bk + d0 * 0.45, config.r_feature(0.15)), 0.03))
    for k_ in range(4):  # bitten, frayed end: ragged tongues of leather
        e = sp[-1] + n0 * (0.33 * (k_ - 1.5)) * 0.9
        de = _n(sp[-1] - sp[-2])
        gops.append(("add", Cone(e, e + de * (0.35 + 0.18 * (k_ % 2)), config.r_feature(0.18), config.r_feature(0.12)), 0.03))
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
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Top of the withers above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mastiff.py",
#  "items": [
#   {"id": "detail:mastiff", "name": "Mastiff", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/mastiff.jpg", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Mastiff (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "hills", "urban"],
#     "features": ["claws", "dewlap", "drop ears", "hackles", "heavy jowls", "short muzzle"],
#     "gear": ["bones", "collar", "leash", "pebbles"],
#     "pose": ["standing guard, head low, growling"],
#     "race": ["mastiff"],
#     "role": ["animal"]}}
#  ]}
# ///
