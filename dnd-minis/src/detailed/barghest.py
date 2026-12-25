"""Barghest, Large, 50 mm base: the monstrous black dog of northern English folklore, chiefly of Yorkshire
(Britannic), a huge black hound with great teeth and claws and eyes as big as saucers. It haunts the
snickelways of York, the ravine of Troller's Gill and the roads round Whitby, and lurks in churchyards;
to see it, or hear its howl, foretells a death. Here it has climbed onto a fallen gravestone in a
churchyard at night, forepaws planted on the slab, hackles up, head low and jaws parted, glaring with its
saucer eyes at whoever came through the gate with a lantern.

Body on the Cù-sìth's frame (`cu_sith.py`): the Dire Wolf's legs and regional lock fur (`dire_wolf.py`)
and the Wolf's long snarling head (`wolf.py`), scaled up for a beast the size of a calf, with a coarse
shaggy coat all over.

Built here:
- The forehand raised: the forelegs reach up onto the fallen slab, so the back slopes down to the
  haunches; the hind feet stay on the flagstones.
- Head: low and thrust forward over the slab, turned a little to its left, the jaws parted; long upper
  and lower fangs.
- Saucer eyes: big domed eyeballs set wide in deep sockets, standing well proud of the face.
- Hackles: a crest of bristling locks standing up along the nape and withers.
- Huge paws with long hooked claws, gripping the edge of the slab.
- Ground (flagstone base): the fallen gravestone, cracked across, with a carved cross and worn lines of
  lettering; an upright headstone behind on the left, leaning, with a round head and an incised cross;
  the dropped lantern on its side; a few loose stones.

FDM: shallower lock tiers, thicker claws, and the carving, crack and lettering cut wider and shallower.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import _n, _tip, fur_pass, surface_details
from detailed.dire_wolf import foreleg_ops, hindleg_ops, lerp
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops
from detailed.wolf import ear_ops, head_ops, paw_ops

META = {"name": "Barghest", "diam": 50.0, "size": "L", "height": 32.0, "color": (66, 64, 72)}
TAGS = {"category": "monster", "race": "barghest", "creature_type": "fiend", "role": "death omen",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["giant dog", "black dog", "shaggy coat", "saucer eyes", "hackles", "fangs", "claws", "fur",
                     "gravestone", "churchyard", "lantern"],
        "pose": "forepaws up on a fallen gravestone, head low, glaring"}
HEAD_TOP = None
SLAB_C = np.array([0.0, -10.6])  # fallen gravestone: centre (x, y) on the base top
SLAB_E = (6.9, 3.7, 1.25)  # its half extents
SLAB_ROT = 6.0  # turned about Z (degrees)
LIFT = 2.15  # the slab top above the base top, less a little texture


def _lift(y):
    """Extra height of the forehand: the whole front of the dog rises toward the slab."""
    return float(np.clip((-y + 9.0) / 18.0, 0.0, 1.0)) * LIFT


def build(seed=4417):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.2
    SH = 2.2  # head scale relative to the wolf kit
    SL = 2.4  # forelegs
    SHL = 2.3  # hind legs
    SP = 2.5  # paws
    rf = config.r_feature
    L = lambda x, y, z: (x, y, z + _lift(y))  # noqa: E731
    ops, det = [], []
    # ---- torso (the Cù-sìth's), the forehand raised toward the slab
    ops += [("add", Ellipsoid(L(0, -3.0, g + 19.4), (4.9, 7.5, 6.5), rot_matrix(-10, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid(L(0, -6.4, g + 15.6), (3.5, 3.8, 4.4)), 1.8),  # deep brisket
            ("add", Ellipsoid(L(0, -9.2, g + 18.8), (3.1, 2.5, 3.2)), 1.4),  # point of the chest
            ("add", Ellipsoid(L(0, -5.0, g + 24.6), (3.5, 4.4, 2.7)), 1.6),  # withers
            ("add", Ellipsoid(L(0, 3.4, g + 20.0), (3.9, 4.0, 4.0), rot_matrix(12, 0, 0)), 1.8),  # last ribs
            ("add", Ellipsoid(L(0, 7.0, g + 20.4), (3.3, 4.4, 3.0), rot_matrix(-4, 0, 0)), 1.8),  # loin
            ("add", Ellipsoid(L(0, 11.0, g + 19.4), (3.8, 4.0, 3.7), rot_matrix(-12, 0, 0)), 1.8),  # croup
            ("sub", Ellipsoid(L(0, 6.0, g + 13.0), (6.5, 3.6, 3.6), rot_matrix(-14, 0, 0)), 1.4)]  # tuck-up
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(L(sx * 3.7, -5.2, g + 20.6), (2.3, 3.7, 5.0), rot_matrix(-18, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid(L(sx * 3.0, 10.0, g + 16.4), (2.4, 4.4, 4.8), rot_matrix(26, 0, 0)), 1.8))  # thighs
    # ---- neck: thrust forward and a little down, the head carried low
    neck0, neck1 = np.array(L(0, -7.8, g + 22.4)), np.array([0, -11.0, g + 22.6 + LIFT])
    ops.append(("add", Cone(neck0, neck1, 4.1, 3.4), 1.4))
    ops.append(("add", Ellipsoid(L(0, -9.2, g + 23.6), (4.7, 3.9, 4.9), rot_matrix(-15, 0, 0)), 1.6))  # ruff
    ops.append(("add", Ellipsoid(L(0, -10.6, g + 19.2), (3.4, 2.6, 3.5)), 1.6))  # chest bib
    # ---- legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    lf = LIFT
    legs = {
        "rf": [(-3.7, -7.4, g + 18.0 + lf), (-3.9, -6.8, g + 12.4 + lf), (-4.0, -8.8, g + 4.6 + lf), (-4.1, -9.8, g + 1.8 + lf)],
        "lf": [(3.7, -7.4, g + 18.0 + lf), (3.9, -7.4, g + 12.4 + lf), (4.0, -9.6, g + 4.6 + lf), (4.1, -10.6, g + 1.8 + lf)],
        "lh": [(3.3, 11.2, g + 18.2), (3.7, 6.4, g + 11.8), (3.6, 13.4, g + 6.2), (3.5, 12.8, g + 1.5)],
        "rh": [(-3.3, 11.2, g + 18.2), (-3.7, 6.8, g + 11.6), (-3.6, 13.8, g + 6.0), (-3.5, 13.2, g + 1.5)],
    }
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    claws = []
    for key, side, front in (("rf", -1, True), ("lf", 1, True), ("lh", 1, False), ("rh", -1, False)):
        e = np.asarray(legs[key][3], float)
        sole = g - 0.12 + (lf if front else 0.0)
        c = (e[0], e[1] - 0.8, sole)
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=SP, front=front, side=side, pads=False)
        ops += b
        det += d
        # long hooked claws over the kit's short ones; on the forepaws they hook over the slab's front edge
        for x in (-0.47, -0.16, 0.16, 0.47):
            y_t = -0.95 if abs(x) < 0.3 else -0.7
            a = np.array([c[0] + x * SP, c[1] + y_t * SP, sole + 0.38 * SP])
            b_ = a + np.array([x * 0.25, -0.75, -0.55 if front else -0.5]) * SP * 0.5
            claws.append((a, b_))
    # ---- tail: thick and shaggy, hanging low and swept a little aside
    tail = [L(0, 13.8, g + 20.4), (0.3, 16.4, g + 18.4), (1.0, 17.8, g + 14.4), (2.0, 17.6, g + 10.2), (3.0, 16.4, g + 7.2)]
    ctrl = [(0, 15.6, g + 20.2), (0.6, 17.6, g + 16.6), (1.4, 18.4, g + 12.2), (2.6, 17.4, g + 8.4)]
    rad = [2.1, 2.2, 2.0, 1.7, 1.3]
    for i in range(4):
        ops += bezier_tube_ops(tail[i], ctrl[i], tail[i + 1], rad[i], rad[i + 1], n=7, k=0.6 if i else 1.0)
    # ---- head: low and thrust forward over the slab, turned a little to its left, the jaws parted
    hc = np.array([0.0, -12.0, g + 22.2 + LIFT])
    hR = rot_matrix(12.0, 0.0, 7.0)
    w = 0.9
    hb, hd, info = head_ops(hc, hR, s=SH, jaw_open=24.0)
    ops += hb
    det += hd
    mh = 0.92
    st = lambda q: np.array([q[0], q[1] + 0.16 * min(0.0, q[1] + 1.5), q[2]])  # noqa: E731  (wolf.head_ops stretch)
    P = lambda q: hc + SH * (hR @ st(np.asarray(q, float)))  # noqa: E731
    piv = np.array([0, -1.0, -0.9])
    Rj0 = rot_matrix(24.0, 0, 0)
    J = lambda q: hc + SH * (hR @ (st(piv) + Rj0 @ (st(np.asarray(q, float)) - st(piv))))  # noqa: E731
    for sx in (-1, 1):  # great fangs, upper and lower
        det.append(("add", Cone(P((sx * 0.5 * mh, -4.05, -0.8)), P((sx * 0.46 * mh, -4.2, -2.15)), rf(0.34 * SH),
                                _tip(0.08 * SH)), 0.05 * SH))
        det.append(("add", Cone(J((sx * 0.4 * mh, -3.95, -1.05)), J((sx * 0.38 * mh, -3.8, -0.1)), rf(0.3 * SH),
                                _tip(0.08 * SH)), 0.05 * SH))
    # saucer eyes: set wide, the sockets carved by surface_details, the eyeballs added after it
    info["eyes"] = [(P((sx * 0.3 * w, -0.9, 0.3)), hR @ _n((sx * 0.78 * w, -1.0, 0.28))) for sx in (-1, 1)]
    f = field_from_ops(ops, h, pad=2.6)
    # ---- fur: coarse and shaggy all over, the hackles standing up along the nape and withers
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.9) for k in ("rf", "lf")] + \
         [(lerp(Jn[k][1], Jn[k][2], 0.55), Jn[k][3], 1.8) for k in ("lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.4) for k in ("rf", "lf")] + \
         [(Jn[k][1], lerp(Jn[k][1], Jn[k][2], 0.45), 2.3) for k in ("lh", "rh")]
    T = [np.asarray(q, float) for q in tail]
    fa = config.fdm_pick(1.0, 0.8)  # FDM: shallower lock tiers
    wither = np.array(L(0, -4.0, g + 26.0))
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.9)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),  # muzzle: short
        LockFur([(hc, info["skull"], 3.0), (info["brow"], info["muzzle0"], 1.9)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.85, 0.1, seed + 1),
        LockFur([(neck0 + np.array([0, 0, 3.0]), wither, 2.8)], (0, 0.45, 0.89), 0.7, 2.0, 0.46, seed + 13),  # hackles: standing up
        LockFur([(neck0, neck1, 5.4)], (0, 0.7, -0.7), 0.9, 2.4, 0.42, seed + 2),  # shaggy ruff
        LockFur([(L(0, -11.0, g + 20.6), L(0, -10.2, g + 15.6), 3.3)], (0, 0.25, -0.97), 0.85, 2.3, 0.38, seed + 3),  # chest bib
        LockFur([(hc + hR @ (np.array([sx * 1.25, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.35, 1.3, -1.05]) * SH), 1.7)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.65, 1.7, 0.3, seed + 10),  # cheek tufts
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 1.5) for k in ("rf", "lf")] +
                [((sx * 3.0, 13.0, g + 17.0), (sx * 3.5, 10.2, g + 11.0), 1.9) for sx in (-1, 1)],
                (0, 0.25, -1.0), 0.75, 2.2, 0.34, seed + 11),  # feathering and breeches
        LockFur([(L(0, -2.0, g + 25.0), L(0, 9.0, g + 23.4), 3.4)], (0, 0.6, -0.8), 0.82, 2.0, 0.32, seed + 9),  # shaggy saddle
        LockFur([(L(sx * 4.3, -3.0, g + 18.6), L(sx * 3.7, 5.0, g + 19.0), 3.0) for sx in (-1, 1)], (0, 0.3, -0.95), 0.8, 2.1, 0.34, seed + 12),  # flanks hang down
        LockFur(UF, (0, 0.3, -1.0), 0.62, 1.5, 0.22, seed + 5),
        LockFur(LF, (0, 0.15, -1.0), 0.4, 0.7, 0.07, seed + 6),
        LockFur([((sx * 3.0, 10.0, g + 18.6), (sx * 3.6, 7.8, g + 12.2), 3.2) for sx in (-1, 1)], (0, 0.45, -0.9), 0.7, 1.7, 0.26, seed + 7),
        LockFur([(T[0], T[2], 2.8), (T[2], T[4], 2.4)], (0.1, 0.2, -0.95), 0.75, 1.9, 0.32, seed + 8),  # tail: locks hang down
    ]
    body_fur = LockFur([], (0, 0.9, -0.4), 0.76, 1.8, 0.26, seed + 9)
    for r_ in regions + [body_fur]:
        r_.amp *= fa
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.6), (info["muzzle0"], info["muzzle1"], 0.9)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    cr0, cr1 = config.fdm_pick(0.34, 0.45), config.fdm_pick(0.1, 0.22)
    for a, b_ in claws:
        f.add(Cone(a, b_, rf(cr0), _tip(cr1)), k=0.1)
    surface_details(f, info)
    for o, d in info["eyes"]:  # the saucer eyes: big domed eyeballs standing well proud of the sockets
        p = f.surface_point(o, d)
        if p is not None:
            n = _n(d)
            f.add(Sphere(p - n * 0.06 * SH, 0.5 * SH), k=0.06)
            f.add(Torus(p - n * 0.06 * SH, n, 0.49 * SH, rf(0.1 * SH)), k=0.08)  # heavy lid rim round each
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: the fallen gravestone, the leaning headstone, the dropped lantern, loose stones
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.22 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    weather = lambda n: (lambda X, Y, Z: 0.1 * n(X, Y, Z))  # noqa: E731
    sR = rot_matrix(0, 0, SLAB_ROT)
    ex, ey, ez = SLAB_E
    sc = np.array([SLAB_C[0], SLAB_C[1], H + LIFT - ez])
    gops = [("add", Displace(Box(sc, (ex, ey, ez), 0.35, sR), weather(Noise3(2.2, seed + 1)), 0.12), 0.0)]
    # the headstone behind on the left: a round-headed slab, leaning back and aside
    hx, hy = -14.4, 11.8
    hRr = rot_matrix(-9.0, 7.0, 24.0)
    hb0 = np.array([hx, hy, H - 0.4])
    hsw, hst, hsh = 3.1, 0.9, 6.4  # half width, half thickness, height of the straight part
    gops += [("add", Displace(Box(hb0 + hRr @ np.array([0, 0, hsh * 0.5]), (hsw, hst, hsh * 0.5), 0.2, hRr),
                              weather(Noise3(1.8, seed + 2)), 0.1), 0.0),
             ("add", Displace(Ellipsoid(hb0 + hRr @ np.array([0, 0, hsh]), (hsw, hst, hsw * 0.62), hRr),
                              weather(Noise3(1.8, seed + 3)), 0.1), 0.15),  # round head
             ("add", Displace(Ellipsoid((hx, hy, H - 0.1), (3.9, 2.4, 0.9)), crag(Noise3(1.6, seed + 4)), 0.4), 0.6)]  # turf at its foot
    # the lantern, dropped on its side at the front right
    lc = np.array([12.8, -12.6, H + 1.15])
    lR = rot_matrix(0, 90.0, -35.0)  # lantern axis (its local Z) lying along the ground
    ax = lR @ np.array([0, 0, 1.0])
    lw = 1.05
    gops += [("add", Box(lc, (lw, lw, 1.55), 0.12, lR), 0.0),  # the body
             ("add", Box(lc - ax * 1.6, (lw + 0.22, lw + 0.22, 0.22), 0.08, lR), 0.05),  # base plate
             ("add", Cone(lc + ax * 1.5, lc + ax * 2.6, lw + 0.25, 0.32), 0.08),  # pyramid roof
             ("add", Torus(lc + ax * 3.05, lR @ np.array([0, 1.0, 0]), 0.5, rf(0.2)), 0.05)]  # carrying ring
    for (x, y, ax_, ay_, az_) in [(16.4, 6.0, 1.5, 1.2, 1.0), (-16.8, -6.4, 1.3, 1.1, 0.9), (9.0, 17.6, 1.2, 1.0, 0.8),
                                  (-6.4, 19.4, 1.0, 0.8, 0.7)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.3), (ax_, ay_, az_)), crag(Noise3(1.5, abs(int(x * 7 + y)) + 3)), 0.5), 0.3))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.8)
    # carving on the slab top: a cross at the head end, worn lines of lettering, and the crack across it
    gw, gd = config.fdm_pick(0.22, 0.38), config.fdm_pick(0.18, 0.14)
    top_z = H + LIFT
    S = lambda x, y: np.array([SLAB_C[0], SLAB_C[1], 0.0]) + sR @ np.array([x, y, 0.0]) + np.array([0, 0, top_z])  # noqa: E731
    cut = [(S(-5.2, -1.8), S(-5.2, 1.8)), (S(-6.2, 0.5), S(-4.2, 0.5))]  # the cross, its head toward the hound's right
    for yy, x0, x1 in ((1.9, -2.6, 0.8), (0.9, -2.8, 1.6), (-0.1, -2.4, 0.2), (-1.1, -2.7, 1.0), (-2.1, -2.2, -0.4)):
        cut.append((S(x0, yy), S(x1, yy)))  # lettering lines, between the paws and under the head
    for a, b_ in cut:
        ground.sub(Cone(a + np.array([0, 0, gw - gd]), b_ + np.array([0, 0, gw - gd]), gw), k=0.04)
    crack = [S(2.6, -3.9), S(3.2, -2.0), S(2.7, -0.4), S(3.6, 1.2), S(3.1, 2.6), S(3.8, 3.9)]
    for a, b_ in zip(crack[:-1], crack[1:]):
        ground.sub(Cone(a + np.array([0, 0, gw * 0.9 - gd]), b_ + np.array([0, 0, gw * 0.9 - gd]), gw * 0.9), k=0.03)
    # incised cross on the headstone's face, toward the hound
    fn = hRr @ np.array([0, -1.0, 0])
    fc = hb0 + hRr @ np.array([0, -hst, hsh * 0.78])
    for a, b_ in ((fc + hRr @ np.array([0, 0, -1.9]), fc + hRr @ np.array([0, 0, 1.6])),
                  (fc + hRr @ np.array([-1.1, 0, 0.5]), fc + hRr @ np.array([1.1, 0, 0.5]))):
        ground.sub(Cone(a - fn * (gw - gd), b_ - fn * (gw - gd), gw), k=0.04)
    # lantern panes: shallow windows in its four side faces
    for v in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0)):
        n_ = lR @ np.array(v, float)
        ground.sub(Box(lc + n_ * lw, (0.62 if v[0] == 0 else 0.25, 0.62 if v[1] == 0 else 0.25, 1.05), 0.08, lR), k=0.04)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + ground.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barghest.py",
#  "items": [
#   {"id": "detail:barghest", "name": "Barghest", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/barghest.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["grassland", "hills", "tomb", "urban"],
#     "features": ["black dog", "churchyard", "claws", "fangs", "fur", "giant dog", "gravestone", "hackles", "lantern", "saucer eyes", "shaggy coat"],
#     "origin": ["britannic"],
#     "pose": ["forepaws up on a fallen gravestone, head low, glaring"],
#     "race": ["barghest"],
#     "role": ["death omen"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
