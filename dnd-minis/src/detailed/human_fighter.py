"""Human Fighter (#20), Medium, 25 mm base: a sword-and-board fighter in an alert guard, turned a little
behind a round shield held forward on the left forearm, the arming sword raised upright beside the right
shoulder, the weight sunk on the back (right) foot, the left foot forward.

Head: a nasal helm (a rounded, slightly peaked skull raised in four riveted strips, a riveted brow band,
a broad nasal bar down over the nose) worn over a mail coif that frames the whole face (cheeks, mouth and
chin bare) and spreads over the shoulders as a short mail cape. Face: a set, alert face (a furrowed brow,
narrowed eyes, a straight nose behind the nasal, a firm mouth, a square jaw). Body: a mail hauberk (ring
relief on the coif, the sleeves and the skirt) under a sleeveless surcoat (its edges stand proud of the
mail; a raised chevron on the chest; the skirt split at the front over the mail and hemmed to the knee);
plate pauldrons of a dome and three lames, each with a rolled, bevelled edge; gauntlets with flared cuffs
and lames over the back of the hand; a sword belt with a buckle, a pouch on the right hip and the empty
scabbard (locket and chape) hanging on the left; poleyns over padded hose, high boots with turned cuffs.
Cloak: hanging behind from both shoulders, tubular folds, a heavy hem, a round clasp on each shoulder.
Sword: an arming sword with a bevelled blade and fuller, a cross-guard, a wrapped grip and a wheel pommel.
Shield: a planked round shield, an iron rim with nails, two notches hacked in the rim, a domed boss on a
riveted flange, enarmes round the forearm behind it. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips; ears
under the coif) given a stern, square-jawed set: a heavy brow drawn down and in, frown lines, lean cheek
planes, squared jaw angles, a square cleft chin and pressed mouth corners, in place of the jowly blob face.
The coif's mail is laid in rows of latitude round the head (`sphere_mail`), so the rings keep an even
pitch over the crown and out across the mail cape instead of smearing into noise. A padded gambeson fills
the chest into one barrel under the mail, and the surcoat carries a plain raised cross instead of a
chevron. Pauldrons: a flatter cap cut square at its lower edge (a rolled rim over the outside of the arm)
and four lames that cover only the top and outside of the arm, each flaring to a proud lower edge that
overlaps the next, riveted at both ends, in place of the dome and stacked full rings. Cloak: the top no
longer ends in a flat rim with a gap round the neck; a yoke drapes over the shoulders and slopes up to the
coif, closed by a rolled collar that thins out under the pauldrons, with folds fanning from the collar.
An arrow is caught in the shield (splintered entry, nock and vanes), and a spent arrow lies snapped in
two on the flagstones. FDM leaves off the frown lines, mouth corners and chin cleft, the cap rim, the
collar folds and the arrow's splintered break, thickens the arrow shafts (1.1 mm) and vanes, and gives
the shield arrow two vanes.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.arms import Plate, longsword
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed.human import (Diff, Inter, Plane, Skirt, Union, add_strap, arm_ops, boot_ops, fist_ops, head_ops,
                            leg_ops, solve_pose, surface_ring, torso_ops)
from detailed.tailor import band_panel, mail_texture, shell_panel, surface_path
from detailed.bandit_kit import head_ops as natural_head_ops

META = {"name": "Human Fighter", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 128, 122)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "fighter",
        "weapons": ["arming sword"], "gear": ["round shield", "pouch", "arrows"], "armor": "mixed", "features": ["helm",
        "cloak", "boots", "mail coif", "pauldrons"], "pose": "guard stance"}
INFO = {}
CROWN = 31.0
SWORD_UP = (0.1, 0.32, 1.0)
BLADE = 10.6
GRIP = 2.0


def pose(H):
    s = 1.04
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (-0.55, 0.75, 0.0), "pelvis_rot": (-2, -3, -16), "chest_rot": (6, 0, -6),
         "head_rot": (-2, 2, 20),
         "ankle": {1: (2.1, -2.3, za), -1: (-2.5, 2.7, za)},
         "toe": {1: (0.15, -1.0, 0), -1: (-0.75, -0.65, 0)},
         "knee_pole": {1: (0.25, -1.0, 0.0), -1: (-0.6, -0.8, 0.0)},
         "hand": {1: (2.4, -5.3, H + 15.2), -1: (-3.9, -3.3, H + 17.2)},
         "elbow_pole": {1: (1.0, 0.1, -0.7), -1: (-1.0, 0.5, -0.6)}}
    J0 = solve_pose(p)
    p["pelvis"] = (-0.55, 0.75, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ head
def face_ops(J, P):
    """Stern, square-jawed set over the naturalistic head: a brow drawn down and in, vertical frown lines,
    a firm mouth with pressed corners, squared jaw angles and a cleft chin. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", E((0, -1.98, 0.5), (1.15, 0.3, 0.2)), 0.15)]  # heavy, lowered brow ridge
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.55, -2.06, 0.43), (0.42, 0.14, 0.1)), 0.06))  # brows drawn in and down
        ops.append(("add", E((sx * 1.12, -0.7, -1.82), (0.4, 0.55, 0.42)), 0.25))  # squared jaw angle
        ops.append(("add", E((sx * 0.92, -1.62, -0.72), (0.32, 0.3, 0.26)), 0.25))  # lean cheek plane
        if not config.FDM:
            ops.append(("sub", Cone(P((sx * 0.1, -2.3, 0.62)), P((sx * 0.16, -2.27, 0.34)), 0.045 * s), 0.02))  # frown line
            ops.append(("sub", Sphere(P((sx * 0.52, -2.25, -1.47)), 0.06 * s), 0.03))  # pressed mouth corner
    ops.append(("add", E((0, -1.9, -1.98), (0.62, 0.4, 0.4)), 0.25))  # square chin
    if not config.FDM:
        ops.append(("sub", Cone(P((0, -2.3, -1.85)), P((0, -2.28, -2.15)), rf(0.05 * s)), 0.03))  # cleft chin
    return ops


