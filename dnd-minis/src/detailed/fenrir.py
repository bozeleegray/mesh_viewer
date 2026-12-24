"""Fenrir, Large, 50 mm base: the monstrous wolf of Norse mythology, son of Loki, bound by the gods with
Gleipnir, the fetter the dwarves made from six impossible things, as soft and smooth as a silk ribbon. When
it was laid on him he bit off the hand of Tyr; the gods then wedged a sword in his jaws, its hilt in his
lower jaw and its point against his palate, and there he howls until Ragnarök. Here he stands braced back
against the fetter, head thrown up, jaws propped wide by the sword.

Body on the Dire Wolf's realism kit (`dire_wolf.py`): its canine legs, heavy head, laid-back ears and
regional lock fur, on a bigger, heavier frame: a longer barrel chest, higher withers, a tall shaggy mane
round the raised neck. Pose: fore legs braced forward, hind legs gathered under him, head raised and turned
up at the sky, the tail low and stiff behind.

Built here:
- The sword: a longsword (`arms.longsword`) with its point in the palate and its cross-guard across the
  lower teeth, the grip running down into the lower jaw and the pommel showing under the chin; the jaws
  open 50 degrees round it.
- Gleipnir: a flat, smooth ribbon laid round the neck over the mane, knotted under the throat with two
  short tails, then running taut down between the fore legs to Gjöll, the great rock it is drawn through,
  pinned into the ground by the stone peg Thviti.
- Læðingr and Drómi, the two iron chains he broke before Gleipnir, lie burst on the ground, one each side.

Base (rocky): the island Lyngvi; scattered stones.

FDM: the tail brush keeps its locks but not the V grooves between them (the fins left between grooves
measured below 1 mm), and the chains are bedded into the ground so no thin wedge of air is left under the links.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.arms import longsword
from detailed.bugbear import LockFur, first_hit
from detailed.canine import _basis, _n, fur_pass, surface_details
from detailed.chain_devil import Link, chain
from detailed.dire_wolf import ear_ops, foreleg_ops, head_ops, hindleg_ops, lerp
from detailed.membrane import polyline
from detailed.parts import bezier_tube_ops
from detailed.wolf import paw_ops

META = {"name": "Fenrir", "diam": 50.0, "size": "L", "height": 38.0, "color": (92, 88, 84)}
TAGS = {"category": "monster", "race": "fenrir", "creature_type": "monstrosity", "role": "bound god-beast",
        "weapons": ["bite"], "gear": ["sword in jaws", "fetter", "broken chains", "rock"], "armor": "none",
        "features": ["giant wolf", "shaggy mane", "fangs", "ribbon fetter", "sword gag", "tail", "claws", "fur"],
        "pose": "braced against the fetter, head thrown up, jaws propped open by a sword"}
HEAD_TOP = None
ROCK = ((0.0, -18.6), (4.6, 3.4, 3.2))  # Gjöll: centre (x, y) on the base top, radii


def ribbon(f, pts, norms, width, thick, k=0.06):
    """Flat ribbon through points, its thickness along the given normals: one rounded box per segment."""
    for (a, na), (b, nb) in zip(zip(pts[:-1], norms[:-1]), zip(pts[1:], norms[1:])):
        L = float(np.linalg.norm(b - a))
        if L < 1e-6:
            continue
        n = _n(np.asarray(na) + np.asarray(nb))
        M = _basis(b - a, n)  # columns: width, normal, length
        f.add(Box((a + b) / 2, (width / 2, thick / 2, L / 2 + width * 0.2), min(0.25, thick * 0.4), M), k=k)


def build(seed=4117):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.2
    SH = 2.0  # head scale relative to the wolf kit
    SL = 2.45  # forelegs
    SHL = 2.35  # hind legs
    SP = 2.15  # paws
    rf = config.r_feature
    ops, det = [], []
    # ---- torso: long barrel chest, high withers, the back sloping down to hindquarters gathered under him
    ops += [("add", Ellipsoid((0, -2.2, g + 19.8), (5.5, 8.0, 7.0), rot_matrix(-10, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -6.4, g + 16.4), (3.8, 4.0, 4.4)), 1.8),  # keel of the brisket
            ("add", Ellipsoid((0, -9.0, g + 19.0), (3.3, 2.6, 3.3)), 1.4),  # point of the chest
            ("add", Ellipsoid((0, -5.2, g + 26.0), (3.8, 4.8, 2.8)), 1.6),  # withers
            ("add", Ellipsoid((0, 3.8, g + 19.6), (4.3, 4.2, 4.6), rot_matrix(14, 0, 0)), 1.8),  # last ribs
            ("add", Ellipsoid((0, 7.0, g + 20.0), (3.6, 4.6, 3.3), rot_matrix(-6, 0, 0)), 1.8),  # loin
            ("add", Ellipsoid((0, 11.2, g + 18.6), (4.0, 4.2, 3.9), rot_matrix(-16, 0, 0)), 1.8),  # croup, sloping
            ("sub", Ellipsoid((0, 6.4, g + 12.6), (6.5, 3.2, 3.3), rot_matrix(-18, 0, 0)), 1.4)]  # tuck-up
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 4.0, -5.4, g + 21.6), (2.4, 3.9, 5.2), rot_matrix(-20, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 3.1, 10.0, g + 15.8), (2.4, 4.6, 5.0), rot_matrix(30, 0, 0)), 1.8))  # thighs
    # ---- the neck raised, a tall shaggy mane round it
    neck0, neck1 = np.array([0, -7.4, g + 22.6]), np.array([0, -10.4, g + 29.0])
    ops.append(("add", Cone(neck0, neck1, 4.7, 3.9), 1.4))
    ops.append(("add", Ellipsoid((0, -8.4, g + 25.6), (6.1, 4.6, 6.2), rot_matrix(-35, 0, 0)), 1.6))  # mane mass
    ops.append(("add", Ellipsoid((0, -10.8, g + 20.4), (3.9, 2.8, 3.8)), 1.6))  # chest bib
    # ---- legs (front: point of shoulder, elbow, carpus, pastern end; hind: hip, stifle, hock, pastern end)
    legs = {
        "rf": [(-3.9, -7.6, g + 18.6), (-4.1, -7.5, g + 12.6), (-4.3, -10.4, g + 4.4), (-4.4, -11.7, g + 1.7)],
        "lf": [(3.9, -7.6, g + 18.6), (4.1, -7.6, g + 12.6), (4.3, -10.8, g + 4.4), (4.4, -12.1, g + 1.7)],
        "lh": [(3.4, 11.4, g + 17.8), (3.9, 6.2, g + 11.6), (3.7, 13.6, g + 6.2), (3.6, 12.6, g + 1.5)],
        "rh": [(-3.4, 11.4, g + 17.8), (-3.9, 6.6, g + 11.4), (-3.7, 14.0, g + 6.0), (-3.6, 13.2, g + 1.5)],
    }
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    for key, side, front in (("rf", -1, True), ("lf", 1, True), ("lh", 1, False), ("rh", -1, False)):
        e = np.asarray(legs[key][3], float)
        c = (e[0], e[1] - 0.6, g - 0.12)
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=SP, front=front, side=side, pads=False)
        ops += b
        det += d
    # ---- tail: low and stiff behind him
    tail = [(0, 13.4, g + 20.6), (0.2, 17.4, g + 18.6), (0.5, 19.4, g + 15.2), (0.8, 20.0, g + 11.6)]
    rh = config.r_haft
    ops += bezier_tube_ops(tail[0], (0.05, 15.8, g + 20.2), tail[1], 1.7, 2.3, n=8, k=1.0)
    ops += bezier_tube_ops(tail[1], (0.35, 18.8, g + 17.4), tail[2], 2.35, 2.5, n=7, k=0.5)
    ops += bezier_tube_ops(tail[2], (0.65, 19.9, g + 13.4), tail[3], 2.5, rh(0.9), n=7, k=0.5)
    # ---- head: raised and turned up, the jaws wide
    hc = np.array([0.0, -11.6, g + 31.4])
    hR = rot_matrix(-30.0, 0.0, 4.0)
    hb, hd, info = head_ops(hc, hR, SH, jaw_open=50.0)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=2.6)
    # ---- fur: directional locks graded by region
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 2.0) for k in ("rf", "lf")] + \
         [(lerp(Jn[k][1], Jn[k][2], 0.55), Jn[k][3], 1.9) for k in ("lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.6) for k in ("rf", "lf")] + \
         [(Jn[k][1], lerp(Jn[k][1], Jn[k][2], 0.45), 2.4) for k in ("lh", "rh")]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 2.0)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),  # muzzle: velvet
        LockFur([(hc, info["skull"], 3.2), (info["brow"], info["muzzle0"], 2.0)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.8, 0.1, seed + 1),
        LockFur([(neck0, neck1, 6.4)], (0, 0.6, -0.8), 0.9, 2.8, 0.45, seed + 2),  # the mane: long tiers falling back and down
        LockFur([((0, -11.0, g + 22.6), (0, -10.2, g + 17.4), 3.6)], (0, 0.25, -0.97), 0.8, 2.3, 0.38, seed + 3),  # chest bib
        LockFur([(hc + hR @ (np.array([sx * 1.45, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.55, 1.3, -1.05]) * SH), 1.8)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.7, 1.9, 0.32, seed + 10),  # cheek ruff
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 1.6) for k in ("rf", "lf")] +
                [((sx * 3.1, 13.2, g + 16.6), (sx * 3.6, 10.2, g + 10.8), 2.0) for sx in (-1, 1)],
                (0, 0.25, -1.0), 0.72, 2.1, 0.32, seed + 11),  # feathering and breeches
        LockFur([((0, -5.2, g + 26.6), (0, 6.0, g + 23.4), 3.4)], (0, 0.95, -0.3), 0.7, 1.6, 0.26, seed + 9),  # saddle
        LockFur(UF, (0, 0.3, -1.0), 0.62, 1.4, 0.2, seed + 5),
        LockFur(LF, (0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        LockFur([((sx * 3.1, 10.0, g + 18.2), (sx * 3.7, 7.8, g + 11.8), 3.4) for sx in (-1, 1)], (0, 0.45, -0.9), 0.68, 1.6, 0.24, seed + 7),
        LockFur([(np.asarray(tail[0]), np.asarray(tail[1]), 3.0), (np.asarray(tail[1]), np.asarray(tail[3]), 3.0)],
                (0.05, 0.4, -0.9), 0.85, 2.5, 0.4, seed + 8),
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.7, 1.6, 0.22, seed + 9)
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.6), (info["muzzle0"], info["muzzle1"], 0.9)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # tail brush: long locks parted by twisting V grooves converging on the tip
    tp = polyline([np.asarray(q, float) for q in tail])
    for j in range(0 if config.FDM else 8):  # FDM: no grooves, the locks between them print as fins
        a0 = 2 * math.pi * j / 8
        pts = []
        for u in np.linspace(0.25, 0.97, 15):
            c = tp(u)
            tg = _n(tp(min(u + 0.04, 1.0)) - tp(max(u - 0.04, 0.0)))
            uu, vv, _w = frame(tg)
            a = a0 + 0.5 * u + 0.25 * math.sin(7 * u + j)
            dv = math.cos(a) * uu + math.sin(a) * vv
            hit = first_hit(f, c, dv, t_max=5.0)
            if hit is not None:
                pts.append(hit + dv * config.fdm_pick(0.07, 0.16))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(q0, q1, config.fdm_pick(0.2, 0.3)), k=0.1)
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    # ---- the sword: point in the palate, guard across the lower teeth, pommel under the chin
    st = lambda q: np.array([q[0], q[1] + 0.05 * min(0.0, q[1] + 1.5), q[2]])  # noqa: E731  head_ops' muzzle stretch
    Pu = lambda q: hc + SH * (hR @ st(np.asarray(q, float)))  # noqa: E731
    piv = st(np.array([0, -1.0, -0.9]))
    Rj0 = rot_matrix(50.0, 0, 0)
    Pj = lambda q: hc + SH * (hR @ (piv + Rj0 @ (st(np.asarray(q, float)) - piv)))  # noqa: E731
    tip = Pu((0.0, -4.05, -0.7))
    guard = Pj((0.0, -4.0, -1.05))
    ax = _n(guard - tip)
    blade = float(np.linalg.norm(guard - tip))
    fwd = hR @ np.array([0, -1.0, 0])
    longsword(f, tip, ax, fwd, blade=blade, grip=1.1)
    # ---- Gleipnir round the neck: a smooth flat ribbon laid over the mane, knotted under the throat
    nc = np.array([0, -9.0, g + 26.4])
    nax = _n(neck1 - neck0)
    u0, v0, _w = frame(nax, up=(0, -1.0, 0))
    ring, rn = [], []
    for j in range(36):
        a = 2 * math.pi * j / 36
        dv = math.cos(a) * u0 + math.sin(a) * v0
        hit = first_hit(f, nc, dv, t_max=9.0)
        if hit is None:
            continue
        ring.append(hit - dv * 0.35)
        rn.append(dv)
    tw, tt = config.fdm_pick(2.2, 2.4), config.fdm_pick(0.75, 1.1)
    ribbon(f, ring + ring[:1], rn + rn[:1], tw, tt)
    low = min(range(len(ring)), key=lambda i: ring[i][2] + 0.5 * ring[i][1])  # under the throat
    knot = ring[low] + rn[low] * 0.9
    f.add(Ellipsoid(knot, (1.5, 1.1, 1.2), rot_matrix(-30, 0, 0)), k=0.3)
    for sx in (-1, 1):  # two short tails hanging from the knot
        a = knot + np.array([sx * 0.6, -0.4, -0.5])
        b = knot + np.array([sx * 1.6, -1.2, -3.6])
        ribbon(f, [a, (a + b) / 2 + np.array([sx * 0.3, -0.3, 0]), b], [np.array([0, -1.0, 0.2])] * 3,
               config.fdm_pick(1.6, 1.8), tt)
    # ---- the taut ribbon from the knot down to Gjöll
    (rx, ry), (rax, ray, raz) = ROCK
    end = np.array([rx, ry + 0.6, H + raz * 0.75])
    tpts = [lerp(knot, end, t) for t in np.linspace(0, 1, 12)]
    tn = []
    for t, p in zip(np.linspace(0, 1, 12), tpts):
        d = _n(end - knot)
        side = _n(np.cross(d, (0, 0, 1.0)))
        nrm = _n(np.cross(side, d))
        a = 0.6 * t  # a slight twist along its length
        tn.append(_n(nrm * math.cos(a) + side * math.sin(a)))
    ribbon(f, tpts, tn, config.fdm_pick(3.2, 3.4), tt, k=0.05)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: Gjöll pinned by the peg-stone Thviti, the two burst chains, scattered stones
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.22 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    gops = [("add", Displace(Ellipsoid((rx, ry, H - 0.4), (rax, ray, raz), rot_matrix(0, 0, 8)), crag(Noise3(2.2, seed + 7)), 0.8), 0.0)]
    pc = np.array([rx - 2.2, ry - 0.4, H + raz])
    gops.append(("add", Displace(Cone(pc + np.array([0, 0, -2.0]), pc + np.array([0.4, 0.2, 4.6]), 1.9, 1.2),
                                 crag(Noise3(1.2, seed + 9)), 0.5), 0.3))  # Thviti, driven down into Gjöll
    for (x, y, sx_, sy_, sz_) in [(-16.0, 2.0, 2.4, 2.0, 1.6), (15.0, 12.0, 2.0, 1.7, 1.4), (-13.0, 16.0, 1.6, 1.4, 1.1),
                                  (17.0, -6.0, 1.4, 1.2, 1.0), (-9.0, -19.0, 1.8, 1.5, 1.2)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.4), (sx_, sy_, sz_)), crag(Noise3(1.5, abs(int(x * 7 + y)) + 3)), 0.6), 0.3))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    gf = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 5.0), config.vox(0.11))
    # Læðingr (right) and Drómi (left): heavy iron chains lying slack on the ground, each with a burst link
    size = config.fdm_pick(2.0, 2.2)
    wire = rf(0.2) * size
    zc = H + wire * 0.45  # bedded into the ground, so no thin wedge of air is left under the links
    for pts, burst in (([(-11.5, -10.0), (-14.6, -4.0), (-14.8, 3.0), (-12.4, 8.6)], (-9.6, -15.4)),
                       ([(11.2, -14.0), (13.8, -8.0), (13.2, -1.0), (11.0, 3.6)], (9.8, -16.2))):
        P = [np.array([x, y, zc]) for x, y in pts]
        chain(gf, P, size=size, k=0.03)
        # the burst link: an open C, torn apart beside the chain's end
        b = np.array([burst[0], burst[1], zc])
        lk = Link(b, _n(P[0] - b), np.array([0, 0, 1.0]), (wire + config.fdm_pick(0.22, 0.26)) * size, config.fdm_pick(0.42, 0.5) * size, wire)
        gf.add(lk, k=0.0)
        gf.sub(Sphere(b + _n(P[0] - b) * (lk.hl + lk.r), 0.9 * size * 0.5), k=0.05)  # torn open at the end facing the chain
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground.to_manifold() + gf.to_manifold() + m_body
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
