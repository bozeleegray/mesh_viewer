"""Japan-Inspired Village (#230): Shrine (#233, `jp_shrine`, 2x3).

A small shrine compound on a raked-gravel plate. At the front stands the worship hall: a
timber-framed white-plaster hall on a dressed-stone plinth, wider than deep, under a removable
round-tile hip-and-gable roof with lifted corners (curved roof kit, vkit_hip.hip_roof, #136). A
plank veranda runs across its front under a board porch roof on two posts; on the veranda sits a
slatted offering box, and from the porch beam hangs a round bell with a thick twisted bell rope
that falls to the deck in front of the box. The wide front opening has two lattice screens slid
aside; inside are floorboards, an offering table with three stands of offerings and a drum on a
stand. Behind it, on a stone platform, the inner sanctuary stands on a raised floor carried on a
grid of posts, ringed by a railed veranda and reached by a straight stair. Its plank walls have
double doors standing open onto an altar dais with a small closed shrine cabinet, a round mirror
on a stand and two branch vases. The sanctuary's removable straight thatch gable roof carries
crossed ridge timbers rising past the ridge at both gables and five round billets laid across
the ridge. A pair of stone lanterns flanks the sanctuary platform. Three pieces: walls (plate,
both buildings, interiors), hall_roof and sanctuary_roof. Original design; not a copy of a
specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.jp_teahouse import _lantern
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, on_face, opening_cut, opening_dress, \
    prism, rod, shell
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import ashlar_texture, lattice_screen, plaster_timber_texture, shoji_panel

# worship hall (front)
W1, D1, HW1 = 38.0, 22.0, 40.0
Y1 = -13.0                             # centre y; walls y -24 .. -2
ZP = 4.0                               # plinth top = hall floor top = veranda deck top
OE1 = 4.0
DW1 = 18.0                             # front opening width
VD = 8.5                               # veranda depth in front of the hall
# inner sanctuary (back)
W2, D2 = 26.0, 16.0
Y2 = 21.0                              # centre y; walls y 13 .. 29
ZS = 3.0                               # stone platform top
ZF = 10.0                              # raised floor top
HW2 = FLOOR + 34.0                     # local wall height (30 mm door plus head)
OE2 = 3.0
RV = 3.5                               # railed veranda width round the sanctuary
DW2 = 10.6


def _za():
    return fdm_pick(1.2, 1.8)


# ------------------------------------------------------------------ worship hall
def _offering_box(x, y, z):
    """Slatted offering box: a plank chest with corner bindings and a slatted, gently sloped top."""
    bw, bd, bh = 10.0, 4.6, 5.0
    body = box(x - bw / 2, x + bw / 2, y - bd / 2, y + bd / 2, z, z + bh)
    g = fdm_pick(0.34, 0.6)
    body = D(body, [box(x - bw / 2 - 0.1, x + bw / 2 + 0.1, y - bd / 2 - 0.1, y - bd / 2 + 0.3, zz - g / 2, zz + g / 2)
                    for zz in (z + 1.7, z + 3.4)])
    # top: a frame with slats (triangular ridges along X) between, the slots reading as dark lines
    fr = fdm_min(0.8, 1.1)
    top = box(x - bw / 2 - 0.3, x + bw / 2 + 0.3, y - bd / 2 - 0.3, y + bd / 2 + 0.3, z + bh, z + bh + 0.6)
    rim = top.translate((0, 0, 0.6)) - box(x - bw / 2 + fr, x + bw / 2 - fr, y - bd / 2 + fr, y + bd / 2 - fr, z, z + 10)
    pitch = fdm_pick(0.9, 1.2)
    slats = []
    for yy in np.arange(y - bd / 2 + fr + pitch / 2, y + bd / 2 - fr, pitch):
        slats.append(prism([(yy - pitch / 2, z + bh + 0.55), (yy + pitch / 2, z + bh + 0.55), (yy, z + bh + 1.0)],
                           x - bw / 2 + fr - 0.05, x + bw / 2 - fr + 0.05))
    cb = fdm_pick(0.35, 0.5)
    corners = [box(x + sx * bw / 2 - (1.0 if sx > 0 else 0) - cb * (sx < 0), x + sx * bw / 2 + (cb if sx > 0 else 1.0),
                   y + sy * bd / 2 - (1.0 if sy > 0 else 0) - cb * (sy < 0), y + sy * bd / 2 + (cb if sy > 0 else 1.0),
                   z, z + bh + 1.2)
               for sx in (-1, 1) for sy in (-1, 1)]
    feet = [box(x + s * (bw / 2 - 1.2) - 0.8, x + s * (bw / 2 - 1.2) + 0.8, y - bd / 2 - 0.2, y + bd / 2 + 0.2, z - 0.01, z + 0.8)
            for s in (-1, 1)]
    return U([body, top, rim] + slats + corners + feet)


def _bell_rope(x, y, z_beam, z_deck):
    """Round bell hung under the porch beam, with a thick twisted rope and two cloth streamers
    falling to the deck, where the rope ends in a flared tassel resting on the boards."""
    rb = 1.9
    zb = z_beam - 1.4 - rb                                       # bell centre
    hanger = cyl(x, y, zb + rb - 0.3, fdm_min(0.6, 0.7), z_beam - (zb + rb - 0.3) + 0.3)
    bell = Manifold.sphere(rb, config.seg(32)).translate((x, y, zb))
    g = fdm_pick(0.3, 0.45)
    belt = cyl(x, y, zb - g / 2, rb + 0.3, g) - cyl(x, y, zb - 1, rb - 0.35, 2)
    slot = box(x - rb - 1, x + rb + 1, y - fdm_pick(0.35, 0.5), y + fdm_pick(0.35, 0.5), zb - rb - 0.1, zb - rb * 0.45)
    bell = D(bell + belt, [slot])
    rr = config.r_haft(0.8)
    z_top, z_bot = zb - rb + 0.6, z_deck + 2.4
    rope = cyl(x, y, z_bot, rr, z_top - z_bot, config.seg(14))
    parts = [hanger, bell, rope]
    if not config.FDM:                                           # twist: two helical strands of beads
        n = int((z_top - z_bot) / 0.75)
        for k in range(n):
            for ph0 in (0.0, np.pi):
                ph = ph0 + k * 0.9
                zz = z_bot + (k + 0.5) * (z_top - z_bot) / n
                parts.append(Manifold.sphere(rr * 0.55, 10).translate((x + rr * 0.7 * np.cos(ph), y + rr * 0.7 * np.sin(ph), zz)))
    tassel = cyl(x, y, z_deck - 0.01, rr * 2.1, 2.5, config.seg(20), r2=rr * 1.05)
    knot = Manifold.sphere(rr * 1.5, config.seg(16)).translate((x, y, z_bot + 0.6))
    parts += [tassel, knot]
    # two cloth streamers hung from the bell's hanger, flat against the rope's sides
    st = fdm_min(0.6, 1.0)
    sw = fdm_pick(1.2, 1.5)
    for s in (-1, 1):
        x0 = x + s * (rr - 0.15)
        parts.append(box(min(x0, x0 + s * st), max(x0, x0 + s * st), y - sw / 2, y + sw / 2, z_bot + 5.0, zb - rb + 1.5))
    return U(parts)


def _hall_interior(rng):
    ix, iy = W1 / 2 - T, D1 / 2 - T
    zf = FLOOR
    parts = []
    # offering table against the back wall with three footed stands of offerings
    tx0, tx1, ty0, ty1 = -8.0, 8.0, iy - 5.0, iy - 0.01
    th = 4.6
    top = box(tx0, tx1, ty0, ty1, zf + th - fdm_min(1.0, 1.2), zf + th)
    legs = [box(x0, x0 + 1.4, ty0 + 0.3, ty0 + 1.7, zf - 0.01, zf + th) for x0 in (tx0 + 0.3, tx1 - 1.7)]
    legs.append(box(tx0, tx1, ty1 - 1.4, ty1, zf - 0.01, zf + th))
    parts += [top] + legs
    for k, x in enumerate((-5.0, 0.0, 5.0)):
        y = (ty0 + ty1) / 2
        z = zf + th
        stand = box(x - 1.8, x + 1.8, y - 1.6, y + 1.6, z + 1.2, z + 1.2 + fdm_min(0.7, 1.1)) + box(x - 1.3, x + 1.3, y - 1.1, y + 1.1, z - 0.01, z + 1.25)
        z2 = z + 1.2 + fdm_min(0.7, 1.1)
        if k == 1:                                               # stacked round rice cakes
            off = [cyl(x, y, z2 - 0.01, 1.4, 1.0), cyl(x, y, z2 + 0.95, 1.0, 0.9), cyl(x, y, z2 + 1.8, 0.6, fdm_min(0.5, 1.0))]
        else:                                                    # fruit pile
            off = [Manifold.sphere(0.8, 16).translate((x + dx, y + dy, z2 + 0.7)) for dx, dy in ((-0.6, -0.4), (0.6, -0.4), (0.0, 0.6))]
            off.append(Manifold.sphere(0.8, 16).translate((x, y, z2 + 1.8)))
        parts += [stand] + off
    # drum on a stand on the left, its axis along Y
    dx, dy = -ix + 6.0, iy - 9.0
    zc = zf + 7.5
    drum = cyl_y(dx, zc, 3.2, dy - 2.2, dy + 2.2)
    heads = [cyl_y(dx, zc, 3.5, yy - 0.35, yy + 0.35) for yy in (dy - 2.2, dy + 2.2)]
    stand_d = [box(dx - 3.6, dx + 3.6, yy - 0.7, yy + 0.7, zf - 0.01, zf + 1.2) for yy in (dy - 1.2, dy + 1.2)]
    stand_d += [rod((dx + s * 2.8, dy, zf + 0.6), (dx + s * 1.4, dy, zc - 2.5), config.r_haft(0.8)) for s in (-1, 1)]
    stand_d.append(box(dx - 2.2, dx + 2.2, dy - 0.9, dy + 0.9, zc - 3.6, zc - 2.4))
    sticks = [rod((dx + 2.4, dy - 2.6, zc + 1.6), (dx + 5.2, dy - 4.0, zf + 0.05 + 0.5), config.r_haft(0.45))]
    parts += [drum] + heads + stand_d + sticks
    # floor cushion before the table
    parts.append(box(-2.6, 2.6, ty0 - 7.0, ty0 - 2.2, zf - 0.01, zf + 0.9))
    return U(parts)


def _hall(rng):
    """Worship hall in local coordinates: shell from z = 0, floor top at FLOOR."""
    w, d = W1, D1
    body = shell(w, d, HW1, floor=FLOOR)
    front_cut = box(-DW1 / 2, DW1 / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)
    win = box(-5.0, 5.0, -0.1, T + 0.1, 15.0, 25.0)
    back_win = box(-4.0, 4.0, -0.1, T + 0.1, 17.0, 25.0)
    cuts = {"front": [front_cut], "left": [win], "right": [win], "back": [back_win.translate((-11.0, 0, 0)),
                                                                        back_win.translate((11.0, 0, 0))]}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        adds.append(on_face(plaster_timber_texture(L, FLOOR, HW1, cuts=cuts[face], post_pitch=9.5, tie=0.78), face, w, d))
        for c in cuts[face]:
            body = body - on_face(c, face, w, d)
        if face in ("left", "right"):
            adds.append(on_face(lattice_screen(0.0, 15.0, 10.0, 10.0), face, w, d))
        if face == "back":
            adds += [on_face(lattice_screen(u, 17.0, 8.0, 8.0), face, w, d) for u in (-11.0, 11.0)]
    # front: heavy lintel and jamb posts, two lattice screens slid aside on their rails
    bw = fdm_pick(1.6, 1.8)
    front = [box(-DW1 / 2 - 1.0, DW1 / 2 + 1.0, -0.8, T, FLOOR + 30.5, FLOOR + 33.0)]
    front += [box(s * (DW1 / 2 + bw / 2) - bw / 2 - 0.2, s * (DW1 / 2 + bw / 2) + bw / 2 + 0.2, -0.8, T, FLOOR, FLOOR + 30.6)
              for s in (-1, 1)]
    sp = shoji_panel(DW1 / 2 + 1.0, DW1 / 2 + 1.0 + 8.4, FLOOR + 0.2, FLOOR + 30.2, rail=10.0)
    front += [sp, sp.mirror((1, 0, 0))]
    adds.append(on_face(U(front), "front", w, d))
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR)])
    return U([body, _hall_interior(rng)])


def _porch(x0, x1, y_wall, z_deck):
    """Board porch roof on two posts over the veranda (world coordinates, front = -Y). The roof
    board slopes from the wall to a beam on the posts; its flat underside bridges about 7 mm."""
    yb = y_wall - (VD - 1.0)                                    # beam line
    pz = z_deck + 33.0                                          # beam top
    pr = fdm_pick(0.9, 1.0)
    posts = [cyl(x, yb, z_deck - 0.2, pr * 1.05, pz - z_deck + 0.2, config.seg(16)) for x in (x0 + 1.4, x1 - 1.4)]
    bases = [cyl(x, yb, z_deck - 0.01, pr + 0.6, 0.8, config.seg(16)) for x in (x0 + 1.4, x1 - 1.4)]
    beam = box(x0, x1, yb - 0.9, yb + 0.9, pz - 1.8, pz)
    th = fdm_min(1.4, 1.6)
    zw = pz + 3.0                                               # board top at the wall
    out = y_wall - (yb - 1.6)
    k = 3.0 / (y_wall - yb)
    prof = [(y_wall + 0.05, zw), (yb - 1.6, zw - k * out), (yb - 1.6, zw - k * out - th), (y_wall + 0.05, zw - th)]
    board = prism(prof, x0 - 1.0, x1 + 1.0)
    g = fdm_pick(0.34, 0.6)
    board = D(board, [rod((x, y_wall + 0.1, zw + 0.05), (x, yb - 1.7, zw - k * (out + 0.1) + 0.05), g / 2, 8)
                      for x in np.arange(x0 + 1.0, x1, 2.0)])
    # rafter ends under the board, a short tie from each post into the wall
    ties = [box(x - 0.6, x + 0.6, yb, y_wall + 0.1, pz - 3.8, pz - 2.6) for x in (x0 + 1.4, x1 - 1.4)]
    return U(posts + bases + [beam, board] + ties), yb, pz


# ------------------------------------------------------------------ inner sanctuary
def _plank_texture(L, z0, z1):
    """Face-local vertical plank grooves (cut) for the sanctuary's plain board walls."""
    g = fdm_pick(0.3, 0.5)
    return [box(u - g / 2, u + g / 2, -0.1, 0.3, z0, z1) for u in np.arange(-L / 2 + 2.4, L / 2 - 1.0, 2.4)]


