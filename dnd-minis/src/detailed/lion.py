"""Lion, Large, 50 mm base: a male lion stalking low across a rocky ledge, head lowered into its mane,
jaws open in a snarl, the left forepaw lifted mid-step.

Modelled at Medium scale on the Panther's body (`panther.py`: wolf leg kit, big-cat forearms and paws,
coiled hind legs, snarling feline head) and scaled up 1.9x onto a 50 mm base. The lion adds a heavy
mane of layered, swept locks (noise-displaced ellipsoid masses with directional ridges) framing the
head, over the shoulders and under the chest; a long tail; a broad rocky ledge base with a boulder, a gnawed
bone, grass tufts and pebbles.

Realism pass (#698): every feature-size clamp (`config.r_feature`, `config.r_haft`) is divided by the 1.9x
scale while the lion is built (`_true_scale`), so whisker roots, claws, teeth and grass blades come out at
the printer minimum instead of 1.9 times it. The tail is a lion's tail, not a hose: about a third as thick
at the root, tapering, hanging from the rump to the ground and lifting at the end into a black tuft (a
pointed brush scored into strands). The mane locks are swept and irregular instead of evenly spaced
radial ridges: the lock phase is warped by noise and runs back along the neck, the lock depth and width
vary from clump to clump, and pointed lock ends break the mane's outline at the cheeks, throat and
shoulders. The boulder is a fractured rock (an ellipsoid cut by tilted planes into flat facets with
rounded arrises, a crack and spalled chips at its foot) instead of a blob.

Engraved HP 26 (SRD 5.1 Lion).

Conventions: millimetres, Z up, the lion faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n, _tip
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

SCALE = 1.9
META = {"name": "Lion", "diam": 50.0, "size": "L", "height": 22.0, "color": (196, 160, 98)}
TAGS = {"category": "monster", "race": "lion", "creature_type": "beast", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["bone"], "armor": "none",
        "features": ["mane", "snarl", "fangs", "whiskers", "tail tuft"], "pose": "stalking low, paw raised"}
TAIL = [(0.0, 7.3, 8.5), (0.15, 8.7, 7.2), (0.45, 9.7, 4.9), (1.0, 10.1, 2.6), (2.2, 9.9, 0.95),
        (3.9, 9.0, 0.75), (5.3, 7.6, 0.95), (6.0, 6.5, 1.6), (6.1, 5.8, 2.3)]
TOP = None


def catmull(ctrl, n=200):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


class _true_scale:
    """While the lion is built at Medium scale, clamp thin features to the printer minimum divided by
    SCALE, so after the 1.9x scale-up they come out at the minimum rather than 1.9 times it."""

    def __enter__(self):
        self.rf, self.rh = config.r_feature, config.r_haft
        mf = config.min_feature() / 2.0 / SCALE
        mh = (1.0 if config.FDM else 0.9) / 2.0 / SCALE
        config.r_feature = lambda r: max(r, mf)
        config.r_haft = lambda r: max(r, mh)
        return self

    def __exit__(self, *exc):
        config.r_feature, config.r_haft = self.rf, self.rh
        return False


# ------------------------------------------------------------------ skeleton
def skeleton(g):
    S = {}
    S["head_c"] = np.array([0.3, -7.2, g + 8.2])
    S["head_R"] = rot_matrix(-8.0, 0.0, 10.0)  # muzzle a little down, head turned to its left
    # front: point of shoulder, elbow, carpus, paw; hind: hip, stifle, hock, paw
    S["rf"] = [(-1.7, -3.9, g + 8.0), (-2.0, -2.5, g + 4.8), (-1.9, -4.3, g + 1.9), (-1.9, -4.8, g + 0.85)]
    S["lf"] = [(1.7, -3.9, g + 8.0), (2.0, -2.4, g + 5.2), (2.0, -4.3, g + 3.9), (2.0, -5.0, g + 3.2)]
    S["lh"] = [(1.65, 5.4, g + 8.4), (2.0, 2.6, g + 5.0), (1.9, 7.2, g + 2.9), (1.9, 6.5, g + 0.85)]
    S["rh"] = [(-1.65, 5.4, g + 8.4), (-2.0, 3.2, g + 4.8), (-1.9, 7.8, g + 2.7), (-1.9, 7.2, g + 0.85)]
    return S


# ------------------------------------------------------------------ head
def head_ops(c, R, s=1.0, jaw_open=30.0):
    """Short, broad snarling cat head (local -Y forward, +X the figure's left).
    Returns (body ops, detail ops, ear ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)
    rf = config.r_feature
    body, det, ears = [], [], []
    body.append(("add", E((0, 0.25, 0.1), (1.45, 1.55, 1.2)), 0.0))  # rounded cranium
    body.append(("add", E((0, 1.1, 0.55), (0.4, 0.9, 0.45)), 0.35 * s))  # sagittal crest
    body.append(("add", E((0, -0.75, 0.42), (1.1, 0.75, 0.66)), 0.4 * s))  # forehead
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.18, -0.45, -0.35), (0.72, 1.0, 0.72)), 0.4 * s))  # zygomatic cheeks
        body.append(("add", E((sx * 0.7, -1.3, 0.58), (0.5, 0.36, 0.24), rot_matrix(0, -sx * 14, 0)), 0.2 * s))  # heavy brows
        body.append(("add", E((sx * 0.46, -2.05, -0.5), (0.5, 0.5, 0.45)), 0.25 * s))  # whisker pads
    body.append(("add", E((0, -1.55, -0.2), (0.82, 0.9, 0.66)), 0.4 * s))  # short muzzle
    body.append(("add", E((0, -1.85, 0.12), (0.46, 0.75, 0.38)), 0.3 * s))  # nose bridge
    # open mouth: cut the gape, then the lower jaw swung down about its hinge
    body.append(("sub", E((0, -1.7, -0.98), (0.62, 1.15, 0.3), rot_matrix(jaw_open * 0.45, 0, 0)), 0.1 * s))
    piv = np.array([0, -0.2, -0.75])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))
    Rj = R @ Rj0
    body.append(("add", Ellipsoid(J((0, -1.2, -1.05)), np.array([0.75, 1.1, 0.38]) * s, Rj), 0.3 * s))  # lower jaw
    body.append(("add", Ellipsoid(J((0, -1.95, -1.08)), np.array([0.45, 0.4, 0.32]) * s, Rj), 0.2 * s))  # chin
    body.append(("add", Ellipsoid(J((0, -1.45, -0.86)), np.array([0.42, 0.95, 0.16]) * s, Rj), 0.08 * s))  # tongue
    # ---- crisp details
    det.append(("add", E((0, -2.45, -0.1), (0.36, 0.22, 0.22)), 0.1 * s))  # broad nose leather
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.15, -2.66, -0.16)), 0.09 * s), 0.03 * s))  # nostrils
    det.append(("sub", Cone(P((0, -2.6, -0.3)), P((0, -2.45, -0.62)), 0.06 * s), 0.04 * s))  # philtrum
    if not config.FDM:
        for k in range(3):  # snarl wrinkles across the nose bridge
            y = -1.45 - 0.22 * k
            det.append(("sub", Cone(P((-0.42, y, 0.28 - 0.03 * k)), P((0.42, y, 0.28 - 0.03 * k)), 0.05 * s), 0.04 * s))
    eyes = []
    for sx in (-1, 1):
        sl = rot_matrix(0, -sx * 12, 0)
        ec = (sx * 0.68, -1.32, 0.2)
        det.append(("sub", E((ec[0], ec[1] - 0.08, ec[2]), (0.46, 0.28, 0.28), sl), 0.08 * s))  # almond socket
        det.append(("add", Sphere(P(ec), 0.32 * s), 0.03 * s))  # eyeball, forward-facing
        det.append(("add", E((ec[0], ec[1] - 0.15, ec[2] + 0.25), (0.44, 0.22, 0.12), sl), 0.06 * s))  # upper lid, lowered
        det.append(("add", E((ec[0], ec[1] - 0.14, ec[2] - 0.24), (0.38, 0.2, 0.09), sl), 0.05 * s))  # lower lid
        if not config.FDM:  # slit pupil, whisker-root dots
            det.append(("sub", Cone(P((ec[0], ec[1] - 0.33, ec[2] - 0.15)), P((ec[0], ec[1] - 0.33, ec[2] + 0.15)), 0.05 * s), 0.02 * s))
            for j, (dz, dy) in enumerate(((0.12, -0.15), (-0.08, -0.05), (-0.28, 0.05))):
                for i in range(3):
                    q = (sx * (0.72 + 0.1 * i), -2.2 + dy + 0.18 * i, -0.45 + dz)
                    det.append(("add", Sphere(P(q), rf(0.07 * s)), 0.015 * s))
        # canines: long, the upper ones overlapping the lower lip line
        det.append(("add", Cone(P((sx * 0.4, -2.2, -0.75)), P((sx * 0.38, -2.15, -1.55)), rf(0.21 * s), _tip(0.07 * s)), 0.05 * s))
        det.append(("add", Cone(J((sx * 0.36, -1.95, -0.92)), J((sx * 0.35, -2.0, -0.3)), rf(0.19 * s), _tip(0.07 * s)), 0.05 * s))
        # lips drawn back from the teeth
        det += bezier_tube_ops(P((sx * 0.8, -1.0, -0.82)), P((sx * 0.72, -1.7, -0.82)), P((sx * 0.3, -2.35, -0.78)),
                               0.17 * s, 0.14 * s, n=6, k=0.06 * s)
        det += bezier_tube_ops(J((sx * 0.62, -0.95, -1.0)), J((sx * 0.55, -1.6, -0.98)), J((sx * 0.22, -2.1, -0.95)),
                               0.16 * s, 0.13 * s, n=6, k=0.06 * s)
        for k in range(2):  # premolars
            yk = -1.4 + 0.35 * k
            det.append(("add", Cone(P((sx * 0.56, yk, -0.78)), P((sx * 0.56, yk, -1.08)), rf(0.15 * s), _tip(0.07 * s)), 0.03 * s))
        eyes.append(P(ec))
    for k in range(4):  # small incisors between the canines
        x = -0.24 + 0.16 * k
        det.append(("add", Sphere(P((x, -2.32, -0.82)), rf(0.11 * s)), 0.03 * s))
        det.append(("add", Sphere(J((x * 0.9, -2.05, -0.88)), rf(0.1 * s)), 0.03 * s))
    # ears: small and rounded, set wide, laid back and out for the snarl, each cupped
    t = config.fdm_pick(0.6, 1.1)
    for sx in (-1, 1):
        b0 = P((sx * 1.0, 0.55, 0.85))
        tip = P((sx * 1.6, 1.25, 1.45))
        opening = R @ _n((sx * 0.6, -0.6, 0.45))
        side = np.cross(opening, tip - b0)
        ears.append(("add", FlatCone(b0, tip, 0.62 * s, rf(0.32 * s), t, side=side, rr=0.35 * t), 0.2 * s))
        cut = opening * (t * 0.5 + 0.08)
        ears.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.42 * s, 0.15 * s, 0.5 * s,
                                     side=side), 0.1 * s))
    info = {"eyes": eyes, "nose": P((0, -2.45, -0.1)), "skull": P((0, 0.6, 0.4)), "muzzle": P((0, -1.8, -0.3))}
    return body, det, ears, info


