"""Hihi, Medium, 25 mm base: the giant baboon of Japanese folklore, an ancient monkey grown huge and shaggy with age,
strong enough to carry off people, which laughs with its upper lip flipped up over its eyes and demands maiden
sacrifices from villages until a hero and his dog slay it. It crouches on a mountain shrine's stone steps beside a
toppled offering box, huge and shaggy, mid-laugh with its upper lip rolled back over its face, one great hand
clutching the shrine's torn shimenawa rope and paper streamers.

Built directly as one signed-distance field in the 25 mm frame: a flight of four mossy stone steps cut into a rocky
bank, each tread laid from two or three dressed blocks, rising to a landing with a hokora shrine (a stone plinth,
a body with pillars and lattice doors, a steep gable roof with crossed chigi at both ends and katsuogi logs on the
ridge, a suzu bell under the eave on a twisted bell rope) and a stone lantern beside the foot of the steps; the
hihi: a hulking, hunched ape body crouched on the steps (haunches on the third step, feet gripping the edge of the
first), in a shaggy coat of five layered rows of fur locks and a long mane, long muscled arms (deltoid, biceps,
knobbly elbows, forearm bulges, fur hanging from them) with big knuckled hands (one knuckle-walking on the step,
one raised fist gripping the torn rope); a long baboon muzzle with a nose pad, the upper lip flipped up and back
over the eyes in a fat rolled fold, the upper gums bared with a U of teeth and long fangs, the jaw dropped open
with lower teeth and a tongue; a toppled offering box spilling coins.

Base (rocky): a mountain shrine.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Hihi", "diam": 25.0, "size": "M", "height": 15.0, "color": (120, 80, 50)}
TAGS = {"category": "monster", "race": "hihi", "creature_type": "monstrosity", "role": "giant baboon",
        "weapons": [], "gear": ["shimenawa rope", "shide streamers"], "armor": "none",
        "features": ["giant baboon", "shaggy mane", "layered shaggy coat", "flipped lip laugh", "long muzzle",
                     "bared teeth and fangs", "knuckled hands", "stone steps", "moss", "stone lantern",
                     "hokora shrine with chigi", "bell rope", "offering box"],
        "pose": "crouched on shrine steps, laughing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _hand(f, wrist, a, b, fp, palm=(0.95, 0.75, 0.5)):
    """Big knuckled ape hand: wrist, a = wrist-to-knuckle direction, b = back-of-hand direction. The fingers curl
    toward the palm side (-b). Returns the point inside the curled fingers (where a grip runs)."""
    a, b = _n(a), _n(b)
    s = np.cross(a, b)
    R = np.stack([s, a, b], 1)
    f.add(Ellipsoid(wrist + a * 0.6, palm, R), k=0.2)  # broad palm
    for i in range(4):
        kn = wrist + a * 1.15 + s * (i - 1.5) * 0.45 + b * 0.12
        f.add(Sphere(kn, 0.34), k=0.06)  # knuckle
        m1 = kn + a * 0.3 - b * 0.42
        m2 = kn - a * 0.15 - b * 0.75
        f.add(Tube([kn, m1, m2], [fp(0.3, 0.5), fp(0.3, 0.5), fp(0.3, 0.48)]), k=0.06)  # curled finger
    th0 = wrist + a * 0.45 + s * 0.75 - b * 0.15
    f.add(Tube([th0, th0 + a * 0.45 + s * 0.2 - b * 0.35, th0 + a * 0.75 - s * 0.2 - b * 0.55], [0.4, fp(0.32, 0.5), fp(0.3, 0.48)]), k=0.1)  # thumb
    return wrist + a * 1.1 - b * 0.4


def _arm(f, sh, el, wr, fwd, fp, rng):
    """Long muscled ape arm with a deltoid, biceps, a knobbly elbow, a forearm bulge and hanging fur."""
    f.add(Sphere(sh, 1.15), k=0.4)  # deltoid
    f.add(Tube([sh, el], [1.0, 0.72]), k=0.35)
    mid = 0.55 * sh + 0.45 * el
    ua = _n(el - sh)
    side = _n(np.cross(ua, fwd))
    fr = _n(np.cross(side, ua))
    f.add(Ellipsoid(mid + fr * 0.35, (0.8, 1.05, 0.75), np.stack([side, ua, fr], 1)), k=0.3)  # biceps
    f.add(Sphere(el, 0.78), k=0.2)  # knobbly elbow
    f.add(Tube([el, wr], [0.78, 0.55]), k=0.25)
    fa = _n(wr - el)
    s2 = _n(np.cross(fa, fwd))
    f.add(Ellipsoid(el + fa * 0.9, (0.85, 1.1, 0.8), np.stack([s2, fa, _n(np.cross(s2, fa))], 1)), k=0.3)  # forearm bulge
    # shaggy fur hanging from the arm, longer on the forearm
    for (p, q, r0, L0) in ((sh, el, 0.95, 1.4), (el, wr, 0.75, 1.7)):
        d = _n(q - p)
        for j in range(5):
            t = 0.12 + 0.18 * j
            ang = rng.uniform(0, 2 * math.pi)
            u_ = _n(np.cross(d, np.array([math.cos(ang), math.sin(ang), 0.3])))
            p0 = p + (q - p) * t + u_ * r0 * 0.75
            hang = _n(np.array([0, 0, -1.0]) + 0.6 * u_ + 0.4 * d)
            L = L0 + rng.uniform(0, 0.6)
            Q = spline([p0, p0 + hang * L * 0.5 + u_ * 0.2, p0 + hang * L + rng.normal(0, 0.12, 3)], 2)
            f.add(Tube(Q, np.linspace(fp(0.42, 0.55), fp(0.3, 0.47), len(Q)).tolist()), k=0.15)


def build(seed=8787):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    nm = Noise3(0.35, seed + 5)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    rough = lambda X, Y, Z: 0.07 * nz(X * 2.2, Y * 2.2, Z * 2.2)
    mossy = lambda X, Y, Z: 0.09 * nm(X, Y, Z)
    # ---- rocky bank the steps are cut into (behind the landing and down both sides)
    for (x, y, rx, ry, rz) in ((0.5, 7.8, 6.5, 2.8, 3.6), (-5.6, 6.0, 2.0, 3.2, 3.0), (-5.4, 2.0, 1.6, 2.0, 1.8),
                               (6.4, 2.4, 1.6, 1.8, 1.7), (6.6, 6.0, 1.6, 2.6, 3.1), (-2.5, 7.8, 2.6, 2.4, 4.2), (4.0, 7.9, 2.8, 2.2, 4.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (rx, ry, rz)), lambda X, Y, Z: 0.3 * nz(X * 1.3, Y * 1.3, Z * 1.3), 0.35), k=0.4)
    # ---- stone steps: four treads of dressed blocks, then a landing
    D, RISE = 1.9, 0.85
    y0s = [-3.0 + D * j for j in range(4)]
    half_w = [4.8, 4.5, 4.3, 4.2]
    for j in range(4):
        zt = G + RISE * (j + 1)
        y0 = y0s[j]
        y1 = y0 + D + 0.4 if j < 3 else 8.6
        xl = -half_w[j] if j < 3 else -4.4
        xr = half_w[j] if j < 3 else 6.6
        nb = 3 if j % 2 == 0 else 2
        cuts = np.sort(rng.uniform(0.3, 0.7, nb - 1))
        xs = [xl] + [xl + (xr - xl) * c for c in cuts] + [xr]
        f.add(Box(np.array([(xl + xr) / 2, (y0 + 0.07 + y1) / 2, (zt - 0.07 + G - 0.6) / 2]), ((xr - xl) / 2 - 0.07, (y1 - y0 - 0.07) / 2, (zt - 0.07 - (G - 0.6)) / 2)), k=0.0)  # solid core: the joints are only surface seams
        for b in range(len(xs) - 1):
            dz = rng.uniform(-0.05, 0.05)
            ctr = np.array([(xs[b] + xs[b + 1]) / 2, (y0 + y1) / 2 + rng.uniform(-0.06, 0.06), (zt + dz + G - 0.6) / 2])
            ext = ((xs[b + 1] - xs[b]) / 2 - 0.02, (y1 - y0) / 2, (zt + dz - (G - 0.6)) / 2)
            f.add(Displace(Box(ctr, ext, 0.18, rot_matrix(0, 0, rng.uniform(-1.5, 1.5))), rough, 0.08), k=0.03)
    # moss: cushions along the tread edges drooping over the risers, and in the back corners of the treads
    for j in range(4):
        zt = G + RISE * (j + 1)
        y0 = y0s[j]
        hw_j = half_w[min(j, 2)]
        for xx in (-hw_j + 0.9 + rng.uniform(0, 0.4), hw_j - 0.9 - rng.uniform(0, 0.4), rng.uniform(-0.8, 0.8)):
            if j in (1, 2) and abs(xx) < 3.3:
                continue  # under the hihi
            w = rng.uniform(0.5, 0.9)
            f.add(Displace(Ellipsoid(np.array([xx, y0 + 0.3, zt + 0.02]), (w, 0.45, fp(0.22, 0.35))), mossy, 0.1), k=0.12)
            f.add(Displace(Ellipsoid(np.array([xx + 0.1, y0 - 0.02, zt - 0.3]), (w * 0.7, fp(0.22, 0.35), 0.38)), mossy, 0.1), k=0.12)
        if j < 3:
            for sx in (-1, 1):
                f.add(Displace(Ellipsoid(np.array([sx * (half_w[j] - 0.7), y0 + D - 0.05, zt + 0.1]), (0.8, 0.45, 0.35)), mossy, 0.1), k=0.15)
    # ---- the hokora shrine on the landing
    z0 = G + RISE * 4
    sh = np.array([3.9, 6.1, z0])
    f.add(Displace(Box(sh + np.array([0, 0, 0.1]), (2.1, 1.8, 0.5), 0.12), rough, 0.08), k=0.03)  # stone plinth
    bt = z0 + 0.6 + 2.6
    f.add(Box(np.array([sh[0], sh[1], (z0 + 0.3 + bt) / 2]), (1.5, 1.2, 1.45), 0.06), k=0.03)  # body
    for sx in (-1, 1):
        for sy in (-1, 1):
            f.add(Tube([np.array([sh[0] + sx * 1.5, sh[1] + sy * 1.2, z0 + 0.3]), np.array([sh[0] + sx * 1.5, sh[1] + sy * 1.2, bt])], [0.3, 0.3]), k=0.03)  # pillars
    f.add(Box(np.array([sh[0], sh[1] - 1.55, z0 + 0.6]), (1.4, 0.35, 0.32), 0.05), k=0.03)  # front sill step
    if not config.FDM:  # lattice doors
        for i in range(5):
            f.sub(Box(np.array([sh[0] - 1.0 + 0.5 * i, sh[1] - 1.2, (z0 + 0.6 + bt) / 2]), (0.07, 0.12, 1.05), 0.02), k=0.01)
        for i in range(4):
            f.sub(Box(np.array([sh[0], sh[1] - 1.2, z0 + 1.2 + 0.5 * i]), (1.1, 0.12, 0.07), 0.02), k=0.01)
        f.sub(Box(np.array([sh[0], sh[1] - 1.2, (z0 + 0.6 + bt) / 2]), (0.06, 0.15, 1.15), 0.02), k=0.01)
    ang = 38.0
    ca, sa = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    run = 2.0
    ridge = np.array([sh[0], sh[1], bt + 0.15 + run * math.tan(math.radians(ang))])
    L = run / ca + 0.35
    t = fp(0.36, 0.45)
    hw = 2.25
    for s in (-1, 1):  # steep gable roof, the ridge along x
        d = np.array([0, -s * ca, -sa])
        nrm = np.array([0, -s * sa, ca])
        f.add(Box(ridge + d * (L / 2 - 0.15) - nrm * t, (hw, L / 2, t), 0.06, rot_matrix(s * ang, 0, 0)), k=0.03)
    f.add(Tube([ridge + np.array([-hw, 0, 0]), ridge + np.array([hw, 0, 0])], [0.32, 0.32]), k=0.04)  # ridge beam
    for sx in (-1, 1):  # chigi: the bargeboards crossing above the ridge at both gable ends
        for s in (-1, 1):
            d = np.array([0, s * ca, sa])
            p = ridge + np.array([sx * (hw - 0.15), 0, 0])
            f.add(Box(p + d * 0.45, (fp(0.32, 0.4), 1.0, 0.32), 0.06, rot_matrix(s * ang, 0, 0)), k=0.02)
    for x in (-1.1, 0.0, 1.1):  # katsuogi logs across the ridge
        f.add(Tube([ridge + np.array([x, -0.55, 0.32]), ridge + np.array([x, 0.55, 0.32])], [0.3, 0.3]), k=0.05)
    # suzu bell under the front eave on a twisted bell rope
    bell = np.array([sh[0], sh[1] - 1.75, bt - 0.45])
    f.add(Tube([bell + np.array([0, 0, 0.3]), np.array([sh[0], bell[1], bt + 0.55])], [0.3, 0.3]), k=0.04)
    f.add(Sphere(bell, 0.55), k=0.03)
    if not config.FDM:
        f.sub(Tube([bell + np.array([-0.6, -0.1, -0.1]), bell + np.array([0.6, -0.1, -0.1])], [0.08, 0.08]), k=0.01)  # bell slit
    rz0, rz1 = bell[2] - 0.5, z0 + 0.35
    zz = np.linspace(rz0, rz1, 22)
    for ph in (0.0, math.pi):  # two twisted strands
        Q = [np.array([sh[0] + 0.2 * math.cos(ph + 9.0 * (rz0 - z)), bell[1] + 0.2 * math.sin(ph + 9.0 * (rz0 - z)), z]) for z in zz]
        f.add(Tube(Q, [fp(0.32, 0.4)] * len(Q)), k=0.04)
    f.add(Cone(np.array([sh[0], bell[1], z0 + 0.8]), np.array([sh[0], bell[1], z0 + 0.15]), 0.3, 0.45), k=0.06)  # tassel
    # ---- stone lantern (toro) beside the foot of the steps
    sl = np.array([-6.6, -2.4, G])
    f.add(Displace(Box(sl + np.array([0, 0, 0.2]), (1.2, 1.2, 0.55), 0.15), rough, 0.08), k=0.05)  # kiso
    f.add(Tube([sl + np.array([0, 0, 0.7]), sl + np.array([0, 0, 2.7])], [0.55, 0.5]), k=0.08)  # sao
    for z in ((1.0, 2.4) if not config.FDM else ()):
        f.add(Torus(sl + np.array([0, 0, z]), (0, 0, 1), 0.55, 0.12), k=0.04)
    f.add(Box(sl + np.array([0, 0, 2.95]), (0.95, 0.95, fp(0.3, 0.47)), 0.1), k=0.05)  # chudai
    f.add(Box(sl + np.array([0, 0, 3.8]), (0.75, 0.75, 0.6), 0.08), k=0.05)  # hibukuro
    for d in (((0, -1), (0, 1), (-1, 0), (1, 0)) if not config.FDM else ()):
        f.sub(Box(sl + np.array([d[0] * 0.7, d[1] * 0.7, 3.85]), (0.35 if d[0] == 0 else 0.2, 0.2 if d[0] == 0 else 0.35, 0.33), 0.05), k=0.02)
    ez = fp(0.45, 0.95)

    def kasa(X, Y, Z):
        m = np.maximum(np.abs(X - sl[0]), np.abs(Y - sl[1]))
        corner = np.clip((np.minimum(np.abs(X - sl[0]), np.abs(Y - sl[1])) - 0.7) / 0.9, 0, 1)
        zb = sl[2] + 4.35 + 0.3 * corner
        hw_ = 1.6 + 0.2 * corner - 0.95 * np.clip((Z - zb - ez) / 0.7, 0, 1)
        return np.maximum(m - hw_, np.maximum(Z - (sl[2] + 5.45), zb - Z)) * 0.8

    f.add(Func(kasa, sl + np.array([-2.2, -2.2, 3.9]), sl + np.array([2.2, 2.2, 5.6])), k=0.05)  # kasa
    f.add(Sphere(sl + np.array([0, 0, 5.75]), 0.45), k=0.1)  # hoju jewel
    f.add(Cone(sl + np.array([0, 0, 5.4]), sl + np.array([0, 0, 6.35]), 0.25, rf(0.15)), k=0.1)
    for (dx, dy, z, w) in ((0.9, -0.9, 0.7, 0.6), (-0.8, 0.6, 0.72, 0.5), (0.4, 0.4, 5.25, 0.55)):  # moss on the lantern
        f.add(Displace(Ellipsoid(sl + np.array([dx, dy, z]), (w, w * 0.8, fp(0.22, 0.35))), mossy, 0.1), k=0.12)
    # ---- toppled offering box (saisen-bako) spilling coins
    ob = np.array([6.4, -5.2, G + 0.8])
    Rb = rot_matrix(0, 70, 25)
    f.add(Box(ob, (1.4, 0.9, 0.9), 0.1, Rb), k=0.05)
    if not config.FDM:
        for i in range(4):  # slatted top
            f.sub(Box(ob + Rb @ np.array([-0.9 + 0.6 * i, 0, 0.9]), (0.1, 0.7, 0.12), 0.03, Rb), k=0.01)
    for (dx, dy) in ((-1.2, -1.3), (-2.0, -0.5), (-0.4, -1.9), (-1.6, -2.1)):
        f.add(Ellipsoid(ob + np.array([dx, dy, -0.72]), (0.4, 0.4, 0.32)), k=0.03)  # spilt coins
    # ---- the hihi, crouched on the steps: haunches on the third tread, feet gripping the edge of the first
    bc = np.array([0.0, 1.0, G + 5.5])
    Rt = rot_matrix(25, 0, 0)
    rad = np.array([2.6, 2.2, 2.8])
    f.add(Displace(Ellipsoid(bc, rad, Rt), lambda X, Y, Z: 0.15 * nz(X * 2, Y * 2, Z * 2), 0.2), k=0.6)
    f.add(Ellipsoid(bc + np.array([0, -0.4, 2.0]), (2.3, 1.5, 1.1)), k=0.5)  # shoulder hump
    f.add(Ellipsoid(np.array([0, -0.2, G + 2.45]), (2.6, 1.0, 0.8)), k=0.3)  # belly fur draped onto the step
    f.add(Ellipsoid(np.array([0, 1.7, G + 2.6]), (2.3, 1.3, 0.6)), k=0.3)  # haunches settled on the third step
    f.add(Ellipsoid(np.array([0, 3.3, G + 3.45]), (2.2, 0.9, 0.5)), k=0.3)  # fur heaped on the landing behind
    for sx in (-1, 1):  # short bent legs, long gripping feet
        hp = bc + np.array([sx * 1.7, 0.3, -1.9])
        kn = np.array([sx * 2.7, -1.5, G + 4.3])
        an = np.array([sx * 2.4, -2.0, G + 1.45])
        f.add(Tube([hp, kn], [1.25, 0.85]), k=0.35)
        f.add(Tube([kn, an], [0.85, 0.55]), k=0.25)
        f.add(Ellipsoid(np.array([an[0], -2.2, G + RISE + 0.35]), (0.8, 1.0, 0.38)), k=0.2)
        for i in range(4):  # toes curled over the step edge
            tx = an[0] + sx * (-0.45 + 0.3 * i)
            f.add(Tube([np.array([tx, -2.9, G + RISE + 0.35]), np.array([tx, -3.2, G + RISE + 0.1]), np.array([tx, -3.15, G + RISE - 0.25])],
                       [fp(0.28, 0.48), fp(0.27, 0.47), fp(0.25, 0.46)]), k=0.06)
    # arms: the left knuckle-walks on the first step, the right raises a fist gripping the torn rope
    sh_l = bc + np.array([2.45, -0.9, 1.75])
    el_l = np.array([4.5, -0.9, G + 4.3])
    wr_l = np.array([4.6, -2.0, G + RISE + 1.65])
    _arm(f, sh_l, el_l, wr_l, np.array([0, -1.0, 0]), fp, rng)
    _hand(f, wr_l, (0.0, -0.2, -1.0), (0.0, -1.0, 0.2), fp)
    sh_r = bc + np.array([-2.45, -0.9, 1.75])
    el_r = np.array([-4.6, -0.6, G + 6.3])
    wr_r = np.array([-4.9, -2.1, G + 8.7])
    _arm(f, sh_r, el_r, wr_r, np.array([0, -1.0, 0.2]), fp, rng)
    a_r = _n((0.0, -0.35, 1.0))
    b_r = _n(np.array([0, -1.0, 0]) - a_r * np.dot(np.array([0, -1.0, 0]), a_r))
    grip = _hand(f, wr_r, a_r, b_r, fp)
    rp = spline([grip + np.array([1.0, 0.1, 0.0]), grip, grip + np.array([-0.6, -1.2, -0.5]), grip + np.array([-0.8, -1.8, -1.6]), grip + np.array([-0.9, -2.0, -2.8])], 3)
    for ph in (0.0, math.pi):  # the broken shimenawa: two twisted straw strands
        Q = [p + np.array([0, 0.17 * math.cos(ph + 1.4 * i), 0.17 * math.sin(ph + 1.4 * i)]) for i, p in enumerate(rp)]
        f.add(Tube(Q, [fp(0.3, 0.42)] * len(Q)), k=0.06)
    end = rp[-1]
    for i in range(4):  # frayed straw end
        a_ = i * math.pi / 2 + 0.4
        f.add(Cone(end, end + np.array([0.3 * math.cos(a_), 0.3 * math.sin(a_), -0.75]), fp(0.3, 0.42), fp(0.3, 0.47)), k=0.04)
    for p in (rp[4], rp[7]):
        for j in range(3):  # zigzag shide streamers
            q = p + np.array([0.28 * (1 if j % 2 else -1), -0.25, -0.65 - 0.62 * j])
            f.add(Box(q, (0.42, fp(0.3, 0.45), 0.32), 0.05), k=0.02)
    # ---- the head: long baboon muzzle, upper lip flipped up over the eyes, gums and teeth bared, jaw dropped
    hc = bc + np.array([0, -3.0, 3.1])
    f.add(Tube([bc + np.array([0, -1.0, 2.0]), hc + np.array([0, 0.5, -0.4])], [1.2, 1.0]), k=0.4)  # thick neck
    f.add(Ellipsoid(hc, (1.55, 1.5, 1.45)), k=0.35)  # cranium
    am = _n((0, -1.0, 0.12))  # head thrown back in the laugh
    sx_ = np.array([1.0, 0, 0])
    um = _n(np.cross(am, sx_))  # muzzle up
    if um[2] < 0:
        um = -um
    O = hc + np.array([0, -0.85, -0.45])
    P = lambda m, s, u: O + am * m + sx_ * s + um * u
    Fm = np.stack([sx_, am, um], 1)
    f.add(Tube([P(0, 0, 0), P(3.0, 0, 0)], [1.1, 0.78]), k=0.35)  # long muzzle
    f.add(Ellipsoid(P(3.62, 0, 0.15), (0.62, 0.26, 0.5), Fm), k=0.1)  # flat nose pad
    for s in (-1, 1):
        f.sub(Sphere(P(3.9, s * 0.22, 0.2), fp(0.15, 0.2)), k=0.03)  # nostrils
        if not config.FDM:
            f.sub(Tube([P(0.9, s * 0.95, 0.2), P(2.4, s * 0.7, 0.15)], [0.09, 0.07]), k=0.02)  # muzzle ridge groove
        f.add(Ellipsoid(hc + np.array([s * 1.45, 0.25, 0.2]), (fp(0.25, 0.4), 0.42, 0.52)), k=0.1)  # small ears
    # the upper lip flipped up: a fat fold lying back along the muzzle and rolled over the eyes
    f.add(Ellipsoid(P(1.4, 0, 0.75), (1.2, 1.55, 0.42), Fm), k=0.2)
    rim = [hc + np.array([1.35 * math.sin(tt), -1.3 + 0.55 * (1 - math.cos(tt)), 0.3 + 0.22 * math.cos(tt)]) for tt in np.linspace(-1.35, 1.35, 9)]
    f.add(Tube(rim, [0.4, 0.46, 0.5, 0.52, 0.52, 0.52, 0.5, 0.46, 0.4]), k=0.15)  # rolled rim covering the eyes
    rim2 = [P(0.75 + 0.35 * (1 - math.cos(tt)), 1.2 * math.sin(tt), 1.05 + 0.1 * math.cos(tt)) for tt in np.linspace(-1.3, 1.3, 9)]
    f.add(Tube(rim2, [0.34] * 9), k=0.1)  # the inner edge of the lip, turned out
    # lower jaw dropped open
    jd = fp(48.0, 60.0)
    cj, sj = math.cos(math.radians(jd)), math.sin(math.radians(jd))
    bj = am * cj - um * sj
    ubj = am * sj + um * cj
    Fj = np.stack([sx_, bj, ubj], 1)
    J0 = P(0.2, 0, -0.55)
    f.add(Tube([J0, J0 + bj * 2.7], [0.8, 0.52]), k=0.3)
    f.add(Ellipsoid(J0 + bj * 2.7 - ubj * 0.1, (0.55, 0.36, 0.38), Fj), k=0.15)  # chin
    f.sub(Ellipsoid(P(1.95, 0, -1.15), (0.62, 1.8, 0.66), np.stack([sx_, _n(am * 0.8 - um * 0.2), _n(um * 0.8 + am * 0.2)], 1)), k=0.08)  # gaping mouth
    if not config.FDM:
        f.add(Ellipsoid(J0 + bj * 1.4 + ubj * 0.3, (0.42, 0.9, 0.22), Fj), k=0.08)  # tongue
    # bared upper gums and a U of teeth along the upper jaw; long fangs at the corners
    U = [P(1.0 + 1.75 * math.sqrt(math.cos(tt)), 0.62 * math.sin(tt), -0.55) for tt in np.linspace(-1.45, 1.45, 11)]
    f.add(Tube(U, [fp(0.27, 0.42)] * len(U)), k=0.08)  # gum ridge
    for tt in np.linspace(-0.95, 0.95, 5):
        tp = P(1.0 + 1.85 * math.sqrt(math.cos(tt)), 0.62 * math.sin(tt), -0.62)
        f.add(Cone(tp, tp - um * 0.55 + am * 0.05, fp(0.31, 0.38), fp(0.27, 0.34)), k=0.02)  # upper teeth
    for s in (-1, 1):
        fb = P(2.05, s * 0.6, -0.6)
        f.add(Cone(fb, fb - um * 0.9 + am * 0.15, fp(0.34, 0.42), fp(0.27, 0.34)), k=0.03)  # long upper fangs
        lb = J0 + bj * 2.0 + ubj * 0.35 + sx_ * s * 0.42
        f.add(Cone(lb, lb + ubj * 0.5, fp(0.32, 0.4), fp(0.27, 0.34)), k=0.03)  # lower fangs
    for tt in (np.linspace(-0.7, 0.7, 3) if not config.FDM else ()):
        lt = J0 + bj * (2.15 + 0.2 * math.cos(tt)) + ubj * 0.35 + sx_ * 0.3 * math.sin(tt)
        f.add(Cone(lt, lt + ubj * 0.4, fp(0.3, 0.36), fp(0.27, 0.33)), k=0.02)  # lower teeth
    # ---- the shaggy coat: five layered rows of fur locks, longer and wilder toward the hem
    rngc = np.random.default_rng(seed + 11)
    for row, el in enumerate((62, 38, 14, -10, -34)):
        nl = 18
        for j in range(nl):
            a = (j + 0.5 * (row % 2) + rngc.uniform(-0.2, 0.2)) * 2 * math.pi / nl
            if row == 4 and math.sin(a) < -0.5:
                continue  # leave the belly front clear above the step
            ce, se = math.cos(math.radians(el)), math.sin(math.radians(el))
            dr = np.array([ce * math.cos(a), ce * math.sin(a), se])
            p0 = bc + Rt @ (dr * rad * 0.92)
            outw = _n(np.array([math.cos(a), math.sin(a), 0]))
            Lf = 1.1 + 0.3 * row + rngc.uniform(0, 1.1)
            wob = rngc.normal(0, 0.22, 3)
            r0 = fp(rngc.uniform(0.38, 0.62), rngc.uniform(0.52, 0.66))
            Q = spline([p0, p0 + outw * 0.35 + np.array([0, 0, -Lf * 0.5]) + wob, p0 + outw * (0.45 + 0.1 * row) + np.array([0, 0.1, -Lf]) + 1.6 * wob], 2)
            f.add(Tube(Q, np.linspace(r0, fp(0.3, 0.47), len(Q)).tolist()), k=0.15)
    for j in range(24):  # long mane from the crown and cheeks, falling over the shoulders and down the back
        a = math.radians(-130 + 260 * j / 23)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 1.1 + np.array([0, 0.25, 0.8 - 0.4 * abs(math.sin(a))])
        side = abs(math.sin(a)) > 0.65
        Lm = 3.4 + 0.9 * rngc.uniform()
        drop = np.array([d[0] * (1.9 if side else 0.9), 0.9 + (0.0 if side else 1.0), -Lm])
        Q = spline([p, p + d * 0.6 + np.array([0, 0.3, 0.1]) + rngc.normal(0, 0.12, 3), p + drop * 0.55 + rngc.normal(0, 0.18, 3), p + drop + rngc.normal(0, 0.2, 3)], 3)
        f.add(Tube(Q, np.linspace(fp(0.5, 0.58), fp(0.3, 0.47), len(Q)).tolist()), k=0.15)
    for s in (-1, 1):  # cheek tufts swept back from the muzzle
        for i in range(3):
            p = hc + np.array([s * 1.3, -0.6 + 0.2 * i, -0.6 - 0.35 * i])
            f.add(Tube(spline([p, p + np.array([s * 0.6, 0.6, -0.3]), p + np.array([s * 0.9, 1.4, -0.9])], 2), np.linspace(fp(0.38, 0.52), fp(0.3, 0.47), 5).tolist()), k=0.12)
    HEAD_TOP = float(hc[2] + 2.0 - H)
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of its head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hihi.py",
#  "items": [
#   {"id": "detail:hihi", "name": "Hihi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/hihi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "temple"],
#     "features": ["bared teeth and fangs", "bell rope", "flipped lip laugh", "giant baboon", "hokora shrine with chigi", "knuckled hands", "layered shaggy coat", "long muzzle", "moss", "offering box", "shaggy mane", "stone lantern", "stone steps"],
#     "gear": ["shide streamers", "shimenawa rope"],
#     "origin": ["japanese"],
#     "pose": ["crouched on shrine steps, laughing"],
#     "race": ["hihi"],
#     "role": ["giant baboon"]}}
#  ]}
# ///
