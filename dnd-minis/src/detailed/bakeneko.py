"""Bakeneko, Small, 25 mm base: the monster cat of Japanese folklore, a house cat grown old and large that gains
uncanny powers: it walks on its hind legs, licks the lamp oil, and dances at night with a tenugui towel tied on its
head. It dances on its hind legs on the tatami beside a toppled andon lamp, a cloth tied over its head, one paw
raised beckoning and the other swinging a fan, its tail curling up, a ghostly will-o'-the-wisp flame floating by.

Built directly as one signed-distance field in the 25 mm frame: tatami floor; the cat standing up on its hind legs
mid-dance: a long furry body, a round head with pointed ears poking through a tied tenugui towel with a knot, big
round eyes with slit pupils, a whiskered muzzle with a little grin, a raised beckoning paw, a folding fan in the
other paw, a long curling tail; a toppled andon lamp with a spilt oil dish; a floating flame (onibi) on a wisp.

Detail pass (#1978): the beckoning paw raised high beside the head (toe beans out) and the fan arm swung out, so
the face reads; combed fur strands with raised calico patches and a chubby pale belly; whiskers incised across
plump cheeks; a pleated fan on ribs and guard sticks with a raised sun, seigaiha waves and a border on its face;
the onibi a flickering ghost flame (teardrop with licking tongues, hollow eyes and mouth) trailing a swirling wispy
tail with a curl; raised polka dots on the tenugui. FDM: the field grows 0.2 mm.

Base (flagstone): a tatami room.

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

META = {"name": "Bakeneko", "diam": 25.0, "size": "S", "height": 13.0, "color": (200, 170, 120)}
TAGS = {"category": "monster", "race": "bakeneko", "creature_type": "monstrosity", "role": "monster cat",
        "weapons": [], "gear": ["polka-dot tenugui", "folding fan"], "armor": "none",
        "features": ["cat on hind legs", "towel on head", "dancing", "beckoning paw", "calico fur",
                     "onibi ghost flame", "toppled andon lamp"],
        "pose": "dancing on its hind legs with a towel on its head"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _cyl(c, r, z0, z1):
    return Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(Z - z1, z0 - Z)),
                (c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1), (c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1))


def build(seed=10505):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.058))
    G = H + 0.2
    # ---- round tatami floor with seams
    f.add(_cyl((0, 0), R_top - 1.2, G - 0.7, G + 0.5), k=0.1)
    for x in (-3.5, 3.5):
        f.sub(Box(np.array([x, 0, G + 0.5]), (0.25, 11, 0.2), 0.05), k=0.03)
    T = G + 0.5
    # ---- the cat dancing on its hind legs
    c = np.array([-0.5, 0.0])
    for (sx, dy, lift) in ((-1, -0.6, 0.0), (1, 0.6, 0.8)):  # hind legs, one lifted mid-step
        ft = np.array([c[0] + sx * 0.9, c[1] + dy, T + lift])
        kn = np.array([c[0] + sx * 1.1, c[1] + dy - 0.8, T + 2.0 + lift * 0.5])
        hp = np.array([c[0] + sx * 0.7, c[1] + 0.3, T + 3.6])
        f.add(Tube([hp, kn, ft + np.array([0, 0.4, 0.4])], [0.9, 0.6, 0.42]), k=0.25)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.25]), (0.45, 0.9, 0.3)), k=0.1)  # long hind paw
    f.add(Ellipsoid(np.array([c[0], c[1] + 0.3, T + 3.8]), (1.4, 1.2, 1.05)), k=0.4)  # haunches
    tc = np.array([c[0], c[1] + 0.1, T + 5.6])
    f.add(Ellipsoid(tc, (1.3, 1.1, 1.9)), k=0.5)  # long furry body
    bl = tc + np.array([0, -0.55, -0.55])
    f.add(Ellipsoid(bl, (1.05, 0.75, 1.15)), k=0.45)  # chubby round belly
    # beckoning paw raised high beside the head (maneki pose), clear of the face
    sh_r = tc + np.array([-1.0, -0.2, 1.2])
    el_r = sh_r + np.array([-1.2, -0.3, 0.4])
    hd_r = el_r + np.array([-0.35, -0.2, 1.65])
    f.add(Tube([sh_r, el_r, hd_r], [0.55, 0.42, 0.4]), k=0.15)
    # fan arm swung out to its left side
    sh_l = tc + np.array([1.0, -0.2, 1.2])
    el_l = sh_l + np.array([1.2, -0.4, -0.7])
    hd_l = el_l + np.array([0.9, -0.5, 0.3])
    f.add(Tube([sh_l, el_l, hd_l], [0.55, 0.42, 0.4]), k=0.15)
    f.add(Sphere(hd_l, 0.45), k=0.1)
    # long curling tail
    tb = np.array([c[0], c[1] + 1.1, T + 3.6])
    Tl = spline([tb, tb + np.array([0.6, 1.8, 0.4]), tb + np.array([1.8, 2.4, 2.6]), tb + np.array([1.2, 1.8, 4.4]), tb + np.array([0.2, 1.4, 4.6])], 3)
    f.add(Tube(Tl, np.linspace(0.58, 0.45, len(Tl)).tolist()), k=0.15)
    # round head
    hc = tc + np.array([0, -0.2, 2.8])
    f.add(Tube([tc + np.array([0, 0, 1.5]), hc + np.array([0, 0.1, -0.7])], [0.7, 0.62]), k=0.3)
    f.add(Ellipsoid(hc, (1.35, 1.2, 1.15)), k=0.3)
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 0.75, -0.55, -0.45]), (0.6, 0.5, 0.45)), k=0.3)  # plump cheeks
    # ---- fur and calico patches on the cat (before the face, towel and props are added)
    idx = np.nonzero(np.abs(f.d) < 0.3)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    rad = np.hypot(P[:, 0] - c[0], P[:, 1] - c[1])
    keep = (P[:, 2] > T + 0.3) & (rad < 4.6)
    P = P[keep]
    idx = tuple(i_[keep] for i_ in idx)
    th = np.arctan2(P[:, 1] - c[1], P[:, 0] - c[0])
    n3 = Noise3(0.5, seed + 3)
    ph = th * 5.5 + 0.45 * n3(P[:, 0], P[:, 1], P[:, 2])
    g = ph - np.floor(ph)
    strand = config.fdm_pick(0.075, 0.09) * (np.abs(g - 0.5) * 2 - 0.5)  # combed strands, broken into clumps
    cut = Noise3(0.35, seed + 4)(P[:, 0], P[:, 1], P[:, 2])
    strand = strand * np.clip(0.6 + cut, 0.2, 1.0)
    pn = Noise3(1.5, seed + 5)(P[:, 0], P[:, 1], P[:, 2])
    patch = np.clip((pn - 0.2) / 0.1, 0.0, 1.0)  # calico patches (raised plateaus for painting)
    belly = (((P[:, 0] - bl[0]) / 1.1) ** 2 + ((P[:, 2] - bl[2]) / 1.3) ** 2 < 1.0) & (P[:, 1] < bl[1] - 0.1)
    patch[belly] = 0.0  # the white belly stays clear
    face = np.linalg.norm((P - (hc + np.array([0, -0.9, -0.2]))) / np.array([1.0, 0.6, 0.8]), axis=1) < 1.0
    strand[face] *= 0.3
    f.d[idx] = (f.d[idx] + strand - config.fdm_pick(0.15, 0.15) * patch).astype(np.float32)
    # beckoning paw with toe beans facing out, tip curled forward
    f.add(Sphere(hd_r, 0.48), k=0.1)
    f.add(Ellipsoid(hd_r + np.array([0, -0.25, 0.4]), (0.38, 0.28, 0.3)), k=0.06)  # curled paw tip
    for dx, dz in ((-0.22, 0.32), (0.0, 0.42), (0.22, 0.32), (0.0, -0.05)):
        f.add(Sphere(hd_r + np.array([dx, -0.46, dz]), rf(0.13) if dz > 0 else rf(0.18)), k=0.03)  # toe beans and pad
    # ---- face
    for sx in (-1, 1):
        f.add(Cone(hc + np.array([sx * 0.75, 0.1, 0.65]), hc + np.array([sx * 1.05, 0.1, 1.8]), 0.5, rf(0.2)), k=0.08)  # pointed ears
        e = hc + np.array([sx * 0.5, -1.0, 0.15])
        f.add(Sphere(e, 0.3), k=0.03)  # big round eyes
        f.sub(Box(e + np.array([0, -0.27, 0]), (0.06 if rf(0.06) == 0.06 else 0.12, 0.1, 0.22), 0.02), k=0.01)  # slit pupils
    f.add(Ellipsoid(hc + np.array([0, -1.05, -0.4]), (0.55, 0.35, 0.35)), k=0.15)  # muzzle
    f.add(Sphere(hc + np.array([0, -1.35, -0.2]), 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)  # nose
    f.sub(Tube([hc + np.array([-0.3, -1.3, -0.6]), hc + np.array([0, -1.38, -0.5]), hc + np.array([0.3, -1.3, -0.6])], [0.08 if rf(0.08) == 0.08 else 0.12] * 3), k=0.01)  # little grin
    # whiskers: fine lines incised across the plump cheeks (raised bars this size hid the face)
    wr = config.fdm_pick(0.075, 0.1)
    for sx in (-1, 1):
        for k_ in range(3):
            q = []
            for xx in np.linspace(0.45, 1.25, 5):
                o = hc + np.array([sx * xx, 0.0, -0.3 - 0.13 * k_ + 0.12 * (xx - 0.45) * (1 - k_)])
                sp = f.surface_point(o, (0, -1, 0), t_max=1.8)
                if sp is not None:
                    q.append(sp + np.array([0, 0.03, 0]))
            if len(q) >= 3:
                f.sub(Tube(q, [wr] * len(q)), k=0.02)
    # tenugui towel tied over the head, ears poking through, knot under the chin, raised polka dots
    tw = hc + np.array([0, 0.15, 0.15])
    TA = np.array([1.5, 1.35, 1.3])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - tw[0]) ** 2 / TA[0] ** 2 + (Y - tw[1]) ** 2 / TA[1] ** 2 + (Z - tw[2]) ** 2 / TA[2] ** 2) - 1.0, (hc[2] + 0.4) - Z),
               hc - 1.8, hc + 1.8), k=0.08)  # towel cap
    side = []
    for sx in (-1, 1):
        S = [hc + np.array([sx * 1.25, -0.2, 0.4]), hc + np.array([sx * 0.9, -0.85, -0.85]), hc + np.array([sx * 0.2, -1.05, -1.25])]
        f.add(Tube(S, [0.3, 0.3, 0.3]), k=0.1)  # towel sides down the cheeks
        side.append(S)
    kt = hc + np.array([0, -1.0, -1.35])
    f.add(Sphere(kt, 0.35), k=0.05)  # knot under the chin
    for sx in (-1, 1):
        f.add(Ellipsoid(kt + np.array([sx * 0.55, -0.15, -0.25]), (0.5, 0.2, 0.3), rot_matrix(0, sx * 30, 0)), k=0.05)  # knot ends
    dr = config.fdm_pick(0.19, 0.24)
    ears = [hc + np.array([sx * 0.85, 0.1, 1.0]) for sx in (-1, 1)]
    for thc, nph, ph0 in ((0.0, 1, 0.0), (0.55, 6, 0.3), (1.0, 9, 0.0), (1.33, 11, 0.15)):
        for j in range(nph):
            phi = ph0 + 2 * math.pi * j / nph
            u = np.array([math.sin(thc) * math.cos(phi), math.sin(thc) * math.sin(phi), math.cos(thc)])
            q = tw + TA * u
            if q[2] < hc[2] + 0.55 or min(np.linalg.norm(q - e_) for e_ in ears) < 0.6:
                continue
            nrm = _n(u / TA)
            f.add(Sphere(q - nrm * 0.07, dr), k=0.03)  # raised polka dot
    for S in side:
        for q in (0.4 * S[0] + 0.6 * S[1], 0.6 * S[1] + 0.4 * S[2]):
            out = _n(np.array([q[0] - hc[0], q[1] - hc[1] - 0.3, 0.0]))
            f.add(Sphere(q + out * 0.22, dr), k=0.03)
    # ---- open folding fan: pleated paper on ribs, a painted sun and waves in relief on its face
    u_ = _n(np.array([0.6, -0.1, 0.8]))  # fan centre line, tilted out to the side
    w_ = _n(np.array([0.0, -1.0, 0.0]) - np.dot(np.array([0.0, -1.0, 0.0]), u_) * u_)  # face normal (towards the viewer)
    v_ = np.cross(w_, u_)
    fp = hd_l + np.array([0.05, -0.25, 0.1])
    FR, FA = 2.1, 0.9
    pt = 0.3  # half thickness of the paper
    ribs = np.linspace(-FA, FA, 11)
    sun = (1.4, -0.38)
    waves = [(1.3, 0.38), (1.62, 0.2), (1.62, 0.56)]

    def fan(X, Y, Z):
        dx, dy, dz = X - fp[0], Y - fp[1], Z - fp[2]
        a = dx * u_[0] + dy * u_[1] + dz * u_[2]
        b = dx * v_[0] + dy * v_[1] + dz * v_[2]
        cc = dx * w_[0] + dy * w_[1] + dz * w_[2]
        r = np.sqrt(a * a + b * b) + 1e-6
        t = np.arctan2(b, a)
        x = t / 0.2
        off = 0.035 * (np.abs(x - np.floor(x) - 0.5) * 4 - 1) * np.clip((r - 0.8) / 0.4, 0, 1)  # accordion pleats
        sect = np.maximum(r - FR, r * (np.abs(t) - FA))
        paper = np.maximum(np.abs(cc - off) - pt, sect)
        # ribs on the back, guard sticks full depth
        dr_ = np.min(np.abs(t[..., None] - ribs), axis=-1) * r
        rib = np.maximum(np.maximum(dr_ - 0.1, r - (FR - 0.08)), np.maximum(-(cc - off) - pt - 0.1, (cc - off)))
        guard = np.maximum(np.maximum(np.minimum(np.abs(t - FA), np.abs(t + FA)) * r - 0.12, r - FR), np.abs(cc) - pt - 0.1)
        # painted relief on the face: sun disc, wave arcs, a border line along the top edge
        P1 = np.stack([r * np.cos(t), r * np.sin(t)])
        sd = np.hypot(P1[0] - sun[0] * math.cos(sun[1]), P1[1] - sun[0] * math.sin(sun[1])) - 0.34
        wv = np.full_like(r, 9.0)
        for (wr, wt) in waves:
            q0, q1 = wr * math.cos(wt), wr * math.sin(wt)
            dd = np.hypot(P1[0] - q0, P1[1] - q1)
            wv = np.minimum(wv, np.maximum(np.abs(dd - 0.22) - 0.055, -((P1[0] - q0) * math.cos(wt) + (P1[1] - q1) * math.sin(wt))))  # seigaiha half-rings
        border = np.maximum(np.abs(r - (FR - 0.17)) - 0.06, r * (np.abs(t) - FA + 0.05))
        mark = np.minimum(np.minimum(sd, wv), border)
        relief = np.maximum(np.maximum(mark, sect), np.maximum((cc - off) - pt - 0.13, -(cc - off)))
        return np.minimum(np.minimum(paper, relief), np.minimum(rib, guard))
    f.add(Func(fan, fp - FR - 0.5, fp + FR + 0.5), k=0.02)
    f.add(Sphere(fp, rf(0.3)), k=0.03)  # pivot rivet
    HEAD_TOP = float(hc[2] + 1.9 - H)
    # ---- toppled andon lamp, spilt oil dish
    al = np.array([5.5, 3.5, T + 0.8])
    f.add(Box(al, (0.9, 0.9, 1.6), 0.1, rot_matrix(70, 0, -30)), k=0.05)
    od = np.array([3.6, 2.0, T])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - od[0]) ** 2 + (Y - od[1]) ** 2) - 0.9, np.abs(Z - od[2] - 0.15) - 0.15),
               od - 1.1, od + 1.1), k=0.03)
    f.add(Ellipsoid(od + np.array([0.9, -0.6, 0.12]), (1.2, 0.8, 0.12 if rf(0.12) == 0.12 else 0.2)), k=0.1)  # spilt oil
    # ---- onibi: a flickering ghost flame trailing a wispy tail down to the mats
    ob = np.array([-5.2, -3.2, T])
    fl = ob + np.array([0.3, -0.2, 5.4])
    fz = Noise3(0.4, seed + 7)
    flick = lambda X, Y, Z: 0.06 * fz(X, Y, Z)
    f.add(Displace(Ellipsoid(fl, (0.95, 0.85, 0.85)), flick, 0.08), k=0.2)  # round flame head
    f.add(Displace(Cone(fl, fl + np.array([-0.1, 0.05, 1.3]), 0.92, 0.6), flick, 0.08), k=0.3)  # teardrop flame body
    tongues = [([fl + np.array([-0.1, 0.05, 1.2]), fl + np.array([0.25, 0.1, 1.9]), fl + np.array([0.0, 0.1, 2.5]), fl + np.array([-0.45, 0.1, 2.9])], [0.6, 0.45, 0.34, 0.3], 0.35),
               ([fl + np.array([-0.65, 0.05, 0.4]), fl + np.array([-0.95, 0.1, 1.0]), fl + np.array([-0.75, 0.1, 1.5])], [0.45, 0.36, 0.3], 0.45),
               ([fl + np.array([0.65, 0.1, 0.5]), fl + np.array([0.95, 0.15, 1.1]), fl + np.array([0.7, 0.2, 1.65])], [0.45, 0.36, 0.3], 0.45)]
    for pts_, rr, kk in tongues:
        Q = spline(pts_, 4)
        rr_ = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rr)), rr)
        f.add(Displace(Tube(Q, [rf(r_) for r_ in rr_]), flick, 0.08), k=kk)  # flickering flame tongues
    for sx in (-1, 1):
        f.sub(Ellipsoid(fl + np.array([sx * 0.32, -0.82, 0.15]), (0.14 if not config.FDM else 0.2, 0.15, 0.2)), k=0.04)  # hollow ghost eyes
    f.sub(Ellipsoid(fl + np.array([0, -0.85, -0.3]), (0.22, 0.15, 0.13 if not config.FDM else 0.18)), k=0.04)  # wailing mouth
    W = spline([fl + np.array([0.1, 0.3, -0.5]), fl + np.array([0.7, 0.7, -1.4]), fl + np.array([0.3, 0.9, -2.5]),
                fl + np.array([-0.6, 0.6, -3.3]), fl + np.array([-0.5, 0.0, -4.3]), ob + np.array([0.2, -0.1, 0.25])], 4)
    f.add(Tube(W, np.linspace(0.75, config.r_haft(0.45), len(W)).tolist()), k=0.25)  # wispy tail, swirling as it fades
    wi = W[len(W) // 3]
    W2 = spline([wi, wi + np.array([-0.7, 0.1, 0.1]), wi + np.array([-1.0, 0.0, 0.7]), wi + np.array([-0.6, -0.1, 0.9])], 3)
    f.add(Tube(W2, np.linspace(0.42, rf(0.3), len(W2)).tolist()), k=0.15)  # a wisp curling off the tail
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of its ears above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bakeneko.py",
#  "items": [
#   {"id": "detail:bakeneko", "name": "Bakeneko", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/bakeneko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["beckoning paw", "calico fur", "cat on hind legs", "dancing", "onibi ghost flame", "toppled andon lamp", "towel on head"],
#     "gear": ["folding fan", "polka-dot tenugui"],
#     "origin": ["japanese"],
#     "pose": ["dancing on its hind legs with a towel on its head"],
#     "race": ["bakeneko"],
#     "role": ["monster cat"]}}
#  ]}
# ///
