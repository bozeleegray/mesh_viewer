"""Japan-Inspired Village (#230): Shop with Curtains (#245, `jp_shop`, 2x2).

A small two-storey street shop. Ground storey: timber frame with white plaster panels on a stone
footing; the street front is a wide open shopfront whose doorway carries a split fabric curtain
hanging from a rod, beside a two-tier plank display shelf set out in front with bowls, jars and bolts
of cloth; a hanging sign board and a small tiled pent roof run along the front above the shopfront.
Inside: an earth-floor entry, a raised plank sales floor with a low counter and shelves of goods
along the back wall. Upper storey (removable): a low plastered storey with a wide wooden lattice
window on the street and small lattice windows at the sides, floorboards and a locating lip into
the ground storey. Roof (removable): round-tile hip-and-gable (curved roof kit, vkit_hip.hip_roof,
#136). Three pieces: walls (with base and interior), upper, roof. Original design; not a copy of
a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.jp_teahouse import _pent
from village.vkit import CLEAR, FLOOR, T, D, U, box, cyl, cyl_x, floorboards, lip_frame, on_face, prism, rod, shell, stone_texture
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture

W_, D_ = 36.0, 26.0                     # storey footprint
H1 = 34.0                               # ground-storey wall top (above its own floor base); 38 before #552
H2 = 15.0                               # upper-storey wall height (above its floor underside); 17 before #552
SF_H = 28.0                             # shopfront opening height above the floor (30.5 before #552)
CX, CY = 0.0, 5.0                       # house centre on the plate (street to the front, -Y)
OE = 3.6
SFU, SFW = -4.0, 24.0                   # shopfront opening: centre (face-local u), width
DU, DWD = -10.0, 10.0                   # doorway (curtained) within the shopfront: centre, width
Z_RAISED = FLOOR + 3.0                  # raised sales floor


def _za():
    return fdm_pick(1.2, 1.8)


def _curtain(u0, u1, z_top, drop=11.0, panels=3):
    """Face-local split curtain hanging from a rod just outside the wall face: `panels` cloth panels
    separated by slits, each with a soft fold relief and a hem band; a round crest on the middle panel."""
    th = fdm_min(0.6, 1.0)
    y0 = -1.2 - th
    rod_ = cyl_x(-1.2 - th / 2, z_top + 0.4, config.r_haft(0.55), u0 - 1.2, u1 + 1.2)
    brackets = [box(u - 0.5, u + 0.5, -1.2 - th - 0.4, 0.05, z_top - 0.4, z_top + 1.2) for u in (u0 - 0.8, u1 + 0.8)]
    slit = fdm_pick(0.5, 0.8)
    fw = fdm_min(0.6, 1.1)                                       # a fold is a rib: 0.6 mm is below the FDM minimum (#1280)
    pw = (u1 - u0 - (panels - 1) * slit) / panels
    parts = [rod_] + brackets
    for i in range(panels):
        a = u0 + i * (pw + slit)
        panel = box(a, a + pw, y0, -1.2, z_top - drop, z_top + 0.5)
        folds = [box(x - fw / 2, x + fw / 2, y0 - fdm_pick(0.25, 0.4), y0 + 0.05, z_top - drop + 1.4, z_top - 0.6)
                 for x in np.linspace(a + 1.0, a + pw - 1.0, 3)]
        hem = box(a, a + pw, y0 - fdm_pick(0.25, 0.4), y0 + 0.05, z_top - drop, z_top - drop + fdm_min(0.8, 1.1))
        parts += [panel, hem] + folds
        if i == panels // 2:
            ring = Manifold.cylinder(fdm_pick(0.3, 0.45), 1.8, 1.8, config.seg(32)).rotate((90, 0, 0))
            hole = Manifold.cylinder(2.0, 1.8 - fdm_pick(0.5, 0.8), 1.8 - fdm_pick(0.5, 0.8), config.seg(32)).rotate((90, 0, 0))
            parts.append((ring - hole.translate((0, 0.5, 0))).translate((a + pw / 2, y0 + 0.05, z_top - drop / 2 + 0.5)))
    return U(parts)


def _shelf(x0, x1, y0, y1, za, rng):
    """Three-tier stepped plank display shelf on legs (#552: the two-tier shelf was small beside the
    shopfront): bowls and lidded jars on the front tier, a basket of fruit and stacked bowls on the
    middle tier, bolts of cloth on the top tier, and a lidded tub on the ground beside it."""
    pt = fdm_min(1.0, 1.2)
    dy = (y1 - y0) / 3
    tiers = [(za + 4.5, y0), (za + 8.0, y0 + dy), (za + 11.5, y0 + 2 * dy)]
    parts = []
    for zt, ya in tiers:
        parts.append(box(x0, x1, ya, y1, zt - pt, zt))
    for (zt, ya), (zn, _) in zip(tiers[1:], tiers[:-1]):
        parts.append(box(x0, x1, ya, ya + 0.9, zn - 0.1, zt - pt + 0.1))               # risers
    lw = fdm_pick(0.9, 1.1)
    for x in (x0 + 0.3, x1 - 0.3 - lw, (x0 + x1 - lw) / 2):
        for y in (y0 + 0.3, y1 - 0.3 - lw):
            parts.append(box(x, x + lw, y, y + lw, za - 0.2, tiers[0][0] - pt + 0.1))
    # front tier: bowls and lidded jars alternating
    zt, ya = tiers[0]
    yc = ya + dy / 2
    for i, x in enumerate(np.linspace(x0 + 1.8, x1 - 1.8, 6)):
        if i % 2 == 0:
            bowl = cyl(x, yc, zt - 0.05, 0.9, 1.0, 20, r2=1.5)
            bi = fdm_pick((0.8, 1.3), (0.4, 0.5))           # FDM: shallow dish, rim >= 1 mm
            parts.append(bowl - cyl(x, yc, zt + 0.5, bi[0], 1.0, 20, r2=bi[1]))
        else:
            parts += [cyl(x, yc, zt - 0.05, 1.2, 2.4, 20, r2=0.9), cyl(x, yc, zt + 2.3, 1.0, 0.6, 16)]
    # middle tier: a basket heaped with fruit, and two stacks of bowls
    zt, ya = tiers[1]
    yc = ya + dy / 2
    bx = x0 + (x1 - x0) * 0.3
    basket = cyl(bx, yc, zt - 0.05, 1.9, 1.6, 24, r2=2.3)
    ki = fdm_pick((1.5, 1.9), (0.9, 1.3))
    parts.append(basket - cyl(bx, yc, zt + 0.6, ki[0], 1.2, 24, r2=ki[1]))
    fr = fdm_pick(0.75, 0.9)
    for k in range(5):
        a = 2 * np.pi * k / 5
        parts.append(Manifold.sphere(fr, 12).translate((bx + 1.1 * np.cos(a), yc + 1.1 * np.sin(a), zt + 1.6)))
    parts.append(Manifold.sphere(fr, 12).translate((bx, yc, zt + 2.3)))
    for sx in (x0 + (x1 - x0) * 0.62, x0 + (x1 - x0) * 0.85):
        # a stack of three bowls: one flared block with two grooves marking the rims
        stack = cyl(sx, yc, zt - 0.05, 0.95, 2.3, 20, r2=1.35)
        gd = fdm_pick(0.25, 0.4)
        for zg in (0.8, 1.55):
            r = 0.95 + 0.4 * zg / 2.3
            stack = stack - (cyl(sx, yc, zt + zg - 0.15, r + 1.0, fdm_pick(0.3, 0.5), 20)
                             - cyl(sx, yc, zt + zg - 0.2, r - gd, 1.0, 20))
        parts.append(stack)
    # top tier: bolts of cloth lying front to back
    zt, ya = tiers[2]
    for x in np.arange(x0 + 1.8, x1 - 1.3, 2.9):
        parts.append(Manifold.cylinder(y1 - ya - 0.8, 1.25, 1.25, 20).rotate((-90, 0, 0)).translate((x, ya + 0.4, zt + 1.15)))
    # lidded tub on the ground at the shelf's street-side corner
    tx, ty = x1 + 2.6, y0 + 2.4
    parts += [cyl(tx, ty, za - 0.1, 2.0, 4.0, 24, r2=2.2), cyl(tx, ty, za + 3.8, 2.4, 0.8, 24),
              cyl(tx, ty, za + 4.5, 0.6, 0.7, 12)]
    hoop = fdm_pick(0.3, 0.5)
    parts += [cyl(tx, ty, za + z, 2.1 + 0.1 * z / 4 + hoop, fdm_min(0.6, 1.0), 24) for z in (0.8, 2.8)]
    return U(parts)


def _interior(rng):
    ix, iy = W_ / 2 - T, D_ / 2 - T
    xs = DU + DWD / 2 + 1.0                                   # raised floor starts right of the entry
    parts = [box(-ix + 0.01, ix - 0.01, iy - 12.0, iy, FLOOR - 0.1, Z_RAISED),
             box(xs, ix, -iy, iy, FLOOR - 0.1, Z_RAISED)]
    raised = D(U(parts), [box(x - 0.15, x + 0.15, -iy - 1, iy + 1, Z_RAISED - 0.3, Z_RAISED + 1) for x in np.arange(xs + 3.0, ix, 3.0)])
    step = box(xs - 2.2, xs + 0.1, -6.0, 0.0, FLOOR - 0.1, FLOOR + 1.6)
    # low counter on the raised floor, facing the shopfront
    counter = box(xs + 3.0, ix - 2.0, -iy + 4.0, -iy + 7.0, Z_RAISED - 0.1, Z_RAISED + 6.0)
    abacus = box(xs + 5.0, xs + 9.0, -iy + 4.6, -iy + 6.4, Z_RAISED + 5.9, Z_RAISED + 6.6)
    # shelves of goods along the back wall
    sh = []
    pt = fdm_min(1.0, 1.2)
    for z in (Z_RAISED + 7.0, Z_RAISED + 14.0, Z_RAISED + 21.0):
        sh.append(box(-ix + 0.01, ix - 0.01, iy - 4.0, iy + 0.01, z - pt, z))
        for x in np.arange(-ix + 2.5, ix - 1.5, 3.4):
            r = rng.uniform(0.9, 1.3)
            if rng.random() < 0.5:
                sh.append(cyl(x, iy - 2.0, z - 0.05, r, rng.uniform(2.0, 3.2), 16))
            else:
                sh.append(box(x - r, x + r, iy - 3.4, iy - 0.6, z - 0.05, z + rng.uniform(1.8, 3.0)))
    for x in (-ix + 0.01, ix - 1.2):
        sh.append(box(x, x + 1.2, iy - 4.0, iy + 0.01, Z_RAISED - 0.1, Z_RAISED + 21.0))
    return U([raised, step, counter, abacus] + sh)


def _walls(rng):
    w, d = W_, D_
    za = _za()
    plate = box(-25.3, 25.3, -25.3, 25.3, 0, za) - _pits(-25.0, 25.0, -25.0, 25.0, za, rng, density=0.15)
    footing = box(-w / 2 - 0.7, w / 2 + 0.7, -d / 2 - 0.7, d / 2 + 0.7, 0.4, za + 2.0)
    zf = za + 2.0 - FLOOR                                      # house base so its floor top sits on the footing
    body = shell(w, d, H1, floor=FLOOR)
    sf_cut = box(SFU - SFW / 2, SFU + SFW / 2, -0.1, T + 0.1, FLOOR, FLOOR + SF_H)
    win_l = box(-3.0, 3.0, -0.1, T + 0.1, 14.0, 22.0)
    cuts = {"front": [sf_cut], "left": [win_l], "right": [win_l], "back": []}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        tex = plaster_timber_texture(L, FLOOR, H1, cuts=cuts[face], post_pitch=9.0, tie=0.62)
        adds.append(on_face(tex, face, w, d))
        for c in cuts[face]:
            body = body - on_face(c, face, w, d)
        if face in ("left", "right"):
            adds.append(on_face(lattice_screen(0.0, 14.0, 6.0, 8.0), face, w, d))
    # shopfront: a heavy lintel, posts at the ends and between the doorway and the display bay
    bw = fdm_pick(1.6, 1.8)
    front = [box(SFU - SFW / 2 - 1.0, SFU + SFW / 2 + 1.0, -0.8, T, FLOOR + SF_H, FLOOR + SF_H + 2.5)]
    for u in (SFU - SFW / 2 - bw / 2, DU + DWD / 2 + bw / 2, SFU + SFW / 2 + bw / 2):
        front.append(box(u - bw / 2 - 0.2, u + bw / 2 + 0.2, -0.8, T, FLOOR, FLOOR + SF_H + 0.1))
    # display bay below the counter line: a low plank board across the bay
    bx0, bx1 = DU + DWD / 2 + bw, SFU + SFW / 2
    board = box(bx0, bx1, 0.0, T, FLOOR, FLOOR + 6.0)
    g = fdm_pick(0.34, 0.6)
    board = D(board, [box(x - g / 2, x + g / 2, -0.1, 0.3, FLOOR - 0.1, FLOOR + 6.1) for x in np.arange(bx0 + 2.4, bx1 - 0.8, 2.4)])
    front += [board, _curtain(DU - DWD / 2 + 0.2, DU + DWD / 2 - 0.2, FLOOR + SF_H - 2.5, drop=10.0)]
    # sign board hanging from two chains (rods) under the pent roof, over the display bay
    sx = (bx0 + bx1) / 2
    st = fdm_min(1.0, 1.2)
    zs = FLOOR + SF_H - 7.5
    sign = box(sx - 5.0, sx + 5.0, -5.4 - st, -5.4, zs, zs + 3.0)
    frame_in = box(sx - 4.3, sx + 4.3, -5.4 - st - 0.5, -5.4 - st + fdm_pick(0.3, 0.45), zs + 0.6, zs + 2.4)
    sign = sign - frame_in
    marks = [box(sx - 3.4 + 2.2 * k, sx - 2.4 + 2.2 * k, -5.4 - st - 0.1, -5.4 - st + fdm_pick(0.3, 0.45) + 0.05, zs + 0.9, zs + 2.1) for k in range(4)]
    hangers = [rod((sx + s * 4.0, -5.4 - st / 2, zs + 2.9), (sx + s * 4.0, -3.0, H1 - 4.2), config.r_haft(0.45)) for s in (-1, 1)]
    front += [sign] + marks + hangers
    front.append(_pent(-w / 2 + 0.4, w / 2 - 0.4, H1 - 0.3, out=4.5, drop=2.0))
    adds += [on_face(U(front), "front", w, d)]
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR)])
    body = U([body, _interior(rng)])
    body = body - _pits(-w / 2 + T, DU + DWD / 2 + 0.9, -d / 2 + T, d / 2 - T - 12.0, FLOOR, rng, density=0.3)
    house = body.translate((CX, CY, zf))
    # display shelf out on the street in front of the bay, and a stepping stone at the doorway
    yf = CY - d / 2
    shelf = _shelf(CX + bx0 + 0.2, CX + bx1 + 0.6, yf - 9.0, yf - 0.9, za, rng)
    stone = box(CX + DU - 4.0, CX + DU + 4.0, yf - 4.0, yf + 0.1, 0, za + 1.2)
    return U([plate, footing.translate((CX, CY, 0)), house, shelf, stone])


def _upper():
    w, d = W_, D_
    base = shell(w, d, H2, floor=FLOOR)
    tex, cuts = [], []
    fw = box(-11.0, 11.0, -0.1, T + 0.1, FLOOR + 3.5, FLOOR + 10.5)
    sw = box(-3.0, 3.0, -0.1, T + 0.1, FLOOR + 4.0, FLOOR + 10.0)
    per = {"front": [(fw, 0.0, 22.0, FLOOR + 3.5, 7.0)], "back": [(sw, 0.0, 6.0, FLOOR + 4.0, 6.0)],
           "left": [(sw, 0.0, 6.0, FLOOR + 4.0, 6.0)], "right": [(sw, 0.0, 6.0, FLOOR + 4.0, 6.0)]}
    adds = []
    for face, ops in per.items():
        L = w if face in ("front", "back") else d
        c = [o[0] for o in ops]
        adds.append(on_face(plaster_timber_texture(L, 0.0, H2, cuts=c, post_pitch=12.0, tie=0.3), face, w, d))
        for cut, u, ww, z0, hh in ops:
            base = base - on_face(cut, face, w, d)
            if face == "front":
                # wide street lattice: close vertical slats over a square lattice behind
                bw = fdm_min(0.7, 1.0)
                pitch = fdm_pick(1.6, 2.2)
                slats = [box(x - bw / 2, x + bw / 2, -0.4, T * 0.3 + 0.05, z0 - 0.1, z0 + hh + 0.1)
                         for x in np.arange(u - ww / 2 + pitch / 2, u + ww / 2, pitch)]
                rail = [box(u - ww / 2 - 0.1, u + ww / 2 + 0.1, -0.4, T * 0.3 + 0.05, z0 + hh / 2 - bw / 2, z0 + hh / 2 + bw / 2)]
                frame = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -0.9, 0.05, z0 - 1.0, z0 + hh + 1.0) - \
                    box(u - ww / 2, u + ww / 2, -2, 1, z0, z0 + hh)
                adds.append(on_face(U(slats + rail + [frame]), face, w, d))
            else:
                adds.append(on_face(lattice_screen(u, z0, ww, hh), face, w, d))
    up = U([base] + adds)
    up = D(up, [floorboards(w, d, FLOOR)])
    # living room: a low clothes chest with drawer pulls and two rolled bedding rolls
    ix, iy = w / 2 - T, d / 2 - T
    chest = box(ix - 9.0, ix - 0.01, iy - 4.5, iy - 0.01, FLOOR - 0.1, FLOOR + 6.0)
    pulls = [Manifold.cylinder(0.7, 0.6, 0.6, config.seg(24)).rotate((90, 0, 0)).translate((x, iy - 4.4, z))
             for x in (ix - 6.8, ix - 2.2) for z in (FLOOR + 1.6, FLOOR + 4.0)]
    rolls = [cyl_x(iy - 2.2 - 3.4 * k, FLOOR + 1.6, 1.8, -ix + 0.5, -ix + 11.0, config.seg(40)) for k in range(2)]
    ties = [cyl_x(iy - 2.2 - 3.4 * k, FLOOR + 1.6, 2.0, x - 0.4, x + 0.4, config.seg(40)) for k in range(2) for x in (-ix + 3.0, -ix + 8.5)]
    lip = lip_frame(w, d, 0.01, 2.5)
    # ceiling joists under the floor (#552): run front to back between the lip's long sides, 2.5 mm
    # deep (flush with the lip's lower edge) at a 5.2 mm pitch, so in FDM the floor bridges 4 mm
    # between them instead of 30 mm inside the lip; a beam along the middle carries them visually
    jw = fdm_pick(1.2, 1.4)
    lx, ly = w / 2 - T - CLEAR - 1.0, d / 2 - T - CLEAR - 1.0
    joists = [box(x - jw / 2, x + jw / 2, -ly, ly, -2.49, 0.05) for x in np.arange(-lx + 4.0, lx - 2.0, 5.2)]
    beam = box(-lx, lx, -jw * 0.75, jw * 0.75, -2.49, 0.05)
    return U([up, chest, lip, beam] + joists + pulls + rolls + ties)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    roof, info = hip_roof(W_, D_, H2, rng, kind="tile", gable=7.0, oe=OE, s0=0.5, s1=1.4, p=1.6,
                          lift=1.2, ridge_rise=1.6)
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
    return D(roof, cuts)


def jp_shop(seed=245):
    rng = np.random.default_rng(seed)
    za = _za()
    z1 = za + 2.0 - FLOOR + H1                                 # top of the ground-storey walls
    walls_ = _walls(rng)
    upper = _upper().translate((CX, CY, z1))
    roof = _roof(seed).translate((CX, CY, z1))
    return {"walls": walls_, "upper": upper, "roof": roof}


jp_shop.open_view = (("roof",), ("roof", "upper"))

JP_SHOP = {
    "jp_shop": ("Shop with Curtains", (2, 2), jp_shop),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_shop.py",
#  "items": [
#   {"id": "village:jp_shop", "name": "Shop with Curtains", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_shop.jpg", "function": "jp_shop",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