def coif_prims(J, P):
    """Mail coif: a hood round the head and neck with an oval face opening, flaring into a short cape
    over the shoulders. Returns (coif prim, face-opening prim)."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    sJ = J["s"]
    Rc = J["Rc"]
    hood = Union([E((0, 0.3, 0.05), (2.32, 2.5, 2.55)),
                  E((0, 0.25, -1.9), (2.05, 2.15, 1.8)),  # round the jaw and throat
                  Cone(J["neck"] + Rc @ np.array([0, 0.1, 0.9]) * sJ, J["neck"] - Rc @ np.array([0, -0.25, 1.15]) * sJ, 1.9 * sJ, 3.0 * sJ),
                  Ellipsoid(J["neck"] - Rc @ np.array([0, -0.3, 1.25]) * sJ, np.array([3.55, 2.45, 0.75]) * sJ, Rc)],  # cape
                 k=0.7 * s)
    opening = E((0, -2.15, -0.75), (1.2, 1.3, 1.6))
    return Diff(hood, opening, 0.12 * s), opening


def helm_ops(J, P):
    """Nasal helm: peaked skull in riveted strips, brow band, nasal. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up = R @ np.array([0, 0, 1.0])
    skull = Union([E((0, 0.25, 0.55), (2.5, 2.7, 2.45)),
                   Cone(P((0, 0.25, 1.6)), P((0, 0.35, 3.35)), 1.85 * s, 0.35 * s)], k=1.0 * s)  # gentle peak
    cut = Plane(P((0, 0, 0.5)), R @ -_n(np.array([0, 0.15, 1.0])))
    ops = [("add", Inter(skull, cut, config.fdm_pick(0.06, 0.25) * s), 0.08)]
    band = [P((2.55 * math.sin(a), 0.25 - 2.75 * math.cos(a), 0.5 + 0.15 * (2.75 * math.cos(a) - 0.25) / 2.75 * 0.0))
            for a in np.linspace(-math.pi, math.pi, 33)]
    band = [p + R @ np.array([0, 0, 0.12]) * s for p in band]
    ops += [("add", Cone(a, b, rf(0.32 * s)), 0.08) for a, b in zip(band[:-1], band[1:])]
    for i in range(0, 32, 4):
        q = band[i]
        ops.append(("add", Sphere(q + _n(q - P((0, 0.25, 0.62))) * 0.3 * s, rf(0.22 * s)), 0.04))
    # four raised strips from the band to the peak, riveted
    for a in (0.0, math.pi / 2, math.pi, -math.pi / 2):
        pts = []
        for t in np.linspace(0.0, 1.0, 8):
            el = t * 1.45
            r = math.cos(el)
            pts.append(P((2.62 * r * math.sin(a), 0.25 - 2.82 * r * math.cos(a), 0.62 + 2.6 * math.sin(el) + 0.25 * t * t)))
        ops += [("add", Cone(a_, b_, rf(0.3 * s), rf(0.26 * s)), 0.1) for a_, b_ in zip(pts[:-1], pts[1:])]
        for i in (1, 3, 5):
            ops.append(("add", Sphere(pts[i] + _n(pts[i] - P((0, 0.25, 0.6))) * 0.22 * s, rf(0.2 * s)), 0.04))
    # nasal: a bar from the band down over the nose bridge, flaring a little at the end
    fwd = R @ np.array([0, -1.0, 0])
    side = R @ np.array([1.0, 0, 0])
    n0 = P((0, -2.6, 0.62))
    n1 = P((0, -2.95, -0.55))
    v = _n(n0 - n1)
    nn = _n(np.cross(side, v))
    poly = [(-0.32 * s, 0.0), (0.32 * s, 0.0), (0.38 * s, -float(np.linalg.norm(n0 - n1))), (-0.38 * s, -float(np.linalg.norm(n0 - n1)))]
    ops.append(("add", Plate(n0, side, v, poly, config.fdm_pick(0.6, 1.05), rr=0.15), 0.1))
    ops.append(("add", Sphere(n0 - v * 0.35 * s + nn * 0.1, rf(0.2 * s)), 0.04))
    return ops


