"""Village Priestess (#43), Medium, 25 mm base: a priestess standing still with her weight on her left leg,
head bowed a little over an open holy book that she holds out in both hands at the height of her waist.

Head: a calm, gentle face (soft jaw, full lips, closed-mouth half smile, lowered lids) framed by a
wimple: a linen shell round the head, chin and throat with an oval opening for the face, a rolled hem
round the opening and soft folds where it gathers under the chin; a band across the brow; a veil
falling from the crown down the back to the shoulder blades with folds and a curved hem. Vestments: an
ankle-length under-robe with tubular folds and a rolled hem over pointed shoes; a calf-length over-robe
with wide bell sleeves (hollow turned cuffs) whose hem carries an embroidered band (two raised cords
with a running zigzag and a row of small lozenges between them); a knotted cord girdle with tasselled
ends; a stole over the shoulders and down the front to below the knees, each end with an embroidered
cross and a fringe. Holy symbol: a sun disc (a raised boss, twelve rays) on a cord at the breastbone.
Book: an open book (two boards, page blocks bowed up toward the gutter, page-edge lines on the
fore-edges, lines of text on both pages, a ribbon), her hands under its lower corners and her thumbs on
the pages. Flagstone base (temple floor).

Realism pass: a naturalistic young face (open eyes under softly lowered lids, a straight nose with
nostril wings, a philtrum, separate full lips with a closed half smile, a defined small chin) in
place of the earlier mask-like one, with only light cheek fullness so the shadow under the chin no
longer reads as a beard; slimmer, sloping shoulders, and bell sleeves cut closer to the arm above the
elbow so the arms read as cloth over slender limbs; the veil gains a weighted, beaded hem and two
deeper folds down the back; the under-robe pools at the hem behind her. Base: an iron pricket
candlestick with a dripping candle and a small offering bowl on the flagstones. FDM keeps the earlier
head (its lids and lip cuts fall below 1 mm) and drops the wax drips.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Local, Sphere
from detailed.arms import Plate
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin_boss import Disc
from detailed import bandit_kit as bk
from detailed.human import (Diff, Plane, Union, add_strap, arm_ops, head_ops, solve_pose, surface_ring, torso_ops)

META = {"name": "Village Priestess", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 124, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "priest",
        "weapons": [], "gear": ["holy book", "holy symbol", "cord girdle", "candlestick", "offering bowl"], "armor": "none",
        "features": ["wimple", "veil", "robe", "stole"], "pose": "standing"}
INFO = {}
CROWN = 30.2
OPEN_Y = -2.2  # local y of the wimple's face opening (head frame, before head scale)


def book_frame(J):
    """Open book centre and frame: columns = across the spread, up the page (away from her), normal."""
    s, Rc = J["s"], J["Rc"]
    c = J["chest"] + Rc @ (np.array([0.0, -5.4, -4.3]) * s)
    nrm = _n(Rc @ np.array([0, -0.55, 1.0]))  # tilted forward: she shows the open pages
    ux = _n(Rc @ np.array([1.0, 0, 0]))
    uy = np.cross(nrm, ux)
    return c, np.stack([ux, uy, nrm], 1)


def pose(H):
    s = 1.0
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.6, 0.0), "pelvis_rot": (0, 0, 5), "chest_rot": (3, 0, -5),
         "head_rot": (13, 0, 3), "head_scale": 1.12,
         "ankle": {1: (1.5, 0.4, za), -1: (-1.6, 0.0, za)},
         "toe": {1: (0.3, -1.0, 0), -1: (-0.3, -1.0, 0)},
         "hand": {1: (2.8, -4.0, H + 16.0), -1: (-2.8, -4.0, H + 16.0)},
         "elbow_pole": {1: (0.6, 0.6, -1.0), -1: (-0.6, 0.6, -1.0)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J0 = solve_pose(p)
    c, B = book_frame(J0)
    for sx in (-1, 1):
        p["hand"][sx] = tuple(c + B @ np.array([sx * 2.55, 1.1, -0.75]))
    return p, g


# ------------------------------------------------------------------ head
def natural_face_ops(J, P):
    """Over the naturalistic head: softly lowered upper lids, light cheek fullness, smile corners."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", E((0, -1.85, 0.32), (1.3, 0.4, 0.45)), 0.45)]  # smooth, feminine brow (no ridge)
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.62, -2.03, 0.12), (0.38, 0.17, 0.14)), 0.05))  # lowered upper lid
        ops.append(("add", Sphere(P((sx * 0.95, -1.62, -0.7)), 0.38 * s), 0.35))  # light cheek fullness
        ops.append(("sub", Sphere(P((sx * 0.55, -2.22, -1.38)), 0.07 * s), 0.03))  # smile corner
    return ops


