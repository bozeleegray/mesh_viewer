"""Japan-Inspired Village (#230): Road Checkpoint (#250, `jp_checkpoint`, 3x1).

A guarded road barrier: a roofed timber gate with a barrier pole across the road, a small guard hut
with a tiled hip-and-gable roof, a timber fence running off from the gate, a spear rack on the hut
wall and a notice board; two loose modular fence segments. Pieces: walls (base, gate, fixed fence,
hut walls, spear rack, notice board), roof (hut roof), fence_a, fence_b. Original design; not a copy
of a specific building."""
import numpy as np

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _lattice, _pits, _sliding_door
from village.vkit import FLOOR, T, D, U, bevel_plate, box, cyl, cyl_x, on_face, prism, rod, walls
from village.vkit_hip import gable_outline, hip_roof

ZB = 1.2                               # top of the base plate
HX, HY = 25.5, 3.0                     # guard hut centre
HWID, HDEP, HH = 20.0, 15.0, 35.0
OE = 2.0
GX, GH = 7.0, 34.0                     # gate post centre |x| and post top


def _fence(x0, x1, y, z0, rng):
    """Timber fence run along X standing on z0: post-and-rail segments of 9 mm with upright boards
    (a solid plank panel in FDM) and a diagonal brace."""
    n = max(1, int((x1 - x0) // 9.0))
    if (x1 - x0) - 9.0 * n >= 4.0:
        n += 1
    edges = [x0 + 9.0 * i for i in range(n)] + [x1]
    rb = max(0.6, fdm_min(0.6, 1.0))
    pw, cw, ch = fdm_pick((0.8, 1.0, 0.6), (1.0, 1.2, 1.6))
    rd = fdm_pick(0.5, 1.0)
    parts = []
    for xa, xb in zip(edges[:-1], edges[1:]):
        for xp in (xa, xb):
            parts.append(box(xp - pw, xp + pw, y - pw, y + pw, z0 - 0.2, z0 + 16.0))
            parts.append(box(xp - cw, xp + cw, y - cw, y + cw, z0 + 16.0, z0 + 16.0 + ch))
        for z in (z0 + 5.0, z0 + 12.5):
            parts.append(box(xa, xb, y - rd, y + rd, z, z + fdm_min(1.2, 1.4)))
        if config.FDM:
            parts.append(box(xa, xb, y - 0.8, y + 0.8, z0 + 2.0, z0 + 14.5))
        else:
            for x in np.arange(xa + 1.2, xb, 2.4):
                if abs(x - xa) < 1.2 or abs(x - xb) < 1.2:
                    continue
                parts.append(box(x - 0.8, x + 0.8, y - 0.4, y + 0.4, z0 + 2.0, z0 + 14.5))
        parts.append(rod((xa + 1.0, y - 0.6, z0 + 5.6), (xb - 1.0, y - 0.6, z0 + 12.9), rb, seg=8))
    return U(parts)


def _fence_piece(x0, x1, y, rng):
    """Loose modular fence segment on a flat strip; the peg at the right end plugs into the socket at
    the left end of the next one."""
    sw, sh = fdm_pick((1.6, 1.0), (2.0, 1.4))
    strip = D(box(x0, x1, y - sw, y + sw, ZB, ZB + sh), [box(x0 - 0.1, x0 + 1.5, y - 0.9, y + 0.9, ZB - 0.1, ZB + sh + 0.1)])
    peg = box(x1 - 0.2, x1 + 1.2, y - 0.6, y + 0.6, ZB, ZB + sh)
    out = U([strip, peg, _fence(x0 + 2.0, x1 - 0.9, y, ZB + sh, rng)])
    for L in (2.0, 1.4, 1.0, 0.7):
        if out.num_tri() >= 2400:
            break
        out = out.refine_to_length(L)
    return out


# ------------------------------------------------------------------ detail pass
def _paper_lantern(px, z_arm, s):
    """Paper lantern hung from an L bracket on the front face of a gate post at x = px: barrel body with
    rib rings (resin), dark caps top and bottom (the bottom a 45-degree cone) and a cord."""
    rr = config.r_haft(0.45)
    ya = -1.3
    yl = -4.0
    parts = [box(px - 0.6, px + 0.6, ya - 0.6, ya + 0.4, z_arm - 2.2, z_arm + 0.6),
             rod((px, ya, z_arm), (px, yl, z_arm), config.r_haft(0.5), seg=8),
             rod((px, ya, z_arm - 2.0), (px, yl + 1.2, z_arm), rr, seg=8)]
    zt = z_arm - 1.2
    parts.append(rod((px, yl, z_arm), (px, yl, zt), rr, seg=8))
    zb = zt - 4.6
    body = cyl(px, yl, zb + 0.5, 1.7, 3.6, 24)
    if not config.FDM:                                                  # shallow rib grooves
        body = D(body, [cyl(px, yl, z - 0.15, 2.0, 0.3, 24) - cyl(px, yl, z - 1, 1.5, 3, 24) for z in (zb + 1.4, zb + 2.3, zb + 3.2)])
    caps = [cyl(px, yl, zt - 0.6, 1.1, 0.6, 24), cyl(px, yl, zb - 0.6, 0.3, 1.15, 24, r2=1.25)]
    return U(parts + [body] + caps)


def _road_marker(x, y, rng):
    """Square stone road-marker pillar on a footing with a pyramid top and raised abstract marks (not real
    characters) down its road face."""
    parts = [box(x - 1.9, x + 1.9, y - 1.9, y + 1.9, ZB - 0.2, ZB + 1.0),
             box(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZB + 0.9, ZB + 12.0)]
    from manifold3d import Manifold
    parts.append(Manifold.batch_hull([box(x - 1.3, x + 1.3, y - 1.3, y + 1.3, ZB + 11.99, ZB + 12.0),
                                      box(x - 0.2, x + 0.2, y - 0.2, y + 0.2, ZB + 13.4, ZB + 13.41)]))
    mk = fdm_pick(0.35, 0.6)
    for k in range(5):
        z = ZB + 10.2 - k * 1.6
        L = rng.uniform(0.7, 1.6)
        xo = rng.uniform(-0.8, 0.8 - L * 0.5)
        if config.FDM:
            break
        parts.append(box(x + xo, x + xo + L, y + 1.25, y + 1.55, z - mk / 2, z + mk / 2))
    return U(parts)


def _stool_hat(x, y):
    """Guard's stool by the hut door with a conical straw hat resting on it."""
    rl = config.r_haft(0.5)
    zt = ZB + 4.6
    parts = [cyl(x, y, zt - 0.8, 1.7, 0.8, 24)]
    for a in (45, 135, 225, 315):
        ar = np.radians(a)
        parts.append(rod((x + 0.9 * np.cos(ar), y + 0.9 * np.sin(ar), zt - 0.7), (x + 1.4 * np.cos(ar), y + 1.4 * np.sin(ar), ZB - 0.2), rl, seg=8))
    bt = fdm_pick(0.6, 1.0)
    parts.append(cyl(x + 0.3, y, zt - 0.05, 2.6, bt, 32))                         # brim
    parts.append(cyl(x + 0.3, y, zt - 0.05 + bt - 0.01, 2.0, 1.3, 32, r2=0.25))
    parts.append(cyl(x + 0.3, y, zt - 0.05 + bt + 1.2, 0.35, 0.3, 12))
    return U(parts)


def _fire_buckets(x, y):
    """Fire buckets stacked in a pyramid (three, two, one) on a low stand against the hut."""
    r, h = 1.15, 1.9
    w = fdm_pick(0.6, 1.0)
    parts = [box(x - 3.8, x + 3.8, y - 1.5, y + 1.5, ZB - 0.2, ZB + 1.0)]
    for row, n in enumerate((3, 2, 1)):
        for k in range(n):
            bx = x + (k - (n - 1) / 2) * 2.4
            z = ZB + 1.0 - 0.05 + row * (h - 0.1)
            b = cyl(bx, y, z, r * 0.88, h, 24, r2=r) - cyl(bx, y, z + 0.6, r * 0.88 - w + 0.07, h, 24, r2=r - w)
            hoop = cyl(bx, y, z + h * 0.7, r + 0.1, fdm_pick(0.35, 0.6), 24) - cyl(bx, y, z, r - w, 3, 24)
            parts += [b, hoop]
    return U(parts)


def jp_checkpoint(seed=250):
    rng = np.random.default_rng(seed)

    # ---- base: packed earth with a gravel road along Y through the gate
    base = bevel_plate(-37.9, 37.9, -12.5, 12.5, ZB, fdm_pick(0.6, 0.3))
    pits = _pits(-37.0, 37.0, -12.0, 12.0, ZB, rng, density=fdm_pick(0.2, 0.0)) - box(-5.5, 5.5, -13.0, 13.0, 0, 5)
    ruts = [box(xr - 0.6, xr + 0.6, -12.6, 12.6, ZB - fdm_pick(0.4, 0.2), ZB + 1) for xr in (-3.2, 3.2)]
    base = D(base, [pits] + ruts)

    # ---- gate: posts on stone footings, lintel, tie beam, plaque, roof cap, barrier pole
    gate = []
    for s in (-1, 1):
        gate.append(box(s * GX - 1.3, s * GX + 1.3, -1.3, 1.3, ZB - 0.2, GH))
        gate.append(box(s * GX - 2.0, s * GX + 2.0, -2.0, 2.0, ZB - 0.2, ZB + 1.6))
        gate.append(box(s * GX - 1.6, s * GX + 1.6, -3.1, -1.1, ZB + 11.6, ZB + 14.4))
    gate.append(box(-10.0, 10.0, -1.2, 1.2, GH - 2.6, GH))
    gate.append(box(-GX, GX, -0.9, 0.9, GH - 8.0, GH - 6.4))
    gate.append(box(-3.0, 3.0, -0.8 - fdm_min(0.7, 1.0), -0.8, GH - 6.6, GH - 2.4))
    cap = [(-1.2, GH - 0.2), (1.2, GH - 0.2), (4.2, GH + 2.8), (4.2, GH + 3.6), (0.0, GH + 6.2),
           (-4.2, GH + 3.6), (-4.2, GH + 2.8)]
    gate.append(prism(cap, -10.0, 10.0))
    gate.append(cyl_x(-1.9, ZB + 13.0, max(0.9, config.r_haft(0.9)), -GX + 1.0, GX - 1.0))
    gate.append(box(GX - 1.2, GX + 1.2, -3.2, -1.0, ZB + 6.0, ZB + 9.0))

    # ---- fences off the gate
    fences = [_fence(-36.5, -9.0, 0.0, ZB, rng), _fence(9.0, 15.5, 0.0, ZB, rng)]

    # ---- guard hut
    win = dict(kind="window", u=0.0, z0=17.0, w=7.0, h=7.0, shutters=False)
    faces = {"front": [{"kind": "door", "u": -2.0, "z0": FLOOR, "w": 10.0, "h": 30.0}],
             "back": [win], "right": [win]}
    hut = walls(HWID, HDEP, HH, faces, "timber", rng, plinth=3.0)
    for face, ops in faces.items():
        for o in ops:
            if o["kind"] != "window":
                continue
            hut = hut - on_face(box(o["u"] - o["w"] / 2, o["u"] + o["w"] / 2, -0.1, T + 0.1, o["z0"], o["z0"] + o["h"]), face, HWID, HDEP)
            hut = hut + on_face(_lattice(o["u"], o["z0"], o["w"], o["h"]), face, HWID, HDEP)
    x0 = -2.0 + 5.0 + 1.7
    door = _sliding_door(x0, x0 + 10.0, FLOOR + 0.2, FLOOR + 30.0) ^ box(-10, 10, -5, 1, 0, 40)
    hut = hut + on_face(door, "front", HWID, HDEP)

    ix0, ix1, iy0, iy1 = -HWID / 2 + T, HWID / 2 - T, -HDEP / 2 + T, HDEP / 2 - T
    g = fdm_pick(0.4, 0.6)
    floor = box(ix0 - 0.1, ix1 + 0.1, iy0 - 0.1, iy1 + 0.1, FLOOR - 0.2, FLOOR + 0.6)
    grooves = [box(ix0 - 1, ix1 + 1, y - g / 2, y + g / 2, FLOOR + 0.3, FLOOR + 1.0) for y in np.arange(iy0 + 1.3, iy1, 2.6)]
    floor = D(floor, grooves)
    bench = box(ix0 - 0.1, ix0 + 4.0, iy0 + 1.0, iy1 - 1.0, FLOOR + 0.4, FLOOR + 5.5)
    brazier = D(cyl(4.0, 3.0, FLOOR + 0.4, 1.8, 3.4, r2=2.2), [cyl(4.0, 3.0, FLOOR + 2.8, 1.4, 2.0)])

    rr = max(config.r_haft(0.45), fdm_pick(0.0, 0.55))
    rack = [box(-6.0, 6.0, -1.4, 0.05, 20.0, 21.6), box(-6.0, 6.0, -1.4, 0.05, 3.0, 4.2)]
    for u in (-4.5, -1.5, 1.5, 4.5):
        rack.append(rod((u, -1.0, 3.2), (u + 0.6, -1.0, 27.0), rr, seg=8))
        rack.append(cyl(0, 0, 0, fdm_pick(0.75, 1.0), 3.0, seg=8, r2=fdm_pick(0.0, 0.4)).translate((u + 0.6, -1.0, 26.6)))
    rack = on_face(U(rack), "left", HWID, HDEP)
    hut = U([hut, floor, bench, brazier, rack]).translate((HX, HY, 0))

    # ---- notice board with three notices under a small roof
    board = [box(xp - 0.7, xp + 0.7, -7.7, -6.3, ZB - 0.2, ZB + 24.0) for xp in (-22.0, -14.0)]
    board.append(box(-23.0, -13.0, -7.6, -6.4, ZB + 12.0, ZB + 21.0))
    for sx, sw, sz, sh in ((-22.0, 3.0, ZB + 16.0, 4.0), (-18.5, 2.6, ZB + 14.0, 3.4), (-15.2, 1.8, ZB + 16.4, 3.6)):
        board.append(box(sx, sx + sw, -7.6 - fdm_min(0.3, 0.6), -7.5, sz, sz + sh))
    board.append(prism([(-8.4, ZB + 21.0), (-6.0, ZB + 21.0), (-6.0, ZB + 24.4), (-9.6, ZB + fdm_pick(23.0, 23.5)), (-9.6, ZB + 22.2)],
                       -23.6, -12.4))

    # ---- detail pass: paper lanterns on the gate posts, a road marker, a stool and hat, fire buckets
    extras = [_paper_lantern(-GX, GH - 9.4, -1), _paper_lantern(GX, GH - 9.4, 1), _road_marker(11.8, -8.6, rng),
              _stool_hat(19.6, -8.4), _fire_buckets(31.0, -5.7)]
    walls_piece = U([base] + gate + fences + [hut] + board + extras)

    # ---- roof: tiled hip-and-gable; board grooves in the gable triangles
    roof, info = hip_roof(HWID, HDEP, HH, np.random.default_rng(seed + 1), kind="tile", gable=6.0, oe=OE,
                          s0=0.5, s1=1.5, p=1.6, lift=1.2, ridge_rise=1.6)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.4, B - 1.0, 2.4):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    roof = D(roof, cuts).translate((HX, HY, 0))

    return {"walls": walls_piece, "roof": roof,
            "fence_a": _fence_piece(-36.5, -14.0, 8.5, rng),
            "fence_b": _fence_piece(-36.5, -25.0, -10.0, rng)}


jp_checkpoint.open_view = (("roof",),)

JP_CHECKPOINT = {
    "jp_checkpoint": ("Road Checkpoint", (3, 1), jp_checkpoint),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_checkpoint.py",
#  "items": [
#   {"id": "village:jp_checkpoint", "name": "Road Checkpoint", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_checkpoint.jpg", "function": "jp_checkpoint",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
