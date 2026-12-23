"""Giant Crab: a shore crab rearing its right claw open over a rocky beach.

Broad, flattened carapace with raised gastric and branchial regions, an H-shaped groove, granules, five
anterolateral spines per side and a notched frontal margin; stalked eyes with corneal caps, short antennules,
folded mouthparts; a heavy right cheliped raised and open (deep, keeled, box-like palm; long pointed fingers with
molariform teeth; spined carpus), a smaller left cheliped resting closed on the ground; four pairs of segmented walking legs with
pointed dactyls planted on the base; barnacles on the carapace; a barnacle-crusted rock, a ribbed scallop shell
and pebbles on a rocky base."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _Limb
from detailed.kobold import catmull

META = {"name": "Giant Crab", "diam": 25.0, "size": "M", "height": 11.4, "color": (176, 104, 74)}
TAGS = {"category": "monster", "race": "giant crab", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["rock", "scallop shell", "barnacles", "pebbles"], "armor": "none", "features": ["shell", "pincers",
        "many legs"], "pose": "rearing"}


def _rf(r):
    return config.r_feature(r)


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _tube(ops, pts, r0, r1, k=0.08):
    """Tapered tube along a polyline."""
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        ops.add(Cone(pts[i], pts[i + 1], ra, rb), k)


def _flat_seg(ops, a, b, r, flat, up, k=0.15):
    """Leg segment with a flattened (oval) section: wide in the plane of up x axis, thin along up."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    w = _n(b - a)
    v = _n(up - np.dot(up, w) * w)
    u = np.cross(v, w)
    half = 0.5 * np.linalg.norm(b - a)
    ops.add(Ellipsoid(0.5 * (a + b), (r, r * flat, half + r * 0.5), np.stack([u, v, w], 1)), k)


def _seg(ops, a, b, w, dep, up, k=0.12, waist=0.82, swell=0.5, rmin=None):
    """Podomere from a to b: laterally compressed (half-depth dep along up, half-width w across it), swelling
    to its widest at `swell` and narrowing to a waist at each articulation, so consecutive segments meet in a
    pinched joint rather than a ball."""
    prof = [(0.0, w * waist, dep * waist, 0.0), (swell, w, dep, 0.0), (1.0, w * waist * 0.92, dep * waist * 0.92, 0.0)]
    ops.add(_Limb(a, b, up, prof, rmin=rmin), k)


def _finger(ops, root, dd, nn, length, r0, curl, flat=None, k=0.2):
    """Claw finger from root along dd: one swept section (no joint rings), compressed across nn x dd and deep
    along nn, thick for most of its length and then drawn to a point (the minimum feature on FDM); curl (mm)
    bends the tip toward nn. Returns points along the cutting edge's centre line."""
    tip = config.fdm_pick(0.17, 0.5)
    flat = config.fdm_pick(0.62, 0.9) if flat is None else flat
    ts = np.linspace(0.0, 1.0, 8)
    rs = tip + (r0 - tip) * (1 - ts) ** 0.55
    off = curl * ts ** 2.2
    prof = [(t, r * flat, r, o) for t, r, o in zip(ts, rs, off)]
    ops.add(_Limb(root, root + dd * length, nn, prof, rmin=config.fdm_pick(0.16, 0.5)), k)
    return np.array([root + dd * length * t + nn * o for t, o in zip(ts, off)])


