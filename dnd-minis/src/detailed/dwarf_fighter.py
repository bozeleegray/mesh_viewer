"""Dwarf Fighter (#23), Medium, 25 mm base: a stocky axe-and-shield fighter in an aggressive broad stance, left
foot forward, a bearded axe raised up and back over the right shoulder ready to strike, a round shield
held forward on the left forearm.

Head: a rounded riveted iron helm (brow band with rivets, no nasal bar) with a notched crest running front
to back over the top, and a short cheek flap beside each cheek; the whole face stays open. Face: a heavy
brow ridge, deep-set eyes under bushy eyebrows, a big bulbous nose, broad cheekbones; thick drooping
moustache with hair grooves over a full beard (strand grooves down the front) that falls in one broad
tapering mass down the chest and is tucked through the belt, a small bulge of it showing below. Body: a mail
hauberk (ring relief on the chest, the sleeves and the skirt to the knee); plate pauldrons of a dome and
three lames, each with a rolled edge; a rune-etched bracer on each forearm (rims at both ends, four runes
cut along the outer face); a wide belt with a large buckle; heavy boots with a reinforced toe cap and an
instep strap.
Axe: a bearded axe (a wrapped haft, a pommel knob, a socket with two bands, a bevelled blade with a long
lower beard point and rivets, a back spike). Shield: a planked round shield with iron rim, nails, a
domed boss. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostrils, lips, human ears) with
the Dwarf Cleric's dwarven features (broad fleshy nose, heavy brow, strand-drawn bushy brows). The beard, which
was five stacked lumps with short random scratches, is a flowing mass over the cheeks and jaw under a parted,
drooping moustache, falling in one broad sweep down the chest: fourteen overlapping sections sampled off the
chest before any is added (placed one by one, each sat on the last and the beard walked out from the body),
narrowing toward the belt and drifting a little to one side, parted into three hanks, with unbroken strand
grooves from the chin to the belt and a combed texture; its forked end shows below the belt as two tapering
hanks. The notched fin crest is a low forged comb (at most 0.75 mm proud, rounded top edge), a nasal bar
hangs from the brow band, and plate greaves with poleyns (from the Dwarf Cleric) cover the shins. The axe
socket is slimmer and tapered, the haft end peened over it. FDM leaves off the beard and moustache grooves and
texture and the brow line, and thickens the comb and the nasal bar.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.arms import Plate
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.biped import lerp, tube
from detailed.canine import _basis, _n
from detailed.dwarf import DWARF, LEG_LEN, belt_top, cheek_guard, heavy_boot, skull_cap, wide_belt
from detailed.dwarf_cleric import face_features, greaves
from detailed.folk import Dress, Torus, cloth_noise
from detailed.goblin import texture
from detailed.human import Inter, Plane, arm_ops, boot_ops, fist_ops, grip_wrap, leg_ops, solve_pose, torso_ops
from detailed.human_fighter import shield
from detailed.tailor import groove_line, mail_texture, shell_panel

META = {"name": "Dwarf Fighter", "diam": 25.0, "size": "M", "height": 23.0, "color": (128, 126, 122)}
TAGS = {"category": "hero", "race": "dwarf", "creature_type": "humanoid", "role": "fighter", "weapons": ["axe"],
        "gear": ["round shield", "bracer", "belt"], "armor": "mixed", "features": ["helm", "nasal", "moustache", "beard",
        "boots", "greaves"], "pose": "broad stance"}
INFO = {}
CROWN = 22.7
AXE_UP = _n((0.15, 0.55, 1.0))
HAFT, BELOW = 11.0, 3.0

RUNES = {  # strokes as ((w0, h0), (w1, h1)) in mm round the rune centre (w across the forearm, h along it)
    "fehu": [((0, -0.3), (0, 0.3)), ((0, 0.3), (0.25, 0.5)), ((0, 0.05), (0.25, 0.25))],
    "uruz": [((-0.15, -0.3), (-0.15, 0.3)), ((-0.15, 0.3), (0.15, 0.1)), ((0.15, 0.1), (0.15, -0.3))],
    "thurisaz": [((-0.1, -0.3), (-0.1, 0.3)), ((-0.1, 0.12), (0.2, 0.0)), ((0.2, 0.0), (-0.1, -0.12))],
    "tiwaz": [((0, -0.3), (0, 0.3)), ((0, 0.3), (-0.2, 0.1)), ((0, 0.3), (0.2, 0.1))],
}


def pose(H):
    s = 1.0
    g = H - 0.15
    za = g + 1.35 * s
    p = dict(DWARF, pelvis=(0.0, 0.0, 0.0), pelvis_rot=(-3, 0, -18), chest_rot=(8, 0, -10), head_rot=(-4, 0, 18),
             ankle={1: (2.4, -2.4, za), -1: (-2.8, 2.0, za)},
             toe={1: (0.35, -1.0, 0), -1: (-0.35, -1.0, 0)},
             knee_pole={1: (0.35, -1.0, 0.0), -1: (-0.35, -1.0, 0.0)},
             hand={1: (3.6, -3.4, H + CROWN - 11.0), -1: (-3.2, 1.0, H + CROWN + 1.0)},
             elbow_pole={1: (1.0, 0.1, -0.7), -1: (-1.0, 0.4, 0.2)})
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J = solve_pose(p)
    for sx in (-1, 1):
        d = float(np.linalg.norm(J[("hip", sx)] - np.asarray(p["ankle"][sx])))
        assert d < 0.98 * LEG_LEN, ("leg overextended", sx, d, LEG_LEN)
    return p, g


def crest_op(J, P):
    """Low forged comb in the sagittal plane over the skull from the brow band to the nape (realism pass:
    at most 0.75 mm proud, swelling over the crown, with a rounded top edge instead of a notched fin)."""
    hs = J["hs"]
    phi0, phi1 = math.radians(9), math.radians(171)
    ph = np.linspace(phi0, phi1, 13)
    hg = lambda a: max(0.18, 0.75 * math.sin(math.pi * (a - phi0) / (phi1 - phi0)) ** 0.8)
    outer, ridge = [], []
    for a in ph:
        ny, nz = -math.cos(a) / 2.75, math.sin(a) / 2.5  # outward normal of the skull ellipse in (y, z)
        nn = math.hypot(ny, nz)
        outer.append((0.25 - 2.75 * math.cos(a) + hg(a) * ny / nn, 0.6 + 2.5 * math.sin(a) + hg(a) * nz / nn))
    inner = [(0.25 - 2.75 * math.cos(a) * 0.96, 0.6 + 2.5 * math.sin(a) * 0.96) for a in ph]
    poly = [(y * hs, z * hs) for y, z in inner] + [(y * hs, z * hs) for y, z in outer[::-1]]
    c = np.array(P((0, 0, 0)))
    u = J["Rh"] @ np.array([0, 1.0, 0])
    v = J["Rh"] @ np.array([0, 0, 1.0])
    t = config.fdm_pick(0.5, 1.0)
    ops = [("add", Plate(c, u, v, poly, t, rr=0.12), 0.1)]
    edge = [P((0, y, z)) for y, z in outer]
    ops += [("add", Cone(a, b, config.r_feature(t * 0.62)), 0.06) for a, b in zip(edge[:-1], edge[1:])]  # rounded top
    return ops


def nasal_bar(f, J, P):
    """Nasal bar hanging from the brow band, clear of the nose tip, with a flared tip."""
    hs, Rh = J["hs"], J["Rh"]
    a, b = np.array(P((0, -2.62, 0.95))), np.array(P((0, -2.98, -0.42)))
    v = _n(b - a)
    side = Rh @ np.array([1.0, 0, 0])
    nrm = _n(np.cross(v, side))
    if nrm @ (Rh @ np.array([0, -1.0, 0])) < 0:
        nrm = -nrm
    L = float(np.linalg.norm(b - a))
    M = np.stack([side, nrm, v], 1)
    f.add(Box(lerp(a, b, 0.5), (config.fdm_min(0.26 * hs, 0.55), config.fdm_pick(0.3, 0.5), L / 2), 0.1, M), k=0.06)
    f.add(Box(b - v * 0.1, (config.fdm_min(0.36 * hs, 0.6), config.fdm_pick(0.32, 0.5), 0.22), 0.12, M), k=0.04)


def long_beard(f, J, P, z_end, seed):
    """Flowing dwarven beard (realism pass): a mass over the cheeks and jaw joining the sideburns, a parted,
    drooping moustache, and one broad sweep down the chest to z_end (under the belt), laid as a continuous
    run of overlapping sections that narrows and drifts a little to one side, split into three loose
    hanks by deeper partings, with unbroken strand grooves from the chin to the belt and a combed texture."""
    hs, Rh, Rc = J["hs"], J["Rh"], J["Rc"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    cc, neck = J["chest"], J["neck"]
    fwd_xy = _n((Rc @ np.array([0, -1.0, 0])) * np.array([1, 1, 0]))
    side_c = Rc @ np.array([1.0, 0, 0])
    # ---- over the face: cheeks, jaw, sideburns, the start of the fall under the chin
    f.add(E((0, -1.55, -1.95), (1.75, 0.98, 1.05)), k=0.4)
    f.add(E((0, -1.75, -2.9), (1.55, 0.9, 1.2)), k=0.45)
    for sx in (-1, 1):
        f.add(E((sx * 1.32, -1.05, -1.35), (0.56, 0.82, 1.08)), k=0.35)
        f.add(E((sx * 1.62, -0.2, -0.6), (0.36, 0.56, 0.86)), k=0.3)
    # ---- the long fall: overlapping sections down the chest
    chin_z = float(P((0, -1.8, -3.6))[2])
    bo = lambda z: cc + (neck - cc) * float(np.clip((z - cc[2]) / (neck[2] - cc[2]), 0.0, 1.2))
    drift = lambda u: 0.25 * math.sin(math.pi * u)  # a slight sideways sway
    width = lambda u: 1.95 - 0.65 * u ** 1.2
    zs = np.linspace(chin_z + 0.4, z_end, 14)
    seg = abs(zs[0] - zs[-1]) / 13
    secs = []  # sample the chest first: placed one by one, each section would sit on the one before
    for i, z in enumerate(zs):
        u = i / 13
        o = bo(z) + side_c * drift(u)
        q = f.surface_point(np.array([o[0], o[1], z]), fwd_xy, t_max=8.0)
        if q is not None:
            secs.append(Ellipsoid(q + fwd_xy * (0.35 - 0.15 * u), np.array([width(u), 1.0 - 0.2 * u, seg * 1.6]), Rc))
    for e_ in secs:
        f.add(e_, k=0.35)
    # ---- moustache: parted, drooping round the mouth into the beard
    for sx in (-1, 1):
        a0, a1, a2 = P((sx * 0.08, -2.64, -1.2)), P((sx * 0.78, -2.5, -1.45)), P((sx * 1.05, -2.32, -2.25))
        f.add(Cone(a0, a1, 0.31 * hs, 0.27 * hs), k=0.1)
        f.add(Cone(a1, a2, 0.27 * hs, rf(0.15 * hs)), k=0.08)
        if not config.FDM:
            for off in (-0.08, 0.1):
                f.sub(Cone(lerp(a0, a1, 0.2) + Rh @ np.array([0, -0.22, off]) * hs,
                           a2 + Rh @ np.array([0, -0.15, off]) * hs, 0.045 * hs), k=0.02)
    if config.FDM:
        return
    f.sub(Cone(P((0, -2.9, -1.05)), P((0, -2.88, -1.35)), 0.05 * hs), k=0.02)  # parting under the nose
    rng = np.random.default_rng(seed + 11)
    z_top = float(P((0, -2.0, -1.6))[2])

    def line(x0, r):
        pts = []
        for z in np.linspace(z_top, z_end + 0.1, 26):
            u = float(np.clip((zs[0] - z) / (zs[0] - zs[-1]), 0.0, 1.0))
            w = width(u) if z < zs[0] else 1.95
            o = bo(z) + side_c * (x0 * w + drift(u) + rng.uniform(-0.03, 0.03))
            q = f.surface_point(np.array([o[0], o[1], z]), fwd_xy, t_max=8.0)
            if q is not None:
                pts.append(q)
        segs = [[pts[0]]] if pts else []
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 1.2:
                segs[-1].append(b_)
            else:
                segs.append([b_])
        for sg in segs:
            if len(sg) > 1:
                tube(f, sg, r, k=0.03, op="sub")
    for x0 in (-0.33, 0.33):  # partings between three hanks
        line(x0, 0.1)
    for x0 in np.linspace(-0.82, 0.82, 15):  # strand grooves
        if min(abs(x0 - 0.33), abs(x0 + 0.33)) > 0.06:
            line(x0, 0.055)

    def where(X):
        q = X - cc
        return (X[:, 2] < z_top) & (X[:, 2] > z_end - 0.2) & (np.abs(q @ side_c) < 2.1) & (q @ fwd_xy > 0.5)
    texture(f, where, 0.04, 0.12, seed + 6, stretch=(1.4, 1.4, 0.35), band=0.25)


def build(seed=23):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.125)
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    side_c = Rc @ np.array([1.0, 0, 0])
    fwd_xy = _n(fwd_c * np.array([1, 1, 0]))
    ops, det = [], []
    ops += torso_ops(J, belly=0.6, chest_mul=1.3)
    ops.append(("add", Ellipsoid(J["chest"] + Rc @ (np.array([0, -0.9, 0.3]) * s), np.array([3.6, 1.6, 2.8]) * s, Rc), 1.2))
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.2)
        ops += leg_ops(J, sx, trouser=1.15)
        b, d = boot_ops(J, sx, cuff=True, top=0.5, ground=g)
        ops += b
        det += d
    hb, hd, P = natural_head_ops(J, ears=True, hair=None, jaw=1.15, age=0.8)
    cap = skull_cap(J, P) + crest_op(J, P)
    guards = [cheek_guard(J, P, sx, z_bot=-1.2) for sx in (-1, 1)]
    zt = pel[2] + 1.0 * s
    hauberk = Dress((pel[0], pel[1] + 0.05, 0), 3.5 * s, 2.7 * s, zt, J[("knee", 1)][2] + 0.6, flare=0.2,
                    folds=(0.12, 12), hem_amp=0.12, bead=config.fdm_pick(0.3, 0.55), seed=seed)
    rh, lh = J[("hand", -1)], J[("hand", 1)]
    up = AXE_UP
    fb_r, fd_r = fist_ops(rh, up, (-0.75, 0.0, -0.3), s=s * 1.05, rh=config.r_haft(0.5))
    sh_n = _n((0.4, -1.0, 0.05))
    fb_l, fd_l = fist_ops(lh, (0.05, 0.1, 1.0), _n(np.cross(sh_n, (0, 0, 1.0))) * -1.0, s=s * 1.05, rh=0.4)
    allops = ops + det + hb + hd + cap + guards + [("add", hauberk, 0)] + fb_r + fb_l
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.4
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], (rh + up * (HAFT - BELOW))[2] + 4.5)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    for op, q, k in det:
        f.apply(q, op, k)
    for sx in (-1, 1):
        heavy_boot(f, J, sx, g)
        greaves(f, J, sx, s)
    pitch, amp = config.fdm_pick(0.82, 1.3), config.fdm_pick(0.075, 0.11)
    # ---- mail sleeves, chest and hauberk skirt
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        for a, b in ((sh, el), (el, wr)):
            ax = _n(b - a)

            def where(X, a=a, b=b, ax=ax):
                q = X - a
                tt = (q @ ax) / float(np.linalg.norm(b - a))
                perp = np.linalg.norm(q - np.outer(q @ ax, ax), axis=1)
                return (tt > (0.5 if a is sh else 0.05)) & (tt < 1.1) & (perp < 1.8 * s)
            mail_texture(f, where, a, ax, -up_c if sx < 0 else up_c, pitch, amp)
    f.apply(hauberk, "add", 0.3)
    mail_texture(f, lambda X: (X[:, 2] < zt - 0.2) & (X[:, 2] > hauberk.zb - 0.6) & (np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1]) < 6.5),
                 (pel[0], pel[1], 0), (0, 0, 1.0), (0, 1.0, 0), pitch, amp)
    cc, neck = J["chest"], J["neck"]
    z_belt = belt_top(J, config.fdm_min(1.15, 1.5))

    def shirt_region(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        sd = (X - cc[0]) * side_c[0] + (Y - cc[1]) * side_c[1] + (Z - cc[2]) * side_c[2]
        return np.maximum.reduce([zt - 0.2 - Z, Z - (neck[2] - 0.3), np.abs(sd) - 4.0 * s])

    def shirt_taper(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        sd = (X - cc[0]) * side_c[0] + (Y - cc[1]) * side_c[1] + (Z - cc[2]) * side_c[2]
        return np.clip((4.0 * s - np.abs(sd)) / 0.9, 0.0, 1.0)
    shell_panel(f, config.fdm_pick(0.35, 0.6), shirt_region, cc - 8.0, cc + 8.0, k=0.1, taper=shirt_taper)

    def chest_zone(X):
        q = X - cc
        return (X[:, 2] > zt + 0.1) & (X[:, 2] < neck[2] - 0.5) & (np.abs(q @ side_c) < 3.9 * s)
    mail_texture(f, chest_zone, cc, up_c, fwd_c, pitch * 0.9, amp)
    cloth_noise(f, J, seed, amp=0.03, cell=1.3, keep_clear=[(J["head"], 3.8 * hs), (rh, 2.0), (lh, 2.0)])
    # ---- pauldrons (domes x1.1)
    for sx in (-1, 1):
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        ax = _n(el - sh)
        out = _n(Rc @ np.array([sx * 1.0, 0, 0.45]))
        dc = sh + out * 0.35 * s + up_c * 0.3
        f.add(Ellipsoid(dc, np.array([2.0, 2.05, 1.3]) * s * 1.1, _basis(out, fwd_c)), k=0.12)
        f.add(Torus(dc + out * 0.6 * s, out, 1.92 * s * 1.1, rf(0.24)), k=0.06)
        for k_ in range(3):
            c0 = sh + ax * (1.05 + 0.68 * k_) * s + out * 0.15
            rr = (1.62 - 0.1 * k_) * s * 1.1
            half = Plane(c0, -_n(out - ax * (out @ ax)))  # keep only the outer half of the arm
            f.add(Inter(Cone(c0 - ax * 0.32, c0 + ax * 0.36, rr + 0.08, rr + 0.02), half), k=0.12)
            f.add(Inter(Torus(c0 + ax * 0.33, ax, rr - 0.03, rf(0.12)), half), k=0.12)
            if k_ == 0:
                q = f.surface_point(c0, out, t_max=3.0)
                if q is not None:
                    f.add(Sphere(q, rf(0.2)), k=0.03)
    # ---- rune-etched bracers
    Rbr = 1.12 * s
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        a0, a1 = lerp(el, wr, 0.3), lerp(el, wr, 0.85)
        f.add(Cone(a0, a1, Rbr, Rbr * 0.93), k=0.05)
        for q in (a0, a1):
            f.add(Torus(q, axf, Rbr * 0.97, rf(0.15)), k=0.03)
    # ---- head, face, helm
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    face_features(f, J, P)
    for op, q, k in cap + guards:
        f.apply(q, op, k)
    nasal_bar(f, J, P)
    # ---- long beard down the chest, its end tucked under the belt
    long_beard(f, J, P, z_belt - 0.6, seed)
    wide_belt(f, J)
    zb = z_belt - config.fdm_min(1.15, 1.5) - 0.3
    o = cc + (neck - cc) * 0.0
    q = f.surface_point(np.array([o[0], o[1], zb]), fwd_xy, t_max=8.0)
    if q is not None:  # the forked end of the beard showing below the belt: two tapering hanks
        for sx in (-1, 1):
            a_ = q + fwd_xy * 0.1 + side_c * sx * 0.3 + np.array([0, 0, 0.5])
            b_ = a_ + side_c * sx * 0.25 + np.array([0, 0, -1.6]) + fwd_xy * 0.2
            f.add(Cone(a_, b_, 0.55, rf(0.16)), k=0.15)
    # ---- bearded axe, raised up and back over the right shoulder
    bot = rh - up * BELOW
    top = bot + up * HAFT
    f.add(Cone(bot, top, config.r_haft(0.5)), k=0.05)
    grip_wrap(f, rh + up * 0.3, up, 2.4, config.r_haft(0.5), turns=6, s=s)
    f.add(Sphere(bot, 0.55), k=0.05)
    f.add(Cone(top - up * 1.8, top - up * 0.1, 0.62, 0.55), k=0.05)  # tapered socket
    f.add(Cone(top - up * 0.15, top + up * 0.05, 0.42), k=0.05)  # haft end, peened over the socket
    for dz, rr in ((0.3, 0.6), (1.6, 0.66)):
        f.add(Torus(top - up * dz, up, rr, rf(0.14)), k=0.04)
    bd = -_n(np.cross(up, (0, -1.0, 0)))  # blade points away from the head
    bd = _n(bd - up * (bd @ up))
    poly = [(0.6, 0.7), (2.0, 0.95), (3.4, 1.5), (3.75, 0.6), (3.85, -0.4), (3.65, -1.4), (3.1, -2.4), (2.3, -3.0),
            (1.6, -2.2), (1.0, -1.0), (0.6, -0.6)]
    mask = [2 <= i <= 8 for i in range(len(poly))]
    tb = config.fdm_pick(0.8, 1.2)
    bc = top - up * 0.9
    blade = Plate(bc, bd, up, poly, tb, te=config.fdm_pick(0.25, 1.0), bevel=0.55, edge_mask=mask, rr=0.05)
    f.add(blade, k=0.05)
    nb = blade.n
    for a_, b_ in ((1.15, 0.2), (1.15, -0.5)):
        for sg in (-1, 1):
            f.add(Sphere(bc + bd * a_ + up * b_ + nb * sg * tb / 2, rf(0.2)), k=0.03)
    f.add(Cone(top - up * 0.6 - bd * 0.3, top - up * 0.6 - bd * 1.6, 0.5, rf(0.12)), k=0.05)  # back spike
    INFO["axe_top"] = float((top + up * 1.0)[2] - H)
    for op, q, k in fb_r + fd_r:
        f.apply(q, op, k)
    # ---- round shield on the left forearm
    el, wr = J[("elbow", 1)], J[("wrist", 1)]
    fa = lerp(el, wr, 0.6)
    sc_c = fa + sh_n * (Rbr + config.fdm_pick(0.85, 1.2) / 2 - 0.1)
    shield(f, sc_c, sh_n, (0, 0, 1.0), seed + 5)
    for op, q, k in fb_l + fd_l:
        f.apply(q, op, k)
    # ---- runes on the outer face of each bracer (last, so nothing covers them)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        axf = _n(wr - el)
        out = _n(side_c * sx + up_c * (0.0 if sx > 0 else 0.0) - axf * ((side_c * sx) @ axf))
        tang = np.cross(axf, out)
        names = list(RUNES)
        for i in range(4):
            cpt = lerp(el, wr, 0.3) + axf * (0.4 + 0.8 * i)
            for (w0, h0), (w1, h1) in RUNES[names[i]]:
                pts = []
                for w, hh in ((w0, h0), (w1, h1)):
                    ang = w / Rbr
                    d = math.cos(ang) * out + math.sin(ang) * tang
                    q = f.surface_point(cpt + axf * hh, d, t_max=3.0)
                    if q is not None:
                        pts.append(q)
                if len(pts) == 2:
                    groove_line(f, pts, r=0.06)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the crest and the axe rise above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dwarf_fighter.py",
#  "items": [
#   {"id": "detail:dwarf_fighter", "name": "Dwarf Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/dwarf_fighter.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "greaves", "helm", "moustache", "nasal"],
#     "gear": ["belt", "bracer", "round shield"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["fighter"],
#     "weapons": ["axe"]}}
#  ]}
# ///