def _sanctuary_interior():
    ix, iy = W2 / 2 - T, D2 / 2 - T
    zf = FLOOR
    parts = []
    # altar dais along the back wall with a nosing
    dy0 = iy - 6.0
    dais = box(-ix + 0.01, ix - 0.01, dy0, iy + 0.01, zf - 0.01, zf + 3.0)
    nose = box(-ix + 0.01, ix - 0.01, dy0 - 0.4, dy0 + fdm_min(1.0, 1.2), zf + 2.0, zf + 3.0)
    parts += [dais, nose]
    z = zf + 3.0
    # small closed shrine cabinet: plinth, body with two closed doors, tiny gabled cap
    cx, cy = 0.0, iy - 3.0
    cab = box(cx - 3.0, cx + 3.0, cy - 2.4, cy + 2.4, z - 0.01, z + 1.0) + box(cx - 2.4, cx + 2.4, cy - 1.9, cy + 1.9, z + 0.99, z + 7.5)
    g = fdm_pick(0.3, 0.45)
    cab = D(cab, [box(cx - g / 2, cx + g / 2, cy - 2.0, cy - 1.6, z + 1.6, z + 6.8)])
    frame = box(cx - 2.6, cx + 2.6, cy - 2.1, cy - 1.8, z + 6.6, z + 7.4)
    handles = [box(cx + s * 0.9 - 0.3, cx + s * 0.9 + 0.3, cy - 2.4, cy - 1.85, z + 3.8, z + 4.8) for s in (-1, 1)]
    fa = fdm_min(0.6, 1.0)
    cap = prism([(cy - 3.0, z + 7.4), (cy + 3.0, z + 7.4), (cy + 3.0, z + 7.4 + fa), (cy, z + 9.6 + fa * 0.5),
                 (cy - 3.0, z + 7.4 + fa)], cx - 3.2, cx + 3.2)
    ridge = cyl_x(cy, z + 9.5, 0.45, cx - 3.4, cx + 3.4, 12)
    parts += [cab, frame, cap, ridge] + handles
    # round mirror on a stand to the left of the cabinet, facing the doors
    mx, my = -6.5, iy - 3.2
    parts.append(box(mx - 1.8, mx + 1.8, my - 1.4, my + 1.4, z - 0.01, z + 0.8))
    parts.append(box(mx - 0.5, mx + 0.5, my - 0.5, my + 0.5, z + 0.7, z + 3.0))
    mt = fdm_min(0.8, 1.4)
    mirror = cyl_y(mx, z + 5.0, 2.4, my - mt / 2, my + mt / 2)
    rim = cyl_y(mx, z + 5.0, 2.4, my - mt / 2 - 0.3, my - mt / 2 + 0.01) - cyl_y(mx, z + 5.0, 1.6, my - 2, my)
    parts += [mirror, rim]
    # two vases of evergreen branches, right side and before the mirror
    for vx, vy in ((6.5, iy - 3.0), (4.0, iy - 3.2)):
        parts.append(cyl(vx, vy, z - 0.01, 1.0, 3.2, 20, r2=0.75) + cyl(vx, vy, z + 3.1, 0.75, 0.6, 20, r2=1.0))
        for ang in (-25.0, 10.0, 35.0):
            a = np.radians(ang)
            tip = (vx + 2.6 * np.sin(a), vy - 0.6, z + 3.6 + 3.0)
            parts.append(rod((vx, vy, z + 3.4), tip, config.r_haft(0.4), 10))
            parts.append(Manifold.sphere(1.0, 14).scale((1.0, 0.6, 1.3)).translate(tip))
    # straw mat before the dais
    parts.append(box(-4.0, 4.0, dy0 - 5.5, dy0 - 0.8, zf - 0.01, zf + 0.6))
    return U(parts)


