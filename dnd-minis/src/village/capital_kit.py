"""Royal Capital (#209): shared kit for the capital pieces.

  ashlar_face       dressed-limestone ashlar on one flat face (vkit.stone_texture with tight joints
                    and long, regular blocks), placed with mtn_gatehouse.face_xf.
  round_ashlar      ashlar course and joint grooves (0.25 mm) cut round a cylindrical tower.
  conical_roof      removable slate cone for a round tower: 45-degree eave underside, slate courses,
                    a lead finial with a ball and spike, and a locating plug that drops into the
                    tower's open top.
  round_parapet     crenellated ring parapet for a round tower top.
  walk_socket       half dog-bone socket in a wall-walk top at a segment end; two sockets of abutting
                    pieces take one `dogbone` clip, which locks wall segments, wall towers and the
                    gatehouse together on the grid.
  dogbone           the separate clip itself.

Common heights: plate top ZG = 2.0, wall-walk top Z_WALK = 40.0. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, D, U, box, cyl, stone_texture
from village.vkit_join import dogbone_clip, dogbone_socket

ZG = 2.0               # plate top
Z_WALK = 40.0          # wall-walk top, shared by the curtain wall, wall tower and gatehouse
SOCK_BAR = 2.4         # dog-bone bar width (socket, before clearance)
SOCK_R = 2.2           # dog-bone end radius (socket, before clearance)
SOCK_L = 4.0           # distance from the end face to a socket's round end
SOCK_D = 3.0           # socket depth below the walk top
STONE = (184, 172, 152)


def ashlar_face(L, z0, z1, rng, parity=0, quoins=True):
    """Face-local dressed ashlar (x along the face, proud toward -y), for mtn_gatehouse.face_xf."""
    return stone_texture(L, z0, z1, rng, parity=parity, course=(3.4, 3.6), length=(6.0, 8.5),
                         gap=fdm_pick(0.3, 0.55), proud=(0.15, 0.25), quoins=quoins)


def round_ashlar(cx, cy, r, z0, z1, rng, course=3.5, block=7.0):
    """Cutters for ashlar on a round tower of radius r centred at (cx, cy): a ring groove at every
    course and staggered vertical joints, 0.25 mm deep. Subtract the returned list from the tower."""
    gw = fdm_pick(0.35, 0.6)
    dep = 0.25
    seg = config.seg(96)
    cuts = []
    zs = list(np.arange(z0 + course, z1 - 1.0, course))
    for z in zs:
        cuts.append(cyl(cx, cy, z - gw / 2, r + 1.0, gw, seg) - cyl(cx, cy, z - gw / 2 - 1, r - dep, gw + 2, seg))
    n = max(6, int(round(2 * math.pi * r / block)))
    edges = [z0] + zs + [z1]
    for i, (za, zb) in enumerate(zip(edges[:-1], edges[1:])):
        off = (0.5 if i % 2 else 0.0) + rng.uniform(-0.08, 0.08)
        for k in range(n):
            a = 360.0 * (k + off) / n
            cuts.append(box(r - dep, r + 1.0, -gw / 2, gw / 2, za, zb).rotate((0, 0, a)).translate((cx, cy, 0)))
    return cuts


def round_parapet(cx, cy, r, z0, t=1.8, breast=5.0, merlon=4.5, n=8, cw=3.6):
    """Crenellated ring parapet, outer radius r, thickness t, from z0: a breast `breast` high, then
    n merlons with n crenels `cw` wide between them."""
    seg = config.seg(96)
    ring = cyl(cx, cy, z0, r, breast + merlon, seg) - cyl(cx, cy, z0 - 1, r - t, breast + merlon + 2, seg)
    cuts = [box(0, r + 1, -cw / 2, cw / 2, z0 + breast, z0 + breast + merlon + 1).rotate((0, 0, 360.0 * (k + 0.5) / n))
            .translate((cx, cy, 0)) for k in range(n)]
    return D(ring, cuts)


def conical_roof(cx, cy, r_wall, z_base, h, r_bore, over=1.6, plug_h=3.0, rows=2.6):
    """Removable slate cone for a round tower of outer radius r_wall whose top (z_base) has an open
    bore of radius r_bore. The eave underside flares out at 45 degrees from r_wall to r_wall + over,
    so the roof prints upright without supports under the eaves; the cone rises h above the eave
    line (over a fascia band) to a lead finial (collar, ball, spike). Slate courses every `rows` mm
    along the slope start with a 45-degree step 0.4 mm proud of the course below (0.5 mm on FDM). A plug of radius r_bore - CLEAR, plug_h deep,
    drops into the bore. Returns the roof in assembled position."""
    seg = config.seg(96)
    R = r_wall + over
    fascia = fdm_pick(1.2, 1.4)
    ze = z_base + over + fascia                          # eave line: 45-degree flare, then a fascia band
    zt = ze + h
    rT = 2.0                                             # the cone stops at this radius under the finial
    slope = math.hypot(h, R)
    dz = rows * h / slope                                # course height
    step = fdm_pick(0.4, 0.5)

    def rs(z):                                           # cone surface radius at height z
        return R * (1.0 - (z - ze) / h)

    # revolved profile (radius, z): flare, fascia, then slate courses, each starting with a 45-degree
    # step out of the course below (no acute lips, no flat ledges), up to the truncated top
    prof = [(0.0, z_base), (r_wall, z_base), (R, z_base + over), (R, ze)]
    z = ze + dz
    while z + dz < zt - (rT / R) * h - 1.0:
        prof += [(rs(z), z), (rs(z) + step, z + step)]
        z += dz
    zc = zt - (rT / R) * h
    prof += [(rT, zc), (0.0, zc)]
    roof = Manifold.revolve(CrossSection([prof]), seg)
    roof = roof.translate((cx, cy, 0))
    plug = cyl(cx, cy, z_base - plug_h, r_bore - CLEAR, plug_h + 0.01, seg)
    # lead finial at the tip
    fr = fdm_pick(0.6, 0.7)
    collar = Manifold.cylinder(2.0, rT + 0.3, 1.3, config.seg(32)).translate((cx, cy, zc - 0.01))
    ball = Manifold.sphere(1.6, config.seg(32)).translate((cx, cy, zc + 3.0))
    spike = Manifold.cylinder(4.5, fr, fr, config.seg(24)).translate((cx, cy, zc + 4.0))
    return U([roof, plug, collar, ball, spike])


def walk_socket(x_end, side, yc, z_walk=Z_WALK):
    """Cutter for a half dog-bone socket in a wall-walk top at a segment end face x = x_end, the
    socket running inward (side = +1 for an end at +x, -1 for an end at -x), centred on y = yc.
    Built by the shared connector kit (vkit_join.dogbone_socket, #141)."""
    return dogbone_socket((x_end, yc, 0.0 if side > 0 else 180.0), z_walk, depth=SOCK_D, bar=SOCK_BAR,
                          r=SOCK_R, reach=SOCK_L)


def dogbone(x=0.0, y=0.0, z=Z_WALK):
    """Separate dog-bone clip lying flat with its bottom at z, centred at (x, y), long axis along x
    (vkit_join.dogbone_clip, #141). It fills two abutting walk_sockets and sits 0.2 mm below the walk."""
    return dogbone_clip(x, y, z, depth=SOCK_D, bar=SOCK_BAR, r=SOCK_R, reach=SOCK_L)
