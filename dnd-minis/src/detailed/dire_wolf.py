"""Dire Wolf (#68), Large, 50 mm base. Not a scaled wolf: a Pleistocene dire wolf, heavier and
stockier than the grey wolf, with a broad, massive skull and jaw, a thick neck, heavy shoulders and a
deep barrel chest on comparatively short, stout legs; scars (across the left eye, a notched left ear,
three claw scars on the right flank). Lunging pose: hind paws crouched on a boulder, right fore paw
reaching to the ground, left fore paw raised to strike with the pads forward. Rocky 50 mm base.

Realism pass (on the Wolf's realism kit, `wolf.py`): canine legs without joint balls, scaled up and
thickened: upper arm under the triceps, point of the elbow, a forearm with its muscle belly high in
front and feathering behind, a flat carpus with the carpal pad, a short sloping pastern; one smooth
thigh mass with a kneecap, gaskin, Achilles tendon to the point of the hock and a metatarsus. Compact
oval paws (wolf.paw_ops) with four arched toes, claws, dewclaws and pads, broader than the wolf's.
The wolf's wedge head made heavy: a broad skull with a sagittal crest and bulging temporal muscles,
wide zygomatic arches and masseters, a defined stop, a shorter, deeper muzzle, nose leather with comma
nostrils and philtrum, transverse snarl wrinkles, the upper lip curled off long canines, almond eyes
under brow ridges. Short broad cupped ears with rounded tips and guard-hair tufts, laid back, the
left one notched. Directional lock fur (bugbear.LockFur) carved into the coat and graded by region:
velvet on the muzzle, short on the face and lower legs, medium on the body, the coat carried down over
the upper legs, longer feathering behind the forearms and on the breeches, long tiers in the heavy
neck ruff, chest bib and swept-back cheek ruff. The bushy tail brush droops behind the lunge, its
long locks parted by shallow twisting V grooves converging on a pointed tip.

Second realism pass: the raised fore leg is no longer held out straight with the pads forward like a
club; the carpus is flexed and the paw hangs curled back with the pads turned to the rear, as a
lunging canid carries a lifted fore foot. The flank tucks up behind the ribs to the stifle (the belly
line no longer runs straight back from the brisket), the metatarsus is thicker and blends into the
hind paw, and the gaskin and kneecap are smaller so the hind leg tapers into the hock instead of
bulging. FDM: the tail-brush grooves are cut shallower so the locks between them stay printable."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import LockFur, _seg_ell, first_hit
from detailed.canine import FlatCone, _n, fur_pass, surface_details, surface_groove
from detailed.membrane import polyline
from detailed.parts import bezier_tube_ops
from detailed.wolf import head_ops as wolf_head_ops, paw_ops

META = {"name": "Dire Wolf", "diam": 50.0, "size": "L", "height": 32.0, "color": (150, 144, 136)}
TAGS = {"category": "monster", "race": "dire wolf", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["boulder"], "armor": "none", "features": ["snarl", "scars", "tail", "claws", "fur"],
        "pose": "lunging"}
HEAD_TOP = None
BOULDER = ((0.0, 15.5), (7.8, 6.0, 4.8))  # centre (x, y) on the base top, radii


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


# ------------------------------------------------------------------ legs (the wolf's, scaled and thickened)
def foreleg_ops(J, s):
    """Upper arm under the triceps, point of the elbow, forearm with its muscle belly high in front,
    feathering behind, a flattened carpus with the carpal pad and a short sloping pastern; no joint
    spheres. s scales the wolf's foreleg."""
    sh, el, wr, pw = (np.asarray(p, float) for p in J)
    rh = config.r_haft
    ops = [("add", Cone(sh, el, 1.15 * s, 0.84 * s), 0.45 * s),
           ("add", Cone(el, wr, 0.9 * s, rh(0.55 * s)), 0.3 * s),
           ("add", Cone(wr, pw, rh(0.56 * s), rh(0.53 * s)), 0.18 * s)]
    fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
    if fwd[1] > 0:
        fwd = -fwd
    ops.append(("add", _seg_ell(sh, el, 0.35, np.array([1.0, 1.1, 1.6]) * s, off=fwd * 0.2 * s, up=fwd), 0.5 * s))  # triceps
    ops.append(("add", _seg_ell(el, wr, 0.24, np.array([0.88, 0.98, 1.75]) * s, off=fwd * 0.1 * s, up=fwd), 0.35 * s))  # forearm belly
    ops.append(("add", Sphere(el - fwd * 0.55 * s + _n(wr - el) * 0.1 * s, 0.5 * s), 0.3 * s))  # point of the elbow
    ops.append(("add", _seg_ell(el, wr, 0.3, np.array([0.52, 0.52, 1.4]) * s, off=-fwd * 0.45 * s, up=fwd), 0.35 * s))  # feathering
    ops.append(("add", _seg_ell(el, wr, 0.97, np.array([0.58, 0.58, 0.5]) * s, up=fwd), 0.15 * s))  # carpus, flattened
    ops.append(("add", Sphere(wr - fwd * 0.38 * s + _n(el - wr) * 0.05 * s, 0.27 * s), 0.1 * s))  # carpal pad
    return ops