def face_ops(J, P):
    """Gentle face: soft jaw, cheeks, full lips, a half smile, lowered lids. Returns ops."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", E((0, -1.85, 0.3), (1.4, 0.45, 0.55)), 0.5),  # smooth forehead over the brow ridge
           ("add", Cone(P((0, -2.18, 0.1)), P((0, -2.55, -0.68)), 0.2 * s, 0.27 * s), 0.18),  # straight nose
           ("add", E((0, -2.12, -1.48), (0.5, 0.24, 0.22)), 0.1)]  # full lips
    for sx in (-1, 1):
        ops.append(("add", Sphere(P((sx * 0.95, -1.75, -0.75)), 0.5 * s), 0.4))  # soft cheeks
        ops.append(("add", E((sx * 0.6, -2.02, 0.05), (0.36, 0.2, 0.22)), 0.06))  # lowered lids over the eyes
    pts = [P((x, -2.33 + 0.12 * x * x, -1.5 + 0.05 * x * x)) for x in np.linspace(-0.4, 0.4, 7)]
    ops += [("sub", Cone(a, b, 0.055 * s), 0.03) for a, b in zip(pts[:-1], pts[1:])]  # mouth line
    return ops


def wimple_parts(J):
    """Wimple shell round the head, chin and throat, opened for the face; the veil down the back."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    shell = Union([E((0, 0.3, 0.3), (2.3, 2.55, 2.55)),
                   E((0, -0.6, -2.0), (2.05, 1.95, 1.75)),  # under the chin
                   E((0, 0.2, -3.5), (2.6, 2.4, 1.3))], k=0.7 * s)  # onto the throat and shoulders
    n_cut = _n(R @ np.array([0, -1.0, 0.18]))
    o_cut = P((0, OPEN_Y, 0.0))
    cavity = E((0, -1.75, -0.45), (1.45, 1.0, 1.82))  # the face oval, closing snugly under the chin
    w = Diff(Diff(shell, Plane(o_cut, -n_cut), 0.1 * s), cavity, 0.25 * s)
    ops = [("add", w, 0.2)]
    det = []
    for sx in ():  # (no folds over the chin: they read as a beard)
        for j in range(3):
            det.append(("add", Cone(P((sx * (0.6 + 0.45 * j), -1.75 + 0.3 * j, -2.85)), P((sx * (0.9 + 0.6 * j), -0.9 + 0.35 * j, -4.0)),
                                    0.22 * s, 0.17 * s), 0.3))
    return ops, det, (o_cut, -n_cut)


