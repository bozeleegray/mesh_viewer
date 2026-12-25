"""Giant Scorpion (new monster), Large, 50 mm base: a desert scorpion braced on eight legs, pincers
raised and open, the tail arched high over its back with the sting poised to strike forward.

Body: a cephalothorax under a carapace plate with a median eye pair on a tubercle and three lateral
eyes either side of the front edge, small chelicerae in front; a seven-segment mesosoma of
overlapping tergite plates, each with a raised rear lip and a keel line; a five-segment tail
(metasoma) of keeled, waisted segments arching up and forward, ending in a bulbous telson and a
curved sting.

Pedipalps: femur, patella and a heavy chela (a swollen hand with a fixed finger and a movable
finger, open, each tapering and lined with a row of teeth on the inner edge).

Legs: four per side, each coxa, femur, patella, tibia and tarsus with joint swellings, knees high,
the feet set wide on the sand with a pair of small claws.

Base (packed earth, a desert floor): a ribcage and long bone half sunk in sand, pebbles and a
dropped curved dagger.

Realism pass: legs and palps are chains of podomeres (detailed/arthro.py): each segment narrow at its
base, swelling to a belly and ending in a slightly flared rim, meeting the next at a narrow articular
membrane instead of a ball joint, flattened and keeled. The four leg pairs now radiate from the
prosoma (front pair reaching forward, back pair back, knees high), with trochanter, femur, patella,
tibia, basitarsus and tarsus, pedal spurs, tarsal claws and macrosetae; before, they stood in a
parallel comb. The body is carried low and flat: a subquadrate, granular carapace with a notched front
edge, superciliary ridges and furrows; tergites with granular median and submedian keels over a
softer belly that shows as the pleural membrane. The metasoma segments lengthen toward the sting
(segment V longest) and carry dorsal keels; a bulbous vesicle, a long down-curved aculeus and a
subaculear tubercle. Chelae: a swollen, keeled manus and two curved fingers with denticle rows.

Detail pass (#55, Personal#648): shorter, thicker legs (femur 3.2, patella 2.5, tibia 3.1 mm at the
front pair, was 4.2/2.9/3.5) with a rake that changes from pair to pair (the front femora rise steeply,
the back ones lie lower and trail); a granular manus and a raised condyle at the movable finger's hinge;
a ring of articular membrane at each tail joint and granules along the tail's dorsal keels (resin); a
granular vesicle; a sagging pleural fold along each side of the mesosoma. Base: wind ripples in three
drifts, a round shield half sunk on its rim (boss, rivets, iron rim, plank seams), a desiccated shrub of
forking, leafless twigs, and a larger curved dagger with finials on the guard, a wire-bound grip and a
round pommel.

Detail pass 2 (#55): the tail segments are rounded squares in section (`square` in detailed/arthro.py),
with the keels along the corners. Underneath: five sternite plates with grooves between them and spiracle
slits, the genital operculum, and a pair of pectines (a spine with a row of teeth; the spine alone on FDM).

Engraved HP 52 (SRD 5.1 Giant Scorpion).

Conventions: millimetres, Z up, the scorpion faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.folk import Torus
from detailed.arthro import Podomere, jointed_ops
from detailed.canine import _n
from detailed.giant_spider import _limb_points
from detailed.parts import bezier_tube_ops, bone_ops, rib_ops

META = {"name": "Giant Scorpion", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "giant scorpion", "creature_type": "beast", "role": "predator",
        "weapons": ["pincers", "sting"], "gear": ["bones", "dagger"], "armor": "none",
        "features": ["carapace", "pincers", "stinger", "segmented tail", "eight legs"], "pose": "sting raised"}
TOP = None


def _frame(ax, up=(0, 0, 1.0)):
    ax = _n(ax)
    u = np.asarray(up, float)
    if abs(ax @ _n(u)) > 0.95:
        u = np.array([0, 1.0, 0])
    x = _n(np.cross(u, ax))
    return np.stack([x, np.cross(ax, x), ax], 1)


def _gran(prim, seed, amp):
    """Granular cuticle: fine low noise over a plate (resin only)."""
    if config.FDM or amp <= 0:
        return prim
    n = Noise3(0.32, seed)
    return Displace(prim, lambda X, Y, Z: amp * n(X, Y, Z), amp)


def _tail_points(p0, angles, lens):
    pts = [np.asarray(p0, float)]
    for a, L in zip(angles, lens):
        r = math.radians(a)
        pts.append(pts[-1] + L * np.array([0.0, math.cos(r), math.sin(r)]))
    return pts


def build(seed=52):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.11, 0.12))
    rf = config.r_feature
    z0 = H + 4.5  # body height: a scorpion is flat and carried low
    gamp = 0.05
    ops = []
    # ---- prosoma: a flat, subquadrate carapace, narrower in front, its front edge notched
    ops.append(("add", _gran(Ellipsoid((0, -3.7, z0 + 0.1), (5.1, 3.4, 1.75)), seed, gamp), 0.0))
    ops.append(("add", _gran(Ellipsoid((0, -7.6, z0 + 0.05), (4.1, 3.3, 1.6)), seed + 1, gamp), 1.6))
    ops.append(("add", Ellipsoid((0, -5.4, z0 - 0.9), (4.0, 4.6, 1.1)), 0.8))  # sternal mass under the plate
    ops.append(("add", Ellipsoid((0, -7.3, z0 + 1.55), (0.95, 1.15, 0.65)), 0.35))  # ocular tubercle
    for sx in (-1, 1):
        # chelicerae: small pincers tucked under the front edge
        cc = np.array([sx * 1.05, -10.7, z0 - 0.35])
        ops.append(("add", Ellipsoid(cc, (0.85, 1.15, 0.7)), 0.3))
        ops.append(("add", Cone(cc + (0, -0.8, 0.1), cc + (-sx * 0.35, -1.7, 0.0), config.r_haft(0.35), rf(0.2)), 0.08))
    # ---- mesosoma: seven tergite plates, broadest at the fourth, the seventh tapering into the tail;
    # a softer belly beneath shows as the pleural membrane along the sides
    ter = []
    for i in range(7):
        y = -0.8 + i * 2.0
        w = (5.0, 5.3, 5.5, 5.6, 5.5, 5.0, 3.7)[i]
        hz = 1.55 - 0.03 * i
        ter.append((y, w))
        ops.append(("add", _gran(Ellipsoid((0, y, z0 + 0.2 - 0.05 * i), (w, 1.32, hz)), seed + 2 + i, gamp), 0.35))
    ops.append(("add", Ellipsoid((0, 5.6, z0 - 0.55), (4.6, 8.0, 1.25)), 1.0))  # belly / pleural membrane
    for sx in (-1, 1):  # the pleural fold: a soft, sagging roll of membrane between tergites and sternites
        ops.append(("add", Cone((sx * 4.7, -0.9, z0 - 0.45), (sx * 5.3, 6.0, z0 - 0.6), 0.55, 0.6), 0.4))
        ops.append(("add", Cone((sx * 5.3, 6.0, z0 - 0.6), (sx * 3.4, 11.6, z0 - 0.35), 0.6, 0.45), 0.4))
    # ---- metasoma: five keeled segments, each longer than the last, arching up and forward; the
    # dorsal side (outside of the arch) carries the paired keels
    tail = _tail_points((0, 12.4, z0 + 0.2), (28, 68, 102, 138, 172), (2.9, 3.3, 3.7, 4.1, 4.9))
    radii = [(1.95, 2.05, 1.8), (1.8, 1.95, 1.75), (1.75, 1.9, 1.7), (1.7, 1.85, 1.65), (1.65, 1.8, 1.6)]
    curl_c = np.array([0, 14.6, z0 + 5.2])

    def dorsal(i):
        a, b = tail[i], tail[i + 1]
        d = _n(b - a)
        o = 0.5 * (a + b) - curl_c
        return _n(o - d * (o @ d))
    prof = [(ra, rm, rb, 0.55) for ra, rm, rb in radii]
    # detail pass 2: the segments are rounded squares in section, as a real scorpion's, with the
    # four keels running along the corners
    jointed_ops(ops, tail, prof, up=dorsal, flat=0.88, k_base=0.6, k_rest=0.05,
                keels=config.fdm_pick(4, 0), keel_amp=config.fdm_pick(0.16, 0.0), square=3.4, keel_phase=math.pi)
    # telson: a bulbous vesicle and a long curved aculeus with a small tubercle under its base
    d5 = _n(tail[5] - tail[4])
    up5 = dorsal(4)
    tc = tail[5] + d5 * 2.1
    ops.append(("add", _gran(Ellipsoid(tc, (1.95, 1.85, 2.5), np.stack([np.cross(up5, d5), up5, d5], 1)), seed + 30, 0.06), 0.45))  # vesicle
    a0 = tc + d5 * 2.0 - up5 * 0.45
    a1 = a0 + d5 * 1.9 - up5 * 0.4
    a2 = a1 + d5 * 0.4 - up5 * 2.1
    ops += bezier_tube_ops(a0, a1, a2, 0.9, config.r_haft(0.28), n=12, k=0.08)  # aculeus curving down
    ops.append(("add", Cone(tc + d5 * 1.6 - up5 * 1.4, tc + d5 * 2.2 - up5 * 1.85, 0.4, rf(0.18)), 0.15))  # subaculear tubercle
    # ---- pedipalps: trochanter, femur, patella (keeled, flattened), then the chela: a swollen keeled
    # hand with two curved fingers, open
    claws = []
    for sx in (-1, 1):
        pp = [np.array([sx * 3.3, -9.6, z0 - 0.2]), np.array([sx * 5.0, -10.8, z0 + 0.7]),
              np.array([sx * 9.3, -10.4, z0 + 2.1]), np.array([sx * 9.9, -14.7, z0 + 2.7])]
        jointed_ops(ops, pp, [(1.0, 1.1, 0.95, 0.5), (0.95, 1.1, 0.9, 0.45), (0.95, 1.15, 0.95, 0.5)],
                    flat=0.78, k_base=0.4, keels=config.fdm_pick(4, 0), keel_amp=config.fdm_pick(0.12, 0.0))
        hax = _n(np.array([-sx * 0.28, -1.0, 0.04]))
        m0 = pp[-1] + hax * 0.2
        m1 = m0 + hax * 4.0
        man = Podomere(m0, m1, 1.05, 2.5, 1.5, 0.5, up=(0, 0, 1.0), flat=0.72, neck=0.8, rim=1.0,
                       keels=config.fdm_pick(5, 0), keel_amp=config.fdm_pick(0.14, 0.0))
        ops.append(("add", _gran(man, seed + 20 + sx, 0.07), 0.25))
        ops.append(("add", Sphere(pp[-1], 0.75), 0.15))
        side_in = np.array([-sx * 1.0, 0, 0])
        side_in = _n(side_in - hax * (side_in @ hax))
        fb = m1 - hax * 0.4 + side_in * 0.55
        mb = m1 - hax * 0.6 - side_in * 0.6
        f1 = fb + hax * 2.1 + side_in * 0.15
        f2 = fb + hax * 3.9 - side_in * 0.55  # fixed finger, its tip curving in to meet the other
        g1 = mb + hax * 1.7 - side_in * 1.2
        g2 = mb + hax * 3.5 - side_in * 0.4  # movable finger, swung open
        ops += bezier_tube_ops(fb, f1, f2, 0.78, config.r_haft(0.3), n=9, k=0.12)
        ops += bezier_tube_ops(mb, g1, g2, 0.74, config.r_haft(0.3), n=9, k=0.12)
        claws.append(((fb, f1, f2), (mb, g1, g2), sx, side_in))
    # ---- legs: four per side radiating from the prosoma, the front pair reaching forward and the
    # back pair back; trochanter, femur up to a high knee, patella, tibia, basitarsus and tarsus
    legs = []
    for sx in (1, -1):
        for j, (yh, yaw, ys, fe, pe) in enumerate(((-7.2, -56, -10, 44, 2), (-5.6, -22, -5, 40, -2),
                                                   (-4.0, 18, 6, 36, -6), (-2.4, 50, 9, 32, -10))):
            s = 1.0 + 0.1 * j
            pts = _limb_points((sx * 3.1, yh, z0 - 0.7), sx, yaw, ys,
                               [1.1, 3.2 * s, 2.5 * s, 3.1 * s, 2.2 * s, 1.4 * s], [12, fe, pe, -52], H + 0.5,
                               tar_rel=30.0) if sx > 0 else None
            if sx < 0:  # mirror of the left leg (x -> -x)
                pts = [p * np.array([-1.0, 1, 1]) for p in legs[j][0]]
            prof = [(0.95, 1.0, 0.9, 0.5), (0.9, 1.08, 0.86, 0.45), (0.84, 0.94, 0.78, 0.5), (0.74, 0.8, 0.64, 0.5),
                    (0.55, 0.58, 0.5, 0.5), (0.47, 0.5, 0.45, 0.5)]
            jointed_ops(ops, pts, prof, flat=[1.0, 0.75, 0.82, 0.82, 0.9, 1.0], k_base=0.35,
                        keels=[0, 2, 2, 2, 0, 0] if not config.FDM else 0, keel_amp=0.09)
            ft = pts[-1]
            dt = _n(pts[-1] - pts[-2])
            for cs in (-1, 1):  # paired tarsal claws
                cl = _n(dt + np.array([0, 0, -0.6]) + _n(np.cross(dt, (0, 0, 1.0))) * cs * 0.6)
                ops.append(("add", Cone(ft, ft + cl * 0.75, config.r_haft(0.3), rf(0.12)), 0.04))
            legs.append((pts, sx))
    f = field_from_ops(ops, h, pad=1.4)
    # ---- details: eyes and superciliary ridges, carapace furrows, tergite keels and lips, pedal spurs,
    # macrosetae, chela denticles
    for sx in (-1, 1):
        f.add(Sphere((sx * 0.42, -7.55, z0 + 2.15), 0.36), k=0.05)  # median eyes
        f.add(Cone((sx * 0.95, -8.2, z0 + 1.9), (sx * 0.95, -6.6, z0 + 2.0), rf(0.22)), k=0.12)  # superciliary ridge
        for k in range(3):
            f.add(Sphere((sx * (3.0 + 0.42 * k), -10.0 + 0.4 * k, z0 + 0.75), 0.25), k=0.04)  # lateral eyes
    f.sub(Sphere((0, -11.3, z0 + 0.9), 0.9), k=0.3)  # notch in the front edge
    if not config.FDM:
        f.sub(Cone((0, -6.4, z0 + 1.75), (0, -1.0, z0 + 1.8), 0.16), k=0.1)  # median furrow
        for sx in (-1, 1):
            f.sub(Cone((sx * 1.4, -5.6, z0 + 1.6), (sx * 3.6, -2.0, z0 + 1.2), 0.15), k=0.1)  # posterolateral furrows
    for i, (y, w) in enumerate(ter):
        if i < 6:
            p = f.surface_point((0, y + 1.05, z0), (0, 0, 1), t_max=6.0)
            if p is not None:
                f.add(Cone(p + (-w * 0.8, 0.1, -0.45), p + (w * 0.8, 0.1, -0.45), config.fdm_pick(0.26, 0.4)), k=0.15)  # rear lip
        if not config.FDM:
            for xk in (-1.6, 0.0, 1.6):  # median and submedian keels, granular
                a = f.surface_point((xk, y - 0.8, z0), (0, 0, 1), t_max=6.0)
                b = f.surface_point((xk, y + 0.85, z0), (0, 0, 1), t_max=6.0)
                if a is not None and b is not None:
                    f.add(Cone(a, b, 0.17 if xk else 0.2), k=0.08)
    # ---- detail pass 2: the underside. Five sternite plates under mesosoma segments III-VII, separated
    # by grooves, each of the first four with a pair of spiracle slits; the genital operculum behind the
    # last coxae; and the pectines, a pair of comb organs spreading out and back from behind it, each a
    # jointed spine with a row of teeth along its rear edge.
    bot = lambda x, y: f.surface_point((x, y, z0), (0, 0, -1), t_max=4.0)  # the belly's underside
    st_y = [3.2, 5.2, 7.2, 9.2, 11.0]
    for j, y in enumerate(st_y):
        w = (3.6, 3.9, 3.9, 3.6, 2.6)[j]
        p = bot(0.0, y)
        if p is None:
            continue
        f.add(Ellipsoid(p + (0, 0, 0.12), (w, 0.95, 0.28)), k=0.25)  # plate
        if j < 4:
            if not config.FDM:
                for sx in (-1, 1):  # spiracles: short oblique slits
                    q = bot(sx * w * 0.6, y)
                    if q is not None:
                        f.sub(Ellipsoid(q, (0.42, 0.14, 0.2), rot_matrix(0, 0, sx * 25)), k=0.03)
            g = [bot(x, y + 1.0) for x in np.linspace(-w * 0.9, w * 0.9, 7)]
            g = [q for q in g if q is not None]
            for a_, b_ in zip(g[:-1], g[1:]):
                f.sub(Cone(a_, b_, config.fdm_pick(0.16, 0.3)), k=0.05)  # groove between plates
    po = bot(0.0, 0.2)
    if po is not None:
        f.add(Ellipsoid(po + (0, 0, 0.05), (1.0, 0.6, 0.25)), k=0.15)  # genital operculum
        for sx in (-1, 1):
            r0 = po + (sx * 0.5, 0.9, -0.05)
            r1 = r0 + (sx * 2.6, 1.0, 0.1)
            sp = config.fdm_pick(0.26, 0.5)
            f.add(Cone(r0, r1, sp, sp * 0.85), k=0.1)  # the pecten's spine
            if config.FDM:
                continue  # FDM: the spine alone, the teeth are under 1 mm
            dd = _n(r1 - r0)
            back = _n(np.cross(dd, (0, 0, sx * 1.0)))
            if back[1] < 0:
                back = -back
            for t in np.linspace(0.12, 0.95, 8):
                c = r0 + (r1 - r0) * t
                f.add(Cone(c, c + back * 0.75 + np.array([0, 0, -0.05]), rf(0.17), rf(0.12)), k=0.02)  # teeth
    for pts, sx in legs:  # pedal spurs at the basitarsus / tarsus joint, a few macrosetae on the tibia
        q = pts[-2]
        dt = _n(pts[-1] - pts[-2])
        for cs in (-1, 1):
            sp = _n(dt + np.array([0, 0, -0.5]) + _n(np.cross(dt, (0, 0, 1.0))) * cs * 0.9)
            f.add(Cone(q, q + sp * 0.55, rf(0.18), rf(0.1)), k=0.03)
        if not config.FDM:
            a, b = pts[3], pts[4]
            d = _n(b - a)
            for t in (0.3, 0.55, 0.8):
                base = a + (b - a) * t
                ln = _n(np.array([0, 0, -1.0]) - d * d[2] + d * 0.6)
                f.add(Cone(base, base + ln * 0.75, rf(0.12), rf(0.08)), k=0.02)
    for fx, mv, sx, side_in in claws:  # the hinge knuckle of the movable finger: a raised condyle
        f.add(Sphere(mv[0] - side_in * 0.35 + np.array([0, 0, 0.35]), 0.72), k=0.25)
    for i in range(1, 5):  # tail joints: a pale, wrinkled articular membrane ring between segments
        d = _n(tail[i + 1] - tail[i - 1])
        f.add(Torus(tail[i], d, radii[i][0] * 0.78, config.fdm_pick(0.32, 0.5)), k=0.12)
    if not config.FDM:  # granules along the tail's dorsal keels
        for i in range(5):
            a, b = tail[i], tail[i + 1]
            d = _n(b - a)
            up = dorsal(i)
            sd = _n(np.cross(d, up))
            for cs in (-0.45, 0.45):
                for t in np.linspace(0.22, 0.82, 4):
                    o = a + (b - a) * t
                    p = f.surface_point(o, _n(up + sd * cs), t_max=4.0)
                    if p is not None:
                        f.add(Sphere(p, 0.3), k=0.06)
    for fx, mv, sx, side_in in claws:  # denticle rows along the cutting edges
        for (p0, p1, p2), sgn in ((fx, -1), (mv, 1)):
            for t in np.linspace(0.12, 0.85, 7):
                q = (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2
                f.add(Cone(q, q + side_in * sgn * 0.62 * (1.1 - 0.5 * t), rf(0.17), rf(0.1)), k=0.03)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(tc, (0, 0, 1), t_max=6.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- sand: half-sunk ribcage and long bone, pebbles, a curved dagger
    T = H + 0.1
    gops = []
    for i in range(4):
        gops += rib_ops((-14.0 + 1.4 * i, 13.0 + 0.2 * i, T), rot_matrix(0, 90, 70), 3.2, 0.1, 2.4, r=0.4)
    gops.append(("add", Cone((-14.6, 12.0, T + 0.2), (-9.4, 14.2, T + 0.2), 0.55), 0.1))  # spine
    gops += bone_ops((10.0, 14.0, T + 0.4), (16.0, 9.0, T + 0.4), r=0.55, knob=0.9)
    dc = np.array([13.0, -15.5, T + 0.5])  # curved dagger (a scimitar-like khanjar), 1.5x
    prev = None
    for t in np.linspace(0, 1, 10):
        q = dc + np.array([-6.8 * t, 2.1 * t * t, 0])
        if prev is not None:
            gops.append(("add", Box((prev + q) / 2, (0.65 * (1.2 - t) + 0.35, np.linalg.norm(q - prev) / 2 + 0.1, config.fdm_pick(0.35, 0.5)), 0.1,
                                    np.stack([np.cross((0, 0, 1.0), _n(q - prev)), _n(q - prev), (0, 0, 1.0)], 1)), 0.05))
        prev = q
    gops.append(("add", Cone(dc + (0.3, -2.0, 0), dc + (-0.3, 2.0, 0), 0.55), 0.05))  # guard
    for e in ((0.3, -2.0, 0), (-0.3, 2.0, 0)):
        gops.append(("add", Sphere(dc + e, 0.75), 0.05))  # guard finials
    gops.append(("add", Cone(dc + (0.4, 0, 0), dc + (3.8, -0.3, 0), 0.62, 0.58), 0.05))  # grip
    for t in (0.3, 0.55, 0.8):
        gops.append(("add", Torus(dc + np.array([0.4 + 3.4 * t, -0.3 * t, 0]), (1.0, -0.09, 0), 0.62, 0.3), 0.03))  # grip wire
    gops.append(("add", Sphere(dc + (4.3, -0.35, 0), 0.85), 0.05))  # pommel
    # a round shield half sunk in the sand, tipped up on its rim: boss, rim and planks
    sc = np.array([-16.5, -5.0, H + 1.6])
    sn = _n(np.array([0.55, -0.15, 0.82]))
    gops.append(("add", Ellipsoid(sc, (4.6, 4.6, config.fdm_pick(0.6, 0.85)), _frame(sn)), 0.1))
    gops.append(("add", Torus(sc + sn * 0.3, sn, 4.25, 0.5), 0.1))  # iron rim
    gops.append(("add", Sphere(sc + sn * 0.35, 1.25), 0.25))  # boss
    for k in range(6):  # rivets round the boss
        a = k * math.pi / 3
        fr = _frame(sn)
        q = sc + sn * 0.55 + fr[:, 0] * 1.9 * math.cos(a) + fr[:, 1] * 1.9 * math.sin(a)
        gops.append(("add", Sphere(q, 0.32), 0.05))
    if not config.FDM:
        fr = _frame(sn)
        for o in (-2.2, -0.9, 0.9, 2.2):  # plank seams
            gops.append(("sub", Cone(sc + sn * 0.6 + fr[:, 0] * o + fr[:, 1] * 3.8, sc + sn * 0.6 + fr[:, 0] * o - fr[:, 1] * 3.8, 0.12), 0.04))
    # a desiccated shrub: a gnarled stump with forking, leafless twigs
    rng = np.random.default_rng(seed)
    st = np.array([17.0, -4.5, H])

    def twig(a, d, L, r, depth):
        b = a + d * L
        gops.append(("add", Cone(a, b, config.r_haft(r), config.r_haft(r * 0.75)), 0.08))
        if depth > 0:
            for sgn in (-1, 1):
                nd = _n(d + np.array([rng.uniform(-0.6, 0.6), rng.uniform(-0.6, 0.6), 0.1]) + sgn * _n(np.cross(d, (0.3, 0.2, 1.0))) * 0.7)
                twig(b, nd, L * 0.7, r * 0.78, depth - 1)
    gops.append(("add", Ellipsoid(st + (0, 0, 0.3), (1.4, 1.2, 0.9)), 0.2))  # root crown
    for k in range(4):
        a = k * math.pi / 2 + 0.4
        twig(st + (0, 0, 0.6), _n(np.array([math.cos(a) * 0.6, math.sin(a) * 0.6, 1.0])), 2.6, 0.62, 2)
    # wind ripples in the sand: low parallel crests in two drifts
    for (cx, cy, R, ang) in ((-5.0, -12.5, 7.5, 20.0), (8.0, 6.5, 7.0, 35.0), (-14.5, 8.5, 5.0, 25.0)):
        ca, sa = math.cos(math.radians(ang)), math.sin(math.radians(ang))

        def rip(X, Y, Z, cx=cx, cy=cy, R=R, ca=ca, sa=sa):
            r2 = ((X - cx) ** 2 + (Y - cy) ** 2) / (R * R)
            w = np.clip(1.0 - r2, 0.0, 1.0)
            u = (X - cx) * ca + (Y - cy) * sa
            crest = 0.5 + 0.5 * np.sin(u * 2 * math.pi / 1.6)
            return np.maximum(Z - (H - 0.3 + w * (0.3 + 0.38 * crest ** 2)), (np.sqrt(r2) - 1.0) * R)
        gops.append(("add", Func(rip, (cx - R, cy - R, H - 0.5), (cx + R, cy + R, H + 0.5)), 0.2))
    for (x, y, r) in [(-12.0, -11.0, 0.9), (4.0, 20.0, 0.7), (19.0, 2.0, 0.8), (-6.0, -20.0, 0.6), (-19.0, 4.0, 0.7)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the telson above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_scorpion.py",
#  "items": [
#   {"id": "detail:giant_scorpion", "name": "Giant Scorpion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/giant_scorpion.jpg", "hp": 52, "armor_class": 15, "challenge": 3.0, "stat_block": "Giant Scorpion (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["desert", "forest", "jungle", "shadowfell"],
#     "features": ["carapace", "eight legs", "pincers", "segmented tail", "stinger"],
#     "gear": ["bones", "dagger"],
#     "pose": ["sting raised"],
#     "race": ["giant scorpion"],
#     "role": ["predator"],
#     "weapons": ["pincers", "sting"]}}
#  ]}
# ///
