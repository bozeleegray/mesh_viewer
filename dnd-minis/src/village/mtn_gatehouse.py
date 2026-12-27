"""Mountain Stone Town (#167): Pass Gatehouse (`mtn_gatehouse`, #174).

A fortified gate closing a mountain pass, 3x2 squares. The road runs along Y (front = -Y).
Four prints:

    gate         - a gravel plate with a cobbled road running through. Two square ashlar towers
                   with battered plinths stand either side of a 26 mm wide arched passage, so a
                   25 mm base walks through. Each tower has blind cross-shaped arrow loops in
                   dressed frames on its front, outer and back faces and a plank guard-room door
                   with a stone arch in its back face. The gate block between the towers carries a
                   voussoir arch with a proud keystone on both faces, a string course carved with a
                   chevron band over the front arch, and a crenellated wall-walk. Six murder holes
                   go through the passage vault into the wall-walk floor. A slot crosses the
                   wall-walk and the vault behind the front arch for the portcullis. Two iron-strapped
                   gate leaves stand open, flush against the passage walls behind it.
    portcullis   - a separate grid of iron-shod bars with spiked feet, a heavy top beam and a
                   lifting ring. It drops into the slot from the wall-walk and rests on the road.
    top_left,    - removable battlemented tower tops on 45-degree corbelled undersides, with a
    top_right      flagstone floor 25.4 x 32.4 mm inside the parapet (a 25 mm base stands on it),
                   a plank hatch, merlons and crenels, and a chevron band on the front face. Each
                   locates on a plug that drops into a recess in its tower.

Frame: x across the road, y along it, z up; everything stays inside 76.2 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, rune_band
from village.mtn_beacon import _plate_boulder
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_y, door_leaf, opening_dress, prism, stone_texture
from village.vkit_fit import make_room

HX, HY = 1.5 * G, G               # footprint half-sizes
ZG = 2.0                           # plate top
PW = 13.0                          # passage half-width (tower inner faces)
TX1, TY = 36.6, 15.0               # tower outer face, tower half-depth
BAT = 1.5                          # plinth batter
BY = 12.0                          # gate block half-depth
ZS = 24.0                          # passage springing line; the semicircular head peaks at ZS + PW
VD = 3.6                           # voussoir ring depth
ZW = 42.0                          # wall-walk floor
ZT = 58.0                          # tower body top (the tops sit on it)
ZF = ZT + 4.0                      # tower-top floor
PT = 1.8                           # parapet thickness
BREAST, MERLON = 5.0, 4.5          # parapet breast height, merlon height above it
CW = 3.6                           # crenel width
SY = -7.5                          # portcullis slot centre line
PC_T = 1.6                         # portcullis thickness (along y)
PC_HW = PW - 0.4                   # portcullis half-width
TOP_X0 = TX1 + BAT - 2 * PT - 25.4 - 0.0   # inner edge of a tower top: floor exactly 25.4 across
TOP_Y = TY + 3.0                   # tower-top half-depth (3 mm overhang front and back)


def _gap():
    return fdm_pick(0.35, 0.7)


def crenel_cuts(x0, x1, y0, y1, zb, k, along="x"):
    """Cutters for k evenly spaced crenels in a parapet from zb (see crenellate)."""
    zm, zt = zb + BREAST, zb + BREAST + MERLON
    a0, a1 = (x0, x1) if along == "x" else (y0, y1)
    L = a1 - a0
    cuts = []
    for i in range(k):
        c = a0 + (i + 0.5) * L / k
        if along == "x":
            cuts.append(box(c - CW / 2, c + CW / 2, y0 - 1, y1 + 1, zm, zt + 1))
        else:
            cuts.append(box(x0 - 1, x1 + 1, c - CW / 2, c + CW / 2, zm, zt + 1))
    return cuts


def crenellate(x0, x1, y0, y1, zb, k, along="x"):
    """Parapet from zb with BREAST then merlons; k crenels spaced evenly so the ends finish in
    half-merlons that meet the next parapet (or a tower face) as solid corners."""
    return D(box(x0, x1, y0, y1, zb, zb + BREAST + MERLON), crenel_cuts(x0, x1, y0, y1, zb, k, along))


def flag_joints(x0, x1, y0, y1, z, rng, size=5.0, skip=()):
    """Flagstone joint grooves on a floor at height z: rows along x, staggered cross joints."""
    gw = fdm_pick(0.35, 0.55)
    g = []
    ys = list(np.arange(y0 + size * rng.uniform(0.7, 1.0), y1 - 1.2, size))
    edges = [y0] + ys + [y1]
    for y in ys:
        g.append(box(x0, x1, y - gw / 2, y + gw / 2, z - 0.35, z + 1))
    for ya, yb in zip(edges[:-1], edges[1:]):
        for x in np.arange(x0 + rng.uniform(1.5, size), x1 - 1.2, size * rng.uniform(0.9, 1.2)):
            g.append(box(x - gw / 2, x + gw / 2, ya, yb, z - 0.35, z + 1))
    return [D(c, list(skip)) for c in g] if skip else g


# ------------------------------------------------------------------ tower details
def face_xf(m, face, x0, x1, y0, y1):
    """Place a face-local part (x along the face, y = 0 on the surface, proud toward -y) on one
    face of the box x0..x1, y0..y1."""
    xc, yc = (x0 + x1) / 2, (y0 + y1) / 2
    if face == "front":
        return m.translate((xc, y0, 0))
    if face == "back":
        return m.rotate((0, 0, 180)).translate((xc, y1, 0))
    if face == "right":
        return m.rotate((0, 0, 90)).translate((x1, yc, 0))
    if face == "left":
        return m.rotate((0, 0, -90)).translate((x0, yc, 0))
    raise ValueError(face)


def arrow_loop(u, z0, h=9.0):
    """Blind cross-shaped arrow loop in a dressed frame, face-local. Returns (frame, cut, clear),
    clear being the area the rubble texture is removed from."""
    w = fdm_pick(1.2, 1.5)
    fw = 2.4
    clear = box(u - fw - 0.6, u + fw + 0.6, -2, 0.0, z0 - 2.2, z0 + h + 2.4)
    frame = U([_stone(u - fw, u + fw, z0 - 1.8, z0 + h + 2.0, 0.6),
               _stone(u - fw - 0.5, u + fw + 0.5, z0 + h + 0.2, z0 + h + 2.2, 0.8)])     # lintel
    zc = z0 + h * 0.55
    cut = U([box(u - w / 2, u + w / 2, -2, 1.8, z0, z0 + h),
             box(u - 1.9, u + 1.9, -2, 1.8, zc - w / 2, zc + w / 2),
             # flared foot (the oillet), a short splay toward the bottom
             box(u - w, u + w, -2, 1.8, z0, z0 + fdm_pick(1.2, 1.5))])
    return frame, cut, clear


def guard_door(z0):
    """Closed plank door into the guard room, face-local at u = 0, in a stone arch. Returns
    (adds, cuts, clear)."""
    w, h = 8.0, 15.0
    top = z0 + h - w / 2
    recess = box(-w / 2, w / 2, -3, 1.0, z0, top) + cyl_y(0, top, w / 2, -3, 1.0)
    leaf = box(-w / 2, w / 2, 0.4, 1.01, z0, top + w / 2) ^ (box(-w / 2, w / 2, 0, 2, z0, top) +
                                                           cyl_y(0, top, w / 2, 0, 2))
    grooves = [box(x - 0.17, x + 0.17, 0.39 - 0.01, 0.7, z0, z0 + h) for x in (-2.0, 0.0, 2.0)]
    leaf = D(leaf, grooves)
    straps = [box(-w / 2 + 0.3, w / 2 - 0.3, 0.0, 0.45, z, z + fdm_min(0.9, 1.1)) for z in (z0 + 3.0, z0 + 9.5)]
    ring = cyl_y(2.4, z0 + 6.6, 0.7, -0.2, 0.45, 16)
    dress = opening_dress({"kind": "arch_door", "u": 0.0, "z0": z0, "w": w, "h": h}, "stone")
    step = _stone(-w / 2 - 1.4, w / 2 + 1.4, ZG - 0.5, z0, 1.6 + BAT, y_back=0.3)
    clear = box(-w / 2 - 2.8, w / 2 + 2.8, -2, 0.0, z0 - 0.5, top + w / 2 + 2.8)
    return U([leaf] + straps + [ring, dress, step]), recess, clear


def gate_leaf_on_wall():
    """Open gate leaf lying flush against the right tower's passage face (x = PW), hung at the
    back. Face-local on the 'left' face of the right tower; returns (leaf, clear)."""
    u0, u1 = -9.5, 3.8                       # face-local u -> world y = -u
    z1 = ZG + 22.0
    leaf = door_leaf(u0, u1, ZG + 0.3, z1)
    hinges = [cyl(u0 + 0.6, -0.6, z - 1.2, fdm_pick(0.6, 0.7), 2.4, 16) for z in (ZG + 5.0, z1 - 5.0)]
    clear = box(u0 - 0.6, u1 + 0.6, -2, 0.0, ZG, z1 + 0.6)
    return U([leaf] + hinges), clear


def tower(rng, seed):
    """Right-hand tower body (x from PW to TX1), with the open gate leaf on its passage face."""
    x0, x1 = PW, TX1
    body = box(x0, x1, -TY, TY, 0, ZT)
    plinth = Manifold.batch_hull([box(x0, x1 + BAT, -TY - BAT, TY + BAT, 0, ZG + 0.6),
                                  box(x0, x1, -TY, TY, ZG + 6.0, ZG + 6.01)])
    adds, cuts, faces = [], [], {}
    L = {"front": x1 - x0, "back": x1 - x0, "right": 2 * TY, "left": 2 * TY}
    for i, f in enumerate(("front", "right", "back", "left")):
        z0 = ZG + 6.0 if f != "left" else ZG
        faces[f] = stone_texture(L[f], z0, ZT, rng, parity=i % 2, proud=fdm_pick((0.15, 0.4), (0.1, 0.25)), gap=_gap(),
                                 quoins=not config.FDM)
    clears = {f: [] for f in faces}
    # arrow loops: two up the front face, one on the outer and one on the back face
    for f, u, z in (("front", -2.0, 18.0), ("front", 1.5, 38.0), ("right", 3.0, 28.0), ("back", 4.0, 34.0)):
        fr, ct, cl = arrow_loop(u, z)
        adds.append(face_xf(fr, f, x0, x1, -TY, TY))
        cuts.append(face_xf(ct, f, x0, x1, -TY, TY))
        clears[f].append(cl)
    # guard-room door in the back face
    dr, rc, cl = guard_door(ZG + 0.6)
    adds.append(face_xf(dr, "back", x0, x1, -TY, TY))
    cuts.append(face_xf(rc, "back", x0, x1, -TY, TY))
    clears["back"].append(cl)
    # open gate leaf on the passage face
    lf, cl = gate_leaf_on_wall()
    adds.append(face_xf(lf, "left", x0, x1, -TY, TY))
    clears["left"].append(cl)
    tex = [face_xf(D(t, clears[f]), f, x0, x1, -TY, TY) for f, t in faces.items()]
    # the passage face only shows below the vault and above the wall-walk
    tex[-1] = D(tex[-1], [box(x0 - 2, x0 + 0.01, -BY + 0.01, BY - 0.01, ZS + PW + 1.0, ZW)])
    # recess for the tower-top plug
    recess = box(x0 + 2.4, x1 - 2.4, -TY + 2.4, TY - 2.4, ZT - 2.6, ZT + 1)
    return D(U([body, plinth] + tex + adds), cuts + [recess])


def tower_top(rng):
    """Removable battlemented top for the right tower (mirrored for the left)."""
    xa, xb = TOP_X0, TX1 + BAT
    corbel = Manifold.batch_hull([box(PW, TX1, -TY, TY, ZT, ZT + 0.01),
                                  box(xa, xb, -TOP_Y, TOP_Y, ZF - 0.1, ZF)])
    plug = box(PW + 2.4 + CLEAR, TX1 - 2.4 - CLEAR, -TY + 2.4 + CLEAR, TY - 2.4 - CLEAR, ZT - 2.4, ZT + 0.01)
    par = [crenellate(xa, xb, -TOP_Y, -TOP_Y + PT, ZF - 0.01, 3),
           crenellate(xa, xb, TOP_Y - PT, TOP_Y, ZF - 0.01, 3),
           crenellate(xa, xa + PT, -TOP_Y, TOP_Y, ZF - 0.01, 4, along="y"),
           crenellate(xb - PT, xb, -TOP_Y, TOP_Y, ZF - 0.01, 4, along="y")]
    top = U([corbel, plug] + par)
    cuts = []
    # string-course joint and a chevron band on the front face; joint lines on the other faces
    cuts.append(rune_band(xa + 0.4, xb - 0.4, ZF + 0.3, ZF + 3.6, -TOP_Y, pitch=2.6))
    gw = fdm_pick(0.35, 0.55)
    # ashlar on the back and inner parapet faces (the outer face is the footprint edge and the
    # front carries the chevron band)
    zt = ZF + BREAST + MERLON - fdm_pick(0.3, 1.2)
    t = stone_texture(xb - xa, ZF + 0.2, zt, rng, quoins=False, proud=(0.15, 0.35), gap=_gap())
    t = D(face_xf(t, "back", xa, xb, -TOP_Y, TOP_Y), crenel_cuts(xa, xb, TOP_Y - PT, TOP_Y + 1, ZF - 0.01, 3))
    t2 = stone_texture(2 * TOP_Y, ZF + 0.2, zt, rng, quoins=False, proud=(0.15, 0.35), gap=_gap())
    t2 = D(face_xf(t2, "left", xa, xb, -TOP_Y, TOP_Y), crenel_cuts(xa - 1, xa + PT, -TOP_Y, TOP_Y, ZF - 0.01, 4, along="y"))
    # individual corbel stones set into the 45-degree underside on the front, back and inner sides
    cs = []
    for f, L in (("front", TX1 - PW), ("back", TX1 - PW), ("left", 2 * TY)):
        dep = 3.0 if f != "left" else 3.9
        for u in np.arange(-L / 2 + 2.4, L / 2 - 1.5, 3.4):
            # a prism lying along the slope: its ends are square to the slope, so neither end
            # leaves a thin wedge where it meets the underside
            H = ZF - 0.1 - ZT
            ln = math.hypot(dep, H)
            nv, nz = -H / ln, -dep / ln               # outward normal of the underside (v, z)
            P = lambda t, o: (-dep * t + nv * o, ZT + H * t + nz * o)
            st = prism([P(0.12, -0.4), P(0.8, -0.4), P(0.8, 0.6), P(0.12, 0.6)], u - 0.8, u + 0.8)
            cs.append(face_xf(st, f, PW, TX1, -TY, TY))
    top = U([top, t, t2] + cs)
    fx0, fx1, fy = xa + PT, xb - PT, TOP_Y - PT
    hatch_xy = (fx1 - 6.5, fy - 6.5)
    hatch = box(hatch_xy[0] - 3.0, hatch_xy[0] + 3.0, hatch_xy[1] - 3.0, hatch_xy[1] + 3.0, ZF - 0.01, ZF + 0.45)
    cuts += flag_joints(fx0 - 0.3, fx1 + 0.3, -fy - 0.3, fy + 0.3, ZF, rng, size=5.4,
                        skip=[box(hatch_xy[0] - 3.4, hatch_xy[0] + 3.4, hatch_xy[1] - 3.4, hatch_xy[1] + 3.4, 0, 200)])
    planks = [box(x - 0.17, x + 0.17, hatch_xy[1] - 3.0, hatch_xy[1] + 3.0, ZF + 0.15, ZF + 1)
              for x in (hatch_xy[0] - 1.0, hatch_xy[0] + 1.0)]
    ring = Manifold.batch_hull([cyl(hatch_xy[0], hatch_xy[1] - 1.8, ZF + 0.44, 0.9, 0.01, 16),
                                cyl(hatch_xy[0], hatch_xy[1] - 1.8, ZF + 0.85, 0.6, 0.01, 16)])
    top = D(top, cuts)
    return U([top, D(hatch, planks), ring])


# ------------------------------------------------------------------ gate block
def passage_void(grow=0.0, y=40.0, x=PW):
    head = cyl_y(0, ZS, x + grow, -y, y, config.seg(128)) ^ box(-60, 60, -y, y, ZS, 100)
    return head + box(-x - grow, x + grow, -y, y, -1, ZS + 0.01)


def voussoir_ring(y_face, s, rng):
    """Arch ring of radial voussoirs proud of the gate block face at y_face (s = -1 front, +1
    back), keystone taller and further out. Returns (ring, cuts)."""
    p = 0.6
    y0, y1 = (y_face - p, y_face + 0.3) if s < 0 else (y_face - 0.3, y_face + p)
    ring = (cyl_y(0, ZS, PW + VD, y0, y1, config.seg(128)) - cyl_y(0, ZS, PW, y0 - 1, y1 + 1, config.seg(128))) ^ \
        box(-30, 30, y0 - 1, y1 + 1, ZS, 100)
    kp = 1.1
    ky0, ky1 = (y_face - kp, y_face + 0.3) if s < 0 else (y_face - 0.3, y_face + kp)
    key = Manifold.batch_hull([box(-1.6, 1.6, ky0, ky1, ZS + PW - 0.2, ZS + PW + 0.01),
                               box(-2.3, 2.3, ky0, ky1, ZS + PW + VD, ZS + PW + VD + 0.01)])
    cuts = []
    if not config.FDM:
        gw = 0.35
        n = 11
        for i in range(1, n):
            a = math.pi * i / n
            if abs(a - math.pi / 2) < 0.2:
                continue
            j = box(-gw / 2, gw / 2, -4, 4, PW - 1, PW + VD + 1).rotate((0, math.degrees(math.pi / 2 - a), 0))
            cuts.append(j.translate((0, y_face, ZS)) ^ box(-30, 30, min(y0, ky0) - 0.5, max(y1, ky1) + 0.5, ZS, 100))
    # springer stones each side
    spr = [_stone(-PW - VD - 0.4, -PW + 0.01, ZS - 3.2, ZS, p + 0.2), _stone(PW - 0.01, PW + VD + 0.4, ZS - 3.2, ZS, p + 0.2)]
    spr = [m.translate((0, y_face, 0)) if s < 0 else m.rotate((0, 0, 180)).translate((0, y_face, 0)) for m in spr]
    return U([ring, key] + spr), cuts


def gate_block(rng):
    blk = box(-PW - 0.5, PW + 0.5, -BY, BY, 0, ZW)
    tex = []
    for s in (-1, 1):
        t = stone_texture(2 * PW, ZG, ZW - 0.6, rng, parity=(s > 0), quoins=False, proud=fdm_pick((0.15, 0.4), (0.1, 0.25)), gap=_gap())
        t = D(t, [passage_void(VD + 0.3, y=3)])
        tex.append(t.translate((0, -BY, 0)) if s < 0 else t.rotate((0, 0, 180)).translate((0, BY, 0)))
    rings, rcuts = [], []
    for s in (-1, 1):
        r, c = voussoir_ring(s * BY, s, rng)
        rings.append(r)
        rcuts += c
    # string course over the front arch (carved) and the back arch (plain)
    scp = fdm_pick(0.6, 1.3)
    sc = [box(-PW - 0.2, PW + 0.2, -BY - scp, -BY + 0.3, ZS + PW + VD - 0.01, ZW + 3.4),
          box(-PW - 0.2, PW + 0.2, BY - 0.3, BY + 0.6, ZW - 0.6, ZW + 1.4)]
    sc_cut = rune_band(-PW + 0.2, PW - 0.2, ZW - 0.5, ZW + 3.3, -BY - scp, pitch=2.6)
    par = [crenellate(-PW - 0.2, PW + 0.2, -BY, -BY + PT, ZW - 0.01, 3),
           crenellate(-PW - 0.2, PW + 0.2, BY - PT, BY, ZW - 0.01, 3)]
    m = U([blk] + tex + rings + sc + par)
    cuts = [passage_void()] + ([] if config.FDM else [sc_cut]) + rcuts
    # murder holes through the vault into the wall-walk
    mh = fdm_pick(2.6, 3.0)
    holes = [box(x - mh / 2, x + mh / 2, y - mh / 2, y + mh / 2, ZS, ZW + 1) for x in (-7.0, 0.0, 7.0) for y in (-1.5, 4.5)]
    cuts += holes
    # wall-walk flagstones, kept clear of the holes and slot
    skip = [box(x - mh / 2 - 0.8, x + mh / 2 + 0.8, y - mh / 2 - 0.8, y + mh / 2 + 0.8, 0, 200)
            for x in (-7.0, 0.0, 7.0) for y in (-1.5, 4.5)]
    skip.append(box(-PW - 1, PW + 1, SY - PC_T / 2 - 1.2, SY + PC_T / 2 + 1.2, 0, 200))
    cuts += flag_joints(-PW - 0.3, PW + 0.3, -BY + PT + 1.0, BY - PT - 1.0, ZW, rng, size=4.6, skip=skip)
    return D(m, cuts)


# ------------------------------------------------------------------ portcullis
def portcullis():
    """Iron-shod timber grid: vertical bars with pyramid spikes, horizontal bars laced through,
    a heavy top beam with a lifting ring. Stands in the slot (y = SY) resting on the road."""
    bw = fdm_pick(1.2, 1.3)
    z0, zt = ZG + 0.05, ZW + 3.2
    y0, y1 = SY - PC_T / 2, SY + PC_T / 2
    xs = np.linspace(-PC_HW + bw / 2, PC_HW - bw / 2, 8)
    zb = z0 + 2.4                                  # spikes below this
    tip = fdm_pick(0.35, 0.5)
    parts = []
    for x in xs:
        parts.append(box(x - bw / 2, x + bw / 2, y0, y1, zb, zt - 1.0))
        parts.append(Manifold.batch_hull([box(x - bw / 2, x + bw / 2, y0, y1, zb, zb + 0.01),
                                          box(x - tip, x + tip, SY - tip, SY + tip, z0, z0 + 0.01)]))
    for z in np.arange(zb + 1.6, zt - 3.0, 4.2):
        parts.append(box(-PC_HW, PC_HW, y0 + 0.2, y1 - 0.2, z, z + bw))
    beam = box(-PC_HW, PC_HW, y0 - 0.2, y1 + 0.2, zt - 3.0, zt)
    rings = [cyl_y(x, zt + 1.0, 1.4, SY - 0.45, SY + 0.45, config.seg(32)) -
             cyl_y(x, zt + 1.0, 1.4 - fdm_pick(0.7, 1.0), SY - 1, SY + 1, config.seg(32)) for x in (-6.0, 6.0)]
    # iron straps where the beam meets the bars
    straps = [box(x - bw / 2 - 0.2, x + bw / 2 + 0.2, y0 - 0.35, y1 + 0.35, zt - 2.6, zt - 1.4) for x in xs[::7]]
    return U(parts + [beam] + rings + straps)


# ------------------------------------------------------------------ plate
def plate(rng):
    base = Manifold.batch_hull([box(-HX, HX, -HY, HY, 0, ZG - 0.6), box(-HX + 0.6, HX - 0.6, -HY + 0.6, HY - 0.6, ZG - 0.01, ZG)])
    parts = [base]
    # cobbled road (setts) through the passage and onto the aprons
    sw, sl, g = 2.9, 2.2, 0.45
    xs = np.arange(-PW + 0.6, PW - sw * 0.5, sw + g)
    xs = xs + (PW - (xs[-1] + sw)) / 2 - 0.0
    row = 0
    for y in np.arange(-HY + 0.9, HY - 0.9 - sl, sl + g):
        off = (sw + g) / 2 if row % 2 else 0.0
        for x in xs:
            xa, xb = max(x + off - 0.3, -PW + 0.5), min(x + off + sw - 0.3, PW - 0.5)
            if xb - xa > 1.2:
                parts.append(Manifold.batch_hull([box(xa, xb, y, y + sl, ZG - 0.1, ZG + 0.15),
                                                  box(xa + 0.2, xb - 0.2, y + 0.2, y + sl - 0.2, ZG + 0.38, ZG + 0.4)]))
        row += 1
    # gravel and pebbles on the shoulders
    for _ in range(140):
        x, y = rng.uniform(-HX + 1.2, HX - 1.2), rng.uniform(-HY + 1.2, HY - 1.2)
        if abs(x) < PW + 0.5 or (abs(y) < TY + BAT + 0.6 and abs(x) < TX1 + BAT + 0.6):
            continue
        r = rng.uniform(0.45, 0.85)
        parts.append(Manifold.sphere(r, 12).scale((1.2, 1.0, 0.6)).translate((x, y, ZG - 0.1)))
    rb = np.random.default_rng(int(rng.integers(1 << 30)))
    for x, y, r in ((33.5, 21.5, 2.2), (-34.0, 21.0, 1.9), (25.0, 22.6, 1.3), (-33.5, -21.8, 1.6), (34.6, -22.2, 1.3),
                    (-24.0, 22.8, 1.1)):
        parts.append(_plate_boulder(x, y, r, ZG, rb))
    return U(parts)


# ------------------------------------------------------------------ builder
@make_room(("portcullis", "gate"))
def gatehouse(seed=174):
    """Pass Gatehouse (#174), 3x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    right = tower(np.random.default_rng(seed + 1), seed)
    left = tower(np.random.default_rng(seed + 2), seed).mirror((1, 0, 0))
    gate = U([plate(np.random.default_rng(seed + 3)), right, left, gate_block(np.random.default_rng(seed + 4))])
    slot = box(-PW + 0.1, PW - 0.1, SY - PC_T / 2 - CLEAR, SY + PC_T / 2 + CLEAR, ZG, ZW + 1)
    gate = D(gate, [slot])
    top_r = tower_top(np.random.default_rng(seed + 5))
    top_l = tower_top(np.random.default_rng(seed + 6)).mirror((1, 0, 0))
    box_all = box(-HX, HX, -HY, HY, -1, 200)
    return {"gate": gate ^ box_all, "portcullis": portcullis(), "top_left": top_l, "top_right": top_r}


gatehouse.open_view = (("top_left", "top_right", "portcullis"),)
gatehouse.open_el = 60.0

MTN_GATEHOUSE = {
    "mtn_gatehouse": ("Pass Gatehouse", (3, 2), gatehouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_gatehouse.py",
#  "items": [
#   {"id": "village:mtn_gatehouse", "name": "Pass Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_gatehouse.jpg", "function": "gatehouse",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
