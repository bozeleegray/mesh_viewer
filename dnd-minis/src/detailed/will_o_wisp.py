"""Will-o'-Wisp (new monster), Tiny, 25 mm base: a ball of ghostly light hovering over a marsh,
luring travellers off the path. Printed solid, the light is shown as form: a glowing orb with a
faint, hollow-eyed face swirling in it, licks of flame curling up off its crown, trailing wisps,
and three twisting strands of marsh mist spiralling down round each other into a low mist pool,
which carry the orb clear of the ground.

Orb: a sphere a little over 8 mm across with spiral swirl grooves wrapping it (resin) and a faint
face on the front (two hollow eyes, a wailing mouth). Crown: seven flame licks rising off the top,
each a tapering, curling tube that leans away from the centre and flicks over at the tip. Sides:
three trailing wisps sweeping back and down. Two sparks (small orbs) float on curling tendrils.

Mist: three strands spiral round a common axis from the orb down to a low pool of mist with a
swirled spiral ridge, each strand thickening toward the ground.

Base (earth, a marsh): a pool of still water with ripple rings, clumps of reeds and a cattail, a
mossy stone, and a traveller's lost lantern lying on its side at the water's edge.

Engraved HP 22 (SRD 5.1 Will-o'-Wisp).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.imp import _Cyl
from detailed.parts import bezier_tube_ops

META = {"name": "Will-o'-Wisp", "diam": 25.0, "size": "M", "height": 30.0, "color": (176, 190, 196)}
TAGS = {"category": "monster", "race": "will-o'-wisp", "creature_type": "undead", "role": "lurer",
        "weapons": [], "gear": ["lantern", "walking staff"], "armor": "none",
        "features": ["glowing orb", "flame licks", "mist", "face", "hovering"], "pose": "hovering"}
ORB = np.array([0.0, -0.5, 21.5])  # orb centre above the base top
R_ORB = 4.2


def _lick(ops, path, w0, th0, wide_hint, k_base=0.5, ridge=True):
    """Flattened flame tongue along `path`: an elliptical section (wide across `wide_hint`, thin
    along the outward normal) narrowing to a sharp tip, with a ridge down the centre of each face."""
    rf = config.r_feature
    m = config.fdm_pick(0.36, 0.55)
    P = [np.asarray(q, float) for q in path]
    n = len(P)
    for i in range(n):
        t = i / (n - 1)
        a = _n(P[min(i + 1, n - 1)] - P[max(i - 1, 0)])
        wd = _n(np.asarray(wide_hint, float) - a * (a @ wide_hint))
        R = np.stack([wd, np.cross(a, wd), a], 1)
        step = np.linalg.norm(P[min(i + 1, n - 1)] - P[max(i - 1, 0)]) * 0.5
        w = max(w0 * (1 - t) ** 0.55, m)
        th = max(th0 * (1 - t) ** 0.6, m)
        ops.append(("add", Ellipsoid(P[i], (w, th, step * 2.2 + 0.05), R), k_base if i == 0 else 0.2))
        if ridge and 0 < i and t < 0.8 and w > 2 * m:  # continuous ridge on both faces
            nrm = R[:, 1]
            for sg in (-1, 1):
                ops.append(("add", Cone(P[i - 1] + nrm * sg * th * 0.75, P[i] + nrm * sg * th * 0.75, m * 0.85), 0.15))
    a = _n(P[-1] - P[-2])
    ops.append(("add", Cone(P[-1], P[-1] + a * 0.7, m, rf(0.1)), 0.08))  # sharp tip


def _tube(ops, pts, r0, r1, k=0.25, wobble=0.0, ph=0.0):
    """Tapering tube through pts; `wobble` swells and pinches the radius along its length."""
    pts = [np.asarray(p, float) for p in pts]
    n = len(pts) - 1
    rh = config.r_haft
    for i in range(n):
        ta, tb = i / n, (i + 1) / n
        ra = rh((r0 + (r1 - r0) * ta) * (1 + wobble * math.sin(9 * ta + ph)))
        rb = rh((r0 + (r1 - r0) * tb) * (1 + wobble * math.sin(9 * tb + ph)))
        ops.append(("add", Cone(pts[i], pts[i + 1], ra, rb), k))


def build(seed=22):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.104))  # FDM: keep under the 500k triangle ceiling
    rh, rf = config.r_haft, config.r_feature
    C = ORB + np.array([0, 0, H])
    ops = [("add", Sphere(C, R_ORB), 0.0)]
    # outer shells breaking the surface (a translucent, layered look): spherical caps with wavy edges
    for nv, off, cut in (((0.35, 0.75, 0.55), 0.32, 0.25), ((-0.8, 0.45, -0.4), 0.28, 0.45)):
        nv = _n(nv)
        def shell(X, Y, Z, nv=nv, off=off, cut=cut):
            dx, dy, dz = X - C[0], Y - C[1], Z - C[2]
            r = np.sqrt(dx * dx + dy * dy + dz * dz) + 1e-9
            cosang = (dx * nv[0] + dy * nv[1] + dz * nv[2]) / r
            phi = np.arctan2(dy, dx)
            edge = cut + 0.12 * np.sin(5 * phi + 3 * dz / R_ORB)
            return np.maximum(r - (R_ORB + off), (edge - cosang) * R_ORB)
        ops.append(("add", Func(shell, C - R_ORB - 0.6, C + R_ORB + 0.6), 0.1))
    # ---- flame licks off the crown: flattened tongues, seven large and seven small between them
    for i in range(14):
        big = i % 2 == 0
        a = 2 * math.pi * (i / 14) + 0.3
        out = np.array([math.cos(a), math.sin(a), 0.0])
        tang = np.array([-math.sin(a), math.cos(a), 0.0])
        L = (3.4 + 1.6 * math.sin(3 * a + 1.0)) if big else 1.9 + 0.5 * math.sin(5 * a)
        p0 = C + out * R_ORB * (0.55 if big else 0.75) + np.array([0, 0, R_ORB * (0.7 if big else 0.55)])
        pts = [p0]
        for t in np.linspace(0.1, 1.0, 12):
            pts.append(p0 + out * (0.8 * t + 0.6 * t * t) * L * 0.4 + tang * 0.6 * math.sin(4.0 * t + i) * L * 0.25
                       + np.array([0, 0, 1.25 * L * t]))
        _lick(ops, pts, 1.8 if big else 1.15, 0.62 if big else 0.48, tang)
    _lick(ops, [C + (0.35 * math.sin(3 * t), 0.3 * math.cos(4 * t), R_ORB * 0.6 + 6.0 * t) for t in np.linspace(0, 1, 14)],
          1.8, 0.8, np.array([1.0, 0, 0]), k_base=0.6)  # central tongue, wavering
    # ---- trailing wisps sweeping back and down off the sides
    for sx, a0 in ((-1, 200), (1, -20)):
        a = math.radians(a0)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        q0 = C + d * R_ORB * 0.8 + np.array([0, 0.6, -0.4])
        _tube(ops, [q0, q0 + d * 1.6 + (0, 1.2, -0.6), q0 + d * 2.6 + (0, 2.8, -0.4), q0 + d * 3.2 + (0, 4.0, 0.6),
                    q0 + d * 3.0 + (0, 4.6, 1.8)], 1.0, config.fdm_pick(0.3, 0.72), k=0.35, wobble=config.fdm_pick(0.2, 0.0), ph=sx)
    # ---- mist strands: four loose strands (one thin) winding down from the orb to the mist pool,
    #      swelling and pinching along their length, with wisps peeling off
    z_top, z_bot = C[2] - R_ORB * 0.6, H + 0.8
    strands = []
    for j, (r_top, r_bot, ph, turns) in enumerate(((0.55, 1.3, 0.0, 1.5), (0.55, 1.15, 2.1, 1.3),
                                                    (0.5, 1.25, 4.2, 1.7), (0.45, 0.75, 1.0, 1.1))):
        pts = []
        for t in np.linspace(0, 1, 40):
            z = z_top + (z_bot - z_top) * t
            rr = 0.6 + (2.2 + 0.4 * j) * t * t
            a = ph + turns * math.pi * t
            pts.append(np.array([C[0] + rr * math.cos(a), C[1] + 0.4 * t + rr * math.sin(a), z]))
        _tube(ops, pts, r_top, r_bot, k=0.55, wobble=0.28, ph=j * 1.7)
        strands.append(pts)
    for j, ti in ((0, 14), (1, 22), (2, 9), (3, 28)):  # wisps peeling off the strands
        p0 = strands[j][ti]
        out = _n(np.array([p0[0] - C[0], p0[1] - C[1], 0.0]) + 1e-6)
        tg = np.array([-out[1], out[0], 0.0])
        w = [p0 + out * 0.5 * s + tg * 0.5 * math.sin(2.5 * s) + np.array([0, 0, 0.6 * s * s]) for s in np.linspace(0, 2.2, 8)]
        _tube(ops, w, 0.6, 0.3, k=0.3)
    # ---- mist pool, swirled into a spiral ridge
    ops.append(("add", Ellipsoid((C[0], C[1] + 0.4, H + 0.2), (5.6, 5.0, 0.9)), 1.0))
    sp = []
    for t in np.linspace(0, 1, 30):
        a = 4.2 * math.pi * t
        rr = 1.0 + 4.0 * t
        sp.append(np.array([C[0] + rr * math.cos(a), C[1] + 0.4 + rr * 0.9 * math.sin(a), H + 0.85 - 0.25 * t]))
    _tube(ops, sp, 0.75, 0.5, k=0.3)
    # ---- sparks: small flame droplets on curling tendrils
    for (a0, z0) in ((-35, 1.5), (150, -1.0)):
        a = math.radians(a0)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        q0 = C + d * R_ORB * 0.85 + np.array([0, 0, z0])
        q1 = q0 + d * 2.4 + np.array([0, 0, 1.0])
        tip = q1 + d * 1.0 + np.array([0, 0, 1.2])
        _tube(ops, [q0, q0 + d * 1.4 + (0, 0, -0.2), q1, tip], config.fdm_pick(0.6, 0.75), config.fdm_pick(0.55, 0.7), k=0.25)
        ops.append(("add", Ellipsoid(tip + np.array([0, 0, 0.35]), (0.75, 0.75, 0.85)), 0.2))
        _lick(ops, [tip + np.array([0.12 * math.sin(2 * s), 0, 0.8 + 1.2 * s]) for s in np.linspace(0, 1, 6)],
              0.7, 0.6, d, k_base=0.3, ridge=False)
    f = field_from_ops(ops, h, pad=1.2)
    # ---- orb surface: shallow, wide swirl grooves; a raised inner swirl; a raised core band
    face = lambda dv: dv[1] < -0.5 and abs(dv[2]) < 0.65
    for j in range(4):
        prev = prev2 = None
        for t in np.linspace(0, 1, 26):
            th = math.pi * (0.36 + 0.5 * t)  # below the crown, clear of the flame-lick roots
            ph = 2 * math.pi * j / 4 + 3.2 * t
            dv = np.array([math.sin(th) * math.cos(ph), math.sin(th) * math.sin(ph), math.cos(th)])
            ph2 = ph + 0.55
            dv2 = np.array([math.sin(th) * math.cos(ph2), math.sin(th) * math.sin(ph2), math.cos(th)])
            p = None if face(dv) else C + dv * (R_ORB + config.fdm_pick(0.32, 0.35))
            p2 = None if face(dv2) else C + dv2 * (R_ORB - 0.1)
            if p is not None and prev is not None:
                f.sub(Cone(prev, p, config.fdm_pick(0.55, 0.65)), k=0.2)
            if p2 is not None and prev2 is not None and 0.2 < t < 0.85:
                f.add(Cone(prev2, p2, config.fdm_pick(0.32, 0.5)), k=0.2)
            prev, prev2 = p, p2
    band = [C + R_ORB * 0.97 * np.array([math.cos(a), math.sin(a), 0.18 * math.sin(a) - 0.05]) for a in np.linspace(0, 2 * math.pi, 49)]
    for p0, p1 in zip(band[:-1], band[1:]):
        if not face(_n(p0 - C)):
            f.add(Cone(p0, p1, config.fdm_pick(0.4, 0.5)), k=0.3)
    # ---- the face: faint and sorrowful, smoothed into the orb
    for sx in (-1, 1):
        e = C + np.array([sx * 1.3, -R_ORB - 0.2, 0.55])
        f.sub(Ellipsoid(e, (0.75, 0.6, 0.85), rot_matrix(0, -sx * 18, 0)), k=0.45)  # eyes slant down at the outer corner
        f.add(Ellipsoid(C + np.array([sx * 1.4, -R_ORB * 0.93, 1.55]), (1.0, 0.35, 0.3), rot_matrix(0, sx * 24, 0)), k=0.35)  # drooping brow
    f.sub(Ellipsoid(C + np.array([0, -R_ORB - 0.25, -1.55]), (0.55, 0.65, 1.4)), k=0.45)  # long wailing mouth
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- marsh floor: rippled pool with lily pads, reeds and a cattail, a mossy stone, the lost
    #      traveller's half-sunk walking staff and lantern (glass panes, a candle stub inside)
    T = H + 0.1
    wn = Noise3(0.6, seed + 3)
    gops = [("add", Displace(Ellipsoid((3.2, -6.6, T - config.fdm_pick(0.1, 0.45)), (5.2, 3.2, config.fdm_pick(0.35, 0.7))),
                             lambda X, Y, Z: config.fdm_pick(0.06, 0.0) * wn(X, Y, Z), 0.1), 0.0)]  # FDM: still water (texture would free the ripple rings)
    for r in (1.6, 3.0):
        pts = [np.array([3.2 + r * math.cos(a), -6.6 + r * 0.62 * math.sin(a), T + 0.22]) for a in np.linspace(0, 2 * math.pi, 25)]
        for p0, p1 in zip(pts[:-1], pts[1:]):
            gops.append(("add", Cone(p0, p1, config.fdm_pick(0.14, 0.4)), 0.05))
    for (x, y, rr, rot) in ((6.4, -5.2, 1.25, 30), (1.0, -8.2, 0.95, 160), (5.0, -8.4, 0.8, 250)):  # lily pads
        pc = np.array([x, y, T + 0.28])
        gops.append(("add", _Cyl(pc, np.array([0, 0, 1.0]), rr, config.fdm_pick(0.3, 0.6), 0.12), 0.05))
        gops.append(("sub", Box(pc + rot_matrix(0, 0, rot) @ np.array([rr * 0.6, 0, 0]), (rr * 0.6, config.fdm_pick(0.18 + 0.04 * rr, 0.4), 0.8), 0.0,
                                rot_matrix(0, 0, rot)), 0.03))  # notch
    for (x, y, n, lean) in ((-8.2, -3.0, 5, 0.25), (8.6, 3.8, 4, -0.3), (-5.6, 7.4, 4, 0.1)):
        rng = np.random.default_rng(int(abs(x * 10 + y)))
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.3, 0.3)
            b = np.array([x + 0.6 * math.cos(a), y + 0.6 * math.sin(a), T])
            ht = rng.uniform(5.0, 9.0)
            tip = b + np.array([lean * ht * 0.4 + 0.9 * math.cos(a), 0.9 * math.sin(a) + 0.2, ht])
            gops.append(("add", Cone(b, tip, rh(0.5), rh(0.3)), 0.1))
    ct = np.array([-8.0, -3.0, T + 9.6])  # one cattail head on the tallest reed of the first clump
    gops.append(("add", Cone((-8.0, -3.0, T), ct, rh(0.5), rh(0.45)), 0.1))
    gops.append(("add", Cone(ct - (0, 0, 0.2), ct + (0, 0, 2.2), 0.75, 0.7), 0.15))
    gops.append(("add", Cone(ct + (0, 0, 2.1), ct + (0, 0, 3.0), rh(0.3), rh(0.25)), 0.05))
    gops.append(("add", Ellipsoid((6.8, 7.6, H + 0.2), (2.2, 1.8, 1.3), rot_matrix(0, 0, 25)), 0.0))  # stone
    s0, s1 = np.array([9.4, -4.4, T + 0.45]), np.array([2.6, -3.9, T - 0.05])  # staff, its foot sunk in the pool
    gops.append(("add", Cone(s0, s1, rh(0.55), rh(0.5)), 0.05))
    gops.append(("add", Sphere(s0 + _n(s0 - s1) * 0.3, 0.8), 0.15))  # knob
    # lost lantern on its side: a box frame with a ring handle and a peaked cap
    lc = np.array([-3.4, -8.4, T + 1.05])
    Rl = rot_matrix(0, 90, -35)
    ax = Rl @ np.array([0, 0, 1.0])
    gops.append(("add", Box(lc, (1.05, 1.05, 1.5), 0.2, Rl), 0.0))
    up_l = int(np.argmax(np.abs(Rl[2, :2])))  # local side axis (0 or 1) that faces up
    sgn_up = float(np.sign(Rl[2, up_l]))
    for axis in (0, 1):
        for sx in (1, -1):
            if axis == up_l and sx == -sgn_up:
                continue  # no window on the face lying on the ground (it would close a void)
            off = np.zeros(3)
            off[axis] = sx * 1.0
            e = (0.3, 0.6, 1.05) if axis == 0 else (0.6, 0.3, 1.05)
            gops.append(("sub", Box(lc + Rl @ off, e, 0.1, Rl), 0.05))
    g = config.fdm_pick(0.72, 0.85)  # glass panes, set back in the window frames (shallower on FDM)
    gops.append(("add", Box(lc, (g, g, 1.0), 0.05, Rl), 0.0))
    if not config.FDM:  # the upper pane is broken open, showing the candle stub inside (resin only:
        top_off = np.zeros(3)  # on FDM the walls round the opening would be below 1 mm)
        top_off[up_l] = sgn_up * 0.6
        gops.append(("sub", Box(lc + Rl @ top_off, (0.55, 0.55, 0.95), 0.1, Rl), 0.05))
        gops.append(("add", Cone(lc - ax * 0.95, lc + ax * 0.05, rh(0.45)), 0.05))  # candle stub
        gops.append(("add", Cone(lc + ax * 0.05, lc + ax * 0.35, rf(0.12)), 0.02))  # wick
    gops.append(("add", Cone(lc + ax * 1.45, lc + ax * 2.35, 1.0, rh(0.25)), 0.1))  # cap
    gops.append(("add", _Cyl(lc - ax * 1.55, ax, 1.2, config.fdm_pick(0.18, 0.5), 0.05), 0.05))  # foot
    hp = [lc + ax * 2.3 + Rl @ np.array([0.9 * math.cos(a), 0, 0.9 * math.sin(a)]) for a in np.linspace(0, math.pi, 9)]
    for p0, p1 in zip(hp[:-1], hp[1:]):
        gops.append(("add", Cone(p0, p1, rh(0.25)), 0.03))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the tallest flame lick above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/will_o_wisp.py",
#  "items": [
#   {"id": "detail:will_o_wisp", "name": "Will-o'-Wisp", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/will_o_wisp.jpg", "hp": 22, "armor_class": 19, "challenge": 2.0, "stat_block": "Will-o'-Wisp (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["lightning"],
#     "environment": ["forest", "swamp", "urban"],
#     "features": ["face", "flame licks", "glowing orb", "hovering", "mist"],
#     "gear": ["lantern", "walking staff"],
#     "immunity": ["lightning", "poison"],
#     "origin": ["britannic", "germanic", "irish", "scottish"],
#     "pose": ["hovering"],
#     "race": ["will-o'-wisp"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "necrotic", "piercing", "slashing", "thunder"],
#     "role": ["lurer"]}}
#  ]}
# ///
