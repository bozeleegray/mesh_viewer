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


# ------------------------------------------------------------------ tower details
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
#   {"id": "village:mtn_gatehouse", "name": "Pass Gatehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "gatehouse",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