def sphere_mail(f, where, c, R, pitch, amp, band=0.3):
    """Mail rings laid out in rows of latitude round the centre c (frame R, column 2 = up): rows follow the
    meridian arc, so the coif keeps an even ring pitch over the crown, round the face and out across the
    mail cape, where rings laid round a vertical axis smeared into noise on the near-flat cape."""
    idx = np.nonzero(np.abs(f.d) < band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = where(P)
    idx = tuple(i[keep] for i in idx)
    P = P[keep]
    if len(P) == 0:
        return 0
    q = (P - np.asarray(c, float)) @ R
    r = np.linalg.norm(q, axis=1)
    rh = np.hypot(q[:, 0], q[:, 1])
    phi = np.arctan2(q[:, 2], rh)
    th = np.arctan2(q[:, 0], q[:, 1])  # seam at the front (face opening), where there is no mail
    rowh = 0.82 * pitch
    v = (math.pi / 2 - phi) * np.maximum(r, 1.0)  # arc length down from the crown
    row = np.floor(v / rowh)
    circ = np.maximum(rh, 0.6)
    du = (th * circ / pitch + 0.5 * (row % 2)) % 1.0 - 0.5
    dv = (v / rowh) % 1.0 - 0.5
    rho = np.sqrt((du * pitch) ** 2 + (dv * rowh) ** 2)
    bump = np.exp(-((rho - 0.3 * pitch) / (0.13 * pitch)) ** 2)
    f.d[idx] = (f.d[idx] - amp * bump + 0.5 * amp).astype(np.float32)
    return len(P)


# ------------------------------------------------------------------ shield
def shield(f, c, nrm, up_hint, seed):
    """Planked round shield: iron rim with nails, two notches, domed boss on a riveted flange.
    Returns (frame, radius, thickness)."""
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)
    a_, b_ = M[:, 0], M[:, 1]
    Rs, t = 4.7, config.fdm_pick(0.85, 1.2)
    rf = config.r_feature
    f.add(Disc(c, nrm, Rs, t, rr=0.2), k=0.0)
    front = c + nrm * t / 2
    W = lambda x, y, z=0.0: front + a_ * x + b_ * y + nrm * z
    rng = np.random.default_rng(seed)
    if not config.FDM:
        for x in np.arange(-3.6, 3.7, 0.9):  # plank seams, with a little grain between them
            hl = math.sqrt(max(Rs * Rs - x * x, 0.0)) - 0.35
            f.sub(Cone(W(x, -hl, 0.03), W(x, hl, 0.03), 0.07), k=0.03)
            for j in range(2):
                xx = x + 0.3 + 0.3 * j
                hg = math.sqrt(max(Rs * Rs - xx * xx, 0.0)) - 0.6
                y0 = rng.uniform(-hg, 0)
                f.sub(Cone(W(xx, y0, 0.02), W(xx, y0 + rng.uniform(1.0, 2.2), 0.02), 0.04), k=0.02)
    ring = [c + a_ * Rs * math.cos(a) + b_ * Rs * math.sin(a) for a in np.radians(np.arange(0, 361, 8))]
    tube(f, ring, max(t * 0.62, rf(0.4)), k=0.05)  # iron rim, clenched round the edge
    for a in np.radians(np.arange(5, 360, 24)):
        f.add(Sphere(W((Rs - 0.45) * math.cos(a), (Rs - 0.45) * math.sin(a), 0.05), rf(0.19)), k=0.03)
    # boss: a flange ring with rivets and a dome
    f.add(Disc(W(0, 0, 0.05), nrm, 1.75, config.fdm_pick(0.3, 0.6), rr=0.1), k=0.04)
    for a in np.radians((45, 135, 225, 315)):
        f.add(Sphere(W(1.4 * math.cos(a), 1.4 * math.sin(a), 0.2), rf(0.2)), k=0.03)
    f.add(Inter(Sphere(W(0, 0, -0.55), 1.55), Plane(W(0, 0, 0.1), -nrm), 0.05), k=0.08)
    f.add(Torus(W(0, 0, 0.12), nrm, 1.38, rf(0.14)), k=0.04)
    # notches hacked into the rim
    for a in (math.radians(62), math.radians(200)):
        p0 = c + (a_ * math.cos(a) + b_ * math.sin(a)) * (Rs + 0.15)
        f.sub(Box(p0, (0.3, 0.42, t), 0.05, np.stack([_n(np.cross(nrm, a_ * math.cos(a) + b_ * math.sin(a))), a_ * math.cos(a) + b_ * math.sin(a), nrm], 1)), k=0.03)
    return M, Rs, t