def _chela(ops, det, wrist, d, up, palm_len, palm_r, finger_len, open_deg, rng):
    """Claw: palm along d from wrist, fixed finger on the -up side, dactyl hinged on the +up side and opened
    by open_deg. Teeth go into det (so they sit on the finished fingers)."""
    d = _n(d)
    up = _n(up - np.dot(up, d) * d)
    s = np.cross(d, up)
    Rm = np.stack([s, up, d], 1)
    # palm (propodus): tall, laterally compressed and box-like, its upper and lower margins keeled, swelling
    # from the wrist to its deepest just before the fingers
    end = wrist + d * palm_len
    # (_Limb closes in a cap of radius min(w, d) beyond its end: stop short so the cap does not swallow the fingers)
    ops.add(_Limb(wrist - d * 0.15, end - d * palm_r * 0.5, up, [(0.0, palm_r * 0.5, palm_r * 0.72, 0.0),
                                             (0.55, palm_r * 0.66, palm_r * 1.12, 0.0),
                                             (1.0, palm_r * 0.6, palm_r * 1.05, -palm_r * 0.08)]), 0.3)
    for sg in (-1, 1):  # keels along the upper and lower margins
        ops.add(Cone(wrist + d * palm_len * 0.15 + up * sg * palm_r * 0.68, end - d * 0.2 + up * sg * palm_r * 0.95,
                     _rf(0.22), _rf(0.26)), 0.25)

    def finger(root, ang, sign, rr):
        a = math.radians(ang)
        dd = d * math.cos(a) + up * math.sin(a)
        nn = -d * math.sin(a) + up * math.cos(a)  # normal toward the dactyl side
        pts = _finger(ops, root, dd, nn, finger_len * 1.15, rr, -sign * 0.26 * finger_len)   # tips hook together
        return pts[1:-1], nn
    fixed, n_fix = finger(end - up * palm_r * 0.5 - d * 0.35, -6, -1, palm_r * 0.52)
    dact, n_dac = finger(end + up * palm_r * 0.46 - d * 0.35, open_deg, 1, palm_r * 0.48)
    # hinge knuckle (the dactyl's articulation, a low boss rather than a ball)
    ops.add(Ellipsoid(end + up * palm_r * 0.42 - d * 0.35, (palm_r * 0.45, palm_r * 0.36, palm_r * 0.4), Rm), 0.2)
    # teeth on the cutting edges (fixed finger edge faces +n_fix, dactyl edge faces -n_dac)
    rt = config.fdm_pick(0.3, 0.5)
    for pts, nn, sgn in ((fixed, n_fix, 1), (dact, n_dac, -1)):
        for i in range(0, len(pts) - 1):
            t = (i + 1) / 7.0
            r_here = 0.17 + (palm_r * 0.5 - 0.17) * (1 - t) ** 0.55
            c = pts[i] + nn * sgn * (r_here * 0.75)
            # low, blunt molariform tubercles, largest near the base of the finger
            det.append(("add", Ellipsoid(c, (rt * 0.8, rt * (1.2 if i in (0, 1) else 0.95), rt * 1.1),
                                         np.stack([np.cross(nn, _n(pts[i + 1] - pts[i])), nn, _n(pts[i + 1] - pts[i])], 1)), 0.06))
    return fixed, dact


