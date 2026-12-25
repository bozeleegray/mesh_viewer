"""Worg (new monster), Large, 50 mm base. An evil, intelligent wolf of goblin war-bands, built on the
Dire Wolf realism kit (`dire_wolf.py`: stout canine legs, compact paws, the heavy broad-skulled
snarling head, directional lock fur) but posed and dressed differently: stalking, all four paws
planted, the left fore paw stepping out ahead, the head carried low and thrust forward below the
line of the back with the jaws open in a snarl. A worg reads as more intelligent and malevolent
than the dire wolf: a heavy overhanging brow that narrows the eyes, frown furrows between them and
deep wrinkling across the muzzle.

Raised hackles: clumped locks of fur standing up and sweeping back along the spine, rising out of
the neck ruff at the nape, tallest over the shoulders and lying flatter toward the loin. The tail
is a bushy brush, its long locks parted by twisting V grooves converging on the tip.

Gear of a goblin mount: a riveted leather collar with a ring of long conical iron spikes and a
buckle with its tongue at the throat; a hide saddle pad that drapes over the withers and down the
flanks, with a rolled hem round its edge, stitching inside the hem, a pommel roll and cantle and a
rope stirrup loop hanging on each side; a girth strap over the pad round the barrel, with a ring
under the chest.

Rocky base with a gnawed human skull, a long bone, a goblin arrow snapped in two and a torn
harness strap with its buckle. Engraved HP 26 (SRD 5.1 Worg)."""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import LockFur, first_hit
from detailed.biped import rays_points, strap
from detailed.canine import _n, fur_pass, surface_details, surface_groove
from detailed.dire_wolf import ear_ops, foreleg_ops, head_ops, hindleg_ops, lerp
from detailed.membrane import polyline
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops
from detailed.wolf import paw_ops

META = {"name": "Worg", "diam": 50.0, "size": "L", "height": 30.0, "color": (122, 116, 110)}
TAGS = {"category": "monster", "race": "worg", "creature_type": "monstrosity", "role": "mount",
        "weapons": [], "gear": ["spiked collar", "saddle pad", "stirrup loops", "girth strap", "skull", "bone", "broken arrow", "harness strap"], "armor": "none",
        "features": ["snarl", "hackles", "tail", "claws", "fur"], "pose": "stalking"}
HEAD_TOP = None


def ring_ops(c, axis, rx, ry, r, n=28, k=0.15):
    """Closed elliptical band of cones around axis through c (rx along the frame's first axis)."""
    u, v, _w = frame(_n(axis))
    pts = [np.asarray(c, float) + rx * math.cos(a) * u + ry * math.sin(a) * v
           for a in np.linspace(0, 2 * math.pi, n + 1)]
    return [("add", Cone(p0, p1, r), k) for p0, p1 in zip(pts[:-1], pts[1:])], pts[:-1], (u, v)


