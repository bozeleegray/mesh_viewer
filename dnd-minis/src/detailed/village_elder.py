"""Village Elder (#37), Medium, 25 mm base: a stooped old man, hunched over a shepherd's crook planted in
front of him, both hands stacked on the staff below the hook.

Head: an old, deeply lined face (deep-set eyes with heavy lids and bags, crow's feet, three furrows across
a high forehead, nasolabial folds, a long nose) under bushy, upswept eyebrows built from tufts; a bald
crown with a fringe of long hair round the sides and back; a drooping moustache and a long beard of strand
clumps falling to the rope belt. Body: a hunched back (a rounded hump between the shoulders, the chest
pitched forward, the head raised to look ahead); layered robes - a long under-robe with tubular folds and
a rolled hem pooling on the floor, an open over-robe to below the knee with trimmed front edges, and a
shawl over the shoulders that falls to a point on the back, with a rolled edge and a tasselled fringe; a
rope belt (two twisted strands) knotted at the front with hanging, frayed ends; wide sleeves with turned
cuffs. Crook: a knotty staff with grain grooves and knots, curling at the top into a shepherd's hook,
a hanging charm (a cord, a bead and a carved disc with a sun sign) under the hook's tip. Soft slippers
peek out under the hem. Earth base with a few pebbles.

Realism pass: the face is built on the naturalistic head (open eyes under heavy lids, temples, a brow
ridge, cheekbones, a defined jaw, ears) with the Old Wizard's aged features (long hooked nose, bags,
crow's feet, forehead wrinkles, tufted brows, sideburns) and his drooping, grooved moustache, so the
mouth is covered and the beard grows from a full mass over the jaw and chin instead of starting as a
row of strands under the lip (which read as teeth). The sleeves hold muscled, thin old arms (bandit
realism kit), and both hands wrap the staff with jointed fingers and the thumbs over the index
fingers. Base: a tied cloth bundle on the ground by his feet. This also repairs the build, which broke
when `wizard_mentor.old_face` changed to return a single list.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus, cloth_noise, hair_clumps
from detailed.goblin_boss import Disc
from detailed.human import Inter, Plane, Union, arm_ops, fist_ops, head_ops, sleeve_folds, solve_pose, surface_ring, torso_ops
from detailed.wizard_mentor import moustache_ops, old_face
from detailed import bandit_kit as kit

META = {"name": "Village Elder", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 124, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "elder",
        "weapons": [], "gear": ["crook", "rope belt", "charm"], "armor": "none", "features": ["bald", "moustache",
        "beard", "robe", "hunched"], "pose": "stooped"}
INFO = {}
CROWN = 30.2
B_STAFF = (-3.4, -8.4)
AX_STAFF = (0.02, 0.06, 1.0)


def staff_point(H, z):
    ax = _n(AX_STAFF)
    B = np.array([B_STAFF[0], B_STAFF[1], H - 0.2])
    return B + ax * (z - B[2]) / ax[2]


def pose(H):
    s = 1.04
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 1.3, 0.0), "pelvis_rot": (8, 0, -4), "chest_rot": (19, 0, -8),
         "head_rot": (-22, 0, 10),
         "ankle": {1: (1.7, 0.3, za), -1: (-1.7, 0.9, za)},
         "toe": {1: (0.3, -1.0, 0), -1: (-0.3, -1.0, 0)},
         "knee_pole": {1: (0.2, -1.0, 0.0), -1: (-0.2, -1.0, 0.0)},
         "hand": {1: tuple(staff_point(H, H + 17.8) + np.array([0.3, 0.55, 0])),
                  -1: tuple(staff_point(H, H + 20.1) + np.array([-0.3, 0.5, 0]))},
         "elbow_pole": {1: (1.0, 0.3, -0.7), -1: (-1.0, 0.3, -0.7)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 1.3, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, g


# ------------------------------------------------------------------ crook
def crook(f, B, ax, length, rs, seed):
    """Knotty staff from B along ax, curling at the top into a hook out to the figure's right (-X).
    Returns (top of the shaft, hook tip, hook direction at the tip)."""
    rng = np.random.default_rng(seed)
    ax = _n(ax)
    T = B + ax * length
    pts = [B + ax * t + np.array([0.12 * math.sin(t * 0.45 + 1.0), 0.1 * math.cos(t * 0.31), 0]) for t in np.linspace(0, length, 14)]
    tube(f, pts, [rs * 1.12] + [rs] * 13, k=0.05)
    f.add(Sphere(B + ax * 0.25, rs * 1.15), k=0.1)
    side = _n(np.cross(ax, (0, -1.0, 0)))
    for t_ in (0.17, 0.39, 0.61, 0.86):  # knots
        q = B + ax * length * t_
        d = _n(rng.normal(0, 1, 3) * np.array([1, 1, 0.2]))
        f.add(Ellipsoid(q + d * rs * 0.45, (rs * 0.75, rs * 0.75, rs * 1.0), _basis(ax, d)), k=0.12)
    if not config.FDM:  # grain grooves
        for a in np.linspace(0, 2 * math.pi, 6, endpoint=False):
            d = math.cos(a) * side + math.sin(a) * np.cross(ax, side)
            z0 = rng.uniform(1.0, 5.0)
            z1 = min(length - 0.8, z0 + rng.uniform(5.0, 12.0))
            f.sub(Cone(B + ax * z0 + d * rs, B + ax * z1 + d * rs, 0.05), k=0.03)
    # the hook: a circle in the plane of ax and the forward direction, starting at the shaft top
    hd_ = np.array([-1.0, -0.25, 0])
    fw = _n(hd_ - ax * (hd_ @ ax))
    Rk = 1.75
    C = T + fw * Rk
    hook = []
    for a in np.linspace(math.pi, -1.15, 15):
        hook.append(C + Rk * (math.cos(a) * fw + math.sin(a) * ax))
    rr = [rs * (1.0 - 0.15 * t) for t in np.linspace(0, 1, 15)]
    tube(f, [pts[-2]] + hook, [rs] + rr, k=0.08)
    tip = hook[-1]
    dt = _n(hook[-1] - hook[-2])
    f.add(Sphere(tip, rr[-1] * 1.15), k=0.08)
    return T, tip, dt, C


def charm(f, tip, seed):
    """Cord hanging from the hook tip, a bead and a carved disc with a sun sign."""
    rf = config.r_feature
    rc = config.fdm_pick(0.34, 0.52)
    bot = tip - np.array([0, 0, 2.0])
    f.add(Cone(tip, bot, rc), k=0.05)
    f.add(Sphere(tip - np.array([0, 0, 0.9]), rf(0.5)), k=0.06)  # bead
    dc = bot - np.array([0, 0, 0.95])
    n = _n(np.array([0.25, -1.0, 0.0]))
    t = config.fdm_pick(0.55, 1.1)
    f.add(Disc(dc, n, 1.05, t, rr=0.14), k=0.05)
    f.add(Torus(bot + np.array([0, 0, -0.05]), np.cross(n, (0, 0, 1.0)), 0.3, rf(0.16)), k=0.04)  # eyelet
    if not config.FDM:
        f.sub(Sphere(dc + n * (t / 2 + 0.12), 0.35), k=0.05)  # sun disc
        u = _n(np.cross(n, (0, 0, 1.0)))
        v = np.cross(n, u)
        for a in np.linspace(0, 2 * math.pi, 8, endpoint=False):
            d = math.cos(a) * u + math.sin(a) * v
            f.sub(Cone(dc + n * t / 2 + d * 0.5, dc + n * t / 2 + d * 0.85, 0.07), k=0.02)
        f.sub(Torus(dc + n * t / 2, n, 0.95, 0.06), k=0.02)


# ------------------------------------------------------------------ model
def build(seed=37):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.103))
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel = J["pelvis"]
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    up_c = Rc @ np.array([0, 0, 1.0])
    fwd_c = Rc @ np.array([0, -1.0, 0])
    ops = torso_ops(J, belly=0.1, chest_mul=0.92)
    ops.append(("add", Ellipsoid(Pc((0, 1.4, 1.2)), np.array([3.0, 1.9, 2.6]) * s, Rc), 0.9))  # hunched upper back
    for sx in (-1, 1):
        ops += kit.arm_ops(J, sx, sleeve=0.95)
    hb, hd, P = kit.head_ops(J, hair=None, jaw=0.95, age=1.0, ears=True)
    face = old_face(J, P)
    must, must_det = moustache_ops(J, P)
    # bald crown, a fringe of long hair round the sides and the back
    hair = hair_clumps(P, hs, rng, n=60, whorl=(0.0, 0.3, 3.2), fringe=False, length=(2.2, 3.0), r0=0.36, lift=0.08)
    hair = [op for op in hair if not (op[0] == "add" and isinstance(op[1], Cone)
                                      and (np.linalg.inv(Rh) @ (op[1].a - J["head"]) / hs)[2] > 0.95)]
    hair = hair[1:]  # no cap: the crown is bald
    hair.append(("add", Ellipsoid(P((0, 0.95, -1.5)), np.array([1.95, 1.4, 2.4]) * hs, Rh), 0.5))  # hair down the nape
    for sx in (-1, 1):
        hair.append(("add", Ellipsoid(P((sx * 1.6, 0.4, -1.5)), np.array([0.65, 1.05, 1.6]) * hs, Rh), 0.45))
    waist = pel + Rp @ (np.array([0, 0, 1.3]) * s)
    under = Dress((pel[0], pel[1] - 0.2, 0), 3.0 * s, 2.6 * s, waist[2] + 0.6, g - 0.2, flare=0.2, folds=(0.22, 14),
                  hem_amp=0.15, bead=0.24, seed=seed, back_bulge=0.4)
    over = Dress((pel[0], pel[1] - 0.1, 0), 3.35 * s, 2.95 * s, waist[2] + 0.8, H + 7.0, flare=0.22, folds=(0.28, 11),
                 hem_amp=0.35, bead=0.26, seed=seed + 1, back_bulge=0.6)
    # ---- staff and hands
    ax_s = _n(AX_STAFF)
    B = staff_point(H, H - 0.2)
    rs = config.r_haft(0.55)
    lh, rh = J[("hand", 1)], J[("hand", -1)]
    hp_l, hp_r = staff_point(H, lh[2]), staff_point(H, rh[2])
    # jointed fingers wrapped round the staff, thumbs over the index fingers on top
    fb_l, fd_l = kit.grip_ops(hp_l, ax_s, (0.75, -0.6, 0.0), rs, s=s * 0.95, thumb_end=1), []
    fb_r, fd_r = kit.grip_ops(hp_r, ax_s, (-0.75, -0.6, 0.0), rs, s=s * 0.95, thumb_end=1), []
    L_staff = (H + 22.9 - B[2]) / ax_s[2]
    allops = ops + hb + hd + face + hair + [("add", under, 0), ("add", over, 0)] + fb_l + fb_r
    los, his = zip(*[q.bbox() for op, q, _k in allops if op == "add"])
    lo, hi = np.min(los, 0) - 1.2, np.max(his, 0) + 1.2
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    lo[2] = max(lo[2], H - 1.0)
    hi[2] = max(hi[2], B[2] + L_staff + 5.0)
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    # ---- over-robe, open at the front, then the under-robe showing in the gap
    f.add(over, k=0.8)
    fy = np.array([0, -1.0, 0])
    gap = Inter(Inter(Box(np.array([pel[0], pel[1] - 4.5, (H + 6.0 + waist[2]) / 2]), (1.1, 2.5, (waist[2] - H) / 2 + 1.5), 0.3),
                      Plane(np.array([0, 0, waist[2] - 1.0]), (0, 0, 1.0))), Plane(np.array([0, 0, H]), (0, 0, -1.0)))
    f.sub(gap, k=0.3)
    f.add(under, k=0.3)
    # trim along the over-robe's front edges
    for sx in (-1, 1):
        pts = []
        for z in np.linspace(waist[2] - 0.6, H + 7.4, 9):
            o = np.array([pel[0] + sx * 1.35, pel[1], z])
            q = f.surface_point(o, fy, t_max=10.0)
            if q is not None:
                pts.append(q + fy * 0.05)
        tube(f, pts, rf(0.3), k=0.1)
    # ---- wide sleeves with turned cuffs
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        cuff = wr + ax * 0.1
        f.add(Cone(sh + np.array([0, 0, 0.2]), el, 1.35 * s, 1.15 * s), k=0.5)
        f.add(Cone(el - ax * 0.4, cuff, 1.15 * s, 1.45 * s), k=0.4)
        f.add(Cone(lerp(el, cuff, 0.3) - np.array([0, 0, 0.3]), cuff - np.array([0, 0, 1.2]) * s - ax * 0.3, 0.7 * s, 0.8 * s), k=0.6)  # sag
        f.sub(Cone(cuff - ax * 0.5, cuff + ax * 2.0, config.fdm_pick(0.8, 0.7) * s, config.fdm_pick(1.0, 0.85) * s), k=0.3)
        f.add(Torus(cuff - ax * 0.1, ax, 1.38 * s, rf(0.3 * s)), k=0.12)
        f.add(Cone(wr - ax * 1.0, wr + ax * 0.6, 0.58 * s, 0.54 * s), k=0.15)  # thin old wrist
        if not config.FDM:
            sleeve_folds(f, el, sh, 1.3 * s, n=3, s=s, side=wr - el)
            sleeve_folds(f, el, wr, 1.25 * s, n=2, s=s, side=sh - el)
    cloth_noise(f, J, seed, amp=0.05, cell=1.4, keep_clear=[(J["head"], 3.0 * hs), (hp_l, 1.4), (hp_r, 1.4)])
    # ---- shawl over the shoulders and upper arms, higher in front, falling to a point on the back
    bk = Rc @ np.array([0, 1.0, 0])
    sdc = Rc @ np.array([1.0, 0, 0])

    def shawl_shell(grow):
        prims = [Ellipsoid(Pc((0, 0.55, 0.8)), np.array([4.3, 3.25, 3.5]) * s + grow, Rc)]
        for sx in (-1, 1):
            sh, el = J[("sh", sx)], J[("elbow", sx)]
            prims.append(Sphere(sh, 1.75 * s + grow))
            prims.append(Cone(sh, lerp(sh, el, 0.55), 1.6 * s + grow, 1.42 * s + grow))
        return Union(prims, k=0.6)

    def shawl_cut(prim, zoff):
        p0 = Pc((0, 0, zoff))
        for sg in (-1, 1):
            prim = Inter(prim, Plane(p0, _n(-up_c + fwd_c * 0.6 + sdc * sg * 0.35)), 0.15)
        return prim

    f.add(shawl_cut(shawl_shell(0.0), 0.0), k=0.2)
    f.add(Inter(shawl_cut(shawl_shell(0.22), 0.0), Plane(Pc((0, 0, 0.55)), _n(up_c - fwd_c * 0.6))), k=0.08)  # rolled edge
    f.sub(Cone(J["neck"] - up_c * 1.5 * s, J["neck"] + up_c * 3.0 * s, 1.35 * s, 1.6 * s), k=0.3)
    f.add(Cone(J["neck"] - up_c * 0.8 * s, J["neck"] + up_c * 0.9 * s, 1.05 * s, 1.0 * s), k=0.3)  # thin neck
    # tasselled fringe along the back point: the edge height follows the cut planes
    for j, lx in enumerate(np.linspace(-2.0, 2.0, 9)):
        ly = 3.6
        q0 = None
        for _ in range(2):
            lz = -0.6 * ly / 1.0 + 0.35 * abs(lx) - 0.15
            q0 = f.surface_point(Pc((lx, 0.0, lz)), bk, t_max=6.0)
            if q0 is None:
                break
            ly = float((np.linalg.inv(Rc) @ (q0 - J["chest"]))[1] / s)
        if q0 is None:
            continue
        q1 = q0 - up_c * (1.0 + 0.3 * (j % 2)) + bk * 0.2
        f.add(Cone(q0 + up_c * 0.2, q1, rf(0.22), rf(0.2)), k=0.05)
        f.add(Sphere(q1, rf(0.27)), k=0.04)
    if not config.FDM:  # knitted rows across the shawl
        for zz in (0.6, 1.4, 2.2):
            ring = surface_ring(f, Pc((0, 0.55, zz)), up_c, fwd_c, 0.2, n=48, t_max=8.0)
            for a_, b_ in zip(ring, ring[1:] + ring[:1]):
                if np.linalg.norm(b_ - a_) < 1.2 and (a_ - J["chest"]) @ fwd_c < 1.0 * s:
                    f.sub(Cone(a_, b_, 0.07), k=0.03)
    # ---- rope belt: two twisted strands round the waist, a knot and frayed hanging ends
    upp = Rp @ np.array([0, 0, 1.0])
    belt = surface_ring(f, waist, upp, Rp @ np.array([0, -1.0, 0]), 0.3, n=48, out=0.0)
    if belt:
        bc = np.mean(belt, 0)
        for j in range(2):
            pts = []
            for i, q in enumerate(belt + belt[:1]):
                ph = 2 * math.pi * 3 * i / len(belt) * 4 + j * math.pi
                rad = _n((q - bc) - upp * ((q - bc) @ upp))
                pts.append(q + rad * (0.28 + 0.14 * math.cos(ph)) + upp * 0.2 * math.sin(ph))
            for a_, b_ in zip(pts[:-1], pts[1:]):
                if np.linalg.norm(b_ - a_) < 2.0:
                    f.add(Cone(a_, b_, rf(0.27)), k=0.05)
        kd = Rp @ _n((0.35, -1.0, 0))
        kq = f.surface_point(waist, kd, t_max=8.0)
        if kq is not None:
            f.add(Ellipsoid(kq + kd * 0.35, (0.6, 0.5, 0.55), _basis(kd, (0, 0, 1))), k=0.1)
            for j, (ox, ln) in enumerate(((-0.4, 6.0), (0.35, 4.6))):
                pts = [kq + kd * 0.35]
                for dz in np.linspace(0.8, ln, 6):
                    o = waist - np.array([0, 0, dz]) + Rp @ np.array([ox + 0.1 * dz * (1 if j else -1) * 0.3, 0, 0])
                    q2 = f.surface_point(o, kd, t_max=9.0)
                    if q2 is not None:
                        pts.append(q2 + grad(f, q2) * 0.32)
                tube(f, pts, rf(0.3), k=0.06)
                e = pts[-1]
                f.add(Torus(e + np.array([0, 0, 0.35]), (0, 0, 1.0), 0.3, rf(0.15)), k=0.03)  # whipping
                for t_ in (-0.25, 0.0, 0.25):  # frayed end
                    f.add(Cone(e, e + np.array([t_ * 0.7, 0, -0.8]) + kd * 0.1, rf(0.17), rf(0.15)), k=0.04)
    # ---- head, face, hair
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face + must + must_det:
        f.apply(q, op, k)
    for op, q, k in hair:
        f.apply(q, op, k)
    if not config.FDM:  # deeper furrows on the bald forehead and age lines
        for z in (1.45, 1.75):  # higher up the bald forehead (old_face cuts the lower ones)
            pts = [P((x, -1.95 + 0.2 * x * x - 0.1 * (z - 1.05), z + 0.06 * math.cos(x * 3))) for x in np.linspace(-0.9, 0.9, 7)]
            for a_, b_ in zip(pts[:-1], pts[1:]):
                f.sub(Cone(a_, b_, 0.06 * hs), k=0.03)
        for sx in (-1, 1):
            f.sub(Cone(P((sx * 0.5, -2.35, -0.85)), P((sx * 0.95, -2.15, -1.6)), 0.065 * hs), k=0.04)
    # ---- beard: from the jaw down the front to the belt, strand clumps over it
    chin = P((0, -1.85, -1.95))
    zb = waist[2] + 0.4
    fyb = _n(Rc @ np.array([0, -1.0, 0]) * np.array([1, 1, 0]))
    sideb = np.cross((0, 0, 1.0), fyb)
    beard_ax = []
    n_b = 8
    for i in range(n_b):
        t = i / (n_b - 1)
        z = chin[2] + 0.4 - (chin[2] + 0.4 - zb) * t
        if i == 0:
            q = chin
        else:
            o = np.array([pel[0] + 0.15 * math.sin(t * 2.5), pel[1] - 1.0, z])
            q = f.surface_point(o, fyb, t_max=12.0)
        if q is None:
            continue
        beard_ax.append((q, (1.9 - 1.35 * t ** 1.3) * s, (1.05 - 0.45 * t) * s))
    Mb = np.stack([sideb, fyb, np.array([0, 0, 1.0])], 1)
    for i, (q, w, dep) in enumerate(beard_ax):
        # the top mass sits back against the chin (pushed forward it jutted out like a lower jaw
        # in front of the moustache)
        f.add(Ellipsoid(q + fyb * (dep * (0.6 if i else 0.05)), (w, dep * (1.0 if i else 0.8), 1.15), Mb), k=0.7)
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 1.05, -1.45, -1.55)), np.array([0.6, 0.65, 0.95]) * hs, Rh), k=0.4)
    f.add(Ellipsoid(P((0, -1.75, -2.2)), np.array([1.35, 0.85, 1.05]) * hs, Rh), k=0.5)  # full beard over the jaw and chin
    f.add(Ellipsoid(P((0, -2.3, -2.0)), np.array([1.0, 0.55, 0.8]) * hs, Rh), k=0.35)  # beard under the moustache, flush with its ends
    f.add(Ellipsoid(P((0, -2.15, -2.75)), np.array([1.15, 0.6, 0.8]) * hs, Rh), k=0.4)  # ... and on down to the strands
    if len(beard_ax) > 2:
        m = len(beard_ax)
        for j, a0 in enumerate(np.linspace(-1.2, 1.2, 12)):
            pts = []
            for i, (q, w, dep) in enumerate(beard_ax):
                if i == 0:
                    continue  # strands start below the chin, under the moustache
                t = i / (m - 1)
                a = a0 * (1 - 0.7 * t) + 0.15 * math.sin(3 * t + j)
                d = fyb * math.cos(a) + sideb * math.sin(a) * 1.4
                sp = f.surface_point(q + fyb * dep * 0.6 - d * 0.1, _n(d), t_max=4.0)
                if sp is not None:
                    pts.append(sp - _n(d) * 0.08)
            if len(pts) > 2:
                rr = [max((0.32 - 0.18 * (i / (len(pts) - 1)) ** 1.5) * s, config.fdm_pick(0.32, 0.5)) for i in range(len(pts))]
                tube(f, pts, rr, k=config.fdm_pick(0.1, 0.25))
        e = beard_ax[-1][0] + fyb * 0.3
        f.add(Cone(e, e - np.array([0, 0, 0.9]), 0.5 * s, config.fdm_pick(0.38, 0.6)), k=0.25)
    # ---- crook, charm, hands
    T, tip, dt, Ck = crook(f, B, ax_s, L_staff, rs, seed)
    charm(f, tip, seed)
    INFO["hook_top"] = float((Ck + ax_s * 1.75)[2] - H)
    for op, q, k in fb_l + fd_l + fb_r + fd_r:
        f.apply(q, op, k)
    for sx in (-1, 1):  # bony wrists into the fists
        f.add(Cone(J[("wrist", sx)], hp_l if sx == 1 else hp_r, 0.55 * s, 0.6 * s), k=0.25)
    # ---- slippers under the hem
    for (x, y, yaw) in ((1.7, -3.2, 15), (-1.9, -2.6, -18)):
        fw = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.0])
        c0 = np.array([x, y, H + 0.55])
        f.add(Ellipsoid(c0, (0.9, 1.35, 0.6), _basis((0, 0, 1), fw)), k=0.3)
        f.add(Ellipsoid(c0 + fw * 1.1 + np.array([0, 0, 0.0]), (0.75, 0.9, 0.5), _basis((0, 0, 1), fw)), k=0.25)
    for op, q, k in base_props(H, seed):
        f.apply(q, op, k)
    for (x, y, r) in ((5.5, -6.0, 0.6), (6.3, -4.9, 0.45), (-7.0, 3.6, 0.55), (4.2, 6.5, 0.5)):  # pebbles
        f.add(Ellipsoid((x, y, H + 0.05), (r * 1.2, r, r * 0.6)), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m_body


def base_props(H, seed):
    """A cloth bundle tied at the top, sitting on the ground beside his left foot."""
    rf = config.r_feature
    c = np.array([6.0, 1.8, H])
    ops = [("add", Ellipsoid(c + np.array([0, 0, 1.1]), (1.8, 1.5, 1.25)), 0.35),  # the sack
           ("add", Cone(c + np.array([0, 0, 2.0]), c + np.array([0, 0, 2.55]), 0.5, 0.4), 0.2),  # gathered neck
           ("add", Torus(c + np.array([0, 0, 2.2]), (0, 0, 1.0), 0.45, rf(0.22)), 0.05)]  # tie
    for a in (0.6, 2.4):  # two knotted corners
        d = np.array([math.cos(a), math.sin(a), 0.6])
        ops.append(("add", Ellipsoid(c + np.array([0, 0, 2.55]) + d * 0.5, (0.45, 0.32, 0.3), _basis(_n(d), (0, 0, 1.0))), 0.12))
    if not config.FDM:
        for a in np.radians(np.arange(0, 360, 45)):  # folds pulled up into the tie
            d = np.array([math.cos(a), math.sin(a), 0])
            ops.append(("sub", Cone(c + d * 1.55 + np.array([0, 0, 0.9]), c + d * 0.55 + np.array([0, 0, 2.0]), 0.09), 0.05))
    return ops


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/village_elder.py",
#  "items": [
#   {"id": "detail:village_elder", "name": "Village Elder", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/village_elder.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bald", "beard", "hunched", "moustache", "robe"],
#     "gear": ["charm", "crook", "rope belt"],
#     "pose": ["stooped"],
#     "race": ["human"],
#     "role": ["elder"]}}
#  ]}
# ///
