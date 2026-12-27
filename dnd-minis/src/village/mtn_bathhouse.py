"""Mountain Stone Town (#167): Hot Spring Bathhouse (#184), key `mtn_bathhouse`.

A dry-stone bathhouse built against living rock, 2x3 squares, two prints:

    walls - rubble walls laid in stone inside and out, with a laid arch, a worn doorstep and two lanterns at the door.
            At the back the mountain comes through the wall: a crag of bedded rock, seen from outside too. The spring
            breaks from a cleft in it and falls from basin to basin down travertine terraces, with fluted dripstone
            under every rim, into the bath, a pool inside a kerb of fitted stones. A macaque and its young soak in the
            warm corner, the old one with a folded towel on its head. Benches, towels, robes on pegs, a wash
            stool, a staved bucket and a ladle; a dwarf has left helmet and axe behind. Steam rises from two floor
            grates. Outside on the right the overflow has built a cone of flowstone against the wall.
    roof  - removable 45-degree roof of heavy, uneven stone slabs held down by poles and boulders, a louvred steam
            vent on the ridge, and the bath's sign, steam over a bowl, on the front gable.

Second detail pass: rock, terraces, water and animals are signed-distance fields; the first build had box-shaped
pools, blank inner walls and steam in lumps.

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
from detailkit import rustmodel


def bathhouse():
    return rustmodel.pieces("mtn_bathhouse")


bathhouse.open_view = (("roof",),)
bathhouse.open_az = (("from SE", -28.0), ("from SW", 28.0), ("from NE, towards the door", -152.0), ("from above", 0.01))

MTN_BATHHOUSE = {
    "mtn_bathhouse": ("Hot Spring Bathhouse", (2, 3), bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_bathhouse.py",
#  "items": [
#   {"id": "village:mtn_bathhouse", "name": "Hot Spring Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/mtn_bathhouse.jpg", "function": "bathhouse",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
