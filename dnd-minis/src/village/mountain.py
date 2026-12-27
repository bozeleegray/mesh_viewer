"""Mountain Stone Town set (#167). Shared dry-stone kit and the Stone Longhouse (#168).

Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS through MOUNTAIN. Face-local frame as in vkit: x along the face (left to
right seen from outside), y into the wall (0 = outer surface, negative = proud), z up.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (CLEAR, FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floor_flags, gable_roof, on_face,
                          opening_cut, opening_dress, prism, shell)
from village.vkit_fit import make_room


# ------------------------------------------------------------------ dry-stone kit
def _stone(xa, xb, za, zb, p, y_back=0.3):
    """One rubble stone proud of the face by p, its face bevelled so the edges read as rounded."""
    if xb - xa < 0.6 or zb - za < 0.6:
        return Manifold()
    bev = min(0.35, p * 0.55, (xb - xa) * 0.25, (zb - za) * 0.25)
    body = box(xa, xb, -p + bev, y_back, za, zb)
    face = box(xa + bev, xb - bev, -p, -p + 0.01, za + bev, zb - bev)
    return Manifold.batch_hull([body, face])


def quoin_rows(z0, z1, seed=0):
    """Course heights of the corner quoins. Seeded per building so the two faces meeting at a
    corner share the same rows and the long and short stones alternate round the corner."""
    rng = np.random.default_rng(seed)
    rows, z = [], z0
    while z < z1 - 0.5:
        h = rng.uniform(4.6, 6.0)
        if z1 - z - h < 2.5:
            h = z1 - z
        rows.append((z, z + h))
        z += h
    return rows


def drystone_texture(L, z0, z1, rng, parity=0, quoins=True, qseed=0, q_long=9.0, q_short=5.5, gap=0.5,
                     proud=(0.3, 0.8), course=(2.2, 4.4), length=(3.5, 9.0)):
    """Dry-laid rubble face: unmortared courses of irregular stones with wide open joints, small
    pinning stones in some joints, occasional through-stones standing further out, and large
    alternating long-and-short corner quoins that wrap the corner (quoins=True)."""
    stones = []
    qx = q_long + gap if quoins else 0.0
    xa_lim, xb_lim = -L / 2 + qx, L / 2 - qx
    z = z0
    while z < z1 - 0.8:
        ch = min(rng.uniform(*course), z1 - z)
        if z1 - z - ch < 1.8:
            ch = z1 - z
        x = xa_lim - rng.uniform(0, length[0])
        while x < xb_lim:
            ln = rng.uniform(*length)
            xa, xb = max(x, xa_lim), min(x + ln, xb_lim)
            if xb - xa > 1.6:
                p = rng.uniform(*proud)
                if rng.uniform() < 0.06:
                    p = proud[1] + 0.5                       # through-stone
                ta = rng.uniform(0.0, 0.45)                 # irregular bed and top lines
                tb = rng.uniform(0.0, 0.45)
                stones.append(_stone(xa + gap / 2, xb - gap / 2, z + gap / 2 + ta, z + ch - gap / 2 - tb, p))
                if rng.uniform() < 0.3 and x + ln < xb_lim - 1.0 and ch > 2.6:  # pinning stone in the joint
                    pz = z + rng.uniform(0.8, ch - 1.8)
                    stones.append(_stone(x + ln - 0.55, x + ln + 0.55, pz, pz + 1.1, proud[0] * 0.8))
            x += ln
        z += ch
    if quoins:
        for row, (za, zb) in enumerate(quoin_rows(z0, z1, qseed)):
            for s in (-1, 1):
                long_ = (row + parity + (s > 0)) % 2 == 0
                ln = q_long if long_ else q_short
                pq = proud[1] + 0.2
                if s > 0:
                    xa, xb = L / 2 - ln, L / 2 + pq
                else:
                    xa, xb = -L / 2 - pq, -L / 2 + ln
                stones.append(_stone(xa + gap / 2 * (s > 0), xb - gap / 2 * (s < 0), za + gap / 2, zb - gap / 2, pq))
                if not long_:  # filler stone beside a short quoin
                    fa, fb = (L / 2 - q_long - gap / 2, L / 2 - q_short - gap / 2) if s > 0 else \
                        (-L / 2 + q_short + gap / 2, -L / 2 + q_long + gap / 2)
                    stones.append(_stone(fa + gap / 2, fb - gap / 2, za + gap / 2 + 0.3, zb - gap / 2 - 0.2,
                                         proud[0] + 0.1))
    return U(stones)


def rune_band(x0, x1, z0, z1, y_face, pitch=3.0):
    """Incised chevron band (an original geometric pattern) cut into a face at y_face: a zigzag of
    V-grooves between two border lines. Returns the cutter."""
    gw = fdm_pick(0.35, 0.55)
    dep = fdm_pick(0.35, 0.45)
    cuts = [box(x0 + 0.6, x1 - 0.6, y_face - 1, y_face + dep, z, z + gw) for z in (z0 + 0.5, z1 - 0.5 - gw)]
    zm = (z0 + z1) / 2
    hh = (z1 - z0) / 2 - 1.3
    if hh > 0.4:
        ln = math.hypot(pitch / 2, 2 * hh)
        ang = math.degrees(math.atan2(2 * hh, pitch / 2))
        x = x0 + 1.4
        k = 0
        while x + pitch / 2 < x1 - 1.4:
            a = ang if k % 2 == 0 else -ang
            g = box(-ln / 2, ln / 2, y_face - 1, y_face + dep, -gw / 2, gw / 2).rotate((0, -a, 0))
            cuts.append(g.translate((x + pitch / 4, 0, zm)))
            x += pitch / 2
            k += 1
    return U(cuts)


def drystone_window(o, t=T):
    """Window in a dry-stone wall dressed with laid stones instead of the kit's flat jamb boards:
    alternating long-and-short jamb stones (one per course, both sides), a projecting sill stone
    and a through-lintel running well past the jambs. o["carve"] cuts a chevron band in the lintel.
    Mullion and transom as in the kit window."""
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    mf = max(1.0, config.min_feature())
    cut = opening_cut(o, t)
    bars = U([box(u - mf / 2, u + mf / 2, t / 2 - 0.5, t / 2 + 0.5, z0, z0 + h),
              box(u - w / 2, u + w / 2, t / 2 - 0.5, t / 2 + 0.5, z0 + h * 0.55 - mf / 2, z0 + h * 0.55 + mf / 2)]) ^ cut
    parts = [bars, _stone(u - w / 2 - 2.4, u + w / 2 + 2.4, z0 - 1.8, z0, 1.3)]
    lint = _stone(u - w / 2 - 3.6, u + w / 2 + 3.6, z0 + h, z0 + h + 3.2, 1.1)
    if o.get("carve"):
        lint = D(lint, [rune_band(u - w / 2 - 2.9, u + w / 2 + 2.9, z0 + h + 0.2, z0 + h + 3.0, -1.1)])
    parts.append(lint)
    n = max(2, int(round(h / 3.0)))
    ch = h / n
    for i in range(n):
        wide = 3.2 if i % 2 == 0 else 2.0
        za, zb = z0 + i * ch + 0.25, z0 + (i + 1) * ch - 0.25
        parts.append(_stone(u + w / 2, u + w / 2 + wide - 0.25, za, zb, 0.9))
        parts.append(_stone(u - w / 2 - wide + 0.25, u - w / 2, za, zb, 0.9))
    return U(parts)


def drystone_walls(w, d, hw, faces, rng, qseed=0, t=T, floor=FLOOR, win_style="kit"):
    """Shell of thick dry-stone walls with large corner quoins; openings dressed in stone.
    win_style="drystone" dresses windows with drystone_window (laid jambs, sill and through-lintel)
    and clears the rubble back to a straight line beside them."""
    s = shell(w, d, hw, t, floor)
    cuts, adds = [], []
    for i, face in enumerate(("front", "right", "back", "left")):
        ops = faces.get(face, [])
        L = w if face in ("front", "back") else d
        lc = [opening_cut(o, t) for o in ops]
        dry = [win_style == "drystone" and o["kind"] == "window" for o in ops]
        grow = [box(o["u"] - o["w"] / 2 - 3.7, o["u"] + o["w"] / 2 + 3.7, -3, 1, o["z0"] - 2.0, o["z0"] + o["h"] + 3.4)
                if dr else
                box(o["u"] - o["w"] / 2 - 2.4, o["u"] + o["w"] / 2 + 2.4, -3, 1, o["z0"] - 1.2, o["z0"] + o["h"] + 2.8)
                for o, dr in zip(ops, dry)]
        tex = D(drystone_texture(L, 0, hw, rng, parity=i % 2, qseed=qseed), grow)
        adds.append(on_face(tex, face, w, d))
        adds += [on_face(drystone_window(o, t) if dr else opening_dress(o, "stone", t), face, w, d)
                 for o, dr in zip(ops, dry)]
        cuts += [on_face(c, face, w, d) for c in lc]
    return U([D(s, cuts)] + adds)


def ridge_stones(x0, x1, z_ridge, block=6.0, gap=0.35, joined=False, seed=0):
    """Dressed ridge stones along X: saddle blocks with a rounded back and splayed feet that sit
    down over both slopes of a 45-degree roof whose upper surface meets at z_ridge.
    joined=True: one continuous saddle with shallow joints at varied block lengths (4.5-7.5 mm),
    so the ridge reads as a laid run of stones rather than a row of separate blocks."""
    if joined:
        saddle = Manifold.batch_hull([box(x0, x1, -3.3, 3.3, z_ridge - 3.4, z_ridge - 3.3),
                                      cyl_x(0, z_ridge - 0.3, 2.3, x0, x1, config.seg(40))])
        rng = np.random.default_rng(seed)
        gw = fdm_pick(0.35, 0.5)
        core = cyl_x(0, z_ridge - 0.3, 2.3 - fdm_pick(0.4, 0.5), x0 - 1, x1 + 1, config.seg(40))
        joints = []
        x = x0 + rng.uniform(4.5, 7.5)
        while x < x1 - 3.0:
            joints.append(box(x - gw / 2, x + gw / 2, -4, 4, z_ridge - 3.5, z_ridge + 3) - core)
            x += rng.uniform(4.5, 7.5)
        return D(saddle, joints)
    out = []
    x = x0
    while x < x1 - 0.5:
        xb = min(x + block, x1)
        foot = box(x + gap / 2 * (x > x0), xb - gap / 2 * (xb < x1), -3.3, 3.3, z_ridge - 3.4, z_ridge - 3.3)
        back = cyl_x(0, z_ridge - 0.3, 2.3, x + gap / 2 * (x > x0), xb - gap / 2 * (xb < x1), config.seg(40))
        out.append(Manifold.batch_hull([foot, back]))
        x = xb
    return U(out)


def stone_chimney(x0, x1, y0, y1, z0, z_tex, z_top, rng, qseed=5):
    """Squat dry-stone stack: plain core from z0, rubble texture above z_tex, a corbelled cap
    course on a 45-degree underside and an open flue."""
    core = box(x0, x1, y0, y1, z0, z_top)
    lx, ly = x1 - x0, y1 - y0
    kw = dict(quoins=True, q_long=min(4.0, lx / 2 - 0.6), q_short=2.6, qseed=qseed, proud=(0.25, 0.6),
              length=(2.4, 4.5), course=(2.0, 3.2))
    tex = [drystone_texture(lx, z_tex, z_top, rng, parity=0, **kw).translate(((x0 + x1) / 2, y0, 0)),
           drystone_texture(lx, z_tex, z_top, rng, parity=0, **kw).rotate((0, 0, 180)).translate(((x0 + x1) / 2, y1, 0)),
           drystone_texture(ly, z_tex, z_top, rng, parity=1, **kw).rotate((0, 0, -90)).translate((x0, (y0 + y1) / 2, 0)),
           drystone_texture(ly, z_tex, z_top, rng, parity=1, **kw).rotate((0, 0, 90)).translate((x1, (y0 + y1) / 2, 0))]
    o = 1.0
    cap = Manifold.batch_hull([box(x0, x1, y0, y1, z_top - o, z_top - o + 0.01),
                               box(x0 - o, x1 + o, y0 - o, y1 + o, z_top, z_top + 1.6)])
    flue = box(x0 + 1.8, x1 - 1.8, y0 + 1.8, y1 - 1.8, z_top - 5, z_top + 3)
    return D(U([core, cap] + tex), [flue])


def log_stack_x(x0, x1, y_wall, rng, r=1.5, rows=((0, 3), (1, 2))):
    """Firewood stack with logs along X, laid against a wall face at y_wall (stack toward +y)."""
    logs = []
    for row, n in rows:
        zc = r + row * (2 * r - 0.8)
        for k in range(n):
            yc = y_wall + r + row * (r - 0.1) + k * (2 * r - 0.3)
            xa, xb = x0 + rng.uniform(0, 1.0), x1 - rng.uniform(0, 1.0)
            lg = cyl_x(yc, zc, r * rng.uniform(0.95, 1.0), xa, xb, config.seg(32))
            if not config.FDM:
                for xe in (xa, xb):
                    ring = cyl_x(yc, zc, r * 0.55, xe - 0.25, xe + 0.25, 24) - cyl_x(yc, zc, r * 0.55 - 0.3, xe - 1, xe + 1, 24)
                    lg = lg - ring
            logs.append(lg)
    return U(logs) ^ box(-200, 200, -200, 200, 0, 100)


def slate_roof(w, d, hw, seed, pitch=45, chimney=None, oe=2.6, og=2.0, row=None, ridge_joined=False, kind="slate"):
    """Removable slate gable roof (ridge along X) with dry-stone gables and dressed ridge stones.
    chimney = (x0, x1, y0, y1): a squat stone stack in the roof piece, its foot at the lip bottom.
    row: slate-row pitch along the slope (None = vkit default 2.6 mm; about 4.6 for stone slabs).
    ridge_joined: continuous ridge with shallow joints (ridge_stones joined=True).
    kind: "slate" or "slab" (heavy stone slabs, vkit roof_rows)."""
    roof, info = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=pitch, kind=kind, gable="none",
                            oe=oe, og=og, row=row)
    r_und, r_top = info["ridge_under"], info["ridge_top"]
    tri = [(-d / 2, hw), (d / 2, hw), (0, r_und + 0.2)]
    parts = [roof]
    for s in (-1, 1):
        xo = s * w / 2
        st = drystone_texture(d, hw, r_und, np.random.default_rng(seed + 20 + s), quoins=False, proud=(0.3, 0.7))
        st = st.rotate((0, 0, -90 if s < 0 else 90)).translate((xo, 0, 0))
        parts.append(st ^ prism(tri, xo - 1.2, xo + 1.2))
    parts.append(ridge_stones(-(w / 2 + og), w / 2 + og, r_top + 0.4, joined=ridge_joined, seed=seed + 40))
    if chimney:
        x0, x1, y0, y1 = chimney
        parts.append(stone_chimney(x0, x1, y0, y1, hw - 3.0, r_top - 5.0, r_top + 5.5,
                                   np.random.default_rng(seed + 30)))
    return U(parts)


# ------------------------------------------------------------------ Stone Longhouse (#168)
def lean_to_log_store(x0, x1, yw, rng, r=1.15):
    """Lean-to log store against a back wall whose outer face is at y = yw (store toward +y,
    4.8 mm deep): a plank sill, a nested stack of logs (rows of two and one), two corner posts
    with a beam, and a mono-pitch plank roof (about 34 degrees) let into the wall."""
    parts = [box(x0, x1, yw - 0.3, yw + 4.9, 0, 0.6)]
    for row in range(6):
        zc = 0.45 + r + row * r * 1.6            # rows overlap a little so the stack is one body
        ys = (yw - 0.2 + r, yw - 0.3 + 3 * r) if row % 2 == 0 else (yw - 0.25 + 2 * r,)
        for yc in ys:
            xa, xb = x0 + 1.4 + rng.uniform(0, 0.6), x1 - 1.4 - rng.uniform(0, 0.6)
            lg = cyl_x(yc, zc, r * rng.uniform(0.95, 1.0), xa, xb, config.seg(32))
            if not config.FDM:
                for xe in (xa, xb):
                    lg = lg - (cyl_x(yc, zc, r * 0.55, xe - 0.25, xe + 0.25, 24) -
                               cyl_x(yc, zc, r * 0.55 - 0.3, xe - 1, xe + 1, 24))
            parts.append(lg)
    zt0, zt1, rt = 18.6, 14.8, fdm_min(1.2, 1.3)       # roof top at the wall and at the front edge
    ya, yb = yw - 0.5, yw + 4.8
    zu = lambda y: zt0 - rt + (y - ya) / (yb - ya) * (zt1 - zt0)
    zf = zu(yw + 4.2)
    for xp in (x0 + 0.65, x1 - 0.65):
        parts.append(box(xp - 0.65, xp + 0.65, yw + 3.6, yw + 4.8, 0, zf + 0.2))
    parts.append(box(x0, x1, yw + 3.6, yw + 4.8, zf - 1.2, zf + 0.2))
    slab = prism([(ya, zt0 - rt), (yb, zt1 - rt), (yb, zt1), (ya, zt0)], x0 - 0.6, x1 + 0.6)
    grooves = [prism([(yw + 1.4, zu(yw + 1.4) + rt - 0.3), (yb + 1, zt1 - 0.3 - 0.67), (yb + 1, zt1 + 1), (yw + 1.4, zt0 + 1)],
                     x - 0.17, x + 0.17) for x in np.arange(x0 + 1.8, x1 - 0.5, 2.4)]
    parts.append(D(slab, grooves))
    return U(parts)


def longhouse_fittings(w, d, rng):
    """Longhouse interior extras: a plank partition fencing a byre stall off the east end (straw,
    a stone manger, a tether ring), two shelves on brackets with jars and bowls on the back wall,
    a peg rail with a hanging cloak, and a rotary quern by the hearth."""
    out = []
    xi, yi = w / 2 - T, d / 2 - T              # inner faces (32.6, 18.0)
    pt = fdm_min(1.0, 1.2)
    # partition across the east end, front wall to y = -1.7 (passage to the box bed behind it)
    px, ya, yb = 18.0, -yi, -1.7
    panel = box(px - pt / 2, px + pt / 2, ya, yb, FLOOR - 0.3, FLOOR + 11.0)
    panel = D(panel, [box(px - pt / 2 - 0.1, px - pt / 2 + 0.3, y - 0.17, y + 0.17, FLOOR, FLOOR + 11.1)
                      for y in np.arange(ya + 2.4, yb - 0.8, 2.4)])
    out += [panel, box(px - 0.7, px + 0.7, ya, yb, FLOOR + 11.0, FLOOR + 12.2),
            box(px - 0.7, px + 0.7, yb - 1.4, yb, FLOOR - 0.3, FLOOR + 13.0)]
    # byre stall: straw on the floor, stone manger against the east wall, tether ring
    straw = []
    for _ in range(26):
        x, y = rng.uniform(px + 2.0, xi - 1.5), rng.uniform(ya + 1.5, yb - 1.5)
        rr = rng.uniform(1.2, 2.0)
        straw.append(Manifold.sphere(1.0, config.seg(16)).scale((rr * 1.4, rr, 0.45)).rotate((0, 0, rng.uniform(0, 180)))
                     .translate((x, y, FLOOR)))
    out.append(U(straw) ^ box(px + pt / 2, xi, ya, yb, FLOOR - 0.3, FLOOR + 1.0))
    mg = D(box(xi - 4.2, xi + 0.1, -15.0, -7.0, FLOOR - 0.3, FLOOR + 4.5), [box(xi - 3.1, xi - 1.0, -14.0, -8.0, FLOOR + 1.5, FLOOR + 6)])
    out.append(mg)
    out.append(cyl_x(-4.0, FLOOR + 10.0, 1.0, xi - 0.6, xi + 0.1, 24) - cyl_x(-4.0, FLOOR + 10.0, 0.45, xi - 1, xi + 1, 16))
    # shelves on brackets against the back wall, with jars and bowls
    st = fdm_min(1.0, 1.2)
    for zs in (FLOOR + 15.0, FLOOR + 20.0):
        out.append(box(-6.0, 4.0, yi - 3.0, yi + 0.05, zs - st, zs))
        for xb in (-5.0, 2.8):
            out.append(prism([(yi + 0.05, zs - st), (yi - 2.6, zs - st), (yi + 0.05, zs - st - 2.65)], xb, xb + 0.9))
        for k, x in enumerate(np.arange(-4.6, 3.5, 2.4)):
            if (k + int(zs)) % 2 == 0:
                out.append(cyl(x, yi - 1.5, zs - 0.05, 0.9, rng.uniform(2.0, 2.8), 24, r2=0.7))
            else:
                out.append(cyl(x, yi - 1.5, zs - 0.05, 1.0, 0.9, 24, r2=1.3))
    # peg rail with three pegs and a hanging cloak
    out.append(box(-13.0, -7.0, yi - 0.45, yi + 0.05, FLOOR + 11.0, FLOOR + 13.0))
    rp = config.r_haft(0.5)
    out += [cyl_y(x, FLOOR + 12.0, rp, yi - 2.0, yi - 0.3, 16) for x in (-12.0, -10.0, -8.0)]
    out.append(Manifold.batch_hull([box(-12.7, -11.3, yi - 1.6, yi - 0.45, FLOOR + 11.4, FLOOR + 12.4),
                                    box(-13.2, -10.6, yi - 1.3, yi - 0.45, FLOOR + 3.8, FLOOR + 3.9)]))
    # rotary quern by the hearth: bed stone, runner stone with an eye and an upright handle
    qx, qy = -20.0, 12.5
    out.append(cyl(qx, qy, FLOOR - 0.3, 2.6, 2.3, config.seg(40)))
    out.append(D(cyl(qx, qy, FLOOR + 2.0, 2.4, 1.7, config.seg(40)), [cyl(qx, qy, FLOOR + 2.7, 0.7, 2, 20)]))
    out.append(cyl(qx + 1.6, qy, FLOOR + 3.5, config.r_haft(0.5), 2.6, 16))
    return out


def gable_loft_opening(roof, w, d, hw):
    """Loft opening in the east gable of a slate_roof: cut through the gable wall, the rubble
    cleared round it, with laid jamb stones, a sill stone and a through-lintel."""
    clear = box(-3.9, 3.9, -3.0, -0.01, hw + 2.4, hw + 12.6)
    cut = box(-2.0, 2.0, -3.0, T + 0.6, hw + 4.0, hw + 9.5)
    dress = [_stone(-2.9, 2.9, hw + 2.6, hw + 4.0, 1.0), _stone(-3.7, 3.7, hw + 9.5, hw + 12.4, 1.0)]
    for s in (-1, 1):
        dress.append(_stone(min(s * 2.0, s * 3.4), max(s * 2.0, s * 3.4), hw + 4.2, hw + 6.7, 0.8))
        dress.append(_stone(min(s * 2.0, s * 2.9), max(s * 2.0, s * 2.9), hw + 6.9, hw + 9.3, 0.8))
    roof = D(roof, [on_face(clear, "right", w, d), on_face(cut, "right", w, d)])
    return U([roof, on_face(U(dress), "right", w, d)])


@make_room(("walls", "roof"))
def longhouse(seed=168):
    """Low dry-stone dwelling, 3x2. Thick rubble walls with big long-and-short corner quoins, small
    deep-set windows, a front door under a carved chevron lintel with a threshold slab, a woodpile
    against the back wall. Inside: flagstone floor, a stone chimney breast in the west end wall with
    an arched fireplace, raised hearth and logs, a table and benches, a box bed and a barrel.
    Removable 45-degree slate roof with dry-stone gables, dressed ridge stones and a squat stone
    chimney stack that continues the breast."""
    rng = np.random.default_rng(seed)
    w, d = 3 * G - 6.2, 2 * G - 10.0         # 70.0 x 40.8
    hw = 36.0
    qseed = seed + 11
    door = {"kind": "door", "u": 9.0, "z0": FLOOR, "w": 12.0, "h": 30.5, "leaf": "right"}
    faces = {"front": [{"kind": "window", "u": -21.0, "z0": 14.0, "w": 6.5, "h": 9.0, "carve": True},
                       {"kind": "window", "u": -6.0, "z0": 14.0, "w": 6.5, "h": 9.0, "carve": True}, door],
             "back": [{"kind": "window", "u": -14.0, "z0": 15.0, "w": 6.0, "h": 8.0},
                      {"kind": "window", "u": 16.0, "z0": 15.0, "w": 6.0, "h": 8.0}],
             "right": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 6.0, "h": 8.0}]}
    body = drystone_walls(w, d, hw, faces, rng, qseed=qseed, win_style="drystone")
    body = body - floor_flags(w, d, FLOOR, rng, size=5.0)

    # carved lintel stone over the door: proud, with an incised chevron band
    u, dw, ztop = door["u"], door["w"], door["z0"] + door["h"]
    lint = _stone(u - dw / 2 - 4.0, u + dw / 2 + 4.0, ztop, ztop + 3.6, 1.2)
    lint = D(lint, [rune_band(u - dw / 2 - 3.2, u + dw / 2 + 3.2, ztop + 0.2, ztop + 3.4, -1.2)])
    # threshold slab and a worn step outside the door
    step = _stone(u - dw / 2 - 2.5, u + dw / 2 + 2.5, 0.0, FLOOR, 3.0, y_back=T)
    step = D(step, [box(u - dw / 2 - 3, u + dw / 2 + 3, -2.0 - 0.17, -2.0 + 0.17, FLOOR - 0.3, FLOOR + 1)])
    body = body + on_face(U([lint, step]), "front", w, d)

    # lean-to log store against the back wall, between the back windows (inside the 2-square depth)
    body = body + lean_to_log_store(-6.5, 6.5, d / 2, np.random.default_rng(seed + 5))

    # ---- chimney breast in the west end wall with an arched fireplace facing east
    xi = -w / 2 + T                          # inner face of the west wall
    bx1 = xi + 7.0
    by = 6.0
    ztb = hw - 3.0 - 0.5                     # clear of the roof's locating lip
    breast = box(xi - 0.1, bx1, -by, by, FLOOR - 0.3, ztb)
    fw, fh = 7.0, 9.0
    zf = FLOOR + 1.2
    fire = box(bx1 - 5.0, bx1 + 1, -fw / 2, fw / 2, zf, zf + fh - fw / 2) + \
        Manifold.cylinder(6.0, fw / 2, fw / 2, config.seg(48)).rotate((0, 90, 0)).translate((bx1 - 5.0, 0, zf + fh - fw / 2))
    flue = box(bx1 - 4.6, bx1 - 1.6, -1.5, 1.5, zf + 2.0, ztb + 1)  # throat up the breast
    breast = D(breast, [fire, flue])
    brng = np.random.default_rng(seed + 7)
    btex = drystone_texture(2 * by, FLOOR, ztb, brng, quoins=True, q_long=3.6, q_short=2.4, qseed=seed + 3,
                            proud=(0.2, 0.5), length=(2.4, 4.6), course=(2.0, 3.2), gap=0.45)
    btex = btex.rotate((0, 0, 90)).translate((bx1, 0, 0))
    btex = D(btex, [box(bx1 - 1, bx1 + 2, -fw / 2 - 1.6, fw / 2 + 1.6, FLOOR, zf + fh + 1.6)])
    arch = (cyl_x(0, zf + fh - fw / 2, fw / 2 + 1.6, bx1 - 0.1, bx1 + 0.7) -
            cyl_x(0, zf + fh - fw / 2, fw / 2, bx1 - 1, bx1 + 2) - box(bx1 - 1, bx1 + 2, -10, 10, 0, zf + fh - fw / 2))
    jambs = [box(bx1 - 0.1, bx1 + 0.7, min(s * fw / 2, s * (fw / 2 + 1.6)), max(s * fw / 2, s * (fw / 2 + 1.6)),
                 FLOOR, zf + fh - fw / 2) for s in (-1, 1)]
    mantel = box(bx1 - 0.2, bx1 + 1.6, -by + 0.4, by - 0.4, zf + fh + 1.6, zf + fh + 2.8)
    mantel = U([mantel, Manifold.batch_hull([box(bx1 - 0.2, bx1, -by + 0.4, by - 0.4, zf + fh + 0.2, zf + fh + 0.21),
                                             box(bx1 - 0.2, bx1 + 1.6, -by + 0.4, by - 0.4, zf + fh + 1.6, zf + fh + 1.61)])])
    hearth = box(bx1 - 0.2, bx1 + 4.5, -6.5, 6.5, FLOOR - 0.3, zf)
    hearth = D(hearth, [box(bx1 + 2.2, bx1 + 2.55, -7, 7, zf - 0.3, zf + 1),
                        box(bx1 - 1, bx1 + 5, -0.17, 0.17, zf - 0.3, zf + 1)])
    logs = [cyl_y(bx1 - 2.6 + 0.9 * k, zf + 0.9 + 0.6 * (k == 1), 0.85, -2.6 + 0.3 * k, 2.4 - 0.2 * k, 24) for k in range(3)]
    pot_hook = U([box(bx1 - 2.8, bx1 - 2.0, -0.4, 0.4, zf + fh - fw / 2 - 2.4, zf + fh - fw / 2 - 0.6),
                   box(bx1 - 5.3, bx1 - 2.0, -0.4, 0.4, zf + fh - fw / 2 - 1.4, zf + fh - fw / 2 - 0.6)])  # crane bar from the fireback
    pot = cyl(bx1 - 2.4, 0, zf + fh - fw / 2 - 5.8, 2.0, 3.6, 32, r2=2.3)
    pot = D(pot, [cyl(bx1 - 2.4, 0, zf + fh - fw / 2 - 3.6, fdm_pick(1.5, 1.2), 3, 32)])
    hearth_set = U([breast, btex, arch, mantel, hearth, pot_hook, pot] + jambs + logs)

    # ---- furniture: table with two benches, box bed in the north-east corner, barrel
    tt = fdm_min(1.2, 1.4)
    tz = FLOOR + 9.5
    tx0, tx1, ty0, ty1 = -10.0, 6.0, -3.0, 4.0
    furn = [box(tx0, tx1, ty0, ty1, tz - tt, tz)]
    furn += [box(x - 0.7, x + 0.7, y - 0.7, y + 0.7, FLOOR - 0.3, tz - tt + 0.05) for x in (tx0 + 1.2, tx1 - 1.2)
             for y in (ty0 + 1.0, ty1 - 1.0)]
    for yb0, yb1 in ((ty0 - 4.2, ty0 - 1.8), (ty1 + 1.8, ty1 + 4.2)):
        bz = FLOOR + 5.5
        furn.append(box(tx0 + 1.0, tx1 - 1.0, yb0, yb1, bz - tt, bz))
        furn += [box(x - 0.6, x + 0.6, yb0 + 0.3, yb1 - 0.3, FLOOR - 0.3, bz - tt + 0.05) for x in (tx0 + 2.0, tx1 - 2.0)]
    furn.append(cyl((tx0 + tx1) / 2 - 3, 0.5, tz - 0.05, 1.3, 1.0, 24, r2=1.5))      # bowl
    furn.append(cyl((tx0 + tx1) / 2 + 3, -0.5, tz - 0.05, 0.9, 2.6, 24))              # cup
    # box bed: plank frame, straw mattress, rolled blanket, against the back wall at the east end
    bx0, bx1b = w / 2 - T - 13.0, w / 2 - T
    by0, by1 = d / 2 - T - 8.5, d / 2 - T
    side = fdm_min(1.0, 1.2)
    frame = D(box(bx0, bx1b, by0, by1, FLOOR - 0.3, FLOOR + 6.0), [box(bx0 + side, bx1b - side, by0 + side, by1 - side, FLOOR + 3.0, FLOOR + 7)])
    mattress = Manifold.batch_hull([box(bx0 + side, bx1b - side, by0 + side, by1 - side, FLOOR + 2.9, FLOOR + 3.0),
                                    box(bx0 + side + 0.6, bx1b - side - 0.6, by0 + side + 0.6, by1 - side - 0.6, FLOOR + 4.8, FLOOR + 4.9)])
    blanket = cyl_y(bx0 + side + 3.0, FLOOR + 5.5, 1.5, by0 + side + 0.3, by1 - side - 0.3, 32)
    furn += [frame, mattress, blanket]
    # barrel beside the door inside, clear of the door opening
    bxr, byr = -1.0, -d / 2 + T + 3.4
    barrel = cyl(bxr, byr, FLOOR - 0.3, 2.6, 8.3, 40, r2=2.6) + cyl(bxr, byr, FLOOR + 3.0, 2.85, 2.0, 40)
    hoops = [cyl(bxr, byr, z, 2.75, fdm_min(0.6, 1.0), 40) for z in (FLOOR + 0.8, FLOOR + 6.4)]
    furn += [barrel] + hoops
    furn += longhouse_fittings(w, d, np.random.default_rng(seed + 13))
    walls_piece = U([body, hearth_set] + furn)

    # ---- roof: 45-degree slate, dry-stone gables, joined ridge stones, squat chimney, loft opening
    cx0 = -w / 2 + T + CLEAR
    roof = slate_roof(w, d, hw, seed, chimney=(cx0, cx0 + 7.0, -5.0, 5.0), ridge_joined=True)
    roof = gable_loft_opening(roof, w, d, hw)
    return {"walls": walls_piece, "roof": roof}


longhouse.open_view = (("roof",),)

MOUNTAIN = {
    "mtn_longhouse": ("Stone Longhouse", (3, 2), longhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mountain.py",
#  "items": [
#   {"id": "village:mtn_longhouse", "name": "Stone Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_longhouse.jpg", "function": "longhouse",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