def _sanctuary(rng):
    """Sanctuary walls in local coordinates: shell from z = 0, floor top at FLOOR."""
    w, d = W2, D2
    body = shell(w, d, HW2, floor=FLOOR)
    door = {"kind": "door", "u": 0.0, "z0": FLOOR, "w": DW2, "h": 30.0, "leaf": "both"}
    cuts = []
    grooves = []
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        gs = _plank_texture(L, FLOOR + 0.5, HW2 - 3.0)
        if face == "front":
            dc = opening_cut(door)
            gs = [g - box(-DW2 / 2 - 4.0, DW2 / 2 + 4.0, -2, 2, -1, HW2) for g in gs]
            cuts.append(on_face(dc, face, w, d))
            adds.append(on_face(opening_dress(door, "plank"), face, w, d))
        grooves += [on_face(g, face, w, d) for g in gs]
        # corner posts and a head beam
        bw = fdm_pick(1.6, 1.8)
        pw = 1.4 if face == "front" else 2.4                    # narrower front posts clear the open door leaves
        frame = [box(-L / 2 - 0.4, -L / 2 - 0.4 + pw, -0.7, 0.3, 0, HW2), box(L / 2 + 0.4 - pw, L / 2 + 0.4, -0.7, 0.3, 0, HW2),
                 box(-L / 2, L / 2, -0.7, 0.3, HW2 - 3.0, HW2 - 3.0 + bw)]
        adds.append(on_face(U(frame), face, w, d))
    body = D(body, cuts + grooves)
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR)])
    return U([body, _sanctuary_interior()])


