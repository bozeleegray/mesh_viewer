"""Arctic Village (#188): three 2x2 pieces on snow plates, built on the shared kit
(dnd-models/src/kits/arctic_*.rs).

  arctic_log_cabin     Log Cabin (#200): round-log walls with saddle-notched corners (alternate
                       courses cross at the corners and run 2.6 mm past them, end grain ringed on
                       resin), chinked seams, a framed plank door (leaf swung in) and three framed
                       windows with cross muntins and snow on the sills. Snow drifts bank against
                       the back, left and front-right walls up to the window sills. A coursed
                       stone chimney stands outside the right gable; inside, a stone fireplace with
                       a mantel and logs, a fur-covered bunk, a table with a stool, and a log
                       stack; outside, a snow-capped woodpile and a chopping block with an axe.
                       Pieces: base, roof (45-degree gable, plank eaves and gables, purlin ends,
                       snow blanket with rolled edges and lumps, notched round the chimney).
  arctic_watchtower    Ice and Stone Watchtower (#201): a coursed stone lower stage (battered
                       footing, quoins, stone door jambs and lintel with blunt icicles, arrow
                       slits, door leaf swung in; firewood and a barrel inside). Pieces: base;
                       stage (plank deck on the stone walls' locating lip, four round log posts
                       with lashings, X braces and ring beams, an inside pole ladder up to the
                       platform hatch); platform (38 mm square plank deck on the post pins with
                       a pole rail, a hatch with its lid laid open, a stone hearth slab carrying
                       an iron fire basket, spare logs and snow along the back).
  arctic_shaman_lodge  Shaman's Lodge (#202): a round sod-and-stone wall (stone footing, cut turf
                       courses on resin) with a framed door and a tied-back hide door flap; two
                       carved poles (original designs: one with stacked lozenges, a face disc and
                       a crescent; one with a spiral rib, rising wing boards and a rayed sun disc)
                       joined by a lashed cross bar hung with bone and feather charms. Inside, a
                       hearth ring, furs, a frame drum and beater, lamps and a pot, a painted hide
                       on a hoop, a spirit staff, herb bundles on pegs and a medicine chest. Pieces: base,
                       dome (hide dome with stitched seams, two binding ropes, a hem band, a smoke
                       hole with a collar and frame-pole ends, and a snow blanket on the crown
                       and windward back).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def log_cabin():
    return rustmodel.pieces("arctic_log_cabin")


def watchtower():
    return rustmodel.pieces("arctic_watchtower")


def shaman_lodge():
    return rustmodel.pieces("arctic_shaman_lodge")


ARCTIC_LODGES = {
    "arctic_log_cabin": ("Log Cabin", (2, 2), log_cabin),
    "arctic_watchtower": ("Ice and Stone Watchtower", (2, 2), watchtower),
    "arctic_shaman_lodge": ("Shaman's Lodge", (2, 2), shaman_lodge),
}

log_cabin.open_view = (("roof",),)
watchtower.open_view = (("platform",), ("platform", "stage"))
shaman_lodge.open_view = (("dome",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_lodges.py",
#  "items": [
#   {"id": "village:arctic_log_cabin", "name": "Log Cabin", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "log_cabin",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_shaman_lodge", "name": "Shaman's Lodge", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "shaman_lodge",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_watchtower", "name": "Ice and Stone Watchtower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "watchtower",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