def build(seed=47):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.14)
    g = H + 0.2
    SH = 1.85
    SL = 2.3
    SHL = 2.25
    SP = 2.05
    rf = config.r_feature
    ops, det = [], []
    # ---- torso: level back, deep chest, a lean tucked-up loin (a hungrier animal than the dire wolf)
    ops += [("add", Ellipsoid((0, -2.5, g + 19.2), (5.0, 7.6, 6.6), rot_matrix(-6, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -6.4, g + 15.8), (3.5, 3.9, 4.2)), 1.8),  # brisket
            ("add", Ellipsoid((0, -9.0, g + 18.2), (3.1, 2.5, 3.0)), 1.4),  # point of the chest
            ("add", Ellipsoid((0, -5.0, g + 24.8), (3.4, 4.8, 2.5)), 1.6),  # withers
            ("add", Ellipsoid((0, 3.6, g + 19.8), (3.8, 4.2, 4.0), rot_matrix(18, 0, 0)), 1.8),  # tuck
            ("add", Ellipsoid((0, 6.8, g + 21.0), (3.2, 4.6, 3.0), rot_matrix(-4, 0, 0)), 1.8),  # loin
            ("add", Ellipsoid((0, 11.4, g + 20.2), (3.7, 4.2, 3.7), rot_matrix(-10, 0, 0)), 1.8)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 3.7, -5.6, g + 20.8), (2.3, 3.9, 5.0), rot_matrix(-22, 0, 0)), 1.4))  # shoulder blades
        ops.append(("add", Ellipsoid((sx * 2.9, 10.4, g + 17.0), (2.2, 4.6, 5.0), rot_matrix(22, 0, 0)), 1.8))  # thighs
    # ---- neck reaching forward and down; the head carried low
    n0, n1 = np.array([0, -7.4, g + 22.2]), np.array([0.2, -11.6, g + 22.8])
    ops.append(("add", Cone(n0, n1, 4.4, 3.6), 1.4))
    ops.append(("add", Ellipsoid((0, -9.8, g + 22.6), (5.4, 4.6, 5.0), rot_matrix(-8, 0, 0)), 1.6))  # ruff mass
    ops.append(("add", Ellipsoid((0, -10.4, g + 18.4), (3.6, 2.8, 3.4)), 1.6))  # chest bib
    # ---- legs: all four planted, the left fore stepping out ahead
    legs = {
        "rf": [(-3.7, -7.6, g + 18.0), (-3.8, -7.4, g + 12.2), (-3.6, -8.4, g + 4.2), (-3.6, -9.6, g + 1.7)],
        "lf": [(3.7, -7.6, g + 18.0), (3.9, -9.0, g + 12.3), (3.8, -12.2, g + 4.3), (3.8, -13.5, g + 1.7)],
        "lh": [(3.2, 11.8, g + 18.6), (3.7, 7.6, g + 12.2), (3.5, 14.6, g + 6.6), (3.4, 14.0, g + 1.6)],
        "rh": [(-3.2, 11.8, g + 18.6), (-3.7, 8.6, g + 12.0), (-3.5, 16.2, g + 6.5), (-3.4, 15.6, g + 1.6)],
    }
    for k in ("rf", "lf"):
        ops += foreleg_ops(legs[k], SL)
    for k in ("lh", "rh"):
        ops += hindleg_ops(legs[k], SHL)
    paws = {"rf": ((-3.6, -10.2, g - 0.12), True, -1), "lf": ((3.8, -14.1, g - 0.12), True, 1),
            "lh": ((3.4, 13.4, g - 0.12), False, 1), "rh": ((-3.4, 15.0, g - 0.12), False, -1)}
    for key, (c, front, side) in paws.items():
        b, d = paw_ops(c, (0, -1, 0), (0, 0, 1), s=SP, front=front, side=side, pads=False)
        ops += b
        det += d
    # ---- tail: held out low and stiff behind, the tip curling down (threat, not fear)
    tail = [(0, 13.2, g + 22.0), (0.2, 16.8, g + 21.0), (0.5, 18.6, g + 18.0), (0.6, 19.0, g + 14.6)]
    ops += bezier_tube_ops(tail[0], (0.1, 15.0, g + 21.8), tail[1], 1.5, 2.1, n=8, k=1.0)
    ops += bezier_tube_ops(tail[1], (0.4, 18.2, g + 20.2), tail[2], 2.3, 2.5, n=7, k=0.5)
    ops += bezier_tube_ops(tail[2], (0.6, 19.1, g + 16.4), tail[3], 2.5, config.r_haft(0.85), n=7, k=0.5)
    # ---- head: low, thrust forward and turned a little to its left, snarling
    hc = np.array([0.5, -14.2, g + 22.6])
    hR = rot_matrix(-2.0, 0.0, 9.0)
    hb, hd, info = head_ops(hc, hR, SH, jaw_open=34.0)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=3.0)
    # ---- fur
    Jn = {k: [np.asarray(p, float) for p in legs[k]] for k in legs}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.9) for k in legs]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 2.5) for k in legs]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 2.0)], hR @ np.array([0, 1.0, 0.3]), 0.34, 0.55, 0.05, seed),
        LockFur([(hc, info["skull"], 3.0), (info["brow"], info["muzzle0"], 1.9)], hR @ np.array([0, 1.0, 0.2]), 0.42, 0.8, 0.1, seed + 1),
        LockFur([(n0, n1, 5.4)], (0, 0.9, -0.4), 0.85, 2.5, 0.4, seed + 2),  # neck ruff
        LockFur([((0, -10.4, g + 21.0), (0, -10.0, g + 16.2), 3.4)], (0, 0.25, -0.97), 0.8, 2.2, 0.36, seed + 3),  # bib
        LockFur([(hc + hR @ (np.array([sx * 1.45, 0.3, -0.9]) * SH), hc + hR @ (np.array([sx * 1.55, 1.3, -1.05]) * SH), 1.7)
                 for sx in (-1, 1)], hR @ _n((0, 1.0, -0.3)), 0.7, 1.9, 0.32, seed + 10),  # cheek ruff
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 1.5) for k in ("rf", "lf")] +
                [((sx * 2.9, 13.6, g + 17.8), (sx * 3.4, 10.6, g + 12.0), 1.9) for sx in (-1, 1)],
                (0, 0.25, -1.0), 0.7, 2.0, 0.3, seed + 11),  # feathering and breeches
        LockFur(UF, (0, 0.3, -1.0), 0.6, 1.4, 0.2, seed + 5),
        LockFur(LF, (0, 0.15, -1.0), 0.38, 0.65, 0.06, seed + 6),
        LockFur([(np.asarray(tail[0]), np.asarray(tail[1]), 2.8), (np.asarray(tail[1]), np.asarray(tail[3]), 2.8)],
                (0.05, 0.6, -0.8), 0.85, 2.4, 0.4, seed + 8),
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.7, 1.6, 0.22, seed + 9)
    quiet = [(info["muzzle1"], info["nose"], 1.4), (info["jaw0"], info["jaw1"], 1.4), (info["muzzle0"], info["muzzle1"], 0.9)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # malevolent face: a heavy brow ridge overhanging each eye (narrowing it), frown furrows between
    # the brows, and deeper transverse wrinkles across the top of the muzzle
    for o, d in info["eyes"]:
        p = f.surface_point(o, d)
        if p is None:
            continue
        upv = hR @ np.array([0, 0, 1.0])
        fwd = hR @ np.array([0, -1.0, 0])
        dn = _n(d)
        Rb = np.stack([_n(np.cross(upv, dn)), dn, upv], 1)
        f.add(Ellipsoid(p + upv * 0.38 * SH - dn * 0.12 + fwd * 0.05, np.array([0.7, 0.38, 0.26]) * SH, Rb), k=0.4)
    brow_c = lerp(info["brow"], hc, 0.25)
    for sx in (-0.28, 0.28):
        surface_groove(f, brow_c, hR @ _n((sx, -0.6, 1.0)), hR @ _n((sx * 1.3, 0.4, 1.0)), 0.12 * SH, 0.06, n=6)
    for t in (0.2, 0.42, 0.64):
        c_ = lerp(info["muzzle0"], info["muzzle1"], t)
        surface_groove(f, c_, hR @ _n((-1.0, 0.1, 0.75)), hR @ _n((1.0, 0.1, 0.75)), 0.1 * SH, 0.06, n=9)
    # tail brush: long locks parted by V grooves running down the tail, twisting toward the tip
    tp = polyline([np.asarray(q, float) for q in tail])
    n_grooves = config.fdm_pick(8, 6)
    for j in range(n_grooves):
        a0 = 2 * math.pi * j / n_grooves
        pts = []
        for uu in np.linspace(0.2, 0.96, 15):
            c_ = tp(uu)
            tg = _n(tp(min(uu + 0.04, 1.0)) - tp(max(uu - 0.04, 0.0)))
            u1, v1, _w = frame(tg)
            a = a0 + 0.5 * uu + 0.25 * math.sin(7 * uu + j)
            dv = math.cos(a) * u1 + math.sin(a) * v1
            hit = first_hit(f, c_, dv, t_max=5.0)
            if hit is not None:
                pts.append(hit + dv * 0.07)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(q0, q1, config.fdm_pick(0.2, 0.22)), k=0.1)
    # an old spear wound: a puckered groove across the right haunch
    surface_groove(f, np.array([0.0, 10.0, g + 19.0]), (-1.0, -0.3, 0.6), (-1.0, 0.4, -0.3), 0.3, 0.12)
    # ---- saddle pad: a hide layer draped over the withers and down the flanks. It is an offset of
    # the smoothed body surface (so the fur does not show through it) inside a mask: between the
    # front and back edges (y), and above the side edges (z).
    PY0, PY1, PZ = -7.0, 2.2, g + 17.6
    X, Y, Z = f.grid()
    sm = gaussian_filter(f.d, 2.5)
    yy = np.broadcast_to(Y, f.d.shape)
    zz = np.broadcast_to(Z, f.d.shape)
    xx = np.broadcast_to(X, f.d.shape)
    region = np.maximum(np.maximum(PY0 - yy, yy - PY1), PZ - zz + 0.25 * np.abs(xx))
    pad_d = np.maximum(sm - config.fdm_pick(0.75, 0.9), region)
    f.d = np.minimum(f.d, pad_d).astype(np.float32)
    # rolled hem round the edge, and stitch holes just inside it
    hem = []
    def hem_hit(y, th):
        dv = np.array([math.sin(th), 0.0, math.cos(th)])
        return first_hit(f, np.array([0.0, y, g + 19.5]), dv, t_max=10.0), dv
    ths = np.radians(np.linspace(-100, 100, 17))
    for th in ths:  # front edge, over the withers
        hem.append(hem_hit(PY0 + 0.25, th))
    for y in np.linspace(PY0 + 0.9, PY1 - 0.9, 7):  # left side edge
        hem.append(hem_hit(y, ths[-1]))
    for th in ths[::-1]:  # back edge
        hem.append(hem_hit(PY1 - 0.25, th))
    for y in np.linspace(PY1 - 0.9, PY0 + 0.9, 7):  # right side edge
        hem.append(hem_hit(y, ths[0]))
    hem = [(p, dv) for p, dv in hem if p is not None]
    for (p0, d0), (p1, d1) in zip(hem, hem[1:] + hem[:1]):
        if np.linalg.norm(p1 - p0) < 3.0:
            f.add(Cone(p0 - d0 * 0.1, p1 - d1 * 0.1, config.fdm_pick(0.48, 0.6)), k=0.15)
    for (p, dv), (q, _) in zip(hem[::2], hem[1::2]):
        c_ = 0.5 * (p + q)
        inward = _n(np.array([0.0, -2.4, g + 26.0]) - c_)
        hit = f.surface_point(c_ + inward * 1.0 - dv * 1.5, dv, t_max=4.0)
        if hit is not None:
            f.sub(Sphere(hit, config.fdm_pick(0.2, 0.3)), k=0.04)
    for yy_, rr, kk in ((-6.0, (2.6, 1.0, 1.0), 0.5), (1.3, (3.0, 1.0, 1.25), 0.5)):  # pommel roll, cantle
        top = first_hit(f, np.array([0.0, yy_, g + 20.0]), (0, 0, 1.0), t_max=14.0)
        if top is not None:
            f.add(Ellipsoid(top + np.array([0, 0, 0.2]), rr, rot_matrix(-15 if yy_ > 0 else 0, 0, 0)), k=kk)
    # rope stirrup loops hanging from the side hems, behind the elbows
    for sx in (-1, 1):
        p, dv = hem_hit(-2.6, ths[-1] if sx > 0 else ths[0])
        if p is None:
            continue
        c_ = p + np.array([sx * 0.7, 0.0, -1.45])
        ring = [c_ + np.array([sx * 0.4 * math.sin(t), 1.0 * math.cos(t), 1.3 * math.sin(t)])
                for t in np.linspace(math.pi / 2, 5 * math.pi / 2, 21)]
        for q0, q1 in zip(ring[:-1], ring[1:]):
            f.add(Cone(q0, q1, config.fdm_pick(0.4, 0.55)), k=0.06)
    # ---- raised hackles: clumped locks standing up and sweeping back along the spine, rising out
    # of the neck ruff at the nape, tallest over the shoulders, lying flatter toward the loin
    rng = np.random.default_rng(seed)
    for i, y in enumerate(np.linspace(-13.2, 5.5, 16)):
        if -7.8 < y < 2.9:
            continue  # under the saddle pad
        for sx in ((-0.75, 0.0, 0.75) if i % 2 else (-0.4, 0.4)):
            o = np.array([sx, y, g + (22.0 if y < -7.0 else 19.0)])  # inside the neck / barrel
            top = first_hit(f, o, (0, 0, 1.0), t_max=12.0)
            if top is None:
                continue
            w = math.sin(math.pi * np.clip((y + 14.0) / 21.0, 0, 1))
            ln = 1.8 + 1.7 * w + rng.uniform(-0.3, 0.3)
            lift = 1.15 - 0.4 * (y > 2.0)
            mid = top + np.array([sx * 0.35, 0.3 * ln, lift * 0.55 * ln])
            tip = mid + np.array([sx * 0.25, 0.5 * ln, lift * 0.2 * ln])
            r0 = config.fdm_pick(0.85, 0.95)
            f.add(Cone(top - np.array([0, 0, 0.7]), mid, r0, config.fdm_pick(0.42, 0.55)), k=0.45)  # a lock: broad root
            f.add(Cone(mid, tip, config.fdm_pick(0.42, 0.55), rf(0.15)), k=0.15)  # tapering to a point
    # girth strap round the barrel behind the elbows, with a ring under the chest
    gc0 = np.array([0.0, -3.6, g + 19.6])
    gu, gv, _gw = frame(_n((0, 1.0, 0.12)))
    girth = rays_points(f, [(gc0, math.cos(a) * gu + math.sin(a) * gv) for a in np.linspace(0, 2 * math.pi, 36, endpoint=False)],
                        off=-0.1, t_max=12.0)
    strap(f, girth, 1.3, config.fdm_pick(0.55, 0.65), closed=True, rivets=0)
    gpts = [p for p, _n_ in girth]
    lo = min(gpts, key=lambda q: q[2])
    f.add(Cone(lo + np.array([0, -0.5, -0.4]), lo + np.array([0, 0.5, -0.4]), 0.9), k=0.1)
    f.sub(Cone(lo + np.array([0, -1, -0.4]), lo + np.array([0, 1, -0.4]), config.fdm_pick(0.4, 0.3)), k=0.05)
    # ---- spiked collar round the neck: a broad riveted band and a ring of conical spikes
    cc = lerp(n0, n1, 0.55) + np.array([0, 0, 0.3])
    axis = _n(n1 - n0)
    band, bpts, (u, v) = ring_ops(cc, axis, 4.9, 5.2, config.fdm_pick(0.75, 0.85), n=32, k=0.25)
    for op, p, k in band:
        f.apply(p, op, k)
    band2, _, _ = ring_ops(cc + axis * 0.9, axis, 4.8, 5.1, config.fdm_pick(0.7, 0.8), n=32, k=0.25)
    for op, p, k in band2:
        f.apply(p, op, k)
    for j, p in enumerate(bpts[::2]):
        out = _n(p - cc)
        base_pt = p + axis * 0.45 + out * 0.5
        if j % 2 == 0:
            f.add(Cone(base_pt, base_pt + out * config.fdm_pick(2.2, 1.8), config.fdm_pick(0.6, 0.8), rf(0.15)), k=0.1)
        else:
            f.add(Sphere(base_pt, config.fdm_pick(0.42, 0.55)), k=0.05)  # rivet
    # buckle at the throat: a square frame with its tongue across, on the lowest point of the band
    bp = min(bpts, key=lambda q: q[2])
    out = _n(bp - cc)
    bt = _n(np.cross(axis, out))
    Rb = np.stack([bt, axis, out], 1)
    bc = bp + out * 0.75 + axis * 0.45
    f.add(Box(bc, (1.05, 0.85, config.fdm_pick(0.3, 0.45)), 0.12, Rb), k=0.08)
    f.sub(Box(bc + out * 0.35, (0.6, 0.42, 0.6), 0.05, Rb), k=0.03)
    f.add(Cone(bc + axis * 0.6 + out * 0.15, bc - axis * 0.55 + out * 0.15, config.fdm_pick(0.22, 0.35)), k=0.05)  # tongue
    # ears last
    for op, p, k in ear_ops(hc, hR, SH):
        f.apply(p, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc + np.array([0, 0, 1.0]), (0, 0, 1))
    global HEAD_TOP
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: rocks, a gnawed skull and a long bone
    crag = lambda n: (lambda X, Y, Z: 0.55 * n(X, Y, Z) - 0.25 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))
    gops = []
    for (x, y, rx, ry, rz) in [(-15.5, -4.0, 2.6, 2.2, 1.8), (14.5, -6.5, 2.2, 1.8, 1.5), (-11.0, 14.0, 2.4, 2.0, 1.6),
                               (15.0, 10.5, 1.6, 1.4, 1.1), (5.5, 19.5, 1.3, 1.1, 0.9)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.4), (rx, ry, rz)), crag(Noise3(1.5, abs(int(x * 7 + y)) + 3)), 0.6), 0.3))
    gops += skull_ops((-9.5, -15.5, H + 1.3), yaw=-35.0, pitch=8.0, roll=12.0, scale=1.25, jaw=False, decay_seed=seed)
    gops += bone_ops((9.0, -16.0, H + 0.5), (16.0, -9.5, H + 0.6), r=0.6, knob=0.95)
    for i in range(4):  # tooth marks on the bone
        q = lerp((9.0, -16.0, H + 0.5), (16.0, -9.5, H + 0.6), 0.3 + 0.12 * i)
        gops.append(("sub", Cone(q + np.array([-0.4, 0.4, 0.9]), q + np.array([0.4, -0.4, 0.9]), 0.22), 0.05))
    # a goblin arrow snapped in two: the fletched half and the head half
    a0, a1 = np.array([-17.0, 4.5, H + 0.45]), np.array([-12.0, 7.5, H + 0.5])
    gops.append(("add", Cone(a0, a1, config.r_haft(0.32)), 0.05))
    ad = _n(a1 - a0)
    an = _n(np.cross(ad, (0, 0, 1.0)))
    for k in range(3):  # fletching: three vanes as thick, tapering fins
        vn = [an, -an, np.array([0, 0, 1.0])][k]
        q0 = a0 + ad * 0.3 + vn * 0.35
        gops.append(("add", Box(q0 + ad * 0.8 + vn * 0.25, (0.25 if k < 2 else 0.25, 0.9, 0.3),
                                0.1, np.stack([np.cross(ad, vn), ad, vn], 1)), 0.05))
    for j in range(3):  # splintered break
        gops.append(("add", Cone(a1, a1 + ad * 0.7 + an * (j - 1) * 0.15, config.fdm_pick(0.3, 0.5), rf(0.12)), 0.03))
    b0, b1 = np.array([-10.5, 12.5, H + 0.45]), np.array([-7.6, 14.2, H + 0.45])
    gops.append(("add", Cone(b0, b1, config.r_haft(0.32)), 0.05))
    bd = _n(b1 - b0)
    gops.append(("add", Cone(b1 - bd * 0.1, b1 + bd * 1.5, config.fdm_pick(0.75, 0.85), rf(0.12)), 0.05))  # leaf head
    # a torn harness strap with a buckle, lying in an S on the rocks
    sp = [np.array([12.0 + 1.6 * t, 14.0 + 2.2 * math.sin(t * 1.4), H + 0.3]) for t in np.linspace(0, 3.0, 8)]
    for q0, q1 in zip(sp[:-1], sp[1:]):
        dd = _n(q1 - q0)
        Rs_ = np.stack([np.cross((0, 0, 1.0), dd), dd, (0, 0, 1.0)], 1)
        gops.append(("add", Box(0.5 * (q0 + q1), (0.75, np.linalg.norm(q1 - q0) / 2 + 0.25, config.fdm_pick(0.32, 0.5)), 0.1, Rs_), 0.05))
    for j in range(3):  # torn end
        gops.append(("add", Cone(sp[-1], sp[-1] + np.array([0.8 + 0.3 * j, (j - 1) * 0.5, 0]), config.fdm_pick(0.3, 0.5), rf(0.15)), 0.03))
    d0 = _n(sp[1] - sp[0])
    Rs_ = np.stack([np.cross((0, 0, 1.0), d0), d0, (0, 0, 1.0)], 1)
    gops.append(("add", Box(sp[0] + np.array([0, 0, 0.2]), (1.05, 0.75, config.fdm_pick(0.3, 0.45)), 0.1, Rs_), 0.05))
    gops.append(("sub", Box(sp[0] + np.array([0, 0, 0.6]), (0.6, 0.35, 0.5), 0.05, Rs_), 0.02))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Highest point of the back (hackles) above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/worg.py",
#  "items": [
#   {"id": "detail:worg", "name": "Worg", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/worg.jpg", "hp": 26, "armor_class": 13, "challenge": 0.5, "stat_block": "Worg (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["claws", "fur", "hackles", "snarl", "tail"],
#     "gear": ["bone", "broken arrow", "girth strap", "harness strap", "saddle pad", "skull", "spiked collar", "stirrup loops"],
#     "origin": ["norse"],
#     "pose": ["stalking"],
#     "race": ["worg"],
#     "role": ["mount"]}}
#  ]}
# ///