def _sanctuary_base(y_c):
    """Raised floor understructure, railed veranda and front stair (world coordinates)."""
    w, d = W2, D2
    zb = ZF - FLOOR                                             # underside of the sanctuary floor slab
    x0, x1, y0, y1 = -w / 2 - RV, w / 2 + RV, y_c - d / 2 - RV, y_c + d / 2 + RV
    parts = []
    # posts on a grid under the floor and the veranda (bridges stay well under 15 mm)
    pr = fdm_pick(0.9, 1.0)
    xs = np.linspace(x0 + 1.0, x1 - 1.0, 6)
    ys = np.linspace(y0 + 1.0, y1 - 1.0, 4)
    for x in xs:
        for y in ys:
            parts.append(cyl(x, y, ZS - 0.2, pr, zb - ZS + 0.4, config.seg(16)))
    # ground sills between the posts along X
    parts += [box(x0 + 1.0, x1 - 1.0, y - 0.7, y + 0.7, ZS - 0.01, ZS + 1.0) for y in ys]
    # veranda deck ring at floor level (boards with grooves), the sanctuary floor slab sits in its middle
    th = fdm_min(1.6, 1.8)
    deck = box(x0, x1, y0, y1, ZF - th, ZF)
    g = fdm_pick(0.34, 0.6)
    deck = D(deck, [box(x - g / 2, x + g / 2, y0 - 1, y1 + 1, ZF - 0.3, ZF + 1) for x in np.arange(x0 + 1.2, x1, 2.4)])
    beam = box(x0, x1, y0, y1, zb - 1.2, zb + 0.01) - box(x0 + 1.6, x1 - 1.6, y0 + 1.6, y1 - 1.6, zb - 2, zb + 1)
    parts += [deck, beam]
    # railing: posts and two rails round the veranda, open at the stair
    rp = fdm_min(0.9, 1.1)
    rh = 5.5
    sx = DW2 / 2 + 1.5
    rx0, rx1, ry0, ry1 = x0 + rp / 2 + 0.2, x1 - rp / 2 - 0.2, y0 + rp / 2 + 0.2, y1 - rp / 2 - 0.2
    rails = []
    for (ax, ay), (bx, by) in (((rx0, ry0), (-sx, ry0)), ((sx, ry0), (rx1, ry0)), ((rx1, ry0), (rx1, ry1)),
                               ((rx1, ry1), (rx0, ry1)), ((rx0, ry1), (rx0, ry0))):
        L = float(np.hypot(bx - ax, by - ay))
        n = max(1, int(round(L / 5.5)))
        for i in range(n + 1):
            px, py = ax + (bx - ax) * i / n, ay + (by - ay) * i / n
            rails.append(box(px - rp / 2, px + rp / 2, py - rp / 2, py + rp / 2, ZF - 0.1, ZF + rh + 0.4))
        for zr, hh in ((ZF + rh, fdm_min(0.9, 1.1)), (ZF + rh * 0.45, fdm_min(0.7, 1.0))):
            rails.append(box(min(ax, bx) - rp / 2, max(ax, bx) + rp / 2, min(ay, by) - rp / 2, max(ay, by) + rp / 2, zr, zr + hh))
    # caps on the four stair-side posts
    caps = [Manifold.sphere(0.9, 14).scale((1, 1, 1.3)).translate((s * sx, ry0, ZF + rh + 0.9)) for s in (-1, 1)]
    parts += rails + caps
    # straight stair from the veranda down to the platform, with string boards
    run, nst = 6.0, 5
    sw = DW2 / 2 + 0.6
    rise = (ZF - ZS) / nst
    for i in range(nst):
        ya = y0 - run + i * run / nst
        parts.append(box(-sw, sw, ya, y0 + 0.01, ZS - 0.01, ZS + rise * (i + 1)))
    strings = [prism([(y0 - run - 0.3, ZS - 0.01), (y0 + 0.01, ZS - 0.01), (y0 + 0.01, ZF + 0.6), (y0 - run - 0.3, ZS + rise + 0.6)],
                     s * sw - (fdm_min(0.8, 1.0) if s > 0 else 0), s * sw + (fdm_min(0.8, 1.0) if s < 0 else 0))
               for s in (-1, 1)]
    parts += strings
    return U(parts)