def veil_ops(J):
    """Veil from the crown down the back to the shoulder blades: a soft slab with folds and a curved hem."""
    s, R, Rc = J["hs"], J["Rh"], J["Rc"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    top = P((0, 0.9, 1.8))
    ops = [("add", Ellipsoid(P((0, 0.5, 0.9)), np.array([2.5, 2.6, 2.1]) * s, R), 0.4)]  # over the crown
    hem_z = J["chest"][2] - 0.6 * s
    for x in np.linspace(-2.3, 2.3, 7):  # tubular folds
        a = top + R @ np.array([x * 0.55, 0.6, 0.0]) * s
        b = J["chest"] + Rc @ (np.array([x * 1.15, 2.6 - 0.12 * x * x, 0.0]) * s)
        b[2] = hem_z + 0.25 * x * x
        ops.append(("add", Cone(a, b, 0.75 * s, 0.6 * s), 0.6))
    return ops


def wimple_hem(f, J, plane):
    """Rolled hem round the wimple's face opening (formerly hooded_stranger.hood_hem, whose signature
    changed in that figure's realism pass): in the cut plane, find the band of hood material around the
    opening along rays from its centre and lay a tube over the middle of the band."""
    s, R = J["hs"], J["Rh"]
    o, n = plane
    u = R @ np.array([1.0, 0, 0])
    v = _n(np.cross(n, u))
    c = o + n * 0.06 + v * (-0.7 * s)
    ring = []
    for a in np.radians(np.linspace(0, 360, 41)[:-1]):
        d = u * math.sin(a) + v * math.cos(a)
        ts = np.arange(0.3, 6.0, f.h * 0.5)
        vals = f.sample(np.array([c + d * t for t in ts]))
        ins = np.nonzero(vals < 0)[0]
        if len(ins) == 0:
            continue
        t_in = ts[ins[0]]
        brk = np.nonzero(np.diff(ins) > 1)[0]
        t_out = ts[ins[brk[0]]] if len(brk) else ts[ins[-1]]
        t_out = min(t_out, t_in + 1.6)
        ring.append((c + d * (t_in + t_out) / 2 - n * 0.04, max(config.fdm_pick(0.34, 0.62), (t_out - t_in) / 2 + 0.1)))
    for (a, ra), (b, rb) in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(b - a) < 2.5:
            f.add(Cone(a, b, ra, rb), k=0.15)


# ------------------------------------------------------------------ book
def open_book(f, c, B):
    """Open book at c, frame B (across, up the page, normal)."""
    L = Local(c, B)
    bt = config.fdm_pick(0.65, 0.6)  # resin 0.65: the 0.45 mm board lip round the page block measured thin (#382)
    W, Hh = 3.1, 2.2  # each page's width, half height
    for sx in (-1, 1):
        a = math.radians(12)  # each half rises toward the gutter
        Ra = np.array([[math.cos(a), 0, -sx * math.sin(a)], [0, 1, 0], [sx * math.sin(a), 0, math.cos(a)]])
        f.add(L.box((sx * (W / 2 + 0.05), 0, -0.25), (W / 2 + 0.12, Hh + 0.12, bt / 2), 0.08, Ra), k=0.0)  # board
        f.add(L.box((sx * (W / 2), 0, 0.12), (W / 2 - 0.05, Hh - 0.02, 0.36), 0.12, Ra), k=0.05)  # page block
        # pages bowing up toward the gutter
        f.add(L.cone((sx * 0.55, -Hh + 0.1, 0.42), (sx * 0.55, Hh - 0.1, 0.42), 0.42), k=0.25)
        if not config.FDM:
            # page-edge lines on the fore-edge and the head and tail
            for z in (-0.02, 0.18, 0.36):
                f.sub(L.cone((sx * (W - 0.02), -Hh + 0.3, z), (sx * (W - 0.02), Hh - 0.3, z), 0.045, None), k=0.02)
            # text: rows of short dashes on each page
            nz = (B @ (Ra @ np.array([0, 0, 1.0])))
            for row in np.linspace(-1.6, 1.6, 9):
                x0 = 0.75
                while x0 < W - 0.45:
                    ln = 0.35 + 0.35 * ((int(row * 7 + x0 * 13)) % 3) / 2
                    x1 = min(x0 + ln, W - 0.4)
                    pa = L.p((sx * x0, row, 0.0))
                    pb = L.p((sx * x1, row, 0.0))
                    qa = f.surface_point(pa - nz * 0.4, nz, t_max=2.0)
                    qb = f.surface_point(pb - nz * 0.4, nz, t_max=2.0)
                    if qa is not None and qb is not None:
                        f.sub(Cone(qa - nz * 0.02, qb - nz * 0.02, 0.05), k=0.02)
                    x0 = x1 + 0.22
    f.add(L.cone((0, -Hh - 0.1, -0.35), (0, Hh + 0.1, -0.35), 0.45), k=0.1)  # spine under the gutter
    # ribbon from the gutter hanging over the near edge
    w, t = config.fdm_min(0.5, 1.0), config.fdm_pick(0.6, 0.75)
    pts = [L.p((0.1, -1.0, 0.5)), L.p((0.25, -Hh - 0.1, 0.35)), L.p((0.35, -Hh - 0.6, -1.0)), L.p((0.2, -Hh - 0.7, -2.5))]
    for a_, b_ in zip(pts[:-1], pts[1:]):
        M = _basis(b_ - a_, B[:, 1])
        f.add(Box(lerp(a_, b_, 0.5), (w / 2, t / 2, float(np.linalg.norm(b_ - a_)) / 2 + 0.1), 0.1, M), k=0.06)


def sun_symbol(f, c, nrm, up):
    """Sun disc: a disc with a domed boss and twelve rays."""
    nrm = _n(nrm)
    u = _n(np.cross(up, nrm))
    v = np.cross(nrm, u)
    t = config.fdm_pick(0.5, 0.8)
    f.add(Disc(c, nrm, 0.8, t, rr=0.15), k=0.05)
    f.add(Sphere(c + nrm * t * 0.35, 0.48), k=0.06)
    for i in range(12):
        a = 2 * math.pi * i / 12
        L = 1.45 if i % 2 == 0 else 1.15
        d = u * math.cos(a) + v * math.sin(a)
        e = np.cross(nrm, d)
        f.add(Plate(c, d, e, [(0.6, -0.28), (L, 0.0), (0.6, 0.28)], config.fdm_pick(0.42, 0.8), rr=0.08), k=0.04)
    if not config.FDM:
        f.add(Torus(c + nrm * t * 0.5, nrm, 0.68, 0.1), k=0.02)
    return c + v * 1.0


# ------------------------------------------------------------------ model
def build(seed=43):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.11)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops = torso_ops(J, belly=0.2, chest_mul=0.92)
    # drop the clothed kit's round deltoid balls (they read as padded shoulders on her); the kit arm's
    # deltoid heads and the sloped-shoulder ellipsoid below shape the shoulder instead
    shs = [J[("sh", sx)] for sx in (-1, 1)]
    ops = [o for o in ops if not (isinstance(o[1], Sphere) and min(np.linalg.norm(o[1].c - q) for q in shs) < 1e-6)]
    ops += bk.torso_extra_ops(J)  # trapezius slopes from the neck to the shoulders
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pc((sx * 1.3, -1.35, -0.35)), np.array([1.15, 0.9, 1.0]) * s, Rc), 0.7))  # bust
    ops.append(("add", Ellipsoid(Pc((0, 0.3, 1.75)), np.array([4.2, 1.85, 1.25]) * s, Rc), 1.0))  # sloped shoulders
    for sx in (-1, 1):
        ops += bk.arm_ops(J, sx, sleeve=0.88)
    if config.FDM:  # FDM: the earlier head; the naturalistic lids and lip cuts fall below 1 mm
        hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
        face = face_ops(J, P)
    else:
        hb, hd, P = bk.head_ops(J, hair=None, ears=False, jaw=0.82)
        face = natural_face_ops(J, P)
    wimple, wimple_det, plane = wimple_parts(J)
    veil = veil_ops(J)
    waist = pel + Rp @ (np.array([0, 0, 1.6]) * s)
    under = Dress((pel[0], pel[1] - 0.05, 0), 2.9 * s, 2.45 * s, waist[2] + 0.5, g - 0.15, flare=0.17, folds=(0.2, 15),
                  hem_amp=0.12, bead=0.28, seed=seed, back_bulge=0.3)
    z_over = H + 4.3
    over = Dress((pel[0], pel[1] - 0.05, 0), 3.15 * s, 2.7 * s, waist[2] + 0.8, z_over, flare=0.2, folds=(0.28, 11),
                 hem_amp=0.22, bead=0.32, seed=seed + 1, back_bulge=0.45)
    bc, BB = book_frame(J)
    allops = ops + hb + hd + face + wimple + veil + [("add", under, 0), ("add", over, 0)]
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(under, "add", 0.6)
    f.apply(over, "add", 0.5)
    # pointed shoes peeking out under the hem
    for sx, (x, y, yaw) in ((1, (1.6, -4.5, 14)), (-1, (-1.7, -4.7, -16))):
        fw = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.0])
        c0 = np.array([x, y, H + 0.5])
        f.add(Ellipsoid(c0, (0.8, 1.2, 0.55), _basis((0, 0, 1), fw)), k=0.3)
        tube(f, [c0 + fw * 0.7, c0 + fw * 1.45 + np.array([0, 0, 0.05])], [0.52, config.r_feature(0.34)], k=0.2)
    # ---- bell sleeves with hollow turned cuffs
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        cuff = wr - ax * 0.15
        f.add(Cone(lerp(sh, el, 0.3), el, 1.08 * s, 1.0 * s), k=0.9)  # starts below the shoulder: no ball on top
        f.add(Cone(el - ax * 0.4, cuff, 1.05 * s, 1.6 * s), k=0.4)
        f.add(Cone(lerp(el, cuff, 0.25) + np.array([0, 0, -0.4]), cuff + np.array([0, 0, -2.1]) * s - ax * 0.4, 0.7 * s, 0.85 * s), k=0.7)  # drape
        f.sub(Cone(cuff - ax * 0.7, cuff + ax * 2.0, config.fdm_pick(0.85, 0.7) * s, config.fdm_pick(1.1, 0.9) * s), k=0.3)
        f.add(Torus(cuff - ax * 0.15, ax, 1.5 * s, config.r_feature(0.3 * s)), k=0.12)
        f.add(Cone(wr - ax * 1.2, wr + ax * 0.55, 0.55 * s, 0.5 * s), k=0.15)  # slender wrist
    cloth_noise(f, J, seed, amp=0.04, cell=1.4, keep_clear=[(J["head"], 3.0 * hs), (bc, 3.5)])
    # ---- embroidered band round the over-robe hem: two cords, a zigzag, lozenges
    zc = z_over + 0.95
    rings = []
    for dz in (-0.42, 0.42):
        rg = surface_ring(f, np.array([pel[0], pel[1] - 0.05, zc + dz]), (0, 0, 1.0), (0, -1.0, 0), 0.0, n=60, t_max=9.0)
        rings.append(rg)
        for a_, b_ in zip(rg, rg[1:] + rg[:1]):
            if np.linalg.norm(b_ - a_) < 1.5:
                f.add(Cone(a_, b_, config.r_feature(0.17)), k=0.14)
    zig = []
    for i, a in enumerate(np.radians(np.arange(-180, 180, 7.5))):
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(np.array([pel[0], pel[1] - 0.05, zc + (0.2 if i % 2 else -0.2)]), d, t_max=9.0)
        if q is not None:
            zig.append(q - d * 0.05)
    if not config.FDM:
        for a_, b_ in zip(zig, zig[1:] + zig[:1]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.add(Cone(a_, b_, 0.14), k=0.1)
        for a in np.radians(np.arange(-180, 180, 15) + 3.75):
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            q = f.surface_point(np.array([pel[0], pel[1] - 0.05, zc]), d, t_max=9.0)
            if q is not None:
                nq = grad(f, q)
                uu = _n(np.cross((0, 0, 1.0), nq))
                M = np.stack([uu, np.array([0, 0, 1.0]) - nq * nq[2], nq], 1)
                M[:, 1] = _n(M[:, 1])
                f.add(Plate(q, (uu + M[:, 1]) / math.sqrt(2), (M[:, 1] - uu) / math.sqrt(2),
                            [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)], 0.34, rr=0.1), k=0.1)
    # ---- girdle: knotted cord, tasselled ends hanging on her right
    belt = surface_ring(f, waist, Rp @ np.array([0, 0, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.3, n=40, out=0.12)
    for a_, b_ in zip(belt, belt[1:] + belt[:1]):
        if np.linalg.norm(b_ - a_) < 1.5:
            f.add(Cone(a_, b_, config.r_feature(0.3)), k=0.08)
    kd = Rp @ _n((-0.5, -1.0, 0))
    kq = f.surface_point(waist, kd, t_max=8.0)
    if kq is not None:
        f.add(Sphere(kq + kd * 0.3, 0.5), k=0.1)
        for j, ox in enumerate((-0.4, 0.3)):
            pts = [kq + kd * 0.3]
            for dz in np.linspace(1.0, 5.5 - 1.2 * j, 5):
                o = waist - np.array([0, 0, dz]) + Rp @ np.array([ox - 0.35, 0, 0])
                q2 = f.surface_point(o, kd, t_max=9.0)
                if q2 is not None:
                    pts.append(q2 + grad(f, q2) * 0.3)
            tube(f, pts, config.r_feature(0.28), k=0.08)
            e = pts[-1]
            f.add(Cone(e, e - np.array([0, 0, 0.9]), 0.38, 0.5), k=0.08)  # tassel
            if not config.FDM:
                for a in np.linspace(0, 2 * math.pi, 6, endpoint=False):
                    f.sub(Cone(e - np.array([0, 0, 0.3]) + np.array([math.cos(a), math.sin(a), 0]) * 0.47,
                               e - np.array([0, 0, 1.0]) + np.array([math.cos(a), math.sin(a), 0]) * 0.55, 0.06), k=0.02)
    # ---- stole: round the back of the neck, over the shoulders, down the front to below the knees
    w_st, t_st = 1.15 * s, config.fdm_min(0.5, 0.8)
    for sx in (-1, 1):
        pts = []
        for z in np.linspace(2.4, -4.3, 14):  # down the chest
            x = sx * (1.05 - 0.05 * z)
            q = f.surface_point(Pc((x, 0.4, z)), _n(fwd_c + up_c * max(0.0, (z - 1.6) * 0.5)), t_max=7.0)
            if q is not None:
                pts.append(q)
        for z in np.linspace(waist[2] - 1.0, z_over + 3.0, 12):  # down the skirt
            q = f.surface_point(np.array([pel[0] + sx * 1.15, pel[1], z]), (0, -1.0, 0), t_max=9.0)
            if q is not None:
                pts.append(q)
        neck_back = J["neck"] + Rc @ (np.array([sx * 1.05, 1.0, -0.3]) * s)
        pts = [neck_back + up_c * 0.2, J[("sh", sx)] * 0.0 + Pc((sx * 1.45, 0.4, 2.85))] + pts
        dense = []
        for a_, b_ in zip(pts[:-1], pts[1:]):
            n_ = max(1, int(np.linalg.norm(b_ - a_) / 0.4))
            dense += [lerp(a_, b_, t) for t in np.arange(n_) / n_]
        dense.append(pts[-1])
        for a_, b_ in zip(dense[:-1], dense[1:]):
            m = lerp(a_, b_, 0.5)
            nq = grad(f, m) if f.sample(m[None])[0] < 0.6 else fwd_c
            M = _basis(b_ - a_, nq)
            f.add(Box(m + nq * 0.12, (w_st / 2, t_st / 2, float(np.linalg.norm(b_ - a_)) / 2 + 0.2), 0.13, M), k=0.14)
        e = pts[-1]
        nq = grad(f, e)
        uu = _n(np.cross((0, 0, 1.0), nq))
        M = np.stack([uu, np.array([0, 0, 1.0]), nq], 1)
        f.add(Box(e + nq * 0.12 - np.array([0, 0, 0.4]), (w_st / 2 + 0.12, 0.55, t_st / 2), 0.1, M), k=0.08)  # widened end
        # embroidered cross near the end
        cc = e + nq * (0.12 + t_st / 2) + np.array([0, 0, 0.7])
        f.add(Box(cc, (0.16, 0.5, config.fdm_min(0.14, 0.4)), 0.06, M), k=0.08)
        f.add(Box(cc + np.array([0, 0, 0.12]), (0.38, 0.16, config.fdm_min(0.14, 0.4)), 0.06, M), k=0.08)
        for t in np.linspace(-0.45, 0.45, 5):  # fringe
            a0 = e + nq * 0.1 + uu * t * w_st - np.array([0, 0, 0.9])
            f.add(Cone(a0, a0 - np.array([0, 0, 0.75]) + nq * 0.05, config.r_feature(0.2), config.r_feature(0.18)), k=0.04)
    # ---- holy symbol on a cord at the breastbone
    sc = f.surface_point(Pc((0, 0.0, 0.3)), fwd_c, t_max=6.0)
    if sc is not None:
        nq = grad(f, sc)
        top = sun_symbol(f, sc + nq * 0.35, nq, up_c)
        cord = []
        for a in np.linspace(-1.0, 1.0, 13):
            q = f.surface_point(Pc((2.1 * math.sin(a * 1.2), 0.3, 2.6 - 2.2 * math.cos(a * math.pi / 2) ** 1.3)),
                                _n(fwd_c + up_c * 0.4), t_max=6.0)
            if q is not None:
                cord.append(q + grad(f, q) * 0.1)
        mid = len(cord) // 2
        tube(f, cord[:mid] + [top] + cord[mid + 1:], config.r_feature(0.15), k=0.04)
    # ---- head, face, wimple, veil
    for op, q, k in veil:
        f.apply(q, op, k)
    for op, q, k in wimple:
        f.apply(q, op, k)
    for op, q, k in wimple_det:
        f.apply(q, op, k)
    wimple_hem(f, J, plane)
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face:
        f.apply(q, op, k)
    # band across the brow over the wimple
    band = [P((math.sin(a) * 2.42, -math.cos(a) * 2.6 + 0.35, 1.25 - 0.25 * math.cos(a))) for a in np.linspace(-1.9, 1.9, 15)]
    for a_, b_ in zip(band[:-1], band[1:]):
        f.add(Cone(a_, b_, config.r_feature(0.36 * hs)), k=0.1)
    # ---- the book and her hands under its lower corners, thumbs on the pages
    open_book(f, bc, BB)
    Lb = Local(bc, BB)
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        palm = Lb.p((sx * 2.55, 1.1, -0.75))
        f.add(Cone(wr, palm, 0.5 * s, 0.6 * s), k=0.25)
        f.add(Lb.ell((sx * 2.55, 1.0, -0.72), (0.85, 1.0, 0.36)), k=0.2)  # palm under the board
        for i, y in enumerate((0.45, 0.0, -0.45, -0.85)):  # fingers curled round the outer edge
            tube(f, [Lb.p((sx * 2.75, y, -0.75)), Lb.p((sx * 3.45, y + 0.05, -0.55)), Lb.p((sx * 3.42, y + 0.1, 0.05))],
                 config.fdm_pick(0.25, 0.5), k=0.08)
        tube(f, [Lb.p((sx * 2.05, 1.75, -0.45)), Lb.p((sx * 2.0, 1.95, 0.35)), Lb.p((sx * 1.85, 1.35, 0.72))],
             [0.3, 0.27, config.fdm_pick(0.25, 0.5)], k=0.1)  # thumb over the page
    veil_hem(f, J)
    for op, q, k in base_props(H, seed):
        f.apply(q, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def veil_hem(f, J):
    """A weighted, beaded hem along the veil's lower edge and two deeper folds down its back."""
    s, Rc = J["s"], J["Rc"]
    rf = config.r_feature
    bkd = Rc @ np.array([0, 1.0, 0])
    hem_z = J["chest"][2] - 0.6 * s
    pts = []
    for x in np.linspace(-2.4, 2.4, 13):
        o = J["chest"] + Rc @ (np.array([x * 1.15, 0.0, 0.0]) * s)
        o[2] = hem_z + 0.25 * (x * 1.0) ** 2 * 1.0 + 0.35
        q = f.surface_point(o, bkd, t_max=7.0)
        if q is not None:
            pts.append(q)
    for a_, b_ in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(b_ - a_) < 1.6:
            f.add(Cone(a_, b_, rf(0.24)), k=0.08)
    if False:  # (fold valleys read as straps down the back; the tubular folds carry the drape)
        for x in (-0.75, 0.75):  # fold valleys between the tubular folds
            seg = []
            for z in np.linspace(J["head"][2] - 1.0, hem_z + 0.8, 8):
                o = J["chest"] + Rc @ (np.array([x * 1.15, 0.0, 0.0]) * s)
                o[2] = z
                q = f.surface_point(o, bkd, t_max=7.0)
                if q is not None:
                    seg.append(q)
            for a_, b_ in zip(seg[:-1], seg[1:]):
                f.sub(Cone(a_, b_, 0.16), k=0.1)


def base_props(H, seed):
    """An iron pricket candlestick with a dripping candle and a small offering bowl."""
    rf = config.r_feature
    ops = []
    c = np.array([-6.4, -4.6, H])
    for a in np.radians((90, 210, 330)):  # three splayed feet
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", Cone(c + np.array([0, 0, 0.9]), c + d * 1.4 + np.array([0, 0, 0.2]), 0.32, 0.3), 0.1))
    ops.append(("add", Cone(c + np.array([0, 0, 0.6]), c + np.array([0, 0, 3.0]), 0.36, 0.3), 0.1))  # stem
    ops.append(("add", Sphere(c + np.array([0, 0, 1.6]), 0.5), 0.1))  # knop
    ops.append(("add", Cone(c + np.array([0, 0, 2.9]), c + np.array([0, 0, 3.25]), 0.55, 1.05), 0.08))  # drip pan
    ops.append(("add", Cone(c + np.array([0, 0, 3.2]), c + np.array([0, 0, 6.2]), 0.6, 0.55), 0.06))  # candle
    ops.append(("sub", Sphere(c + np.array([0, 0, 6.5]), 0.42), 0.1))  # shallow melted dip (a cup leaves a thin rim)
    ops.append(("add", Cone(c + np.array([0, 0, 5.8]), c + np.array([0, 0, 6.6]), 0.3, 0.28), 0.04))  # wick (a stub; a finer one measures thin)
    if not config.FDM:
        for a, ln in ((0.4, 1.6), (2.3, 0.9), (4.0, 2.2)):  # wax drips down the candle
            d = np.array([math.cos(a), math.sin(a), 0])
            ops.append(("add", Cone(c + d * 0.55 + np.array([0, 0, 6.1]), c + d * 0.6 + np.array([0, 0, 6.1 - ln]), 0.28, 0.32), 0.08))
    b = np.array([6.6, -4.4, H])
    ops.append(("add", Ellipsoid(b + np.array([0, 0, 0.55]), (1.35, 1.35, 0.7)), 0.2))  # bowl
    ops.append(("sub", Ellipsoid(b + np.array([0, 0, 1.1]), (0.95, 0.95, 0.55)), 0.1))  # hollow
    ops.append(("add", Torus(b + np.array([0, 0, 1.05]), (0, 0, 1.0), 1.1, rf(0.22)), 0.06))  # rim
    for (x, y) in ((-0.25, 0.1), (0.3, -0.15), (0.0, 0.35)):  # three loaves/fruit offerings
        ops.append(("add", Sphere(b + np.array([x, y, 1.0]), 0.36), 0.06))
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the wimple and veil add about 0.8 mm)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/priestess.py",
#  "items": [
#   {"id": "detail:priestess", "name": "Village Priestess", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/priestess.jpg", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["robe", "stole", "veil", "wimple"],
#     "gear": ["candlestick", "cord girdle", "holy book", "holy symbol", "offering bowl"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["priest"]}}
#  ]}
# ///
