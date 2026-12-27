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
import numpy as np

from detailkit import rustmodel
from detailkit.config import fdm_pick
from village.mountain import _stone
from village.vkit import D, U, box
BREAST, MERLON = 5.0, 4.5          # parapet breast height, merlon height above it
CW = 3.6                           # crenel width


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


# ------------------------------------------------------------------ builder
def gatehouse():
    """Pass Gatehouse (#174), 3x2. See the module docstring."""
    return rustmodel.pieces("mtn_gatehouse")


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