# ------------------------------------------------------------------ build
def build(seed=13):
    with _true_scale():
        return _build(seed)


def _build(seed):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    ops, det = [], []
    # ---- torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops += [("add", Ellipsoid((0, -1.0, g + 8.5), (2.25, 3.6, 2.4), rot_matrix(-3, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -3.6, g + 7.8), (1.9, 1.7, 2.2)), 0.9),  # deep chest
            ("add", Ellipsoid((0, -4.5, g + 8.4), (1.4, 1.1, 1.5)), 0.6),  # point of the chest
            ("add", Ellipsoid((0, 2.6, g + 8.9), (1.75, 2.6, 1.75)), 0.9),  # slim loin
            ("add", Ellipsoid((0, 5.6, g + 9.0), (2.0, 2.0, 1.9), rot_matrix(-8, 0, 0)), 0.9)]  # rump
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.4, -3.0, g + 9.4), (0.8, 1.5, 1.8), rot_matrix(-30, sx * 10, 0)), 1.0))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.15, -2.9, g + 10.3), (0.55, 1.1, 0.4), rot_matrix(-20, 0, 0)), 0.9))  # blade tip, standing up in the stalk
        ops.append(("add", Ellipsoid((sx * 1.75, -3.3, g + 7.2), (0.9, 1.3, 1.7), rot_matrix(20, 0, 0)), 0.6))  # deltoid / triceps mass
        ops.append(("add", Ellipsoid((sx * 1.45, 5.2, g + 7.2), (1.15, 2.4, 2.4), rot_matrix(22, 0, 0)), 0.8))  # haunch
    # ---- neck, carried low and forward
    ops.append(("add", Cone((0, -3.8, g + 9.2), (0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8))
    ops.append(("add", Ellipsoid((0.1, -5.0, g + 8.7), (1.6, 1.6, 1.5)), 0.7))
    # ---- legs
    for key in ("rf", "lf"):
        J = S[key]
        ops += foreleg_ops(J)
        sh, el, wr = (np.asarray(p, float) for p in J[:3])
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (1.0, 1.05, 1.5), off=fwd * 0.15, up=fwd), 0.4))  # big cat forearm
        ops.append(("add", Cone(el, wr, 0.95, 0.72), 0.35))  # heavy wrist and lower forearm
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.15, 1.3, 1.8)), 0.6))  # thick thigh
    paws = [("rf", (0, -1, 0), (0, 0, 1), True, -1, False, 1.2), ("lh", (0, -1, 0), (0, 0, 1), False, 1, False, 1.1),
            ("rh", (0, -1, 0), (0, 0, 1), False, -1, False, 1.1),
            ("lf", (0, 0.34, -0.94), (0, -0.94, -0.34), True, 1, True, 1.15)]
    for key, f_, u_, front, side, pads, sc in paws:
        foot = np.array(S[key][-1], float)
        c = foot + np.array([0, 0.45, -0.35]) if key == "lf" else np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u_, s=sc, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- tail: thick at the root, tapering, hanging to the ground and lifting into a tuft
    tpts, tu = catmull([(x, y, g + z) for x, y, z in TAIL])
    tr = lambda q: 0.62 - 0.3 * q
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    # black tuft: a brush swelling past the tail tip and drawn to a point, scored into strands
    ta = _n(tpts[-1] - tpts[-6])
    tc = tpts[-1] + ta * 0.35
    u, v, w = frame(ta)
    TR = np.stack([u, v, w], 1)
    ops.append(("add", Ellipsoid(tc, (0.6, 0.55, 1.05), TR), 0.25))
    ops.append(("add", Cone(tc + ta * 0.4, tc + ta * 1.45, 0.42, rh(0.12)), 0.3))
    if not config.FDM:
        for k in range(7):
            a = 2 * math.pi * k / 7 + 0.3
            r0 = u * math.cos(a) + v * math.sin(a)
            det.append(("sub", Cone(tc - ta * 0.75 + r0 * 0.52, tc + ta * 1.2 + r0 * 0.3, 0.06, 0.04), 0.03))
    # ---- head
    hc, hR = S["head_c"], S["head_R"]
    hb, hd, he, info = head_ops(hc, hR)
    ops += hb
    # ---- mane: layered masses round the head and over the shoulders, hanging under the chest
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 1.4, 0.1)), (2.9, 2.6, 2.7), hR), 0.8),
            ("add", Ellipsoid(P((0, 2.6, -0.5)), (2.6, 2.4, 2.4), hR), 0.8),
            ("add", Ellipsoid((0, -4.0, g + 8.3), (2.4, 2.4, 2.5)), 0.8),
            ("add", Ellipsoid((0, -3.2, g + 6.2), (1.5, 2.6, 1.2)), 0.7)]  # chest fringe
    f = field_from_ops(ops, h, pad=1.4)
    Xm, Ym, Zm = f.grid()
    mc = np.asarray(hc, float)
    near = np.abs(f.d) < 0.6
    near &= (np.broadcast_to(Ym, f.d.shape) < -1.0) & (np.broadcast_to(Ym, f.d.shape) > -7.0)
    near &= np.broadcast_to(Zm, f.d.shape) > g + 5.0
    Xs, Ys, Zs = (np.broadcast_to(A, f.d.shape)[near] for A in (Xm, Ym, Zm))
    ang = np.arctan2(Zs - (mc[2] + 0.3), Xs - mc[0])
    rad = np.hypot(Zs - (mc[2] + 0.3), Xs - mc[0])
    nw, na, nc = Noise3(1.3, seed + 7), Noise3(0.8, seed + 8), Noise3(2.2, seed + 9)
    # lock phase: around the head, warped by noise so the locks sweep and wander back along the neck
    ph = 11.0 * ang + 0.55 * (Ys - mc[1]) + 3.2 * nw(Xs, Ys, Zs)
    amp = 0.1 + 0.07 * na(Xs, Ys, Zs)                       # deeper and shallower lock clumps
    clump = 0.06 * nc(Xs * 0.8, Ys * 0.4, Zs * 0.8)          # broad clump masses under the locks
    # fade out toward the edges of the mane region so the lock pattern has no hard boundary
    fade = np.clip((-1.0 - Ys) / 1.4, 0, 1) * np.clip((Ys + 7.0) / 0.8, 0, 1) * np.clip((Zs - (g + 5.0)) / 1.0, 0, 1)
    locks = (amp * np.sin(ph) + 0.04 * np.sin(2.3 * ph + 1.7) - clump) * np.clip(rad / 2.6, 0, 1) * fade
    f.d[near] = (f.d[near] + locks).astype(np.float32)
    # pointed lock ends breaking the mane outline at the cheeks, throat and shoulders
    lrng = np.random.default_rng(seed + 3)
    for k in range(18):
        a = math.radians(-160 + 340 * k / 17 + lrng.uniform(-8, 8))
        d0 = hR @ np.array([math.cos(a), 0.15, math.sin(a)])
        q = f.surface_point(P((0, 1.5, 0.0)), _n(d0), t_max=5.0)
        if q is None or q[2] < g + 4.6:
            continue
        nq = _n(q - P((0, 1.5, 0.0)))
        flow = _n(np.array([0, 1.0, -0.45]) + d0 * 0.2 + lrng.normal(0, 0.1, 3))
        flow = _n(flow - nq * (flow @ nq) + nq * 0.18)  # lies back along the mane, lifting a little
        L = lrng.uniform(0.8, 1.3)
        det.append(("add", Cone(q - nq * 0.35, q + flow * L, 0.36, config.r_feature(0.06)), 0.3))
    # ---- coat: short and sleek, fine streaks (resin) over a faint ripple
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    n1, n2 = Noise3(1.6, seed), Noise3(0.45, seed + 1)
    disp = config.fdm_pick(0.035, 0.05) * n1(Xb, Yb, Zb)
    if not config.FDM:
        disp = disp + 0.008 * np.sin(26.0 * (Xb * 0.55 + Zb * 0.85) + 2.5 * n2(Xb, Yb * 0.3, Zb))
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((-1.25, -2.85, g + 10.0), (0, 0, 1), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else None
    m_body = f.to_manifold()
    # ---- rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    T = H + 0.1
    gops = [("add", Ellipsoid((-6.6, 6.2, H + 0.4), (3.2, 2.4, 2.0), rot_matrix(0, 8, 30)), 0.0),  # boulder core
            ("add", Ellipsoid((-8.2, 3.6, H + 0.2), (1.6, 1.3, 1.1), rot_matrix(0, -10, 60)), 0.3)]
    # fracture planes: each cut is a big box whose inner face is a plane at distance dist from the boulder
    # centre along the outward normal, leaving flat facets with slightly rounded arrises
    bcen = np.array([-6.6, 6.2, H + 0.4])
    for nrm, dist in (((0.15, 0.1, 1.0), 1.55), ((0.85, -0.2, 0.55), 1.9), ((-0.7, 0.45, 0.6), 2.0),
                      ((0.2, 0.9, 0.5), 1.7), ((0.45, -0.85, 0.35), 1.8), ((-0.85, -0.3, 0.4), 2.1)):
        nv = _n(np.array(nrm, float))
        u_, v_, w_ = frame(nv)
        gops.append(("sub", Box(bcen + nv * (dist + 4.0), (6.0, 6.0, 4.0), 0.0, np.stack([u_, v_, w_], 1)), 0.12))
    gops += [("sub", Cone((-9.2, 5.2, H + 2.4), (-6.0, 7.6, H + 2.3), 0.12), 0.04),  # crack across the top
             ("sub", Cone((-6.0, 7.6, H + 2.3), (-4.4, 8.4, H + 0.6), 0.1), 0.04)]
    for (x, y, r, a) in ((-3.8, 7.4, 0.45, 20), (-4.2, 8.3, 0.32, 70), (-9.3, 2.0, 0.38, 40), (-2.9, 6.0, 0.3, 0)):
        gops.append(("add", Box((x, y, H + r * 0.4), (r, r * 0.75, r * 0.55), r * 0.2, rot_matrix(8, -6, a)), 0.08))  # spalled chips
    bc = np.array([-6.2, -6.6, T + 0.45])  # gnawed bone
    ba = _n(np.array([1.0, -0.5, 0.0]))
    gops.append(("add", Cone(bc - ba * 1.8, bc + ba * 1.8, rh(0.36), rh(0.32)), 0.1))
    for e in (-1, 1):
        for o in (-1, 1):
            gops.append(("add", Sphere(bc + ba * e * 1.9 + np.array([-ba[1], ba[0], 0]) * o * 0.3, rh(0.42)), 0.15))
    rng = np.random.default_rng(seed)
    for cx, cy in ((7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)):
        for _ in range(9):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(20, 45)
            ln = rng.uniform(1.1, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln,
                                    rf(0.3), rf(0.2), n=4, k=0.05)
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lion.py",
#  "items": [
#   {"id": "detail:lion", "name": "Lion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/lion.jpg", "hp": 26, "armor_class": 12, "challenge": 1.0, "stat_block": "Lion (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "forest", "grassland", "hills", "mountain"],
#     "features": ["fangs", "mane", "snarl", "tail tuft", "whiskers"],
#     "gear": ["bone"],
#     "pose": ["stalking low, paw raised"],
#     "race": ["lion"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
