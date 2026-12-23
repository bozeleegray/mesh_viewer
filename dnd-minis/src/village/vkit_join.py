"""Segment connector kit (#141) for walls, palisades, docks, boardwalks and bridges on the 1 in grid.

A segment piece has one or more *ends*: an end is a point on the piece's end face (the face that
butts the next piece) and the outward direction of that face, as (x, y, ang) with ang in degrees
(0 = the end faces +X, 90 = +Y). `grid_ends` gives the ends of the standard straight, corner, tee,
cross and end pieces on the grid; every kit function below takes an end in that form, so the same
call serves a +X end, a -Y end or a diagonal one.

Three joints, all of which drop in vertically, so a piece is lifted out without disturbing its
neighbours:

  dogbone_socket / dogbone_clip  half dog-bone sockets cut into the tops of two abutting ends take
                                 one separate clip (wall walks, palisade tops, dock decks).
  tongue / slot                  a tongue standing proud of one end drops into a through-height slot
                                 in the next end (low pieces: boardwalks, bridge abutments, fences).
  pin / pin_socket               a pin on one piece in a socket of another (stacked pieces, a bridge
                                 deck on its piers, a segment on a pile).

Tolerance (`join_clear`): 0.3 mm per side for resin, 0.4 mm per side with --fdm, the fit used
across the set for sliding parts (the 0.3 mm roof lips and portcullis slots; the 0.4 mm FDM
clearance of the watermill axle). Sockets and slots take the clearance; clips, tongues and pins are
built to their nominal size. Sockets that open downward end in a 45-degree cone so they print
without supports.

Units mm, Z up, front = -Y."""
import math

from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import G, U, box, cyl

DOG_BAR = 2.4          # dog-bone bar width (clip, before clearance)
DOG_R = 2.2            # dog-bone end radius
DOG_L = 4.0            # end face to the centre of the round end
DOG_D = 3.0            # socket depth below the top
TONGUE_W = 3.0         # tongue width
TONGUE_L = 2.0         # tongue reach past the end face
PIN_R = 1.0            # pin radius (resin; FDM 1.2)
PIN_H = 2.0            # pin height


def join_clear():
    """Fit clearance per side for kit joints: 0.3 mm resin, 0.4 mm FDM."""
    return fdm_pick(0.3, 0.4)


def _at(m, end):
    """Place a solid built for an end at the origin facing +X onto `end` = (x, y, ang)."""
    x, y, ang = end
    return m.rotate((0, 0, ang)).translate((x, y, 0))


def grid_ends(kind, L=G, cx=0.0, cy=0.0):
    """Ends of a standard segment piece centred on (cx, cy): 'straight' (along X, length L),
    'end' (stub with one end at +X), 'corner' (+X and +Y arms meeting at the centre), 'tee'
    (both X ends and +Y) and 'cross' (all four)."""
    h = L / 2
    arms = {"straight": (0, 180), "end": (0,), "corner": (0, 90), "tee": (0, 180, 90), "cross": (0, 90, 180, 270)}[kind]
    return [(cx + h * math.cos(math.radians(a)), cy + h * math.sin(math.radians(a)), float(a)) for a in arms]


# ------------------------------------------------------------------ dog-bone clip
def dogbone_socket(end, z_top, depth=DOG_D, bar=DOG_BAR, r=DOG_R, reach=DOG_L, clear=None):
    """Cutter for a half dog-bone socket in a top face at height z_top, at `end`, running inward from
    the end face. Two abutting ends with sockets take one `dogbone_clip`."""
    c = join_clear() if clear is None else clear
    bw = bar / 2 + c
    m = U([box(-reach, 1.0, -bw, bw, z_top - depth, z_top + 1),
           cyl(-reach, 0.0, z_top - depth, r + c, depth + 1, config.seg(32))])
    return _at(m, end)


