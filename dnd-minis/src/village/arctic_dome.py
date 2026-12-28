"""Arctic Village (#188): two buildings on snow plates, built on the shared kit (dnd-models/src/kits/arctic_*.rs).

  arctic_snow_dome  Snow-Block Dome House (#189, 2x2): a ring wall of snow blocks under a removable
                    spiral-coursed dome with an ice-pane skylight, a low vaulted entrance tunnel,
                    a snow-block windbreak, and inside a sleeping platform with furs, a stone oil
                    lamp and a cooking pot. Pieces: base, dome (lifts off the ring lip).
  arctic_hide_tent  Hide Tent (#192, 1x1): a conical hide cover tied with crossing pole tips,
                    stitched panel seams, a tied-back door flap, stones weighting the hem, over a
                    base with a hearth and furs, a pot on a pole tripod, firewood, a lamp and a bowl. Pieces: base, cover (lifts off the ring lip).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel
from village.vkit import G
from village.vkit_terrain import engrave_key


def snow_dome():
    pieces = rustmodel.pieces("arctic_snow_dome")
    pieces["base"] = engrave_key(pieces["base"], "arctic_snow_dome", 2 * G, 2 * G)
    return pieces


def hide_tent():
    return rustmodel.pieces("arctic_hide_tent")


ARCTIC_DOME = {
    "arctic_snow_dome": ("Snow-Block Dome House", (2, 2), snow_dome),
    "arctic_hide_tent": ("Hide Tent", (1, 1), hide_tent),
}

snow_dome.open_view = (("dome",),)
hide_tent.open_view = (("cover",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_dome.py",
#  "items": [
#   {"id": "village:arctic_hide_tent", "name": "Hide Tent", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "hide_tent",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_snow_dome", "name": "Snow-Block Dome House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "snow_dome",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
