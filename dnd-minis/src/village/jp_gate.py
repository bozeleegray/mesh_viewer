"""Japan-Inspired Village (#230): Shrine Gate (#234, `jp_gate`, 2x1; variant `jp_gate_rope`).

A freestanding two-post shrine gate: two round, slightly battered posts stand on chamfered stone
bases with metal foot collars. A straight lower lintel and a heavier upper lintel whose underside
and top sweep upward toward the ends cap the posts; a lower tie beam passes through both posts
(wedged on the outside) and a short central strut carrying a framed name board joins it to the lower
lintel. The ground plate is raked gravel with a flagstone path through the gate. The `jp_gate_rope`
variant adds a sagging twisted straw rope slung between the posts below the tie beam, with four
zigzag paper streamers and two tassels. One piece each. Original design; not a copy of a specific
structure.
Detail pass (#50): the rope is a two-strand shimenawa, fattest in the middle; flared, bound straw tassels;
square-ended streamer tips.
Second detail pass (#50): the cap on the upper lintel is a pitched roof board with a ridge instead of a flat strip; metal
sleeves with studs on the lintel and tie-beam ends, taller banded sheaths at the post feet and flared ring capitals under
the lintel; the name board hangs under its own little roof and has battens on the back. On the ground a pair of seated
stone foxes on plinths flank the approach, two stone lanterns stand behind, and moss creeps over the footings.
"""
from manifold3d import Manifold

from detailkit import config, rustmodel


def _ball(x, y, z, a, b=None, c=None, seg=20):
    return Manifold.sphere(1.0, config.seg(seg)).scale((a, b or a, c or a)).translate((x, y, z))


def jp_gate():
    return rustmodel.pieces("jp_gate")


def jp_gate_rope():
    return rustmodel.pieces("jp_gate_rope")


JP_GATE = {
    "jp_gate": ("Shrine Gate", (2, 1), jp_gate),
    "jp_gate_rope": ("Shrine Gate (rope and streamers)", (2, 1), jp_gate_rope),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_gate.py",
#  "items": [
#   {"id": "village:jp_gate", "name": "Shrine Gate", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_gate.jpg", "function": "jp_gate",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}},
#   {"id": "village:jp_gate_rope", "name": "Shrine Gate (rope and streamers)", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_gate_rope.jpg", "function": "jp_gate_rope",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
