"""Royal Capital (#209): City Jail (`capital_jail`, #228).

A stone gaol, 2x2 squares, two prints:

    jail  - flagstone plate with a cobbled apron in front; dressed-stone walls (46 x 38 mm, 34 mm
            high) with an arched, iron-bound entrance (strapped and studded plank leaf standing open,
            the royal crest on a plaque over the arch, a lantern on a bracket),
            barred windows (three bars and a cross bar in a stone frame) to the guard room and to
            both cells. Inside: a guard room along the front with a desk, a stool, a key ring on a
            wall hook and a bench; two cells along the back behind an iron grille, split by a stone
            wall, each with a barred door (the left one standing open into the guard room, the right
            one shut with a lock box), a straw pallet, a bucket and wall shackles.
    roof  - removable slate gable roof with stone gables on a locating lip.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from village.vkit_masonry import masonry_walls
from detailkit.config import fdm_pick
from village.capital_trim import crest
from village.mtn_gatehouse import flag_joints
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floor_flags, gable_roof, on_face, prism, rod, walls
from village.vkit_fit import make_room

G = 25.4
H = G
ZG = 2.0
W, Dp, HW = 46.0, 38.0, 34.0
DY = 2.0                     # building centre offset toward the back
XI = W / 2 - T               # inner half-width (20.6)
Y0, Y1 = -Dp / 2 + DY + T, Dp / 2 + DY - T     # inner y range (-14.6 .. 18.6)
YC = 1.0                     # cell grille line
def br():
    return fdm_pick(0.45, 0.6)  # bar radius (read at build time: the print mode is set after import)


def bars_x(x0, x1, y, z0, z1, pitch=2.2):
    """A run of vertical round bars along x at y, from z0 to z1."""
    n = max(1, int((x1 - x0) / pitch))
    xs = np.linspace(x0 + (x1 - x0) / (n + 1), x1 - (x1 - x0) / (n + 1), n)
    return U([cyl(x, y, z0 - 0.01, br(), z1 - z0 + 0.02, 16) for x in xs])


def grille():
    """Iron grille closing both cells along y = YC, with a door in each cell."""
    rt = fdm_pick(0.9, 1.2)
    zt = 28.0
    parts = [box(-XI - 0.01, XI + 0.01, YC - rt / 2, YC + rt / 2, zt, zt + 1.6),      # top rail into the walls
             box(-XI - 0.01, XI + 0.01, YC - rt / 2, YC + rt / 2, FLOOR - 0.01, FLOOR + 1.2)]  # bottom rail
    # above the top rail the cell fronts are stone up to the wall top (a lintel wall)
    parts.append(box(-XI - 0.01, XI + 0.01, YC - 1.2, YC + 1.2, zt + 1.6, HW))
    doors = []
    for s in (-1, 1):
        dx0, dx1 = sorted((s * 6.0, s * 14.0))          # door opening in each cell front
        # fixed bars either side of the door
        for a, b in ((min(s * 1.2, s * XI), max(s * 1.2, s * XI)),):
            for c, d in ((a, dx0), (dx1, b)):
                if d - c > 1.5:
                    parts.append(bars_x(c, d, YC, FLOOR + 1.2, zt))
        # door frame posts
        parts += [box(x - rt / 2, x + rt / 2, YC - rt / 2, YC + rt / 2, FLOOR - 0.01, zt + 0.01) for x in (dx0, dx1)]
        if s < 0:
            # open door: a barred leaf hinged at dx1, swung 90 degrees into the guard room
            hx = dx1 - rt
            lw = dx1 - dx0 - rt - 0.3
            leaf = [box(hx - rt / 2, hx + rt / 2, YC - lw, YC - 0.4, FLOOR + 0.3, FLOOR + 1.3),
                    box(hx - rt / 2, hx + rt / 2, YC - lw, YC - 0.4, 24.0, 25.0),
                    box(hx - rt / 2, hx + rt / 2, YC - lw - rt / 2, YC - lw + rt / 2, FLOOR + 0.3, 25.0),
                    box(hx - rt / 2, hx + rt / 2, YC - 0.4 - rt, YC - 0.4, FLOOR + 0.3, 25.0)]
            for y in np.linspace(YC - lw + 1.6, YC - 1.6, 3):
                leaf.append(cyl(hx, y, FLOOR + 1.29, br(), 22.72, 16))
            doors.append(U(leaf))
        else:
            # closed door: bars in a frame with cross bands and a lock box
            leaf = [bars_x(dx0, dx1, YC, FLOOR + 1.2, 25.0),
                    box(dx0, dx1, YC - rt / 2, YC + rt / 2, 24.0, 25.0),
                    box(dx0, dx1, YC - rt / 2, YC + rt / 2, 13.0, 14.0),
                    box(dx0 + 0.6, dx0 + 2.6, YC - 1.2, YC + rt / 2, 12.2, 15.0)]
            doors.append(U(leaf))
    return U(parts + doors)


def cell_furniture(s, rng):
    """Straw pallet, bucket and wall shackles in one cell (s = -1 left, +1 right)."""
    cx = s * (XI + 1.2) / 2
    out = []
    # straw pallet against the back wall
    px0, px1 = sorted((s * 3.0, s * 15.5))
    pal = box(px0, px1, Y1 - 7.0, Y1 + 0.01, FLOOR - 0.01, FLOOR + 1.4)
    gw = fdm_pick(0.3, 0.5)
    if not config.FDM:
        pal = D(pal, [box(px0 - 1, px1 + 1, y - gw / 2, y + gw / 2, FLOOR + 1.0, FLOOR + 2) for y in np.arange(Y1 - 6.2, Y1 - 0.4, 1.3)])
    out.append(pal)
    # bucket by the grille
    bx, by = s * 17.0, YC + 4.0
    b = cyl(bx, by, FLOOR - 0.01, 1.6, 3.2, 24) - cyl(bx, by, FLOOR + 1.2, 1.6 - fdm_pick(0.6, 1.0), 5, 24)
    out.append(U([b, cyl(bx, by, FLOOR + 2.2, 1.85, 0.6, 24) - cyl(bx, by, FLOOR, 1.6 - 0.05, 5, 24)]))
    # shackles: two wall plates with a chain of rings and an open cuff on the side wall
    xo = s * XI
    for yy in (Y1 - 11.0, Y1 - 15.0):
        out.append(box(*sorted((xo, xo - s * 0.8)), yy - 1.0, yy + 1.0, 18.0, 20.0))
        for k in range(3):
            z = 17.2 - k * 1.5
            ring = cyl_x(yy, z, 0.8, *sorted((xo - s * 0.4, xo - s * 1.4)), 16) - cyl_x(yy, z, 0.8 - fdm_pick(0.45, 0.6), *sorted((xo - s * 0.2, xo - s * 1.6)), 16)
            out.append(ring)
        out.append(box(*sorted((xo - s * 0.2, xo - s * 1.4)), yy - 0.4, yy + 0.4, 13.6, 18.0))
    return U(out)


def guard_room():
    out = []
    # desk against the right wall
    dx0, dx1 = XI - 6.0, XI + 0.01
    out.append(box(dx0, dx1, Y0 + 4.0, Y0 + 12.0, FLOOR + 6.0, FLOOR + 7.0))
    out.append(Manifold.batch_hull([box(dx0 + 0.8, dx1, Y0 + 4.8, Y0 + 11.2, FLOOR + 5.99, FLOOR + 6.0),
                                    box(dx0 + 1.8, dx1, Y0 + 5.8, Y0 + 10.2, FLOOR - 0.01, FLOOR)]))
    out.append(box(dx0 + 0.6, dx0 + 3.2, Y0 + 5.0, Y0 + 7.0, FLOOR + 6.99, FLOOR + 7.3))      # ledger
    out.append(cyl(dx0 - 3.0, Y0 + 8.0, FLOOR - 0.01, 1.4, 4.0, 24))                         # stool
    # key ring on a wall hook (left wall)
    kx = -XI
    out.append(box(kx - 0.01, kx + 0.9, -4.4, -3.6, 20.0, 21.0))
    out.append(cyl_x(-4.0, 18.6, 1.2, kx, kx + 0.7, 24) - cyl_x(-4.0, 18.6, 1.2 - fdm_pick(0.5, 0.6), kx - 1, kx + 2, 24))
    for k, (dz, dy) in enumerate(((-1.6, -1.0), (-2.0, 0.2), (-1.5, 1.2))):
        out.append(box(kx, kx + 0.7, -4.0 + dy - 0.35, -4.0 + dy + 0.35, 18.6 + dz - 2.6, 18.6 + dz))
    # bench along the left wall
    out.append(box(-XI - 0.01, -XI + 3.2, Y0 + 1.0, Y0 + 11.0, FLOOR - 0.01, FLOOR + 4.0))
    return U(out)


def stocks(x, y):
    """#1036: stocks on the apron: two posts, a lower and an upper board meeting on a joint with a
    head hole and two wrist holes cut through, and a footing stone."""
    bt = fdm_pick(1.0, 1.3)
    parts = [box(x - 4.6, x + 4.6, y - 1.6, y + 1.6, ZG - 0.4, ZG + 0.5)]
    for sx in (-1, 1):
        parts.append(box(x + sx * 3.8 - 0.65, x + sx * 3.8 + 0.65, y - 0.65, y + 0.65, ZG + 0.4, ZG + 10.0))
        parts.append(Manifold.sphere(0.8, 12).translate((x + sx * 3.8, y, ZG + 10.4)))
    zj = ZG + 6.6
    boards = U([box(x - 3.8, x + 3.8, y - bt / 2, y + bt / 2, zj - 1.6, zj), box(x - 3.8, x + 3.8, y - bt / 2, y + bt / 2, zj + 0.15, zj + 1.9)])
    holes = [cyl_y(x, zj + 0.07, 1.0, y - 2, y + 2, 20)] + [cyl_y(x + sx * 2.2, zj + 0.07, 0.6, y - 2, y + 2, 16) for sx in (-1, 1)]
    parts.append(D(boards, holes))
    return U(parts)


def notice_board(x, y):
    """#1036: a notice board on a post with three pinned bills (proud sheets) and a small roof."""
    bt = fdm_pick(0.8, 1.2)
    parts = [cyl(x, y, ZG - 0.4, 0.7, 13.0, 16), box(x - 3.6, x + 3.6, y - bt / 2, y + bt / 2, ZG + 7.0, ZG + 11.6)]
    sp = fdm_pick(0.3, 0.5)
    for bx_, bz, w_, h_ in (() if config.FDM else ((-1.9, ZG + 8.8, 2.4, 2.8), (1.4, ZG + 9.2, 2.6, 2.0), (0.9, ZG + 7.5, 1.8, 1.1))):   # bills: resin
        parts.append(box(x + bx_ - w_ / 2, x + bx_ + w_ / 2, y - bt / 2 - sp, y - bt / 2 + 0.05, bz - h_ / 2 + 1.0, bz + h_ / 2 + 1.0))
    parts.append(prism_roof(x, y, ZG + 11.6, 4.3, 1.6))
    return U(parts)