def _platform(rng, y_c):
    """Dressed-stone platform under the sanctuary, from y_c - 18.5 to y_c + 13.5."""
    x0, x1, y0, y1 = -18.5, 18.5, y_c - 18.5, y_c + 13.5
    plat = box(x0, x1, y0, y1, 0.5, ZS)
    L1, L2 = x1 - x0, y1 - y0
    texs = []
    for i, face in enumerate(("front", "right", "back", "left")):
        L = L1 if face in ("front", "back") else L2
        tex = ashlar_texture(L, 0.5, ZS, rng, parity=i % 2, quoins=False, drafted=False, course=(2.4, 2.5))
        texs.append(on_face(tex, face, L1, L2))
    plat = U([plat] + [t.translate(((x0 + x1) / 2, (y0 + y1) / 2, 0)) for t in texs])
    # flagstone joints on the top
    g = fdm_pick(0.3, 0.5)
    joints = [box(x - g / 2, x + g / 2, y0 + 0.4, y1 - 0.4, ZS - 0.3, ZS + 1) for x in np.arange(x0 + 4.6, x1 - 1, 4.6)]
    joints += [box(x0 + 0.4, x1 - 0.4, y - g / 2, y + g / 2, ZS - 0.3, ZS + 1) for y in np.arange(y0 + 5.0, y1 - 1, 5.0)]
    return D(plat, joints)


