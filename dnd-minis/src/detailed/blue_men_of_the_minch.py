"""Blue Man of the Minch, Medium, 25 mm base: one of the blue men of the Minch (the storm kelpies) of Scottish
folklore, the blue-skinned, grey-bearded sea men of the strait between Lewis and the Shiant Isles in the Outer
Hebrides, who swim out to passing boats, call up storms and sink them, unless the skipper can answer the two
lines of verse their chief shouts to him with two of his own. Here one heaves up out of a swell to the waist,
seizing the bow of a foundering boat with one hand and calling down the storm with the other.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), broad and muscular, waist-deep
in the sea, leaning out toward the boat on his left.
- Head: a heavy brow over deep-set eyes, a broad nose, high cheekbones and the mouth open to shout his verse;
  long wet hair plastered back over his skull and down his back, a long grey beard hanging in wet, pointed
  clumps over his chest, a drooping moustache.
- Right arm thrown up over his head, the hand open with the fingers spread, a twist of water spiralling up the
  forearm as the storm answers.
- Left hand clamped over the gunwale of a clinker-built boat whose bow rears out of the water beside him,
  stern already under, with strakes, a thwart and a stem post.
- Kelp: ribbons of wrack slung over his left shoulder and across his back.
- The water heaves up round him in a swell, with a ring of foam at his waist.

Base (rocky, under the sea): a choppy sea surface covering the whole base, a breaking wave crest across the
back with a foam lip, the boat's lost oar and a floating herring barrel.

FDM: thicker hull, oar loom, beard and hair clumps, kelp and water twist; no clinker steps on the hull.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Blue Man of the Minch", "diam": 25.0, "size": "M", "height": 23.0, "color": (78, 112, 160)}
TAGS = {"category": "monster", "race": "blue man of the minch", "creature_type": "fey", "role": "storm caller",
        "weapons": ["none"], "gear": ["kelp"], "armor": "none",
        "features": ["blue skin", "grey beard", "long wet hair", "waist-deep in the sea", "sinking boat",
                     "breaking wave", "water spiral", "oar", "barrel"],
        "pose": "rising waist-deep from a swell, one hand on a sinking boat's gunwale, the other raised to call the storm"}
HEAD_TOP = None


class _Hull(Func):
    """Open boat hull at c: a half-ellipsoid shell along a (bow at +a), open toward up, half-length L, half-beam
    B, depth D, wall t; clinker steps (strakes) on the outside, a thwart across at u = thwart_u."""

    def __init__(self, c, a, up, L, B, D, t, clinker, thwart_u):
        c, a, up = (np.asarray(q, float) for q in (c, a, up))
        v = np.cross(up, a)
        r = min(B, D)

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            u = px * a[0] + py * a[1] + pz * a[2]
            w = px * up[0] + py * up[1] + pz * up[2]
            s = px * v[0] + py * v[1] + pz * v[2]
            sheer = 0.35 * D * np.clip(u / L, 0.0, 1.0) ** 2  # the gunwale sweeps up toward the bow
            wl = w - sheer
            Bu = B * (1.0 - 0.35 * np.clip(u / L, 0.0, 1.0) ** 2)  # a finer entry at the bow
            eo = (np.sqrt((u / L) ** 2 + (s / Bu) ** 2 + (np.minimum(wl, 0.0) / D) ** 2) - 1.0) * r
            if clinker > 0:  # each strake laps over the one below: a sawtooth step in depth
                eo = eo - clinker * np.mod(-wl / (D / 4.0), 1.0)
            ei = (np.sqrt((u / (L - t)) ** 2 + (s / np.maximum(Bu - t, 0.2)) ** 2 + (np.minimum(wl, 0.0) / (D - t)) ** 2) - 1.0) * (r - t)
            shell = np.maximum(np.maximum(eo, -ei), wl)
            thwart = np.maximum(np.maximum(np.abs(u - thwart_u) - 0.5, np.abs(wl + 0.45) - 0.22), eo)
            return np.minimum(shell, thwart)
        m = np.array([L, L, L]) + D + 1.0
        super().__init__(fn, c - m, c + m)


def build(seed=1909):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(fp(0.105, 0.105))
    W = H + 1.3  # mean sea level
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(0.7, seed)
    # ---- the boat: bow rearing out of the water at his front left, stern under
    bc = np.array([4.9, -3.3, W + 0.5])
    ba = _n(np.array([0.3, -0.55, 0.85]))
    bup = _n(np.array([0, 0, 1.0]) - ba * ba[2])
    bv = np.cross(bup, ba)
    L_b, B_b, D_b = 5.2, 2.4, 1.9
    if np.dot(bv, -bc) < 0:  # bv points to the side nearest the figure
        bv = -bv
    t_hull = fp(0.7, 1.05)
    gu = 2.8
    grip = bc + ba * gu + bv * (B_b * (1.0 - 0.35 * (gu / L_b) ** 2) - 0.25) + bup * (0.35 * D_b * (gu / L_b) ** 2)
    # ---- pose
    S = 0.84
    pose = {"scale": S, "pelvis": (-0.6, 1.4, Z(3.4)), "pelvis_rot": (8, 0, 14), "chest_rot": (14, -8, 12),
            "head_rot": (-20, 6, -8), "span_mul": 1.08, "head_scale": 1.1, "arm_mul": 1.04,
            "ankle": {-1: (-2.0, 1.4, Z(-3.0)), 1: (1.6, 1.4, Z(-3.0))},
            "hand": {-1: (-5.4, 1.0, Z(19.0)), 1: tuple(grip + bup * 0.55 + bv * 0.35)},
            "elbow_pole": {-1: (-1.0, 0.5, -0.3), 1: (1.0, 0.6, -0.4)}}
    J = solve_pose(pose)
    s, Rc = J["s"], J["Rc"]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(24.0)), h)
    ops = torso_ops(J, belly=-0.2, chest_mul=1.08)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.98, bare_forearm=True)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    chest, pel = J["chest"], J["pelvis"]
    upc, fwd_c = Rc @ np.array([0, 0, 1.0]), Rc @ np.array([0, -1.0, 0])
    Pc = lambda q: chest + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    # ---- musculature: a groove between the pectorals, a few abdominal bands above the water
    f.sub(Cone(Pc((0, -2.35, 1.1)), Pc((0, -2.3, -1.4)), rf(0.16)), k=0.15)
    for z in (-2.2, -3.2):
        f.sub(Cone(Pc((-1.4, -2.15, z)), Pc((1.4, -2.15, z)), rf(0.12)), k=0.15)
    # ---- head
    hb, hd, P = head_ops(J, ears=True, hair="short", jaw=1.08)
    f.apply_ops(hb)
    f.apply_ops(hd)
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    up_h, fwd_h = Rh @ np.array([0, 0, 1.0]), Rh @ np.array([0, -1.0, 0])
    f.add(E((0, -2.0, 0.42), (1.45, 0.45, 0.36)), k=0.2)  # heavy brow
    f.add(Cone(P((0, -2.45, -0.3)), P((0, -2.7, -0.75)), 0.42 * hs, 0.4 * hs), k=0.15)  # broad nose
    f.sub(E((0, -2.15, -1.55), (0.6, 0.5, 0.4)), k=0.1)  # mouth open, shouting the verse
    f.add(Cone(P((-0.45, -2.25, -1.3)), P((0.45, -2.25, -1.3)), rf(0.13 * hs)), k=0.04)  # upper teeth
    hair = []
    for j in range(11):  # long wet hair plastered back over the skull and down the back in clumps
        sa = -1.0 + 2.0 * j / 10
        r0 = P((sa * 1.25, -1.5, 1.75 - 0.5 * abs(sa)))
        r1 = P((sa * 1.45, 0.4, 2.55 - 0.7 * sa * sa))
        r2 = P((sa * 1.55, 2.25, 1.3 - 0.4 * sa * sa))
        r3 = P((sa * 1.3, 2.6, -0.9))
        r4 = Pc((sa * 1.5 + rng.uniform(-0.2, 0.2), 2.45, 0.6))
        r5 = Pc((sa * 1.2 + rng.uniform(-0.3, 0.3), 2.35, -0.6 - rng.uniform(0, 1.0)))
        Q = spline([r0, r1, r2, r3, r4, r5], 4)
        rs = list(np.linspace(fp(0.4, 0.55), rf(fp(0.22, 0.5)), len(Q)))
        hair.append(("add", Displace(Tube(Q, rs), lambda X, Y, Z: 0.04 * nz(X * 3, Y * 3, Z * 3), 0.05), 0.06))
    f.apply_ops(hair)
    beard = []
    for j in range(7):  # the long grey beard in wet, pointed clumps
        a = math.radians(-60 + 120 * j / 6)
        r0 = P((math.sin(a) * 1.35, -1.65 + 0.4 * abs(math.sin(a)), -1.0 - 0.6 * math.cos(a)))
        ln = 4.2 - 1.6 * abs(math.sin(a)) + rng.uniform(-0.3, 0.3)
        r1 = r0 + fwd_h * 0.5 - up_h * 1.2 * hs
        r2 = np.array([r1[0] * 0.8 + chest[0] * 0.2, r1[1], r1[2]]) + fwd_c * 0.7 - np.array([0, 0, ln * 0.55])
        r3 = r2 - np.array([0, 0, ln * 0.45]) + fwd_c * 0.2 + rng.normal(0, 0.1, 3)
        Q = spline([r0, r1, r2, r3], 4)
        rs = list(np.linspace(fp(0.62, 0.7), rf(fp(0.2, 0.5)), len(Q)))
        beard.append(("add", Displace(Tube(Q, rs), lambda X, Y, Z: 0.04 * nz(X * 3.3, Y * 3.3, Z * 3.3), 0.05), 0.2))
    f.apply_ops(beard)
    for sx in (-1, 1):  # drooping moustache
        Q = spline([P((sx * 0.15, -2.6, -1.0)), P((sx * 0.75, -2.5, -1.35)), P((sx * 1.05, -2.25, -2.3))], 4)
        f.add(Tube(Q, list(np.linspace(fp(0.3, 0.5), rf(fp(0.18, 0.45)), len(Q)))), k=0.1)
    # ---- hands: the right thrown up, open and spread; the left clamped over the gunwale
    ho = OpList()
    _hand(ho, J[("wrist", -1)], J[("hand", -1)] - J[("elbow", -1)], np.array([0.3, -0.6, 0.4]), s=0.8,
          spread=18.0, curl=18.0, talon=0.25)
    _hand(ho, J[("wrist", 1)], J[("hand", 1)] - J[("elbow", 1)], -bup, s=0.82, spread=7.0, curl=72.0, talon=0.25)
    for op, q, k in ho.ops:
        f.apply(q, op, k)
    # ---- the storm answering: a twist of water spiralling up the raised forearm
    el, wr = J[("elbow", -1)], J[("wrist", -1)]
    ax = _n(wr - el)
    e1 = _n(np.cross(ax, (0, 0.3, 1.0)))
    e2 = np.cross(ax, e1)
    ts = np.linspace(-0.25, 1.15, 26)
    Q = [el + ax * (np.linalg.norm(wr - el) * t) + (e1 * math.cos(6.0 * t) + e2 * math.sin(6.0 * t)) * (0.78 * s - 0.08 * t)
         for t in ts]
    f.add(Tube(Q, list(np.linspace(fp(0.26, 0.5), fp(0.34, 0.5), len(Q)))), k=0.08)
    # ---- kelp: ribbons of wrack slung over the left shoulder and down across the back
    for j, (dx, ln) in enumerate(((0.0, 1.0), (0.5, 0.85), (-0.45, 0.75))):
        sh = J[("sh", 1)]
        Q = spline([Pc((2.4 + dx, -2.3, -0.6 * ln)), sh + upc * 1.2 * s + np.array([dx * 0.3, 0, 0]),
                    Pc((1.2 + dx, 2.4, 0.6)), Pc((-1.2 + dx, 2.5, -1.8 * ln)), Pc((-2.4 + dx, 2.3, -3.6 * ln))], 4)
        rib = Tube(Q, [fp(0.34, 0.52)] * len(Q))
        f.add(Displace(rib, lambda X, Y, Z: 0.06 * nz(X * 2.2, Y * 2.2, Z * 2.2), 0.07), k=0.1)
        for t in (0.3, 0.7):  # bladder floats on the wrack
            i = int(t * (len(Q) - 1))
            f.add(Sphere(Q[i] + upc * 0.2, fp(0.42, 0.55)), k=0.06)
    # ---- skin: a faint wet sheen of noise
    band = np.abs(f.d) < 0.3
    skin = Noise3(1.0, seed + 1)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.03 * skin(Xb, Yb, Zb)).astype(np.float32)
    HEAD_TOP = float(J[("hand", -1)][2] + 1.2 - H)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- the sea: a swell heaving up round him, chop over the base, a breaking crest at the back
    gops = []
    chop = Noise3(1.1, seed + 9)
    sw_c = np.array([pel[0], pel[1]])
    sw_top = (pel[2] + 2.4 * s) - W  # the swell reaches his waist

    def sea(X, Y, Z):
        r2 = (X - sw_c[0]) ** 2 + (Y - sw_c[1]) ** 2
        swell = sw_top * np.exp(-r2 / (2 * 3.8 ** 2))
        crest = 3.2 * np.exp(-((Y - 8.2 - 0.12 * X) / 2.0) ** 2) * (0.75 + 0.25 * np.cos(X * 0.45))
        top = W + swell + crest + 0.16 * chop(X, Y, Z * 0.3) + 0.08 * np.sin(X * 1.9 + Y * 1.3)
        return np.maximum((Z - top) * 0.45, (H - 0.4) - Z)
    gops.append(("add", Func(sea, np.array([-R_top, -R_top, H - 0.5]), np.array([R_top, R_top, Z(9.5)])), 0.0))
    # foam lip along the crest, curling forward
    for j in range(13):
        x = -9.0 + 18.0 * j / 12
        yc = 8.2 + 0.12 * x
        zc = W + 3.2 * (0.75 + 0.25 * math.cos(x * 0.45)) - 0.1
        c = np.array([x, yc - 0.9, zc])
        if math.hypot(c[0], c[1]) > R_top - 1.2:
            continue
        gops.append(("add", Displace(Ellipsoid(c, (1.0, 0.9, 0.55)), lambda X, Y, Z: 0.12 * chop(X * 3, Y * 3, Z * 3), 0.15), 0.35))
    # foam ring at his waist, and foam round the sinking hull
    wz = W + sw_top - 0.35
    gops.append(("add", Displace(Torus(np.array([pel[0], pel[1] - 0.1, wz]), (0, 0, 1.0), 2.7, fp(0.6, 0.7)),
                                 lambda X, Y, Z: 0.15 * chop(X * 3, Y * 3, Z * 3), 0.18), 0.4))
    gops.append(("add", Displace(Torus(np.array([bc[0], bc[1], W + 0.15]), (0, 0, 1.0), 2.4, fp(0.45, 0.6)),
                                 lambda X, Y, Z: 0.12 * chop(X * 3, Y * 3, Z * 3), 0.15), 0.3))
    # the boat
    gops.append(("add", _Hull(bc, ba, bup, L_b, B_b, D_b, t_hull, fp(0.09, 0.0), 1.2), 0.0))
    tip = bc + ba * L_b
    gops.append(("add", Cone(tip - ba * 0.9 - bup * 0.9, tip + ba * 0.25 + bup * 0.75, fp(0.4, 0.55), fp(0.32, 0.5)), 0.08))  # stem post
    # the lost oar, floating at his front right
    o0, o1 = np.array([-9.2, -1.4, W + 0.25]), np.array([-4.0, -8.4, W + 0.25])
    od = _n(o1 - o0)
    gops.append(("add", Cone(o0, o1, config.r_haft(fp(0.38, 0.55)), config.r_haft(fp(0.36, 0.55))), 0.05))
    on = _n(np.cross(od, (0, 0, 1.0)))
    gops.append(("add", Ellipsoid(o1 + od * 1.6, (fp(0.9, 1.0), 2.0, fp(0.3, 0.55)), np.stack([on, od, np.cross(on, od)], 1)), 0.2))
    # a herring barrel floating on its side at the back right
    kc = np.array([-6.6, 4.2, W + 0.6])
    ka = _n(np.array([1.0, 0.4, 0.15]))
    gops.append(("add", Cone(kc - ka * 1.6, kc + ka * 1.6, 1.3, 1.3), 0.0))
    gops.append(("add", Ellipsoid(kc, (1.55, 1.55, 1.55)), 0.4))  # bilge
    for t in (-1.15, -0.4, 0.4, 1.15):
        gops.append(("add", Torus(kc + ka * t, ka, 1.38 + 0.12 * (1 - abs(t)), rf(fp(0.16, 0.45))), 0.03))  # hoops
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zgg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zgg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the raised hand above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/blue_men_of_the_minch.py",
#  "items": [
#   {"id": "detail:blue_men_of_the_minch", "name": "Blue Man of the Minch", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/blue_men_of_the_minch.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["barrel", "blue skin", "breaking wave", "grey beard", "long wet hair", "oar", "sinking boat", "waist-deep in the sea", "water spiral"],
#     "gear": ["kelp"],
#     "origin": ["scottish"],
#     "pose": ["rising waist-deep from a swell, one hand on a sinking boat's gunwale, the other raised to call the storm"],
#     "race": ["blue man of the minch"],
#     "role": ["storm caller"]}}
#  ]}
# ///