def hindleg_ops(J, s):
    """One smooth thigh mass over the femur, kneecap, gaskin with its muscle belly, Achilles tendon to
    the point of the hock and the metatarsus."""
    hp, st, hk, pw = (np.asarray(p, float) for p in J)
    rh = config.r_haft
    ops = [("add", Cone(hp, st, 1.4 * s, 0.88 * s), 0.5 * s),
           ("add", Cone(st, hk, 0.95 * s, rh(0.56 * s)), 0.3 * s),
           ("add", Cone(hk, pw, rh(0.72 * s), rh(0.64 * s)), 0.32 * s)]
    back = _n(np.cross(_n(hk - st), (1, 0, 0)))
    if back[1] < 0:
        back = -back
    ax = _n(hk - st)
    ops.append(("add", _seg_ell(st, hk, 0.26, np.array([0.62, 0.84, 1.55]) * s, off=back * 0.22 * s, up=-back), 0.4 * s))  # gaskin belly, tapering into the hock
    ops.append(("add", Cone(st + (hk - st) * 0.3 + back * 0.6 * s, hk + back * 0.42 * s + (0, 0, 0.1 * s), 0.42 * s, 0.3 * s), 0.3 * s))
    ops.append(("add", Sphere(hk + back * 0.38 * s + ax * 0.08 * s, 0.34 * s), 0.18 * s))  # point of the hock
    ops.append(("add", Sphere(st + np.array([0, -0.3 * s, 0.1 * s]), 0.42 * s), 0.35 * s))  # stifle / kneecap
    return ops


# ------------------------------------------------------------------ head
def head_ops(c, R, s, w=1.08, mh=1.1, jaw_open=30.0):
    """The wolf's snarling head made heavy for the dire wolf: a broad skull with a sagittal crest and
    bulging temporal muscles, wide zygomatic arches and heavy masseters, a shorter and deeper muzzle
    (less stretch ahead of the stop), and a healed scar across the left eye."""
    body, det, info = wolf_head_ops(c, R, s=s, w=w, mh=mh, jaw_open=jaw_open, stretch=0.05)
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else rr)
    body.append(("add", E((0, 0.5, 1.25), (0.32, 1.5, 0.4)), 0.35 * s))  # sagittal crest
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.95 * w, 0.2, 0.75), (0.75, 1.35, 0.7), R @ rot_matrix(0, sx * 25, 0)), 0.45 * s))  # temporalis
        body.append(("add", E((sx * 1.35 * w, -1.0, -0.65), (0.6, 1.0, 0.55)), 0.4 * s))  # zygomatic arch
        body.append(("add", E((sx * 1.15 * w, -1.25, -1.35), (0.6, 0.95, 0.75), R @ rot_matrix(25, 0, 0)), 0.45 * s))  # masseter
    info["scar"] = [(P((0.55 * w, -1.7, 0.1)), R @ _n((0.15, -0.55, 1.0)), R @ _n((1.0, -0.2, -0.75)))]
    return body, det, info