# ------------------------------------------------------------------ assembly
def _walls(rng):
    za = _za()
    hx, hy = 25.3, 38.0
    plate = box(-hx, hx, -hy, hy, 0, za)
    rp, rw, rd = fdm_pick(1.6, 2.4), fdm_pick(0.6, 1.0), fdm_pick(0.4, 0.5)
    rakes = [box(-hx - 0.1, hx + 0.1, y - rw / 2, y + rw / 2, za - rd, za + 1) for y in np.arange(-hy + 1.8, hy - 1.2, rp)]
    keep = [box(-12.0, 12.0, -hy - 1, -24.0, -1, 5),                  # path and veranda
            box(-W1 / 2 - 1.0, W1 / 2 + 1.0, -24.0 - VD - 1.0, -1.0, -1, 5),
            box(-19.0, 19.0, Y2 - 19.0, Y2 + 14.0, -1, 5)]
    plate = D(plate, [D(U(rakes), keep)])
    plate = D(plate, [_pits(-22.0, 22.0, -2.0, Y2 - 18.6, za, rng, density=0.3)])      # packed earth between the halls
    # flagstone path from the front edge to the veranda step
    path = []
    yv = Y1 - D1 / 2 - VD                                       # veranda front edge
    for k, ya in enumerate(np.arange(-hy + 0.4, yv - 3.0, 3.4)):
        off = 0.7 * (k % 2)
        path.append(box(-4.6 + off, 4.6 - off * 0.5, ya, ya + 3.0, 0, za + 0.4))
    # worship hall on its plinth, veranda in front
    plinth = box(-W1 / 2 - 0.8, W1 / 2 + 0.8, Y1 - D1 / 2 - 0.8, Y1 + D1 / 2 + 0.8, 0.4, ZP)
    texs = []
    for i, face in enumerate(("right", "back", "left")):
        L = W1 + 1.6 if face == "back" else D1 + 1.6
        tex = ashlar_texture(L, 0.4, ZP, rng, parity=i % 2, quoins=False, drafted=False, course=(1.8, 1.9))
        texs.append(on_face(tex, face, W1 + 1.6, D1 + 1.6).translate((0, Y1, 0)))
    hall = _hall(rng).translate((0, Y1, ZP - FLOOR))
    yw = Y1 - D1 / 2
    deck = box(-W1 / 2, W1 / 2, yv, yw + 0.1, 0.4, ZP)
    g = fdm_pick(0.34, 0.6)
    deck = D(deck, [box(x - g / 2, x + g / 2, yv - 1, yw, ZP - 0.3, ZP + 1) for x in np.arange(-W1 / 2 + 2.4, W1 / 2 - 0.5, 2.4)])
    nosing = box(-W1 / 2, W1 / 2, yv - 0.5, yv + 1.2, ZP - 1.4, ZP)
    step = box(-7.0, 7.0, yv - 3.0, yv + 0.1, 0, ZP * 0.5)
    porch, yb, pz = _porch(-W1 / 2 + 0.5, W1 / 2 - 0.5, yw, ZP)
    obox = _offering_box(0.0, yw - 2.4, ZP)
    rope = _bell_rope(0.0, yb + 0.6, pz - 1.8, ZP)
    # inner sanctuary on its platform
    platform = _platform(rng, Y2)
    under = _sanctuary_base(Y2)
    sanct = _sanctuary(rng).translate((0, Y2, ZF - FLOOR))
    lanterns = [_lantern(s * 22.0, Y2 - 14.0) for s in (-1, 1)]
    return U([plate] + path + [plinth] + texs + [hall, deck, nosing, step, porch, obox, rope,
                                                platform, under, sanct] + [ln.translate((0, 0, za - 0.2)) for ln in lanterns])


