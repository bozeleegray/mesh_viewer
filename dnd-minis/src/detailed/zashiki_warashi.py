"""Zashiki-warashi, Small, 25 mm base: the parlour child of Japanese (Iwate) folklore, a house spirit that looks
like a five- or six-year-old child with a bobbed haircut and red face, in a little kimono, who plays pranks in the
inner tatami rooms of old houses; a house it lives in prospers, and a house it leaves falls to ruin. The child
stands on the tatami beside a folded screen, bouncing a temari ball, a toy spinning top and a kendama on the mat,
grinning mischievously, its little footprints left in the ash of the hearth.

Built directly as one signed-distance field in the 25 mm frame: a small child in a short patterned kimono with an
obi tied in a bow at the back, wide sleeves, bare legs and little geta; a round face with a bobbed okappa haircut
and straight-cut fringe, big eyes and a grin; one hand raised above a temari ball with stitched bands, the other
holding a pinwheel; a folded byobu screen, a spinning top and a kendama on the mat; a sunken irori hearth.

Base (flagstone): a tatami room floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Zashiki-warashi", "diam": 25.0, "size": "S", "height": 12.0, "color": (180, 70, 70)}
TAGS = {"category": "monster", "race": "zashiki_warashi", "creature_type": "fey", "role": "house spirit",
        "weapons": [], "gear": ["temari ball", "pinwheel", "spinning top", "kendama"], "armor": "none",
        "features": ["child", "bobbed hair", "kimono", "toys"],
        "pose": "bouncing a temari ball on the tatami"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _cyl(c, r, z0, z1):
    return Func(lambda X, Y, Z: np.maximum(np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r, np.maximum(Z - z1, z0 - Z)),
                (c[0] - r - 0.1, c[1] - r - 0.1, z0 - 0.1), (c[0] + r + 0.1, c[1] + r + 0.1, z1 + 0.1))


def build(seed=3535):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.065))
    G = H + 0.2
    # ---- round tatami floor with mat seams and a sunken hearth
    f.add(_cyl((0, 0), R_top - 1.2, G - 0.7, G + 0.5), k=0.1)
    for x in (-3.5, 3.5):
        f.sub(Box(np.array([x, 0, G + 0.5]), (0.25, 11, 0.2), 0.05), k=0.03)
    T = G + 0.5
    hc = np.array([5.5, 4.5])
    f.sub(Box(np.array([hc[0], hc[1], T]), (2.0, 2.0, 0.55), 0.1), k=0.05)  # irori pit
    f.add(Box(np.array([hc[0], hc[1], T - 0.5]), (2.0, 2.0, fp(0.15, 0.3)), 0.05), k=0.02)
    for (dx, dy) in ((0, 2.35), (0, -2.35)):
        f.add(Box(np.array([hc[0] + dx, hc[1] + dy, T + 0.1]), (2.7, fp(0.35, 0.47), fp(0.3, 0.46)), 0.08), k=0.03)  # wood frame
    for (dx, dy) in ((2.35, 0), (-2.35, 0)):
        f.add(Box(np.array([hc[0] + dx, hc[1] + dy, T + 0.1]), (fp(0.35, 0.47), 2.7, fp(0.3, 0.46)), 0.08), k=0.03)
    for (dx, dy) in (((-0.6, -0.8), (0.4, -0.2), (-0.2, 0.7)) if not config.FDM else ()):  # little footprints in the ash
        f.sub(Ellipsoid(np.array([hc[0] + dx, hc[1] + dy, T - 0.35]), (0.3, 0.45, 0.15 if rf(0.15) == 0.15 else 0.2)), k=0.02)
    f.add(Cone(np.array([hc[0], hc[1], T - 0.35]), np.array([hc[0], hc[1] + 0.4, T + 0.6]), 0.5, 0.42), k=0.1)  # embers / kettle stand
    # ---- folded byobu screen behind: framed panels, hinges, a raised landscape of mountains, clouds and a pine
    pth = fp(0.34, 0.56)
    panels = []
    for j in range(4):
        a = math.radians(25 if j % 2 == 0 else -25)
        x0 = -6.8 + 2.3 * j
        c = np.array([x0, 6.4 + (0.45 if j % 2 else 0.0), T + 3.4])
        Rp = rot_matrix(0, 0, math.degrees(a))
        f.add(Box(c, (1.15, pth, 3.4), 0.05, Rp), k=0.03)
        fr = c + Rp @ np.array([0, -pth, 0.15])
        if not config.FDM:
            f.sub(Box(fr, (0.9, 0.06, 2.95), 0.03, Rp), k=0.02)  # recessed panel inside a raised frame
        panels.append((c, Rp))
        pk = [(-0.2, -0.9, 1.0), (0.4, -0.3, 1.4), (-0.4, -1.2, 0.8), (0.3, -0.6, 1.2)][j]
        f.add(Ellipsoid(fr + Rp @ np.array([pk[0], 0.02, pk[1]]), (0.85, 0.14, pk[2]), Rp), k=0.15)  # mountain
        f.add(Ellipsoid(fr + Rp @ np.array([-pk[0] * 0.8, 0.02, -1.9]), (0.8, 0.12, 0.5), Rp), k=0.15)  # foothill
        f.add(Ellipsoid(fr + Rp @ np.array([0.1 - 0.3 * (j % 2), 0.02, 1.6 - 0.2 * j]), (0.75, 0.12, fp(0.22, 0.3)), Rp), k=0.1)  # cloud band
    pc_, Rp_ = panels[3]
    pb = pc_ + Rp_ @ np.array([-0.3, -pth, -2.6])
    f.add(Tube([pb, pb + Rp_ @ np.array([0.2, 0, 1.8])], [fp(0.17, 0.3), fp(0.14, 0.28)]), k=0.05)  # pine trunk in relief
    for zz, w in ((0.9, 0.6), (1.4, 0.45), (1.8, 0.3)):
        f.add(Ellipsoid(pb + Rp_ @ np.array([0.2, 0.02, zz]), (w, 0.12, 0.2), Rp_), k=0.08)  # pine boughs
    for j in range(3):  # hinges between the panels
        q = (panels[j][0] + panels[j + 1][0]) / 2
        for zz in (-2.2, 2.2):
            f.add(Box(q + np.array([0, -0.1, zz]), (0.35, fp(0.3, 0.46), 0.25), 0.05), k=0.03)
    # ---- the child
    cc = np.array([-0.8, -0.5])
    for sx in (-1, 1):  # bare legs and little geta
        ft = np.array([cc[0] + sx * 0.6, cc[1] - 0.1, T])
        f.add(Box(ft + np.array([0, -0.1, 0.25]), (0.45, 0.85, fp(0.25, 0.46)), 0.1), k=0.03)  # geta
        f.add(Tube([ft + np.array([0, 0, 0.5]), ft + np.array([0, 0.1, 2.8])], [fp(0.42, 0.48), fp(0.48, 0.52)]), k=0.15)
    f.add(Dress((cc[0], cc[1], T), 1.35, 1.15, T + 5.2, T + 2.2, flare=0.2, folds=(0.18, 9), hem_amp=0.1, bead=fp(0.25, 0.45), seed=seed), k=0.2)  # short kimono
    f.add(Ellipsoid(np.array([cc[0], cc[1], T + 5.4]), (1.3, 1.05, 1.3)), k=0.5)  # chest
    f.add(Torus(np.array([cc[0], cc[1], T + 4.6]), (0, 0, 1), 1.2, fp(0.38, 0.48)), k=0.2)  # obi
    for sx in (-1, 1):  # big obi bow at the back
        f.add(Ellipsoid(np.array([cc[0] + sx * 0.8, cc[1] + 1.4, T + 4.8]), (0.85, fp(0.35, 0.47), 0.55), rot_matrix(0, sx * 15, 0)), k=0.1)
    f.add(Sphere(np.array([cc[0], cc[1] + 1.3, T + 4.75]), 0.4), k=0.05)
    for sx in (-1, 1):  # crossed collar
        f.add(Tube([np.array([cc[0] + sx * 0.6, cc[1] - 0.6, T + 6.4]), np.array([cc[0] - sx * 0.2, cc[1] - 1.05, T + 5.2])], [fp(0.22, 0.47)] * 2), k=0.08)
    # kasuri pattern: small woven splashes dotted over the kimono
    for zi, zz in enumerate(np.arange(T + 2.7, T + 5.0, 0.55)):
        dep = T + 5.2 - zz
        for ai in range(10):
            th = (ai + 0.5 * (zi % 2)) * 2 * math.pi / 10
            r0 = 1.0 / math.sqrt((math.sin(th) / 1.35) ** 2 + (math.cos(th) / 1.15) ** 2) + 0.2 * dep
            q = np.array([cc[0] + r0 * math.sin(th), cc[1] - r0 * math.cos(th), zz])
            if config.FDM:
                f.add(Ellipsoid(q, (0.3, 0.2, 0.15), rot_matrix(0, 0, -math.degrees(th))), k=0.08)  # raised kasuri splash
            else:
                f.sub(Ellipsoid(q, (0.2, 0.1, 0.07), rot_matrix(0, 0, -math.degrees(th))), k=0.02)
    # tasuki cord crossing the back to tie up the sleeves
    for sx in (-1, 1):
        f.add(Tube(spline([np.array([cc[0] + sx * 1.05, cc[1] - 0.4, T + 6.25]), np.array([cc[0] + sx * 0.7, cc[1] + 1.0, T + 5.85]),
                           np.array([cc[0] - sx * 0.7, cc[1] + 1.05, T + 4.95]), np.array([cc[0] - sx * 1.25, cc[1] + 0.2, T + 4.75])], 2), [fp(0.17, 0.47)] * 7), k=0.08)
    # arms in wide sleeves: right hand raised over the ball, left holds a pinwheel
    hands = []
    for sx in (-1, 1):
        sh = np.array([cc[0] + sx * 1.2, cc[1], T + 6.1])
        if sx < 0:
            el = sh + np.array([-0.8, -0.8, -0.9])
            hd = el + np.array([-0.2, -1.1, 0.1])
        else:
            el = sh + np.array([0.9, -0.4, -1.0])
            hd = el + np.array([0.3, -0.9, 0.7])
        f.add(Tube([sh, el], [0.55, 0.55]), k=0.2)
        f.add(Ellipsoid(el + np.array([0, 0.2, -0.45]), (0.55, 0.6, 0.65)), k=0.25)  # sleeve, tied up short by the tasuki
        f.add(Tube([el, hd], [fp(0.3, 0.52), fp(0.28, 0.5)]), k=0.1)
        hands.append(hd)
    # right hand: palm up, the temari ball just caught on the bounce, fingers curling round it
    hr = hands[0]
    f.add(Ellipsoid(hr, (0.38, 0.42, 0.24)), k=0.1)  # palm
    bl = hr + np.array([0, -0.15, 0.95])
    f.add(Sphere(bl, 0.8), k=0.05)
    for n in ((0, 0, 1), (1, 0, 0.3), (-1, 0, 0.3)):  # stitched bands
        f.add(Torus(bl, n, 0.8, fp(0.14, 0.2)), k=0.02)
    if not config.FDM:
        for k_ in range(3):
            a = math.radians(-50 + 50 * k_)
            d = np.array([math.sin(a), -math.cos(a), 0])
            f.add(Tube(spline([hr + d * 0.3, hr + d * 0.6 + np.array([0, 0, 0.3]), bl + d * 0.75 + np.array([0, 0, -0.2])], 2), [0.27] * 5), k=0.05)  # fingers
        f.add(Tube([hr + np.array([0.3, 0.1, 0.05]), bl + np.array([0.75, 0.15, -0.25])], [0.28, 0.27]), k=0.05)  # thumb
    else:
        f.add(Ellipsoid(hr + np.array([0, -0.05, 0.2]), (0.55, 0.55, 0.35)), k=0.15)  # cupped hand
    # left hand round the pinwheel stick
    pw = hands[1]
    top = pw + np.array([0.1, -0.2, 2.4])
    sd_ = _n(top - pw)
    f.add(Tube([pw + np.array([0, 0, -0.3]), top], [fp(0.27, 0.5)] * 2), k=0.05)
    f.add(Ellipsoid(pw + np.array([0.15, 0.1, 0]), (0.32, 0.3, 0.38)), k=0.08)  # back of the hand
    if config.FDM:
        f.add(Sphere(pw, 0.5), k=0.1)
    else:
        for k_ in range(3):
            f.add(Torus(pw + sd_ * (0.3 * (k_ - 1)), sd_, 0.32, 0.27), k=0.04)  # fingers round the stick
    for j in range(4):  # vanes: paper folded and curled forward into loops
        a = j * math.pi / 2 + 0.3
        d = np.array([math.cos(a), 0, math.sin(a)])
        sd = np.array([-math.sin(a), 0, math.cos(a)])
        w = np.array([0, -1.0, 0])
        V = spline([top + d * 0.15, top + d * 0.8 - sd * 0.1, top + d * 1.3 + sd * 0.25 + w * 0.35, top + d * 1.05 + sd * 0.6 + w * 0.8,
                    top + d * 0.55 + sd * 0.45 + w * 0.75], 3)
        f.add(Tube(V, np.linspace(fp(0.34, 0.52), fp(0.28, 0.5), len(V)).tolist()), k=0.08)
    f.add(Sphere(top + np.array([0, -0.3, 0]), 0.36), k=0.03)  # pin
    # ---- head: round face, bobbed okappa hair with a straight fringe
    hd_c = np.array([cc[0], cc[1] - 0.15, T + 8.1])
    f.add(Tube([np.array([cc[0], cc[1], T + 6.3]), hd_c + np.array([0, 0, -1.0])], [0.5, 0.5]), k=0.2)
    f.add(Ellipsoid(hd_c, (1.45, 1.35, 1.5)), k=0.2)
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - hd_c[0]) ** 2 / 1.75 ** 2 + (Y - hd_c[1] - 0.25) ** 2 / 1.7 ** 2 + (Z - hd_c[2] - 0.2) ** 2 / 1.8 ** 2) - 1.0,
                                          np.maximum((hd_c[2] - 0.75) - Z, -(Y - (hd_c[1] - 0.6)) - 1.2 * np.clip(Z - (hd_c[2] + 0.45), 0, None) * 0 - (Z < hd_c[2] + 0.45) * 0.0)),
               hd_c - 2.2, hd_c + 2.2), k=0.1)  # bob: cut level at the jaw, fringe straight across
    f.sub(Box(hd_c + np.array([0, -1.6, -0.15]), (1.1, 0.45, 0.6), 0.1), k=0.08)  # face window below the fringe
    hcen = hd_c + np.array([0, 0.25, 0.2])
    hr_ = np.array([1.75, 1.7, 1.8])
    gr = fp(0.07, 0.12)
    for ai in range(26):  # strand grooves running down from the crown to the cut
        ph = -math.pi + (ai + 0.5) * 2 * math.pi / 26
        if abs(ph) < 0.62:
            continue  # the fringe has its own
        P = []
        for t in np.linspace(0.3, 2.1, 8):
            dr = np.array([math.sin(t) * math.sin(ph), -math.sin(t) * math.cos(ph), math.cos(t)])
            P.append(hcen + dr * hr_ * 1.02)
        f.sub(Tube(P, [gr] * len(P)), k=0.03)
    for x in np.linspace(-0.95, 0.95, 8):  # fringe strands
        f.sub(Tube([hd_c + np.array([x, -1.62, 1.2]), hd_c + np.array([x, -1.38, 0.5])], [gr, gr]), k=0.03)
    PP = [hcen + _n(np.array([0.4, -math.cos(s_), math.sin(s_)])) * hr_ * 1.0 for s_ in np.linspace(0.5, 1.9, 8)]
    f.sub(Tube(PP, [fp(0.1, 0.14)] * len(PP)), k=0.03)  # side part
    f.add(Torus(np.array([hd_c[0], hd_c[1] + 0.25, hd_c[2] - 0.72]), (0, 0, 1), 1.48, fp(0.16, 0.46)), k=0.1)  # turned-under ends at the jaw-level cut
    f.sub(Box(hd_c + np.array([0, -1.7, -0.6]), (1.0, 0.6, 0.9), 0.1), k=0.05)  # keep the face clear of the cut roll
    for sx in (-1, 1):
        e = hd_c + np.array([sx * 0.5, -1.3, -0.1])
        f.add(Sphere(e, 0.28), k=0.03)  # big eyes
        f.sub(Sphere(e + np.array([0, -0.22, 0]), fp(0.15, 0.18)), k=0.02)
        f.add(Sphere(hd_c + np.array([sx * 0.75, -1.05, -0.65]), 0.3), k=0.1)  # round cheeks
    f.sub(Ellipsoid(hd_c + np.array([0, -1.35, -0.75]), (0.45, 0.25, 0.12 if rf(0.12) == 0.12 else 0.18)), k=0.04)  # grin
    HEAD_TOP = float(hd_c[2] + 2.0 - H)
    # ---- toys on the mat: spinning top and kendama
    tp = np.array([3.0, -4.5, T])
    f.add(Cone(tp + np.array([0, 0, 0.1]), tp + np.array([0, 0, 1.0]), 0.3, 0.9), k=0.05)
    f.add(Tube([tp + np.array([0, 0, 1.0]), tp + np.array([0, 0, 1.7])], [fp(0.3, 0.46)] * 2), k=0.03)
    kd = np.array([-5.0, -4.0, T + 0.4])
    f.add(Tube([kd + np.array([-1.4, 0, 0]), kd + np.array([1.0, 0, 0])], [fp(0.35, 0.5)] * 2), k=0.03)  # ken
    f.add(Tube([kd + np.array([-0.4, -0.7, 0]), kd + np.array([-0.4, 0.7, 0])], [fp(0.4, 0.5)] * 2), k=0.03)  # cross piece
    f.add(Sphere(kd + np.array([2.2, -1.0, 0.25]), 0.65), k=0.03)  # tama
    f.add(Tube(spline([kd + np.array([1.0, 0, 0]), kd + np.array([1.6, -0.7, -0.2]), kd + np.array([2.0, -1.0, 0])], 2), [fp(0.3, 0.5)] * 5), k=0.03)  # string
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
    """Top of the child's head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/zashiki_warashi.py",
#  "items": [
#   {"id": "detail:zashiki_warashi", "name": "Zashiki-warashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/zashiki_warashi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bobbed hair", "child", "kimono", "toys"],
#     "gear": ["kendama", "pinwheel", "spinning top", "temari ball"],
#     "origin": ["japanese"],
#     "pose": ["bouncing a temari ball on the tatami"],
#     "race": ["zashiki_warashi"],
#     "role": ["house spirit"]}}
#  ]}
# ///