def _walking_leg(ops, det, root, tip, knee_h, up_axis, r0, H):
    """Four-segment walking leg from body root to a pointed dactyl planted at tip."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    out = _n((tip - root) * np.array([1, 1, 0]))
    L = np.linalg.norm((tip - root)[:2])
    knee = root + out * 0.46 * L
    knee[2] = knee_h
    carp = root + out * 0.6 * L
    carp[2] = knee_h - 0.35
    ankle = root + out * 0.8 * L
    ankle[2] = 0.45 * knee_h + 0.55 * tip[2] + 0.6
    # each podomere is compressed front-to-back (deep in the vertical plane of the leg, thin across it), as in
    # a shore crab: the leg reads slim from above and broad from the side; joints pinch in
    fl = config.fdm_pick(0.62, 0.95)
    pl = _n(np.cross(out, [0, 0, 1.0]))           # across the leg (its thin direction)

    def vup(a, b):
        e = _n(b - a)
        return _n(np.cross(e, pl))                # in the leg plane, square to the segment
    _seg(ops, root, knee, r0 * 1.0 * fl, r0 * 1.0, vup(root, knee), 0.3, waist=0.72, swell=0.45)   # merus: long and deep
    _seg(ops, knee, carp, r0 * 0.7 * fl, r0 * 0.72, vup(knee, carp), 0.08, waist=0.8)              # carpus: short
    _seg(ops, carp, ankle, r0 * 0.66 * fl, r0 * 0.7, vup(carp, ankle), 0.08, waist=0.82, swell=0.4)  # propodus
    # dactyl: a smooth, slightly curved, pointed claw to the ground
    mid = 0.5 * (ankle + tip) + out * 0.12 + np.array([0, 0, 0.2])
    rm = max(r0 * 0.4, config.r_haft(0.45))
    _seg(ops, ankle, mid, max(r0 * 0.5, rm) * fl, max(r0 * 0.5, rm), vup(ankle, mid), 0.08, waist=0.9, swell=0.2,
         rmin=config.r_haft(0.45) * fl)
    ops.add(Cone(mid, tip + np.array([0, 0, 0.15]), rm * 0.9, config.r_haft(0.45)), 0.1)
    # a row of small spines along the top of the merus
    if not config.FDM:
        for t in (0.35, 0.55, 0.75):
            p = root + (knee - root) * t + np.array([0, 0, r0 * 0.6])
            det.append(("add", Cone(p - np.array([0, 0, 0.1]), p + out * 0.25 + np.array([0, 0, 0.35]),
                                    0.3, 0.3), 0.05))
    return knee


def _barnacle(ops, p, nrm, r):
    """Volcano-shaped barnacle with an opening at the top."""
    nrm = _n(nrm)
    h = r * 0.55
    ops.append(("add", Cone(p - nrm * 0.2, p + nrm * h, r * 1.1, r * 0.6), 0.15))
    if not config.FDM:
        ops.append(("sub", Cone(p + nrm * (h - 0.25), p + nrm * (h + 0.3), r * 0.28), 0.04))


def build(seed=23):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.5), h)
    shell = Noise3(1.4, seed + 1)
    fine = Noise3(0.5, seed + 2)

    def sk(X, Y, Z):
        return 0.06 * shell(X, Y, Z) + 0.025 * fine(X, Y, Z)

    det = []  # detail ops applied after the main body is meshed into the field
    ops = OpList()
    # --------------------------------------------------------------- carapace and body
    cc = np.array([0.0, 1.4, H + 3.5])  # carapace centre
    ops.add(Displace(Ellipsoid(cc, (6.6, 5.0, 2.0)), sk, 0.08))
    # wider front-lateral shoulders give the shield shape
    for sx in (-1, 1):
        ops.add(Ellipsoid(cc + np.array([sx * 2.6, -1.4, 0.0]), (4.0, 3.4, 1.75), rot_matrix(0, 0, sx * 25)), 1.0)
    # underside / sternum, thicker so the legs root into it
    ops.add(Ellipsoid(cc + np.array([0, 0.2, -1.5]), (5.2, 4.0, 1.5)), 1.0)
    # regions: gastric (centre front), cardiac (centre back), branchial (sides)
    ops.add(Ellipsoid(cc + np.array([0, -1.0, 1.5]), (2.2, 2.0, 0.75)), 0.8)
    ops.add(Ellipsoid(cc + np.array([0, 2.0, 1.4]), (1.5, 1.3, 0.6)), 0.7)
    for sx in (-1, 1):
        ops.add(Ellipsoid(cc + np.array([sx * 3.4, 0.9, 1.0]), (2.2, 2.6, 0.75)), 0.8)
    # frontal margin between the eyes: a downturned rostral plate
    front_y = cc[1] - 5.0
    ops.add(Ellipsoid((0, front_y - 0.2, cc[2] + 0.3), (1.9, 0.9, 0.6), rot_matrix(25, 0, 0)), 0.4)
    # mouthparts (third maxillipeds) under the front margin
    for sx in (-1, 1):
        ops.add(Ellipsoid((sx * 0.75, front_y + 0.9, cc[2] - 0.9), (0.75, 0.5, 0.9), rot_matrix(-30, 0, 0)), 0.4)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- eyes, antennae, legs, claws
    ops = OpList()
    eyes = []
    for sx in (-1, 1):
        a = np.array([sx * 1.55, front_y + 0.6, cc[2] + 0.4])
        b = np.array([sx * 2.0, front_y - 0.3, cc[2] + 1.15])
        ops.add(Cone(a, b, 0.62, 0.5), 0.3)                       # short eyestalk
        ops.add(Ellipsoid(b + np.array([0, -0.1, 0.2]), (0.58, 0.6, 0.6)), 0.12)  # eye
        eyes.append(b + np.array([0, -0.1, 0.2]))
        # orbit: a socket notched into the frontal margin around the stalk base
        ops.add(Ellipsoid(a + np.array([sx * 0.35, 0.1, 0.25]), (1.05, 0.8, 0.45)), 0.35)
        # antennule: a short whip curling up between the eyes
        p = catmull([(sx * 0.5, front_y - 0.3, cc[2] + 0.2), (sx * 0.6, front_y - 0.95, cc[2] + 0.75),
                     (sx * 0.9, front_y - 1.25, cc[2] + 1.15)], 3)
        _tube(ops, p, _rf(0.34), _rf(0.3), 0.06)

    # walking legs: 4 per side, rooted along the sternum side, tips on a ring
    rock_c = np.array([-3.6, 8.7, H + 0.55])  # barnacled rock behind the right hind leg
    leg_angles = (-14, 14, 42, 70)   # degrees back from the lateral axis
    for sx in (-1, 1):
        for i, ang in enumerate(leg_angles):
            a = math.radians(ang)
            dirv = np.array([sx * math.cos(a), math.sin(a), 0.0])
            root = cc + np.array([sx * 3.9, -0.9 + i * 1.25, -1.3])
            reach = 10.0 - 0.25 * i
            tip = np.array([cc[0], cc[1], H]) + dirv * reach
            tip[1] = min(tip[1], 9.3)
            if sx < 0 and i == 3:  # the right hind leg steps up onto the rock
                tip = rock_c + np.array([0.35, 0.1, 1.25])
            r0 = 0.9 - 0.05 * i
            _walking_leg(ops, det, root, tip + np.array([0, 0, 0.35]), cc[2] + 1.4 - 0.15 * i, None, r0, H)

    # right cheliped (-X): raised high and open, menacing
    sh = cc + np.array([-4.2, -3.0, -0.6])
    elbow = np.array([-6.8, -4.6, H + 5.6])
    wrist = np.array([-5.8, -6.4, H + 7.2])
    zz = np.array([0, 0, 1.0])
    _seg(ops, sh, elbow, 0.85, 1.15, _n(np.cross(elbow - sh, [1.0, 0, 0])), 0.4, waist=0.78)    # merus: trigonal, deep
    _seg(ops, elbow, wrist, 1.0, 1.05, zz, 0.3, waist=0.8, swell=0.6)                            # carpus
    for t in (0.35, 0.65):  # carpal spines
        p = elbow + (wrist - elbow) * t
        det.append(("add", Cone(p, p + np.array([-0.55, -0.15, 0.55]) * 1.3, 0.4, _rf(0.3)), 0.12))
    d_r = _n(np.array([0.75, -0.3, 0.6]))
    up_r = _n(np.array([-0.2, -0.9, 0.2]))  # dactyl opens forward, toward the viewer
    _chela(ops, det, wrist, d_r, up_r, 3.1, 1.95, 3.0, 34, rng)

    # left cheliped (+X): smaller, resting closed on the ground in front
    sh = cc + np.array([4.2, -3.0, -0.6])
    elbow = np.array([6.4, -4.6, H + 3.6])
    wrist = np.array([4.9, -6.4, H + 2.4])
    _seg(ops, sh, elbow, 0.72, 0.95, zz, 0.35, waist=0.78)
    _seg(ops, elbow, wrist, 0.82, 0.88, zz, 0.25, waist=0.8, swell=0.6)
    d_l = _n(np.array([-0.8, -0.55, -0.22]))
    up_l = _n(np.array([0.0, 0.0, 1.0]))
    fx, _ = _chela(ops, det, wrist, d_l, up_l, 2.4, 1.4, 2.2, 4, rng)
    # a small pad where the fixed finger rests on the ground
    ops.add(Sphere(np.array([fx[-1][0], fx[-1][1], H + 0.25]), _rf(0.32)), 0.25)

    # scenery: barnacled rock, scallop shell, pebbles
    ops.add(Displace(Ellipsoid(rock_c, (2.5, 1.8, 1.55), rot_matrix(0, 8, -20)),
                     lambda X, Y, Z: 0.3 * shell(X * 0.8, Y * 0.8, Z * 0.8) + 0.06 * fine(X, Y, Z), 0.35), 0.4)
    for (x, y, r) in ((7.6, 5.4, 0.8), (8.6, 4.3, 0.55), (1.6, 10.2, 0.6), (2.3, -10.0, 0.6)):
        ops.add(Ellipsoid((x, y, H + 0.15), (r * 1.2, r, r * 0.6), rot_matrix(0, 0, x * 20)), 0.2)
    f.apply_ops(ops.ops)

    # scallop: fan of ribs with ears at the hinge, lying flat
    ops = OpList()
    sc_h = np.array([7.4, -4.0, H + 0.1])      # hinge
    sc_dir = _n(np.array([0.2, -1.0, 0.0]))
    sc_side = np.array([sc_dir[1], -sc_dir[0], 0.0])
    sc_r = 3.0
    for j in range(-4, 5):
        a = math.radians(j * 14)
        dd = sc_dir * math.cos(a) + sc_side * math.sin(a)
        tip = sc_h + dd * sc_r + np.array([0, 0, 0.35])
        mid = sc_h + dd * sc_r * 0.55 + np.array([0, 0, 0.75])
        ops.add(Cone(sc_h + np.array([0, 0, 0.25]), mid, 0.3, 0.42), 0.15)
        ops.add(Cone(mid, tip, 0.42, 0.42), 0.15)
    ops.add(Ellipsoid(sc_h + sc_dir * 1.4 + np.array([0, 0, 0.3]), (2.2, 1.6, 0.45),
                      rot_matrix(0, 0, math.degrees(math.atan2(sc_dir[1], sc_dir[0])) + 90)), 0.4)
    for s in (-1, 1):  # hinge ears
        ops.add(Ellipsoid(sc_h + sc_side * s * 0.75 - sc_dir * 0.15 + np.array([0, 0, 0.2]), (0.6, 0.45, 0.3)), 0.15)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- surface details
    ops = OpList()
    for kind, prim, k in det:
        (ops.add if kind == "add" else ops.sub)(prim, k)
    # anterolateral spines: 5 per side along the front-lateral margin
    for sx in (-1, 1):
        for j in range(5):
            phi = math.radians(38 + j * 13)  # from the front (-Y) toward the side
            dvec = np.array([sx * math.sin(phi), -math.cos(phi), 0.0])
            p = f.surface_point(cc + np.array([0, 0, 0.35]), dvec)
            if p is None:
                continue
            ln = 0.85 if j < 4 else 1.25
            tip = p + _n(dvec + np.array([0, -0.35, 0.12])) * ln
            ops.add(Cone(p - dvec * 0.35, tip, 0.48 if j < 4 else 0.55, _rf(0.3)), 0.12)
    # frontal margin lobes either side of the midline
    for x in (-0.95, 0.95):
        p = f.surface_point(np.array([x, front_y + 1.5, cc[2] + 0.3]), (0, -1, 0.15))
        if p is not None:
            ops.add(Sphere(p, 0.42), 0.15)
    # H-shaped groove and cervical groove across the top
    gr = config.fdm_min(0.2, 0.42)
    groove = []
    for sx in (-1, 1):
        line = []
        for t in np.linspace(0, 1, 8):
            x = sx * (1.6 + 0.4 * math.sin(t * math.pi))
            y = cc[1] - 1.8 + t * 3.6
            p = f.surface_point(np.array([x, y, cc[2]]), (0, 0, 1))
            if p is not None:
                line.append(p)
        groove.append(line)
        cerv = []
        for t in np.linspace(0, 1, 7):
            x = sx * (1.8 + 3.2 * t)
            y = cc[1] - 0.4 - 1.6 * t * t
            p = f.surface_point(np.array([x, y, cc[2]]), (0, 0, 1))
            if p is not None:
                cerv.append(p)
        groove.append(cerv)
    cross = []
    for x in np.linspace(-1.6, 1.6, 5):
        p = f.surface_point(np.array([x, cc[1] + 0.2, cc[2]]), (0, 0, 1))
        if p is not None:
            cross.append(p)
    groove.append(cross)
    for line in groove:
        for a, b in zip(line[:-1], line[1:]):
            ops.sub(Cone(a, b, gr), 0.12)
    # granules over the front half and the regions
    n_g = 0
    tries = 0
    while n_g < (130 if not config.FDM else 55) and tries < 6000:
        tries += 1
        x = rng.uniform(-6.0, 6.0)
        y = rng.uniform(cc[1] - 4.6, cc[1] + 3.8)
        if (x / 6.4) ** 2 + ((y - cc[1]) / 4.9) ** 2 > 0.92:
            continue
        p = f.surface_point(np.array([x * 0.3, y, cc[2]]), (x * 0.08, 0, 1))
        if p is None or p[2] < cc[2] + 0.6:
            continue
        if any(np.linalg.norm(p - e) < 1.2 for e in eyes):
            continue
        # fine, low granules, densest toward the front margin and fading over the smooth back
        fr_ = (cc[1] + 3.8 - y) / 8.4
        if rng.uniform() > 0.35 + 0.65 * fr_:
            continue
        r = rng.uniform(0.2, 0.3) if not config.FDM else rng.uniform(0.5, 0.6)
        ops.add(Ellipsoid(p - np.array([0, 0, r * 0.55]), (r, r, r * 0.8)), 0.08)
        n_g += 1
    f.apply_ops(ops.ops)

    # barnacles on the back of the carapace and on the rock
    ops = []
    for (x, y, r) in ((2.6, 4.6, 0.7), (1.6, 5.2, 0.5), (-3.2, 4.4, 0.55)):
        p = f.surface_point(np.array([x * 0.5, y - 1.0, cc[2]]), _n(np.array([x * 0.5, 1.0, 1.6])))
        if p is not None:
            _barnacle(ops, p, _n(np.array([x * 0.08, 0.35, 1.0])), config.fdm_pick(r, max(r, 0.65)))
    for k in range(9):
        th = rng.uniform(-0.3, 2.4)
        d = _n(np.array([math.cos(th), math.sin(th), rng.uniform(0.4, 1.4)]))
        p = f.surface_point(rock_c, d)
        if p is not None:
            _barnacle(ops, p, d, rng.uniform(0.5, 0.75))
    o2 = OpList()
    for kind, prim, k in ops:
        (o2.add if kind == "add" else o2.sub)(prim, k)
    f.apply_ops(o2.ops)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)