def _hall_roof(seed):
    rng = np.random.default_rng(seed + 1)
    roof, info = hip_roof(W1, D1, HW1, rng, kind="tile", gable=7.5, oe=OE1, s0=0.5, s1=1.45, p=1.6,
                          lift=1.6, ridge_rise=2.2)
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
    return D(roof, cuts).translate((0, Y1, ZP - FLOOR))


def _sanctuary_roof(seed):
    """Straight steep thatch gable roof with crossed ridge timbers at both gables and round
    billets laid across the ridge."""
    rng = np.random.default_rng(seed + 2)
    roof, info = hip_roof(W2, D2, HW2, rng, kind="thatch", gable=0.0, oe=OE2, s0=1.05, s1=1.25, p=1.0,
                          lift=0.0, ridge_rise=0.0, row=2.6)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zr = info["ridge_top"]
    yg, zg = outline[0]                                         # lower corner of the gable triangle (+y side)
    ztop = max(z for _, z in outline)
    parts = [roof]
    # crossed timbers: on each gable, two boards along the roof edges crossing above the ridge
    bt = fdm_min(1.0, 1.2)                                      # thickness (along X)
    bh = fdm_pick(1.4, 1.6)                                     # depth, perpendicular to the slope
    ext = 7.0                                                   # rise past the ridge line
    sl = (ztop - zg) / yg
    for sx in (-1, 1):
        xin = sx * Xg
        xa, xb = sorted((xin - sx * 0.6, xin + sx * bt))
        for sy in (-1, 1):
            # board from the eave corner of the gable up across the ridge line to the far side
            y_lo, z_lo = sy * (yg + 0.3), zg - 0.6
            dy = ext / np.hypot(1, sl)
            y_hi, z_hi = -sy * dy, ztop + sl * dy
            n = np.array([0.0, sy * sl, 1.0]) / np.hypot(1, sl)    # outward normal of the slope (y, z)
            p0 = (y_lo, z_lo)
            p1 = (y_hi, z_hi)
            off = (n[1] * bh, n[2] * bh)
            poly = [p0, p1, (p1[0] + off[0], p1[1] + off[1]), (p0[0] + off[0], p0[1] + off[1])]
            board = prism(poly, xa, xb)
            # vertical cut at the top end (a flat-topped fork tip) so no knife edge remains
            board = board ^ box(xa - 1, xb + 1, -B - 5, B + 5, 0, z_hi + bh * 0.6)
            parts.append(board)
    # billets across the ridge
    rb = fdm_pick(1.15, 1.3)
    for x in np.linspace(-Xg + 3.6, Xg - 3.6, 5):
        parts.append(cyl_y(x, zr + rb - 0.5, rb, -3.0, 3.0, config.seg(20)))
        bl = fdm_min(0.6, 1.1)
        for yy in (-3.0, 3.0):                                  # bound ends
            parts.append(cyl_y(x, zr + rb - 0.5, rb + 0.25, yy - bl if yy > 0 else yy, yy if yy > 0 else yy + bl, config.seg(20)))
    return U(parts).translate((0, Y2, ZF - FLOOR))


def jp_shrine(seed=233):
    rng = np.random.default_rng(seed)
    return {"walls": _walls(rng), "hall_roof": _hall_roof(seed), "sanctuary_roof": _sanctuary_roof(seed)}


jp_shrine.open_view = (("hall_roof", "sanctuary_roof"),)

JP_SHRINE = {
    "jp_shrine": ("Shrine", (2, 3), jp_shrine),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_shrine.py",
#  "items": [
#   {"id": "village:jp_shrine", "name": "Shrine", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_shrine.jpg", "function": "jp_shrine",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
