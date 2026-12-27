"""Mountain Stone Town (#167): Stone Cistern (#187, key `mtn_cistern`, 2x2).

A round, thick-walled water cistern of dressed stone on a rocky gravel plate, capped by a low,
removable stone dome. The drum is coursed ashlar (horizontal joints and staggered vertical joints)
with a carved rune band under a projecting coping. Inside: still water a little below the rim, a
stone stair of five treads down the inner wall and a stone ledge with a ladle. The dome is a low
spherical cap of stepped stone courses on a 45-degree foot flare, with a carved band round its foot
and a round capstone with a lifting ring; it seats on a plug in the drum bore (45-degree cavity
underneath, so it prints on its plug without supports). In front of the cistern, a separate well head
draws from it: a stone curb with water, two posts, a windlass drum with a crank, a rope and a hanging
bucket, and a second bucket on the curb. On the right, an overflow spout lets water fall into a
stone channel that bends on its way to the front edge of the plate, with a raised sluice board on two
posts and moss along its walls. A covered stone duct links the well head curb to the drum; two rings of
flagstones pave the drum foot; a stone trough stands at the back left and a stone bench at the back
right. The dome courses carry V-shaped radial joints (45-degree flanks pass the wall-thickness check).
FDM: the rune band is twelve larger V-cut marks in the drum wall, and the drum joints are V-shaped.
Two prints: `walls` and `dome`.
Original design; not a copy of a specific building."""
from detailkit import rustmodel


def mtn_cistern():
    return rustmodel.pieces("mtn_cistern")


mtn_cistern.open_view = (("dome",),)

MTN_CISTERN = {
    "mtn_cistern": ("Stone Cistern", (2, 2), mtn_cistern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_cistern.py",
#  "items": [
#   {"id": "village:mtn_cistern", "name": "Stone Cistern", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_cistern.jpg", "function": "mtn_cistern",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
