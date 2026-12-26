"""Room between the prints of a building that cut into each other when they are put together (mesh_viewer#1649).

    @make_room(("base", "roof"), ("chimney", "roof"))      # the first of each pair is trimmed to clear the second
    def cottage(seed=1): ...

The trimmed piece loses what the two have in common, plus `GAP` to the sides, and the way out of it: pieces are
listed from the bottom up and lift off upward, so a lower piece is cut open to the top of its own material there and a
higher one to its underside. There is no gap in height, so a piece keeps the level it rests at. Where nothing overlaps,
nothing is cut. An overlap larger than `limit` (mm3) is a mistake in the design and not a matter of fit; it is left as
it is, and build_village.py reports it."""
import functools

from manifold3d import Manifold

from village.vkit import U, clean

GAP = 0.2           # mm: clearance beside a trimmed place
REACH = 80.0        # mm: length of the way out
EPS = 0.01          # mm: overcut in height, so that no skin is left on the face that carries
SKIN = 0.02         # mm: parts thinner than this are two faces in contact


def trimmed(m, other, up, limit=60.0, reach=REACH):
    """m without the room that `other` needs; up: `other` leaves upward past m (m is the lower piece). reach: how far
    the way out goes, for a piece that has something above it."""
    both = m ^ other
    if both.is_empty() or both.volume() > limit:
        return m
    way = Manifold.cube((2 * GAP, 2 * GAP, reach)).translate((-GAP, -GAP, -EPS if up else EPS - reach))
    cuts = []
    for c in both.decompose():
        b = c.bounding_box()
        if min(b[i + 3] - b[i] for i in range(3)) >= SKIN:
            cuts.append(c.minkowski_sum(way))
    return clean(m - U(cuts)) if cuts else m


def make_room(*pairs, limit=60.0, reach=REACH):
    def wrap(fn):
        @functools.wraps(fn)
        def build(*a, **kw):
            pieces = fn(*a, **kw)
            order = list(pieces)
            for yields, to in pairs:
                pieces[yields] = trimmed(pieces[yields], pieces[to], order.index(yields) < order.index(to), limit, reach)
            return pieces
        return build
    return wrap