def prism_roof(x, y, z, hw, d):
    f = fdm_pick(0.0, 0.8)                                   # FDM: a vertical fascia under each eave (sharp eaves read thin)
    return prism([(y - d, z - 0.01), (y + d, z - 0.01), (y + d, z + f), (y, z + 1.4 + f), (y - d, z + f)], x - hw, x + hw)


def weapon_rack():
    """#1036: a spear rack on the guard room's left wall over the bench: a back board, a rest rail and
    three spears with leaf heads leaning in it."""
    x = -XI
    parts = [box(x - 0.01, x + 0.8, Y0 + 2.0, Y0 + 10.0, FLOOR + 9.0, FLOOR + 22.0),
             box(x - 0.01, x + 2.0, Y0 + 2.0, Y0 + 10.0, FLOOR + 17.0, FLOOR + 17.0 + fdm_pick(0.8, 1.2))]
    rs = fdm_pick(0.4, 0.55)
    for y in (Y0 + 3.6, Y0 + 6.0, Y0 + 8.4):
        parts.append(rod((x + 1.6, y, FLOOR + 4.0), (x + 1.2, y, FLOOR + 24.0), rs, 8))
        if config.FDM:                                       # FDM: blunt butt-end caps instead of leaf heads
            parts.append(Manifold.sphere(0.8, 10).translate((x + 1.2, y, FLOOR + 24.0)))
            continue
        parts.append(Manifold.batch_hull([Manifold.sphere(rs, 8).translate((x + 1.2, y, FLOOR + 24.0)),
                                          Manifold.sphere(0.2, 6).scale((1, fdm_pick(2.6, 2.6), 1)).translate((x + 1.15, y, FLOOR + 25.4)),
                                          Manifold.sphere(0.2, 6).translate((x + 1.1, y, FLOOR + 27.2))]))
    return U(parts)