def dogbone_clip(x=0.0, y=0.0, z=0.0, ang=0.0, depth=DOG_D, bar=DOG_BAR, r=DOG_R, reach=DOG_L):
    """Separate dog-bone clip lying flat with its bottom at z, centred at (x, y), long axis at ang
    degrees. It sits 0.2 mm below the top of the sockets and has a 0.3 mm top-edge chamfer."""
    t = depth - 0.2
    bw = bar / 2
    seg = config.seg(192)          # fine ends: the clip is a printed piece and needs the building triangle floor
    c = 0.3
    ends = [Manifold.batch_hull([cyl(xx, 0.0, z, r, t - c, seg), cyl(xx, 0.0, z + t - c, r - c, c, seg)])
            for xx in (-reach, reach)]
    clip = U(ends + [box(-reach, reach, -bw, bw, z, z + t)])
    return clip.rotate((0, 0, ang)).translate((x, y, 0)) if ang else clip.translate((x, y, 0))


# ------------------------------------------------------------------ tongue and slot
def tongue(end, z0, z1, w=TONGUE_W, reach=TONGUE_L):
    """Tongue standing proud of the end face from z0 to z1 (union it onto the piece). Its tip is
    chamfered 0.4 mm on both sides in plan so it finds the slot."""
    c = 0.4
    body = box(-0.5, reach - c, -w / 2, w / 2, z0, z1)
    tip = Manifold.batch_hull([box(reach - c - 0.01, reach - c, -w / 2, w / 2, z0, z1),
                               box(reach - 0.01, reach, -w / 2 + c, w / 2 - c, z0, z1)])
    return _at(U([body, tip]), end)


def slot(end, z0, z1, w=TONGUE_W, reach=TONGUE_L, clear=None):
    """Cutter for the slot that takes a `tongue` of the same w and reach: open at the end face and
    through the full height z0-1 .. z1+1, so the next piece drops its tongue in from above."""
    c = join_clear() if clear is None else clear
    return _at(box(-reach - c, 1.0, -w / 2 - c, w / 2 + c, z0 - 1.0, z1 + 1.0), end)


# ------------------------------------------------------------------ pin and socket
def pin_radius():
    """Pin radius: 1.0 mm resin, 1.2 mm FDM."""
    return fdm_pick(PIN_R, PIN_R + 0.2)


def pin(x, y, z, h=PIN_H, down=False):
    """Locating pin rising from a face at z (down=True: hanging from an underside at z), tapering
    0.25 mm to its tip so it finds the socket."""
    r = pin_radius()
    if down:
        return cyl(x, y, z - h, r - 0.25, h + 0.1, config.seg(24), r2=r)
    return cyl(x, y, z - 0.1, r, h + 0.1, config.seg(24), r2=r - 0.25)


def pin_socket(x, y, z, h=PIN_H, down=True, clear=None):
    """Cutter for the socket that takes a `pin` of height h. down=True: the socket opens downward
    from an underside at z and ends in a 45-degree cone (prints without supports); down=False: it
    opens upward from a top face at z and has a flat floor. The socket is 0.3 mm deeper than the pin."""
    c = join_clear() if clear is None else clear
    rr = pin_radius() + c
    d = h + 0.3
    s = config.seg(24)
    if down:
        return U([cyl(x, y, z - 1.0, rr, d + 1.0, s), cyl(x, y, z + d - 0.01, rr, rr, s, r2=0.05)])
    return cyl(x, y, z - d, rr, d + 1.0, s)


# ------------------------------------------------------------------ convenience
def end_cuts(ends, z_top, kind="dogbone", z0=None, **kw):
    """Cutters for every end in `ends`: 'dogbone' sockets in the top at z_top, or 'slot's from z0 to
    z_top. Subtract the result from the piece."""
    if kind == "dogbone":
        return U([dogbone_socket(e, z_top, **kw) for e in ends])
    if kind == "slot":
        return U([slot(e, z0, z_top, **kw) for e in ends])
    raise ValueError(kind)


def end_tongues(ends, z0, z1, **kw):
    """Tongues on every end in `ends` (union the result onto the piece)."""
    return U([tongue(e, z0, z1, **kw) for e in ends])
