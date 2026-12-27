"""Mountain Stone Town set (#167). Shared dry-stone kit and the Stone Longhouse (#168).

Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS through MOUNTAIN. Face-local frame as in vkit: x along the face (left to
right seen from outside), y into the wall (0 = outer surface, negative = proud), z up.
"""
from manifold3d import Manifold

from detailkit import config, rustmodel
from village.vkit import U, box, cyl_x


# ------------------------------------------------------------------ dry-stone kit
def _stone(xa, xb, za, zb, p, y_back=0.3):
    """One rubble stone proud of the face by p, its face bevelled so the edges read as rounded."""
    if xb - xa < 0.6 or zb - za < 0.6:
        return Manifold()
    bev = min(0.35, p * 0.55, (xb - xa) * 0.25, (zb - za) * 0.25)
    body = box(xa, xb, -p + bev, y_back, za, zb)
    face = box(xa + bev, xb - bev, -p, -p + 0.01, za + bev, zb - bev)
    return Manifold.batch_hull([body, face])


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


def longhouse():
    """Low dry-stone dwelling, 3x2. Thick rubble walls with big long-and-short corner quoins, small
    deep-set windows, a front door under a carved chevron lintel with a threshold slab, a woodpile
    against the back wall. Inside: flagstone floor, a stone chimney breast in the west end wall with
    an arched fireplace, raised hearth and logs, a table and benches, a box bed and a barrel.
    Removable 45-degree slate roof with dry-stone gables, dressed ridge stones and a squat stone
    chimney stack that continues the breast."""
    return rustmodel.pieces("mtn_longhouse")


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