def brazier(x, y):
    """#1036: an iron brazier on three legs with a heap of coals, warming the guard room."""
    parts = [rod((x + 1.6 * np.cos(a), y + 1.6 * np.sin(a), FLOOR - 0.01), (x + 1.0 * np.cos(a), y + 1.0 * np.sin(a), FLOOR + 3.4),
                 fdm_pick(0.35, 0.65), 8) for a in np.radians((90, 210, 330))]
    bowl = Manifold.cylinder(1.6, 0.9, 2.0, 24).translate((x, y, FLOOR + 3.3)) - Manifold.cylinder(1.6, 0.5, fdm_pick(1.6, 1.0), 24).translate((x, y, FLOOR + fdm_pick(3.7, 4.3)))
    coals = [Manifold.sphere(0.5, 8).translate((x + dx, y + dy, FLOOR + 4.7)) for dx, dy in ((0, 0), (0.7, 0.3), (-0.6, 0.4), (0.2, -0.7))]
    return U(parts + [bowl] + coals)


def cell_marks(s):
    """#1036: cell details, resin only: tally marks scratched into the side wall (groups of four with a
    slash) and an iron drain grate in the floor."""
    if config.FDM:
        return [], []
    xo = s * XI
    cuts, adds = [], []
    for g in range(3):
        y0 = Y1 - 3.0 - g * 2.6
        for k in range(4):
            cuts.append(box(*sorted((xo - s * 0.25, xo + s * 0.2)), y0 - k * 0.45 - 0.12, y0 - k * 0.45 + 0.12, 10.0, 12.2))
        cuts.append(box(*sorted((xo - s * 0.25, xo + s * 0.2)), y0 - 1.8, y0 + 0.2, 11.0, 11.25))      # slash
    gx, gy = s * 9.0, YC + 8.0
    adds.append(box(gx - 1.4, gx + 1.4, gy - 1.4, gy + 1.4, FLOOR - 0.01, FLOOR + 0.3) -
                U([box(gx - 1.0, gx + 1.0, gy + d - 0.15, gy + d + 0.15, FLOOR - 1, FLOOR + 1) for d in (-0.6, 0.0, 0.6)]))
    return cuts, adds


