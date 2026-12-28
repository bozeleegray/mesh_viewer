"""Arctic Village (#188): three larger buildings on snow plates, built on the shared kit
(dnd-models/src/kits/arctic_*.rs).

  arctic_great_dome      Communal Snow Dome (#190, 3x3): a snow-block ring wall under a removable
                         spiral-coursed dome with two ice-pane skylights, reached by two connected
                         entrance tunnels (an outer tunnel into a small porch dome, an inner tunnel
                         from the porch into the hall). Inside: a raised sleeping platform with furs,
                         two lower work platforms and five lamp ledges with stone lamps.
                         Pieces: base, dome (lifts off the ring lip).
  arctic_turf_longhouse  Turf Longhouse (#191, 3x2): layered turf walls (plain and herringbone courses)
                         on a coursed stone footing, a planked timber gable end with a framed door,
                         an inward-swung door leaf and blunt icicles; inside, a long hearth, two
                         fur-covered side benches, roof posts with tie beams and hanging fish, a pot
                         on a tripod over the hearth and a warp-weighted loom. The removable roof is a grass-sod roof with a turf
                         eave roll, sod lumps, a snow blanket with a ragged lower edge and a rounded
                         ridge drift, a timber front gable with crossed bargeboards and a diamond vent,
                         a turf back gable and a smoke louvre. Pieces: base, roof.
  arctic_bone_hut        Whalebone Hut (#193, 2x2): a rubble-stone base wall (straight sides, round
                         back), a free-standing jawbone arch with lashed crossed tips over the
                         entrance, and inside a hearth, a raised back sleeping platform with furs, a
                         stone lamp and a vertebra stool. The removable cover is a pointed hide vault
                         with a round apse, whale-rib arches standing proud of the hide, stitched
                         seams, a pointed door and snow on the ridge. Pieces: base, cover.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def great_dome():
    return rustmodel.pieces("arctic_great_dome")


def turf_longhouse():
    return rustmodel.pieces("arctic_turf_longhouse")


def bone_hut():
    return rustmodel.pieces("arctic_bone_hut")


ARCTIC_HALLS = {
    "arctic_great_dome": ("Communal Snow Dome", (3, 3), great_dome),
    "arctic_turf_longhouse": ("Turf Longhouse", (3, 2), turf_longhouse),
    "arctic_bone_hut": ("Whalebone Hut", (2, 2), bone_hut),
}

great_dome.open_view = (("dome",),)
turf_longhouse.open_view = (("roof",),)
bone_hut.open_view = (("cover",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_halls.py",
#  "items": [
#   {"id": "village:arctic_bone_hut", "name": "Whalebone Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "bone_hut",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_great_dome", "name": "Communal Snow Dome", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "great_dome",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_turf_longhouse", "name": "Turf Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "turf_longhouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
