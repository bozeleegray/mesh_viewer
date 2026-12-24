"""Cailleach, Medium, 25 mm base: the divine hag of Scottish and Irish folklore (the Cailleach Bheur of the
Highlands, the Hag of Beara in Ireland), the old woman of winter who rules the dark half of the year from
Samhain to Beltane. She is told of as a giant crone with a blue-grey face, one eye in the middle of her
forehead, rust-red teeth and hair white as frost; she herds the deer, carried the boulders that made the hills
in her creel, and freezes the ground with a stroke of her staff (the slachdan). Here she strides stooped over
a frozen hillside, her staff struck down so that frost bursts from the ground at its foot, her free hand
stretched out over the ice, the creel of stones on her back and a plaid drawn over her head.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` for the skull and jaw only):
a stooped, tall old woman, the head thrust forward under a hood. Face: one large eye under a heavy brow in
the middle of the forehead (no side eyes), a long hooked nose, sunken cheeks, deep wrinkles, a jutting chin
and two long rust-red teeth over the lower lip. Lank white hair spills from the hood over the shoulders.
The free hand is the ghoul's long knuckled hand (`ghoul._hand`), fingers spread palm down.

Built here:
- Clothes: an ankle-length arisaid (`folk.Dress`, ragged hem) belted at the waist; a plaid shawl drawn over
  the head as a hood and wrapped round the shoulders, scored in a square tartan sett, with a fringed edge.
- The slachdan: a gnarled staff with a knotted head, struck down at an angle into the ground.
- A wicker creel (`folk.basket_ops`) on her back on two shoulder straps, heaped with boulders.
- Ground (rocky): a burst of ice shards from the staff's foot and a skin of ice spreading from it, a small
  cairn of stones behind her (the hills she dropped), and two clumps of frozen heather.

FDM: thicker hair locks, fringe and heather; fewer, blunter ice shards.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _basis, _n, _tip
from detailed.folk import Dress, Torus, basket_ops
from detailed.ghoul import _hand
from detailed.human import Diff, Inter, Plane, arm_ops, fist_ops, head_ops, solve_pose, surface_ring, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Cailleach", "diam": 25.0, "size": "M", "height": 24.0, "color": (150, 160, 176)}
TAGS = {"category": "monster", "race": "cailleach", "creature_type": "fey", "role": "winter hag",
        "weapons": ["staff"], "gear": ["slachdan staff", "creel of stones", "plaid shawl"], "armor": "none",
        "features": ["one eye", "hooked nose", "rust-red teeth", "white hair", "hooded plaid", "frost", "stooped"],
        "pose": "striding stooped, staff struck into the frozen ground, hand outstretched"}
HEAD_TOP = None
STAFF_FOOT = (-5.6, -6.4)  # where the staff strikes the ground (x, y)


def build(seed=1702):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.095, 0.1))
    Z = lambda z: H + z  # noqa: E731
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    up = np.array([0, 0, 1.0])
    pose = {"scale": 0.9, "pelvis": (0.2, 1.2, Z(11.6)), "pelvis_rot": (6, 0, 4), "chest_rot": (26, 0, -6),
            "head_rot": (-22, 0, 8), "span_mul": 0.86, "head_scale": 1.16,
            "ankle": {-1: (-1.6, 0.4, Z(1.6)), 1: (1.6, 2.6, Z(1.6))},
            "hand": {-1: (-5.0, -4.4, Z(13.4)), 1: (3.6, -6.0, Z(12.2))},
            "elbow_pole": {-1: (-0.9, 0.5, -0.4), 1: (0.8, 0.5, -0.5)}}
    J = solve_pose(pose)
    s, hs, Rh = J["s"], J["hs"], J["Rh"]
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops, det = [], []
    ops += torso_ops(J, belly=-0.5, chest_mul=0.88)
    ops.append(("add", Ellipsoid(Pc((0, 1.3, 1.4)), np.array([3.0, 1.7, 2.3]) * s, J["Rc"]), 1.1))  # the stoop of the back
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.9, bare_forearm=True)
    hb, _hd, P = head_ops(J, ears=False, hair=None, jaw=0.82)
    ops += hb  # skull and jaw only: the face is her own
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if rr is None else Rh @ rr)  # noqa: E731
    # ---- the staff, struck down at an angle, in the right fist
    gR = J[("hand", -1)]
    foot = np.array([STAFF_FOOT[0], STAFF_FOOT[1], Z(-0.2)])
    ax = _n(gR - foot)
    top = gR + ax * 4.2
    fb, fd = fist_ops(gR, ax, _n(np.array([-1.0, 0.3, 0.2])), s=1.0, rh=0.5)
    ops += fb
    det += fd
    staff = bezier_tube_ops(foot, (foot + top) / 2 + np.array([0.35, 0.25, 0.0]), top, config.r_haft(0.5),
                            config.r_haft(0.44), n=14, k=0.1)
    # ---- the free hand: long fingers spread palm down over the ice
    hops = OpList()
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)] + np.array([0, 0, -0.3])),
          np.array([0.0, 0.1, -1.0]), s=1.1, spread=26.0, curl=14.0, talon=0.7)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(28.0)), h)
    f.apply_ops(ops + staff)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    # ---- arisaid: a long dress to the ground, belted
    waist = Pp((0, 0, 1.6))
    dress = Dress((0.25, 1.5, 0), 2.5 * s, 2.15 * s, waist[2], Z(0.0), flare=0.2, folds=(0.3, 12), hem_amp=0.12,
                  bead=fp(0.3, 0.5), ragged=fp(0.3, 0.15), seed=seed, back_bulge=0.4)
    f.add(dress, k=0.4)
    ring = surface_ring(f, waist, _n(J["Rp"] @ up), np.array([0, -1.0, 0]), 0.3, n=40, out=0.02)
    for a_, b_ in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(b_ - a_) < 1.5:
            f.add(Cone(a_, b_, rf(0.42)), k=0.12)  # belt
    bk = f.surface_point(waist + np.array([1.0, 0, 0]), (0.2, -1.0, 0), t_max=6.0)
    if bk is not None:
        f.add(Ellipsoid(bk + np.array([0, -0.15, 0]), (0.55, 0.3, 0.5)), k=0.08)  # brooch-buckle
        f.add(Torus(bk + np.array([0, -0.32, 0]), (0, -1.0, 0), 0.4, rf(0.12)), k=0.03)
    # ---- face: one eye in the middle of the forehead, hooked nose, sunken cheeks, rust-red teeth
    f.add(E((0, -1.95, 0.62), (1.05, 0.42, 0.3)), k=0.25)  # heavy single brow
    eye = P((0, -2.02, 0.12))
    f.sub(Sphere(eye, 0.52 * hs), k=0.12)  # socket
    f.add(Sphere(eye + Rh @ np.array([0, 0.12, 0]), 0.42 * hs), k=0.04)  # the great eye
    f.add(Sphere(eye + Rh @ np.array([0, -0.32, 0.0]) * hs, rf(0.17)), k=0.02)  # pupil boss
    f.add(E((0, -2.08, 0.42), (0.6, 0.22, 0.12)), k=0.06)  # upper lid
    f.add(E((0, -2.06, -0.22), (0.5, 0.16, 0.08)), k=0.06)  # lower lid
    f.add(Cone(P((0, -2.15, -0.25)), P((0, -3.3, -1.1)), rf(0.34 * hs), rf(0.22 * hs)), k=0.22)  # long nose
    f.add(Cone(P((0, -3.3, -1.1)), P((0, -3.0, -1.5)), rf(0.22 * hs), fp(_tip(0.1), 0.45)), k=0.1)  # its hook
    for sx in (-1, 1):
        f.sub(E((sx * 1.15, -1.55, -1.0), (0.42, 0.5, 0.55)), k=0.25)  # sunken cheeks
        f.add(E((sx * 0.95, -1.75, -0.4), (0.45, 0.35, 0.3)), k=0.15)  # bony cheekbones
        for j in range(3):  # crow's-foot wrinkles fanning from the brow
            a0 = P((sx * 0.75, -1.95, 0.2 - 0.25 * j))
            f.sub(Cone(a0, P((sx * 1.4, -1.55, 0.35 - 0.4 * j)), 0.06 * hs), k=0.03)
        f.sub(Cone(P((sx * 0.4, -2.35, -1.0)), P((sx * 0.9, -2.05, -1.75)), 0.07 * hs), k=0.04)  # nasolabial furrow
    for j in range(3):  # brow furrows across the forehead
        z = 1.0 + 0.25 * j
        f.sub(Cone(P((-0.8, -1.85 + 0.1 * j, z)), P((0.8, -1.85 + 0.1 * j, z)), 0.06 * hs), k=0.03)
    f.add(E((0, -2.0, -2.0), (0.5, 0.45, 0.45)), k=0.3)  # jutting chin
    f.sub(Cone(P((-0.65, -2.2, -1.5)), P((0.65, -2.2, -1.5)), 0.1 * hs), k=0.05)  # thin wide mouth
    for sx in (-1, 1):  # two long teeth over the lower lip
        t0 = P((sx * 0.28, -2.18, -1.42))
        f.add(Cone(t0, t0 + Rh @ np.array([0, -0.12, -0.55]), rf(0.17), fp(_tip(0.08), 0.3)), k=0.03)
    # ---- the plaid: drawn over the head as a hood and wrapped round the shoulders
    hood = Diff(Ellipsoid(P((0, 0.45, 0.3)), np.array([2.55, 2.8, 2.75]) * hs, Rh),
                Ellipsoid(P((0, -2.7, -0.6)), np.array([1.75, 1.9, 2.5]) * hs, Rh), 0.25)
    f.add(hood, k=0.2)
    f.add(Ellipsoid(Pc((0, 0.5, 1.9)), np.array([4.5, 3.3, 2.2]) * s, J["Rc"]), k=0.6)  # shawl over the shoulders
    f.add(Cone(P((0, 1.6, -1.6)), Pc((0, 1.2, 2.4)), 2.0 * hs, 2.6 * s), k=0.6)  # hood falling to the back
    # tartan sett: a square grid of grooves pressed into the hood and shawl
    nz = Noise3(0.9, seed + 7)
    sc_ = Pc((0, 0.4, 2.2))
    rc = Pc((0, 0.2, 3.0))
    for a in np.linspace(-0.45 * math.pi, 0.45 * math.pi, 9):  # vertical lines over the shoulders and back
        dirn = _n(J["Rc"] @ np.array([math.sin(a), math.cos(a), 0.35]))
        pts = [f.surface_point(rc - up * t, dirn, t_max=7.0) for t in np.linspace(-1.5, 3.2, 6)]
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 1.6:
                f.sub(Cone(a_, b_, fp(0.08, 0.14)), k=0.03)
    for t in np.linspace(-1.2, 2.8, 5):  # horizontal lines
        pts = []
        for a in np.linspace(-0.5 * math.pi, 0.5 * math.pi, 13):
            dirn = _n(J["Rc"] @ np.array([math.sin(a), math.cos(a), 0.25]))
            pts.append(f.surface_point(rc - up * t, dirn, t_max=7.0))
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 1.6:
                f.sub(Cone(a_, b_, fp(0.08, 0.14)), k=0.03)
    # the hood's rolled front edge round the face
    edge = []
    for a in np.linspace(-0.62 * math.pi, 0.62 * math.pi, 21):
        q = P((2.25 * math.sin(a), -1.6 - 0.25 * math.cos(a), -0.6 + 2.6 * math.cos(a)))
        edge.append(q)
    for a_, b_ in zip(edge[:-1], edge[1:]):
        f.add(Cone(a_, b_, rf(0.38)), k=0.12)
    # the shawl's lower edge: a rolled hem with a fringe
    hem = []
    for a in np.linspace(-0.9 * math.pi, 0.9 * math.pi, 25):
        dirn = _n(J["Rc"] @ np.array([math.sin(a), math.cos(a), -0.45]))
        q = f.surface_point(sc_, dirn, t_max=8.0)
        if q is not None:
            hem.append((q, dirn))
    for (q0, d0), (q1, d1) in zip(hem[:-1], hem[1:]):
        if np.linalg.norm(q1 - q0) < 2.0:
            f.add(Cone(q0 + d0 * 0.12, q1 + d1 * 0.12, rf(0.34)), k=0.1)
    for q, d0 in hem[::2]:
        if (J["Rc"].T @ d0)[1] < 0.1:
            continue  # fringe at the back and sides only
        ln = rng.uniform(0.7, 1.2)
        f.add(Cone(q + d0 * 0.1, q + d0 * 0.3 + np.array([0, 0, -ln]), rf(0.3), rf(0.24)), k=0.08)  # fringe
    # ---- white hair spilling from the hood over the shoulders
    for sx in (-1, 1):
        for j in range(4):
            q0 = P((sx * (1.2 + 0.2 * j), -1.3 + 0.35 * j, 0.6 - 0.2 * j))
            q1 = P((sx * (1.9 + 0.2 * j), -1.1 + 0.4 * j, -1.6))
            q2 = q1 + np.array([sx * 0.4, -0.2 + 0.2 * j, -rng.uniform(2.5, 4.2)])
            f.apply_ops(bezier_tube_ops(q0, q1, q2, rf(fp(0.42, 0.55)), rf(fp(0.26, 0.45)), n=8, k=0.12))
    # ---- the creel on her back on two straps, heaped with boulders
    back_n = _n(J["Rc"] @ np.array([0, 1.0, 0.15]))
    cb = f.surface_point(Pc((0, 0, -0.6)), back_n, t_max=8.0)
    cr_ax = _n(J["Rc"] @ np.array([0, 0.35, 1.0]))
    cr_bot = cb + back_n * 0.5 - cr_ax * 3.2
    cops, ctop = basket_ops(cr_bot, cr_ax, (1.0, 0, 0), 2.35, 1.75, 4.8, t=0.75, handle=False, seed=seed)
    f.apply_ops(cops)
    f.add(Ellipsoid(cb + back_n * 0.4 + cr_ax * 0.4, (1.8, 0.9, 2.2), _basis(cr_ax, (1.0, 0, 0))), k=0.4)  # creel resting on the back
    for j, (dx, dy, r_) in enumerate(((-0.8, 0.2, 1.05), (0.85, -0.3, 0.95), (0.1, 0.7, 0.9), (0.2, -0.6, 0.8))):
        c = ctop + _basis(cr_ax, (1.0, 0, 0)) @ np.array([dx, dy, 0.25 + 0.2 * j])
        f.add(Ellipsoid(c, (r_, r_ * 0.9, r_ * 0.8), rot_matrix(20 * j, 10 * j, 30 * j)), k=0.1)  # boulders heaped above the rim
    for sx in (-1, 1):  # straps from the rim over the shoulders and under the arms
        sh = J[("sh", sx)]
        p0 = ctop - _basis(cr_ax, (1.0, 0, 0))[:, 1] * 0.2 + np.array([sx * 1.4, 0, -0.4])
        p1 = sh + np.array([sx * -0.3, -0.4, 1.2])
        p2 = sh + np.array([0, -1.6, -1.4])
        st = [f.surface_point(q + np.array([0, -0.0, 3.0]), (0, 0, -1.0), t_max=6.0) for q in (p0, p1)]
        a = st[0] if st[0] is not None else p0
        b = st[1] if st[1] is not None else p1
        f.apply_ops(bezier_tube_ops(a, b + np.array([0, 0, 0.3]), p2, rf(0.4), rf(0.38), n=8, k=0.12))
    # ---- staff: knots and a knotted head
    for t in (0.3, 0.55, 0.75):
        q = foot + (top - foot) * t
        f.add(Sphere(q + np.array([0.3, 0.2, 0]), rf(0.48)), k=0.15)
    f.add(Ellipsoid(top + ax * 0.7, (0.85, 0.85, 1.1), _basis(ax, (1.0, 0, 0))), k=0.2)  # knotted root-ball head
    for j in range(4):
        a = 2 * math.pi * j / 4 + 0.4
        d = _basis(ax, (1.0, 0, 0)) @ np.array([math.cos(a), math.sin(a), 0.4])
        f.add(Sphere(top + ax * 0.9 + d * 0.7, rf(0.36)), k=0.12)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- frozen hillside: ice shards bursting from the staff's foot, a skin of ice, a cairn, frozen heather
    gops = []
    fc = np.array([STAFF_FOOT[0], STAFF_FOOT[1], H])
    gops.append(("add", Ellipsoid(fc + np.array([0.6, 0.6, 0.05]), (4.4, 3.6, 0.35), rot_matrix(0, 0, 30)), 0.0))  # ice sheet
    n_sh = 9 if not config.FDM else 6
    for j in range(n_sh):
        a = 2 * math.pi * j / n_sh + rng.uniform(-0.2, 0.2)
        r0 = rng.uniform(0.7, 1.6)
        b = fc + np.array([r0 * math.cos(a), r0 * math.sin(a), -0.1])
        lean = rng.uniform(30, 55)
        ln = rng.uniform(1.6, 3.0)
        d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                      math.cos(math.radians(lean))])
        gops.append(("add", Cone(b, b + d * ln, fp(0.55, 0.65), fp(0.2, 0.42)), 0.08))  # ice shard
    cairn = [(5.6, 6.0, 0.6, 1.5), (7.2, 4.8, 0.5, 1.2), (6.2, 4.4, 0.5, 1.1), (6.4, 5.4, 1.6, 1.0), (6.1, 5.2, 2.5, 0.75)]
    for (x, y, z, r_) in cairn:
        gops.append(("add", Ellipsoid((x, y, H + z), (r_, r_ * 0.85, r_ * 0.65), rot_matrix(0, 0, x * 23)), 0.15))
    for cx, cy in ((7.8, -4.2), (-7.6, 4.4)):  # heather tufts rimed with frost
        for _ in range(8):
            ang, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.7)
            p0 = np.array([cx + r * math.cos(ang), cy + r * math.sin(ang), H - 0.2])
            lean = rng.uniform(15, 40)
            ln = rng.uniform(1.3, 2.0)
            d = np.array([math.cos(ang) * math.sin(math.radians(lean)), math.sin(ang) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            mid = p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2
            gops += bezier_tube_ops(p0, mid, p0 + d * ln, rf(fp(0.26, 0.4)), rf(fp(0.2, 0.34)), n=4, k=0.05)
            gops.append(("add", Sphere(p0 + d * ln, rf(fp(0.28, 0.4))), 0.06))
    for (x, y, r) in [(9.0, 1.0, 0.6), (-2.0, 9.4, 0.55), (3.6, -9.4, 0.5)]:  # stones
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.085), pad=0.6)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + gf.to_manifold() + m_fig
    parts = out.decompose()
    if len(parts) > 1:
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the hood above the base top (the staff and creel excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)
