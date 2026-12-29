"""Steppe Nomad Camp (#162), batch 5: the camp's spirit places, built on the set kit
(dnd-models/src/kits/steppe_camp.rs).

  steppe_sky_shrine    Sky Cairn Shrine (#181, 1x1, solid scenery): a cairn of stacked stones round a
                       central pole with a spear tip and a horsehair tassel; four cloth scarves tied
                       to the pole and draped over the stones; four lines of prayer flags from the
                       pole to stakes in the corners; an offering slab with two bowls and a horse
                       skull, a second horse skull on the cairn; a worn ring path round it.
                       Detail pass (#2439): a marmot walks the ring path with a stone for the cairn;
                       a second one pulls a stone back out for the door of its burrow; a pup eats
                       the grain in the right bowl. Pieces: base.
  steppe_shaman_tent   Sky Shaman's Tent (#182, 2x2): felt wall and door from the kit, set back to
                       leave room for two carved spirit posts (faces, ribbon ties, eagles with raised
                       wings) at the door; inside a smoke altar with a censer and a rising smoke
                       column under the crown ring, a frame drum on a stand with its beater, an
                       antlered headdress and a mirror robe on a post, felt spirit dolls hung on the
                       lattice, a chest, a bedroll and a rug. Pieces: base, roof (open crown).
  steppe_burial_mound  Chieftain's Burial Mound (#183, 3x3): a grass mound split at the top of a
                       timber-lined chamber; the top lifts out of a recess in the lower mound. In
                       the chamber a log coffin with the chief's skeleton, sword and torc, the
                       broken lid, a saddle, a cauldron, a chest with a bow, a quiver, spears and
                       horse skulls; a robber's trench and propped tunnel breaking through the
                       chamber wall, spoil heaps with a spade and a basket; a kerb at the mound foot
                       and a ring of standing stones with a carved stele and a toppled stone.
                       Pieces: base, top.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def sky_shrine():
    return rustmodel.pieces("steppe_sky_shrine")


def shaman_tent():
    return rustmodel.pieces("steppe_shaman_tent")


def burial_mound():
    return rustmodel.pieces("steppe_burial_mound")


STEPPE_SPIRIT = {
    "steppe_sky_shrine": ("Sky Cairn Shrine", (1, 1), sky_shrine),
    "steppe_shaman_tent": ("Sky Shaman's Tent", (2, 2), shaman_tent),
    "steppe_burial_mound": ("Chieftain's Burial Mound", (3, 3), burial_mound),
}

shaman_tent.open_view = (("roof",),)
shaman_tent.open_el = 72.0
burial_mound.open_view = (("top",),)
burial_mound.open_el = 62.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_spirit.py",
#  "items": [
#   {"id": "village:steppe_burial_mound", "name": "Chieftain's Burial Mound", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "burial_mound",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_shaman_tent", "name": "Sky Shaman's Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "shaman_tent",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_sky_shrine", "name": "Sky Cairn Shrine", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "sky_shrine",
#    "tags": {
#     "environment": ["grassland", "temple"],
#     "set": ["steppe"]}}
#  ]}
# ///