# ------------------------------------------------------------------ model
def build(seed=20):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.125)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    Pp = lambda q: pel + Rp @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops, det = [], []
    ops += torso_ops(J, chest_mul=1.1)
    # padded gambeson under the mail: one barrel chest, the valley between the pectorals filled
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ (np.array([0, -1.45, 0.45]) * s), np.array([2.1, 1.12, 1.5]) * s, Rc), 0.9))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.14)
        ops += leg_ops(J, sx, trouser=1.06)
        b, d = boot_ops(J, sx, cuff=True, top=0.5, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=False, hair=None, jaw=1.1, age=0.4)
    face = face_ops(J, P)
    coif, opening = coif_prims(J, P)
    helm = helm_ops(J, P)
    zt = pel[2] + 1.0 * s
    hauberk = Dress((pel[0], pel[1] + 0.05, 0), 3.2 * s, 2.55 * s, zt, J[("knee", 1)][2] + 2.0, flare=0.26,
                    folds=(0.12, 12), hem_amp=0.12, bead=config.fdm_pick(0.3, 0.55), seed=seed)
    z_sh = J["chest"][2] + 2.6 * s
    cloak = Skirt((pel[0] - 0.2, pel[1] + 1.2, 0), 4.0 * s, 2.9 * s, z_sh - 1.0, g + 1.9, config.fdm_pick(0.95, 1.5),
                  flare=0.1, open0=1.35, open1=1.5, folds=(0.3, 15), hem_amp=0.35, vent=0.0, yaw=-12)
    # hands
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    sax_up = _n(SWORD_UP)
    fb_r, fd_r = fist_ops(rh, sax_up, (-0.75, 0.0, -0.3), s=s * 1.05, rh=config.r_haft(0.45))
    sh_n = _n((0.35, -1.0, 0.08))
    fb_l, fd_l = fist_ops(lh, (0.05, 0.1, 1.0), _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0, s=s * 1.05, rh=0.4)
    allops = ops + det + hb + hd + face + helm + [("add", coif, 0), ("add", hauberk, 0), ("add", cloak, 0)] + fb_r + fb_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], rh[2] + BLADE + 4.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    pitch, amp = config.fdm_pick(0.82, 1.3), config.fdm_pick(0.075, 0.11)
    # ---- mail sleeves (upper arm below the pauldron, forearm above the gauntlet cuff)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        for a, b in ((sh, el), (el, wr)):
            ax = _n(b - a)

            def where(X, a=a, b=b, ax=ax):
                q = X - a
                tt = (q @ ax) / float(np.linalg.norm(b - a))
                perp = np.linalg.norm(q - np.outer(q @ ax, ax), axis=1)
                return (tt > (0.5 if a is sh else 0.05)) & (tt < 1.1) & (perp < 1.6 * s)
            mail_texture(f, where, a, ax, -up_c if sx < 0 else up_c, pitch, amp)
    # ---- hauberk skirt with mail, then the surcoat skirt split at the front over it
    f.apply(hauberk, "add", 0.3)
    mail_texture(f, lambda X: (X[:, 2] < zt - 0.2) & (X[:, 2] > hauberk.zb - 0.6) & (np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1]) < 5.2),
                 (pel[0], pel[1], 0), (0, 0, 1.0), (0, 1.0, 0), pitch, amp)
    sc_skirt = Skirt((pel[0], pel[1] + 0.05, 0), 3.35 * s, 2.7 * s, zt + 1.2, J[("knee", 1)][2] + 0.4,
                     config.fdm_pick(0.7, 1.2), flare=0.3, open0=0.12, open1=0.42, folds=(0.18, 11), hem_amp=0.2,
                     vent=0.25, yaw=-14)
    f.apply(sc_skirt, "add", 0.2)
    # ---- surcoat body: grown over the torso, sleeveless (feathered armholes), a raised chevron
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]
    neck_c = J["neck"]

    def sc_region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = (zt + 0.4) - Z
        return np.maximum(d, 1.35 * s - np.sqrt((X - neck_c[0]) ** 2 + (Y - neck_c[1]) ** 2))

    def taper(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        w = np.ones(X.shape)
        for c, e in arms:
            ab = e - c
            tt = np.clip(((X - c[0]) * ab[0] + (Y - c[1]) * ab[1] + (Z - c[2]) * ab[2]) / float(ab @ ab), -0.3, 1.0)
            dd = np.sqrt((X - c[0] - ab[0] * tt) ** 2 + (Y - c[1] - ab[1] * tt) ** 2 + (Z - c[2] - ab[2] * tt) ** 2)
            w = np.minimum(w, np.clip((dd - 1.85 * s) / 0.8, 0.0, 1.0))
        return w
    slo = np.array([pel[0] - 7.0, pel[1] - 7.0, zt - 0.5])
    shi = np.array([pel[0] + 7.0, pel[1] + 7.0, J["neck"][2] + 1.0])
    shell_panel(f, config.fdm_pick(0.45, 0.6), sc_region, slo, shi, k=0.06, taper=taper)
    cloth_noise(f, J, seed, amp=0.03, cell=1.3, keep_clear=[(J["head"], 3.4 * hs), (rh, 2.0), (lh, 2.0)])
    # chevron on the chest: a raised band in the chest frame
    cc = Pc((0, 0, -0.6))
    ux, uz = Rc @ np.array([1.0, 0, 0]), up_c

    def chev(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        q = np.stack([X - cc[0], Y - cc[1], Z - cc[2]], -1)
        x = q @ ux
        z = q @ uz
        dist = np.minimum(np.abs(x) - 0.42, np.abs(z - 0.75) - 0.4)  # a plain cross
        dist = np.maximum(dist, z - 2.6)
        front = -(q @ fwd_c)
        return np.maximum(np.maximum(np.maximum(dist, np.abs(x) - 2.3), front), -2.9 - z)
    shell_panel(f, config.fdm_pick(0.18, 0.45), chev, cc - 5.0, cc + 5.0, k=0.03)
    # ---- belt, buckle, pouch, scabbard
    wc = np.array([pel[0], pel[1], pel[2] + 1.55 * s])
    belt = surface_ring(f, wc, Rp @ np.array([0, 0.12, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=44, out=0.1, t_max=7.0)
    add_strap(f, belt, wc, config.fdm_min(0.72 * s, 1.3), config.fdm_min(0.42, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.22, (0.6, 0.55, config.fdm_min(0.2, 0.5)), 0.12, Mb), k=0.05)
        f.sub(Box(front + nq * 0.44, (0.36, 0.3, 0.2), 0.06, Mb), k=0.03)
        rside = max(belt, key=lambda q: q @ _n(Rp @ np.array([-1.0, 0.5, 0])))  # pouch on the right hip
        nq = grad(f, rside)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mp = np.stack([uu, np.cross(nq, uu), nq], 1)
        pc = rside + nq * 0.65 - np.array([0, 0, 0.9])
        f.add(Box(pc, (0.85, 0.95, 0.5), 0.35, Mp), k=0.12)
        f.add(Box(pc + nq * 0.42 + np.array([0, 0, 0.45]), (0.88, 0.55, config.fdm_min(0.14, 0.5)), 0.18, Mp), k=0.05)  # flap
        f.add(Sphere(pc + nq * 0.62 + np.array([0, 0, 0.05]), rf(0.2)), k=0.03)
        lside = max(belt, key=lambda q: q @ _n(Rp @ np.array([1.0, 0.1, 0])))  # scabbard on the left hip
        nq = grad(f, lside)
        dd = _n(Rp @ np.array([0.15, 0.55, -1.0]))
        top = lside + nq * 0.65
        bot = top + dd * 9.0
        if bot[2] < H + 2.0:
            bot = top + dd * ((top[2] - H - 2.0) / -dd[2])
        tube(f, [top, lerp(top, bot, 0.5), bot], [0.62, 0.56, 0.48], k=0.06)
        f.add(Cone(top - dd * 0.15, top + dd * 0.85, 0.72, 0.68), k=0.04)  # locket
        f.add(Cone(bot - dd * 0.9, bot + dd * 0.1, 0.56, 0.4), k=0.04)  # chape
        f.add(Sphere(bot + dd * 0.15, 0.42), k=0.04)
        tube(f, [lside + nq * 0.2, top + dd * 0.4], rf(0.28), k=0.06)  # hanger
    # ---- cloak behind, from the shoulders; clasps on both shoulders
    f.apply(cloak, "add", 0.3)
    # the cloak's top drapes over the shoulders and closes round the back of the neck: a sloping yoke from
    # the skirt's top edge up to the coif (the skirt alone ended in a flat rim with a gap round the neck),
    # a soft rolled collar at the neck, and folds fanning down from the collar over the shoulder blades
    yc = np.array([pel[0] - 0.2, pel[1] + 1.2, z_sh - 1.0])
    nk = J["neck"]
    yoke = Union([Ellipsoid(yc, np.array([4.0 * s + 0.8, 2.9 * s + 0.8, 1.9 * s]), _basis((0, 0, 1.0), (0, -1.0, 0))),
                  Ellipsoid(nk - up_c * 0.9 * s - fwd_c * 0.25 * s, np.array([3.3, 2.75, 2.2]) * s, Rc)], k=1.2 * s)  # slope up to the neck
    behind = Plane(nk + fwd_c * 0.35 * s, fwd_c)
    f.add(Inter(Inter(yoke, behind, 0.4), Plane(np.array([0, 0, z_sh - 1.3]), (0, 0, -1.0)), 0.3), k=1.1)
    col = []
    for a in np.linspace(-1.5, 1.5, 13):
        d = _n(np.cos(a) * -fwd_c + np.sin(a) * (Rc @ np.array([1.0, 0, 0])))
        q = f.surface_point(nk + up_c * (0.35 * s - 0.3 * abs(a)), d, t_max=6.0)
        if q is not None:
            col.append(q)
    cr = config.fdm_pick(0.48, 0.6) * s
    for i, (a_, b_) in enumerate(zip(col[:-1], col[1:])):
        if np.linalg.norm(b_ - a_) < 2.0:  # the collar thins out where it tucks under the pauldrons
            ra = cr * min(1.0, 0.45 + 0.55 * min(i, len(col) - 1 - i) / 2.0)
            rb = cr * min(1.0, 0.45 + 0.55 * min(i + 1, len(col) - 2 - i) / 2.0)
            f.add(Cone(a_, b_, ra, rb), k=0.3)
    if not config.FDM:
        for a in np.linspace(-1.5, 1.5, 7):  # folds fanning from the collar down over the yoke
            d = _n(np.cos(a) * -fwd_c + np.sin(a) * (Rc @ np.array([1.0, 0, 0])))
            pts = [f.surface_point(nk - up_c * (0.6 + 0.8 * j) * s + d * (0.4 * j) * s, d - up_c * 0.2, t_max=7.0) for j in range(4)]
            pts = [q for q in pts if q is not None]
            if len(pts) > 2:
                tube(f, pts, [0.12, 0.2, 0.24, 0.24][:len(pts)], k=0.15, op="sub")
    hem = []
    for a in np.radians(np.arange(-180, 181, 10)):
        if abs(a - math.radians(-12)) < cloak.o1 + 0.03 and abs(a) < math.pi - 0.2:
            continue
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(np.array([pel[0] - 0.2, pel[1] + 1.1, cloak.zb + 0.35 + 0.3 * math.sin(round(13 / 2) * (a - math.radians(-12)) + 1.3)]), d, t_max=10.0)
        if q is not None:
            hem.append(q)
    for a_, b_ in zip(hem[:-1], hem[1:]):
        if np.linalg.norm(b_ - a_) < 2.5:
            f.add(Cone(a_, b_, config.fdm_pick(0.55, 0.8)), k=0.25)
    # ---- pauldrons: a domed cap and four lames, each plate covering the top and the outside of the arm,
    # each lame flaring a little to a proud lower edge that overlaps the next one down (no full rings)
    pt = config.fdm_pick(0.02, 0.06)  # near-hard unions keep the plate steps crisp
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.45]))
        outp = _n(out - ax * (out @ ax))
        dc = sh + out * 0.3 * s + up_c * 0.25
        cap = Ellipsoid(dc, np.array([2.1, 2.15, 1.12]) * s, _basis(out, fwd_c))
        f.add(Inter(cap, Plane(sh + ax * 1.05 * s, ax), 0.05), k=0.12)  # cap, its lower edge cut square
        if not config.FDM:
            # rolled edge along the cap's lower rim, over the outside of the arm only
            rim = []
            for a_ in np.linspace(-1.35, 1.35, 11):
                d = _n(outp * math.cos(a_) + np.cross(ax, outp) * math.sin(a_))
                q = f.surface_point(sh + ax * 0.92 * s, d, t_max=4.0)
                if q is not None:
                    rim.append(q)
            rim = [q for q in rim if abs((q - sh) @ ax - 0.92 * s) < 0.5]
            for q0, q1 in zip(rim[:-1], rim[1:]):
                if np.linalg.norm(q1 - q0) < 1.2:
                    f.add(Cone(q0, q1, 0.13), k=0.04)
        for k_ in range(4):
            t0 = (0.95 + 0.56 * k_) * s
            c0, c1 = sh + ax * t0 + outp * 0.12, sh + ax * (t0 + 0.72 * s) + outp * 0.12
            r0, r1 = (1.5 - 0.09 * k_) * s, (1.7 - 0.09 * k_) * s
            lame = Inter(Cone(c0, c1, r0, r1), Plane(sh - outp * 0.55 * s, -outp), 0.04)
            f.add(lame, k=pt)
            for a_ in (-1.15, 1.15):  # rivets near the front and back ends of each lame
                d = _n(outp * math.cos(a_) + np.cross(ax, outp) * math.sin(a_))
                q = f.surface_point(lerp(c0, c1, 0.5), d, t_max=3.0)
                if q is not None:
                    f.add(Sphere(q, rf(0.12)), k=0.02)
        # poleyn on the knee
        kn = J[("knee", sx)]
        kfw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        f.add(Ellipsoid(kn + kfw * 0.62 * s, np.array([1.15, 0.65, 1.15]) * s, _basis(kfw, (0, 0, 1.0))[:, [0, 2, 1]]), k=0.15)
        f.add(Torus(kn + kfw * 0.75 * s, kfw, 0.95 * s, rf(0.16)), k=0.04)
        side_k = np.cross(kfw, (0, 0, 1.0))
        f.add(Ellipsoid(kn + kfw * 0.2 * s - side_k * sx * 0.85 * s, np.array([0.45, 0.8, 0.8]) * s), k=0.2)  # side wing
    # ---- gauntlets: flared cuffs
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        f.add(Cone(wr - axf * 1.15, wr + axf * 0.2, 1.22 * s, 0.82 * s), k=0.08)
        f.add(Torus(wr - axf * 1.1, axf, 1.18 * s, rf(0.16)), k=0.03)
    # ---- coif with mail, then the head, face and helm
    f.apply(coif, "add", 0.2)
    Ch = J["head"]

    def coif_zone(X):
        ql = (X - Ch) @ Rh / hs
        near = np.linalg.norm(X - J["neck"], axis=1) < 6.5
        face_hole = ((ql[:, 0] / 1.45) ** 2 + ((ql[:, 1] + 2.15) / 1.6) ** 2 + ((ql[:, 2] + 0.75) / 1.85) ** 2) < 1.0
        on_coif = coif(X[:, 0], X[:, 1], X[:, 2]) < 0.15
        return near & on_coif & ~face_hole & (ql[:, 2] < 0.6)
    sphere_mail(f, coif_zone, Ch + Rh @ np.array([0, 0.2, -0.3]) * hs, Rh, pitch * 1.08, amp * 1.15)
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    for op, q, k in helm:
        f.apply(q, op, k)
    # ---- sword, raised upright beside the right shoulder
    tip = rh + sax_up * (BLADE + 0.9 + GRIP / 2)
    g_, gc, pc = longsword(f, tip, -sax_up, (0.3, -1.0, 0.0), blade=BLADE, grip=GRIP)
    INFO["sword_tip"] = float(tip[2] - H)
    for op, q, k in fb_r + fd_r:
        f.apply(q, op, k)
    # ---- shield on the left forearm, enarmes round the forearm
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    fa = lerp(el, wr, 0.6)
    sc_c = fa + sh_n * (1.05 * s + config.fdm_pick(0.85, 1.2) / 2 + 0.25)
    Ms, Rs_, ts_ = shield(f, sc_c, sh_n, (0, 0, 1.0), seed + 5)
    # an arrow caught in the shield: the head buried in the planks, the shaft standing out at a slant,
    # a nock and three vanes at its end (FDM: a thicker shaft, two thick vanes)
    a_s, b_s = Ms[:, 0], Ms[:, 1]
    entry = sc_c + sh_n * ts_ / 2 + a_s * 2.3 - b_s * 1.6
    adir = _n(sh_n * 1.0 - a_s * 0.25 + b_s * 0.35)
    tail = entry + adir * 4.0
    shr = config.fdm_pick(0.34, 0.55)
    f.add(Cone(entry - adir * 0.3, tail, shr, shr), k=0.1)
    f.add(Cone(entry - adir * 0.05, entry + adir * 0.35, shr * 1.7, shr), k=0.12)  # splintered planks round the shaft
    f.add(Sphere(tail + adir * 0.1, shr * 1.15), k=0.05)  # nock
    vt = config.fdm_pick(0.32, 0.6)
    for j, ang in enumerate((0.0, 2.09, 4.19)[:config.fdm_pick(3, 2)]):
        side = _n(np.cross(adir, a_s)) * math.cos(ang) + a_s * math.sin(ang)
        side = _n(side - adir * (side @ adir))
        vb = np.stack([np.cross(adir, side), adir, side], 1)
        f.add(Box(tail - adir * 1.0 + side * (shr + 0.3), (vt / 2, 0.85, 0.42), 0.12, vb), k=0.06)
    axf = _n(wr - el)
    for t_ in (0.3, 0.85):
        q = lerp(el, wr, t_)
        f.add(Torus(q, axf, 1.05 * s, rf(0.3)), k=0.06)
    for op, q, k in fb_l + fd_l:
        f.apply(q, op, k)
    # gauntlet lames over the backs of the hands
    for hand, bk in ((rh, (-0.75, 0.0, -0.3)), (lh, _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0)):
        bkn = _n(np.asarray(bk, float))
        for j in range(3):
            q = f.surface_point(hand - bkn * 0.3 + np.array([0, 0, 0.0]), bkn, t_max=3.0)
            if q is None:
                continue
            ax2 = _n(J[("wrist", 1 if hand is lh else -1)] - hand)
            f.add(Ellipsoid(q + ax2 * (0.35 + 0.42 * j) * s + bkn * 0.05, np.array([0.75, 0.24, 0.3]) * s, _basis(bkn, ax2)[:, [0, 2, 1]]), k=0.06)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body + base_props(H)


def base_props(H):
    """A spent arrow snapped in two on the flagstones in front of the right foot (resting in the
    joints, sunk 0.25 mm into the base so it fuses with it)."""
    f = Field(np.array([-11.0, -11.0, H - 1.0]), np.array([0.0, 0.0, H + 2.0]), config.vox(0.1))
    r = config.fdm_pick(0.36, 0.55)
    z = H + r - 0.25
    a0, a1 = np.array([-8.6, -3.0, z]), np.array([-5.6, -5.8, z])  # front half with the head
    f.add(Cone(a0, a1, r, r), k=0.0)
    d = _n(a1 - a0)
    sd = np.array([-d[1], d[0], 0.0])
    head = [a1 + sd * 0.55 - d * 0.1, a1 + d * 1.4, a1 - sd * 0.55 - d * 0.1]
    for p_, q_ in ((head[0], head[1]), (head[2], head[1]), (head[0], head[2])):
        f.add(Cone(p_, q_, config.fdm_pick(0.22, 0.4)), k=0.15)  # leaf-shaped iron head
    if not config.FDM:
        f.sub(Cone(a0 - d * 0.4, a0 + d * 0.25 + sd * 0.15, 0.2), k=0.05)  # splintered break
    b0, b1 = np.array([-4.3, -7.6, z]), np.array([-7.0, -8.6, z])  # rear half with the fletching
    f.add(Cone(b0, b1, r, r), k=0.0)
    e = _n(b1 - b0)
    se = np.array([-e[1], e[0], 0.0])
    vt = config.fdm_pick(0.35, 0.6)
    f.add(Box((b1 + b0) / 2 + e * 0.6 + np.array([0, 0, r + 0.1]), (0.42, 0.9, vt / 2), 0.12,
              np.stack([se, e, np.array([0, 0, 1.0])], 1)), k=0.08)  # vane lying flat on top
    for sv in (-1, 1):
        f.add(Box((b1 + b0) / 2 + e * 0.6 + se * sv * (r + 0.2), (vt / 2, 0.9, 0.42), 0.12,
                  np.stack([se, e, np.array([0, 0, 1.0])], 1)), k=0.08)
    return f.to_manifold()


def measure_height(m):
    """Crown of the skull above the base top (the helm and the sword rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/human_fighter.py",
#  "items": [
#   {"id": "detail:human_fighter", "name": "Human Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/human_fighter.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cloak", "helm", "mail coif", "pauldrons"],
#     "gear": ["arrows", "pouch", "round shield"],
#     "pose": ["guard stance"],
#     "race": ["human"],
#     "role": ["fighter"],
#     "weapons": ["arming sword"]}}
#  ]}
# ///
