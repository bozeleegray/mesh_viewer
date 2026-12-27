"""Royal Capital (#209): Playhouse (`capital_playhouse`, #222).

An open-air theatre on a ten-sided plan, 3x3 squares (76.2 x 76.2 mm), two prints:

    theatre - square flagstone plate carrying the decagonal galleried house: a dressed-ashlar outer
              wall (36.6 mm circumradius, 40 mm to the wall top) with an arched entrance (10 x 30 mm) on
              the street face under a carved crest, framed playbills on the faces either side and small arched
              windows lighting the upper gallery. Inside the wall, two tiers of galleries round
              an open yard for the groundlings: ten timber posts on the inner ring carry a ring
              beam; the upper gallery floor is carried on a 45-degree raked soffit (no supports),
              has two stepped bench rows and a turned-baluster balustrade between the posts. The
              entrance passes under the upper gallery. Opposite, the stage thrusts into the yard:
              a panelled platform with a trapdoor and side steps, four columns carrying the
              canopy (the "heavens", a 45-degree gable roof with a sun disc in its pediment), and
              behind it the tiring-house screen with two arched doors and a curtained centre
              opening. A throne and a property table under the heavens; two barrels, an orange-
              seller's handcart and two benches in the yard.
    roof    - the removable gallery roof ring: a ten-sided ring of slate roof pitched outward and
              into the yard over 45-degree undersides, coursed in slate rows with hip rolls at every
              angle and a ridge roll, a locating lip that
              drops inside the outer wall, and over the stage a small gabled hut with a flagpole
              and a swallow-tailed flag.

Frame: front = -Y, z up; everything inside 76.2 x 76.2 mm. The plan is a regular decagon with
vertices at 0, 36, ... degrees, so the street (-Y) and stage (+Y) faces are flat. Radii below are
circumradii (to the vertices); a face's apothem is r * cos(18 degrees).
"""
from detailkit import rustmodel


def playhouse():
    return rustmodel.pieces("capital_playhouse")


playhouse.open_view = (("roof",),)
playhouse.open_el = 60.0

CAPITAL_PLAYHOUSE = {
    "capital_playhouse": ("Playhouse", (3, 3), playhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_playhouse.py",
#  "items": [
#   {"id": "village:capital_playhouse", "name": "Playhouse", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/capital_playhouse.jpg", "function": "playhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