def ear_ops(c, R, s, w=1.08):
    """Short, broad-based triangular ears with rounded tips (the wolf's, set wider on the broad skull),
    laid back and out for the snarl, deeply cupped with guard-hair tufts. The left ear carries an old
    notch bitten out of its rear edge."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 1.0 * w, 0.75, 1.15))
        tip = P((sx * 1.5 * w, 1.75, 2.55))
        opening = R @ _n((sx * 0.5, -1.0, 0.3))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.95, 1.2)
        ops.append(("add", FlatCone(b0, tip, 0.95 * s, rf(0.22 * s), t, side=side, rr=0.3 * t), 0.25 * s))
        ops.append(("add", Ellipsoid(b0 - opening * 0.15 * s + R @ np.array([0, 0.2, -0.2]) * s, np.array([0.7, 0.6, 0.5]) * s, R), 0.25 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.64 * s, 0.12 * s, 0.6 * s, side=side), 0.15 * s))
        ax = _n(tip - b0)
        wv = _n(side - ax * (side @ ax))
        for o in (-0.22, 0.18):
            q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s
            ops += bezier_tube_ops(q0, q0 + ax * 0.45 * s + opening * 0.04 * s, q0 + ax * 0.8 * s - wv * o * 0.4 * s,
                                   rf(0.2), rf(0.17), n=5, k=0.06)
        if sx == 1:  # old bite: a round notch out of the rear edge of the left ear
            q = b0 + (tip - b0) * 0.6 + wv * 0.55 * s
            ops.append(("sub", Cone(q - opening * s, q + opening * s, 0.28 * s), 0.05 * s))
    return ops


# ------------------------------------------------------------------ build
def build(seed=31):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.2
    SH = 1.9  # head scale relative to the wolf kit
    SL = 2.4  # forelegs: stout
    SHL = 2.3  # hind legs
    SP = 2.1  # paws: broad
    ops, det = [], []
    # ---- torso: deep barrel chest, heavy shoulders, the spine sloping down to the crouched rear
    ops += [("add", Ellipsoid((0, -2.5, g + 19.6), (5.4, 7.6, 6.9), rot_matrix(-8, 0, 0)), 0.0),  # ribcage, deep and broad
            ("add", Ellipsoid((0, -6.6, g + 16.2), (3.7, 4.0, 4.4)), 1.8),  # keel of the brisket, down between the elbows
            ("add", Ellipsoid((0, -9.0, g + 18.6), (3.2, 2.6, 3.2)), 1.4),  # point of the chest
            ("add", Ellipsoid((0, -5.0, g + 25.6), (3.6, 4.8, 2.6)), 1.6),  # withers, heavy
            ("add", Ellipsoid((0, 3.6, g + 19.8), (4.2, 4.2, 4.6), rot_matrix(14, 0, 0)), 1.8),  # last ribs rising to the tuck
            ("add", Ellipsoid((0, 6.6, g + 20.8), (3.5, 4.6, 3.3), rot_matrix(-6, 0, 0)), 1.8),  # loin
            ("add", Ellipsoid((0, 11.4, g + 19.6), (3.9, 4.2, 3.8), rot_matrix(-12, 0, 0)), 1.8),  # croup
            ("sub", Ellipsoid((0, 6.2, g + 13.0), (6.5, 3.2, 3.3), rot_matrix(-18, 0, 0)), 1.4)]  # tuck-up of the flank behind the ribs
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 3.9, -5.4, g + 21.4), (2.4, 3.9, 5.2), rot_matrix(-25, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 3.0, 10.3, g + 16.6), (2.3, 4.6, 5.0), rot_matrix(28, 0, 0)), 1.8))  # thigh, one smooth mass
    # ---- thick neck under the ruff
    ops.append(("add", Cone((0, -7.6, g + 22.4), (0.3, -11.6, g + 27.0), 4.6, 3.8), 1.4))
    ops.append(("add", Ellipsoid((0, -9.0, g + 24.0), (5.9, 4.5, 5.5), rot_matrix(-25, 0, 0)), 1.6))  # ruff mass
    ops.append(("add", Ellipsoid((0, -10.6, g + 19.6), (3.9, 2.8, 3.6)), 1.6))  # chest bib
    # ---- legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    legs = {
        "rf": [(-3.8, -7.6, g + 18.4), (-3.9, -7.9, g + 12.6), (-3.6, -12.0, g + 4.3), (-3.6, -13.4, g + 1.7)],
        "lf": [(3.8, -7.6, g + 18.4), (4.1, -10.6, g + 14.6), (4.0, -14.9, g + 13.4), (4.0, -15.5, g + 10.9)],
        "lh": [(3.3, 11.8, g + 18.4), (3.9, 6.8, g + 12.6), (3.6, 14.8, g + 9.0), (3.5, 13.9, H + 5.3)],
        "rh": [(-3.3, 11.8, g + 18.4), (-3.8, 7.4, g + 11.9), (-3.5, 15.8, g + 8.4), (-3.4, 14.9, H + 5.1)],
    }
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    # raised fore paw: the carpus flexed, the paw hanging and curled back, pads turned to the rear
    lff = _n((0, 0.3, -0.95))
    lfu = _n((0, -0.95, -0.3))
    paws = {"rf": ((-3.6, -14.0, g - 0.12), (0, -1, 0), (0, 0, 1), True, -1, False),
            "lf": (np.asarray(legs["lf"][3]) - lfu * 0.55 * SP + lff * 0.3 * SP, lff, lfu, True, 1, True),
            "lh": ((3.5, 13.4, H + 3.75), (0, -1, 0), (0, 0, 1), False, 1, False),
            "rh": ((-3.4, 14.4, H + 3.65), (0, -1, 0), (0, 0, 1), False, -1, False)}
    for key, (c, f_, u, front, side, pads) in paws.items():
        b, d = paw_ops(c, f_, u, s=SP, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- tail: a bushy brush drooping behind the lunge
    tail = [(0, 13.0, g + 21.6), (0.15, 17.0, g + 20.0), (0.35, 18.9, g + 16.8), (0.5, 19.6, g + 13.4)]
    rh = config.r_haft
    ops += bezier_tube_ops(tail[0], (0.05, 15.4, g + 21.4), tail[1], 1.6, 2.25, n=8, k=1.0)
    ops += bezier_tube_ops(tail[1], (0.3, 18.4, g + 18.8), tail[2], 2.3, 2.45, n=7, k=0.5)
    ops += bezier_tube_ops(tail[2], (0.45, 19.5, g + 15.2), tail[3], 2.45, rh(0.9), n=7, k=0.5)
    # ---- head: heavy and broad, lowered for the lunge
    hc = np.array([-0.6, -12.6, g + 28.0])
    hR = rot_matrix(-12.0, 0.0, -10.0)
    hb, hd, info = head_ops(hc, hR, SH)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=2.6)
    # ---- fur: directional locks graded by region
    neck0, neck1 = np.array([0, -7.4, g + 22.8]), np.array([0.2, -11.2, g + 26.6])
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 2.0) for k in ("rf", "lf")] + \
         [(lerp(Jn[k][1], Jn[k][2], 0.55), Jn[k][3], 1.9) for k in ("lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.6) for k in ("rf", "lf")] + \
         [(Jn[k][1], lerp(Jn[k][1], Jn[k][2], 0.45), 2.4) for k in ("lh", "rh")]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 2.0)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),  # muzzle: velvet
        LockFur([(hc, info["skull"], 3.1), (info["brow"], info["muzzle0"], 1.9)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.8, 0.1, seed + 1),
        LockFur([(neck0, neck1, 5.8)], (0, 0.85, -0.5), 0.85, 2.6, 0.42, seed + 2),  # neck ruff: long tiers back and down
        LockFur([((0, -10.6, g + 21.8), (0, -10.0, g + 16.6), 3.6)], (0, 0.25, -0.97), 0.8, 2.3, 0.38, seed + 3),  # chest bib: down
        LockFur([(hc + hR @ (np.array([sx * 1.45, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.55, 1.3, -1.05]) * SH), 1.7)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.7, 1.9, 0.32, seed + 10),  # cheek ruff: swept back
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 1.6) for k in ("rf", "lf")] +
                [((sx * 3.0, 13.6, g + 17.4), (sx * 3.5, 10.6, g + 11.6), 2.0) for sx in (-1, 1)],
                (0, 0.25, -1.0), 0.72, 2.1, 0.32, seed + 11),  # forearm feathering and breeches: longer, hanging
        LockFur([((0, -5.0, g + 26.4), (0, 6.0, g + 23.4), 3.4)], (0, 0.95, -0.3), 0.7, 1.6, 0.26, seed + 9),  # saddle: body coat, deeper
        LockFur(UF, (0, 0.3, -1.0), 0.62, 1.4, 0.2, seed + 5),  # upper legs: the body coat carried down
        LockFur(LF, (0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),  # lower legs: short and close
        LockFur([((sx * 3.0, 10.3, g + 19.0), (sx * 3.6, 8.2, g + 12.6), 3.4) for sx in (-1, 1)], (0, 0.45, -0.9), 0.68, 1.6, 0.24, seed + 7),
        LockFur([(np.asarray(tail[0]), np.asarray(tail[1]), 3.0), (np.asarray(tail[1]), np.asarray(tail[3]), 3.0)],
                (0.05, 0.4, -0.9), 0.85, 2.5, 0.4, seed + 8),  # tail: down along it
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.7, 1.6, 0.22, seed + 9)
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.4), (info["muzzle0"], info["muzzle1"], 0.9)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # three parallel claw scars across the right flank, cut through the fur
    c0 = np.array([0.0, -2.0, g + 20.0])
    for k in range(3):
        surface_groove(f, c0 + np.array([0, 2.2 * k, 0]), (-1.0, -0.25, 0.75), (-1.0, 0.45, -0.35), 0.32, 0.12)
    # tail brush: long locks parted by V grooves running down the tail, twisting, converging on the tip
    tp = polyline([np.asarray(q, float) for q in tail])
    for j in range(8):
        a0 = 2 * math.pi * j / 8
        pts = []
        for u in np.linspace(0.25, 0.97, 15):
            c = tp(u)
            tg = _n(tp(min(u + 0.04, 1.0)) - tp(max(u - 0.04, 0.0)))
            uu, vv, _w = frame(tg)
            a = a0 + 0.5 * u + 0.25 * math.sin(7 * u + j)
            dv = math.cos(a) * uu + math.sin(a) * vv
            hit = first_hit(f, c, dv, t_max=5.0)
            if hit is not None:
                pts.append(hit + dv * config.fdm_pick(0.07, 0.16))  # FDM: shallower, so the locks between stay >= 1 mm
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(q0, q1, config.fdm_pick(0.2, 0.3)), k=0.1)
    # ears last, so no ruff lock lands on them
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    global HEAD_TOP
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: boulder under the hind paws, scattered rocks
    gops = []
    crag = lambda n: (lambda X, Y, Z: 0.55 * n(X, Y, Z) - 0.25 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))
    (bx, by), brad = BOULDER
    gops.append(("add", Displace(Ellipsoid((bx, by, H - 0.4), brad, rot_matrix(0, 0, 12)), crag(Noise3(2.4, seed + 7)), 0.9), 0.0))
    for (x, y, rx, ry, rz) in [(-15.0, -6.0, 2.6, 2.2, 1.8), (13.5, -10.0, 2.0, 1.7, 1.4), (-10.0, -18.0, 1.6, 1.4, 1.1),
                               (16.0, 6.0, 1.4, 1.2, 1.0), (-14.5, 12.5, 2.2, 1.8, 1.5)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.4), (rx, ry, rz)), crag(Noise3(1.5, abs(int(x * 7 + y)) + 3)), 0.6), 0.3))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dire_wolf.py",
#  "items": [
#   {"id": "detail:dire_wolf", "name": "Dire Wolf", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/dire_wolf.jpg", "hp": 37, "armor_class": 14, "challenge": 1.0, "stat_block": "Dire Wolf (SRD 5.1)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "feywild", "forest", "grassland", "hills", "mountain"],
#     "features": ["claws", "fur", "scars", "snarl", "tail"],
#     "gear": ["boulder"],
#     "pose": ["lunging"],
#     "race": ["dire wolf"],
#     "role": ["animal"]}}
#  ]}
# ///