def barred(o, face):
    """Two extra vertical bars in a window opening (the kit dresses it with one bar and a cross
    bar), face-local, mapped onto the face."""
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    b = fdm_pick(0.45, 0.55)
    m = U([box(x - b, x + b, T / 2 - b, T / 2 + b, z0 - 0.01, z0 + h + 0.01) for x in (u - w / 4, u + w / 4)])
    return on_face(m, face, W, Dp).translate((0, DY, 0))


@make_room(("jail", "roof"))
def jail(seed=228):
    rng = np.random.default_rng(seed)
    door = {"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": 12.0, "h": 31.0, "leaf": "left"}
    win_f = [{"kind": "window", "u": u, "z0": 16.0, "w": 5.0, "h": 7.0} for u in (-15.0, 15.0)]
    win_b = [{"kind": "window", "u": u, "z0": 20.0, "w": 4.6, "h": 5.4} for u in (-11.0, 11.0)]
    win_l = [{"kind": "window", "u": -9.0, "z0": 20.0, "w": 4.6, "h": 5.4}]
    win_r = [{"kind": "window", "u": 9.0, "z0": 20.0, "w": 4.6, "h": 5.4}]
    faces = {"front": [door] + win_f, "back": win_b, "left": win_l, "right": win_r}
    body = masonry_walls(W, Dp, HW, faces, "ashlar", rng).translate((0, DY, 0))
    plate = Manifold.batch_hull([box(-H, H, -H, H, 0, ZG - 0.6), box(-H + 0.6, H - 0.6, -H + 0.6, H - 0.6, ZG - 0.01, ZG)])
    plate = D(plate, flag_joints(-H + 0.8, H - 0.8, -H + 0.8, H - 0.8, ZG, rng, size=5.0,
                                 skip=[box(-W / 2 - 0.3, W / 2 + 0.3, -Dp / 2 + DY - 0.3, H, -1, 10)]))
    shell = D(U([plate, body]), [floor_flags(W, Dp, FLOOR, rng, size=4.6).translate((0, DY, 0))])
    parts = [shell]
    for f, ops in (("front", win_f), ("back", win_b), ("left", win_l), ("right", win_r)):
        parts += [barred(o, f) for o in ops]
    # cell partition wall
    parts.append(box(-1.2, 1.2, YC, Y1 + 0.01, FLOOR - 0.01, HW))
    parts.append(grille())
    parts += [cell_furniture(-1, rng), cell_furniture(1, rng), guard_room(), weapon_rack(), brazier(-7.0, -8.0)]
    marks = [cell_marks(s_) for s_ in (-1, 1)]
    parts += [a for _, ad in marks for a in ad]
    # entrance: studs on the open leaf, crest plaque over the arch, lantern on a bracket
    yf = -Dp / 2 + DY
    lx0 = -6.0 - 2.4 - 12.0                         # the kit hangs the open leaf left of the opening
    parts += [Manifold.sphere(0.45, 12).translate((x, yf - fdm_pick(1.0, 1.3) - 0.4, z))
              for x in np.arange(lx0 + 1.6, lx0 + 12.0 - 1.0, 2.4) for z in (FLOOR + 9.5, FLOOR + 17.0)]
    plaque = box(-4.0, 4.0, yf - 0.6, yf + 0.3, HW - 1.0 - 9.0, HW - 1.0)
    parts.append(plaque)
    parts.append(crest(0.0, HW - 5.6, s=0.6, p=0.6).translate((0, yf - 0.6, 0)))
    bx = 9.6
    parts.append(box(bx - 0.5, bx + 0.5, yf - 3.0, yf + 0.3, 27.0, 27.9))
    parts.append(Manifold.batch_hull([box(bx - 0.5, bx + 0.5, yf - 0.01, yf + 0.3, 24.5, 24.6),
                                      box(bx - 0.5, bx + 0.5, yf - 2.6, yf + 0.3, 26.99, 27.0)]))
    lan = U([box(bx - 1.0, bx + 1.0, yf - 3.8, yf - 1.8, 23.0, 25.8), Manifold.cylinder(1.0, 1.2, 0.3, 16).translate((bx, yf - 2.8, 25.79)),
             cyl(bx, yf - 2.8, 26.7, 0.4, 0.4, 12)])
    if not config.FDM:
        lan = D(lan, [box(bx - 0.55, bx + 0.55, yf - 4.0, yf - 3.5, 23.6, 25.2)])
    parts.append(lan)
    parts += [stocks(14.0, -21.6), notice_board(-21.0, -22.4)]
    m = D(U(parts), [c for cu, _ in marks for c in cu])
    roof, _ = gable_roof(W, Dp, HW, np.random.default_rng(seed + 1), pitch=40, kind="slate", gable="stone")
    # #1036: a louvred smoke vent astride the ridge, over the guard room's brazier
    zr = (roof ^ box(-1.0, 1.0, -0.3, 0.3, 0, 200)).bounding_box()[5]
    vx = -7.0
    vent = box(vx - 2.4, vx + 2.4, -1.8, 1.8, zr - 2.5, zr + 3.0)
    lv = fdm_pick(0.5, 0.8)
    vent = D(vent, [box(vx - 1.8, vx + 1.8, sy * 1.8 - 0.6, sy * 1.8 + 0.6, z, z + lv) for sy in (-1, 1) for z in (zr + 0.6, zr + 1.8)])
    cap = prism([(-2.6, zr + 2.99), (2.6, zr + 2.99), (0.0, zr + 5.0)], vx - 2.8, vx + 2.8)
    roof = U([roof, vent, cap])
    return {"jail": m, "roof": roof.translate((0, DY, 0))}


jail.open_view = (("roof",),)
jail.open_el = 72.0                     # #1036: steeper, so the cells read

CAPITAL_JAIL = {
    "capital_jail": ("City Jail", (2, 2), jail),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_jail.py",
#  "items": [
#   {"id": "village:capital_jail", "name": "City Jail", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_jail.jpg", "function": "jail",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
