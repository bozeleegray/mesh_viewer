"""Roster of every miniature and the build entry point.

Usage:
    python catalog.py [--quality draft|print] [--fdm] [--views] [--no-validate] [--jobs N] [keys...]

ROSTER entries: (category, display name, base size, builder[, opts]) where opts is an optional dict
with "texture" (base texture) and "footprint_allow" (mm of allowed footprint overhang).
"""
import argparse
import io
import multiprocessing as mp
import os

import sys
import time

import cloud  # noqa: E402
if __name__ == "__main__":
    cloud.no_builds()  # before the packages below are asked for

import numpy as np

import creatures as C
from detailkit import config
from detailkit.engrave import add_arguments, engrave
from humanoid import humanoid
import quality
import sdf
import tagging
from minilib import BASES, on_base, save_stl, stats

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "stl")
OUT_DRAFT = os.path.join(HERE, "..", "stl_draft")
PREV = os.path.join(HERE, "..", "previews")


def H(race, **cfg):
    return lambda: humanoid(race, **cfg)


# key: (category, display name, base size, builder[, opts])

# Shared costume for the owner's PC (issues #18 and #19): scale-mail torso, plate pauldrons with bolt
# etching, gauntlets and greaves, storm tabard, cloak, digitigrade-hinted clawed boots, curled tail.
TABAXI_CLERIC = dict(outfit="armor", armor_tex="scale", pauldron_bolt=True, tabard="storm", cloak=True,
                     hair=None, toe_claws=True, weight=1, symbol_chest=True, symbol_z=20.2)


def tabaxi_storm_cleric(variant="hammer"):
    cfg = dict(TABAXI_CLERIC)
    if variant == "hammer":
        cfg.update(rhand="warhammer", rpose=(48, 22, 98, 10, 0), rdir=(0.1, -0.18, 1.0), lhand="storm_shield",
                   lpose="fwd_low", cloak_wind=2.6, stride=1.6, head_turn=-8)
    else:
        cfg.update(rhand="lightning", rpose="up", lhand="holy_symbol", lpose=(38, 6, 72, 22, 0), mouth_open=True, fur_amp=1.4,
                   updraft=0.6, cloak_wind=0.8, head_tilt=-14, head_turn=-6, bolt_height=9.0)
    return humanoid("tabaxi", **cfg)

# ID tags (tagging.py) for catalog keys that have no detailed module to borrow TAGS from; fields as in
# src/detailed/*.py; plain literals (read with ast.literal_eval). Source: TABAXI_CLERIC, tabaxi_storm_cleric(), README.md.
CATALOG_TAGS = {
    "tabaxi_storm_cleric_hammer": {
        "category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "cleric",
        "weapons": ["warhammer"], "gear": ["shield", "tabard", "holy symbol"], "armor": "mixed",
        "features": ["cloak", "tail", "fur", "claws", "pointed ears"], "pose": "striding"},
    "tabaxi_storm_cleric_lightning": {
        "category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "cleric",
        "weapons": [], "gear": ["holy symbol", "tabard"], "armor": "mixed",
        "features": ["cloak", "tail", "fur", "claws", "pointed ears", "open mouth", "lightning"], "pose": "casting"},
    "killer_whale": {
        "category": "monster", "race": "killer whale", "creature_type": "beast", "role": "predator",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["black back", "white flanks", "dorsal fin", "flukes", "pectoral fins"], "pose": "surfacing"},
    "lamplighter": {
        "category": "npc", "race": "human", "creature_type": "humanoid", "role": "lamplighter",
        "weapons": ["torch"], "gear": ["lantern", "pouch"], "armor": "none",
        "features": ["beard", "flat cap", "tunic", "belt pouches"], "pose": "raising torch"},
}

# Non-humanoid baseline creatures scaled uniformly to fit inside their base (per-creature detail passes
# in issues #62-#75 will re-proportion them).
FIT_TO_BASE = {"wolf", "dire_wolf", "giant_rat", "boar", "giant_bat", "giant_spider", "young_dragon", "owlbear",
               "ooze"}

ROSTER = {
    # ---------------------------------------------------------------- heroes
    "tabaxi_storm_cleric_hammer": ("heroes", "Tabaxi Storm Cleric (hammer & shield)", "M",
        lambda: tabaxi_storm_cleric("hammer")),
    "tabaxi_storm_cleric_lightning": ("heroes", "Tabaxi Storm Cleric (calling lightning)", "M",
        lambda: tabaxi_storm_cleric("lightning")),
    "human_fighter": ("heroes", "Human Fighter", "M",
        H("human", outfit="armor", hat="helm", rhand="sword", rpose="fwd", lhand="shield", lpose="fwd_low",
          cloak=True)),
    "elf_wizard": ("heroes", "Elf Wizard", "M",
        H("elf", outfit="robe", hat="wizard", hair="long", rhand="staff", rpose="staff", lhand="orb",
          lpose="chest")),
    "dwarf_cleric": ("heroes", "Dwarf Cleric", "M",
        H("dwarf", outfit="armor", hat="helm", helm_horns=True, rhand="mace", rpose="fwd", lhand="heater",
          lpose="fwd_low", symbol_chest=True)),
    "dwarf_fighter": ("heroes", "Dwarf Fighter", "M",
        H("dwarf", outfit="armor", hat="helm", helm_crest=True, rhand="axe", rpose="out", rdir=(-0.05, 0.05, 1), lhand="shield",
          lpose="fwd_low", beard="long")),
    "halfling_rogue": ("heroes", "Halfling Rogue", "M",
        H("halfling", outfit="leather", hat="hood", cloak=True, rhand="dagger", rpose="fwd", lhand="dagger",
          lpose="fwd_low", pouches=True)),
    "half_orc_barbarian": ("heroes", "Half-Orc Barbarian", "M",
        H("half-orc", outfit="loincloth", hair="mohawk", rhand="greataxe", rpose="out", rdir=(-0.12, 0.12, 1),
          lpose="hip", arm_bulk=1.25, boots=True)),
    "tiefling_warlock": ("heroes", "Tiefling Warlock", "M",
        H("tiefling", outfit="leather", horns=True, hair="long", rhand="orb", rpose="out", lhand="book",
          lpose="chest", cloak=True)),
    "dragonborn_paladin": ("heroes", "Dragonborn Paladin", "M",
        H("dragonborn", outfit="armor", rhand="longsword", rpose="chest", rdir=(0, -0.1, 1), lhand="heater",
          lpose="fwd_low", cloak=True)),
    "gnome_bard": ("heroes", "Gnome Bard", "M",
        H("gnome", outfit="tunic", hat="cap", hair="short", beard="short", rhand="lute", rpose="chest",
          lpose="chest", cloak=True)),
    "elf_ranger": ("heroes", "Wood Elf Ranger", "M",
        H("elf", outfit="leather", hat="hood", cloak=True, lhand="bow", lpose="fwd_low", rpose="down",
          quiver=True)),
    "human_monk": ("heroes", "Human Monk", "M",
        C.figure("human_monk")),
    "half_elf_sorcerer": ("heroes", "Half-Elf Sorcerer", "M",
        H("half-elf", outfit="robe", hair="long", rhand="lightning", rpose=(25, 35, 100, -15, 0), lhand="wand", lpose="fwd_low",
          bust=True)),
    "human_druid": ("heroes", "Human Druid", "M",
        H("human", outfit="robe", hair="braids", rhand="druid_staff", rpose="staff", lpose="chest", necklace=True,
          bust=True)),
    "tabaxi_rogue": ("heroes", "Tabaxi Rogue", "M",
        H("tabaxi", outfit="leather", hat="bandana", rhand="scimitar", rpose="fwd", lhand="dagger",
          lpose="fwd_low", hair=None)),
    # ---------------------------------------------------------------- NPCs
    "innkeeper": ("npcs", "Innkeeper", "M",
        H("human", outfit="tunic", belly=True, apron=True, hair="bald", beard="short", rhand="tankard",
          rpose="chest", lpose="hip")),
    "barmaid": ("npcs", "Tavern Server", "M",
        H("human", outfit="dress", apron=True, hair="bun", bust=True, rhand="tray", rpose="chest", lpose="down")),
    "blacksmith": ("npcs", "Blacksmith", "M",
        H("dwarf", outfit="tunic", apron=True, hair="bald", rhand="smith_hammer", rpose="out", lpose="hip",
          arm_bulk=1.2)),
    "village_elder": ("npcs", "Village Elder", "M",
        H("human", outfit="robe", hair="bald", beard="long", rhand="crook", rpose="staff", lpose="chest",
          hunch=0.6)),
    "merchant": ("npcs", "Merchant", "M",
        H("halfling", outfit="tunic", hat="cap", belly=True, rhand="purse", rpose="chest", lpose="hip",
          backpack=True)),
    "farmer": ("npcs", "Farmer", "M",
        H("human", outfit="tunic", hat="straw", rhand="pitchfork", rpose="staff", lpose="down")),
    "town_guard_spear": ("npcs", "Town Guard (spear)", "M",
        H("human", outfit="armor", hat="helm", tabard=True, rhand="spear", rpose="staff", lhand="shield",
          lpose="fwd_low")),
    "town_guard_halberd": ("npcs", "Town Guard (halberd)", "M",
        H("human", outfit="armor", hat="helm_full", tabard=True, rhand="halberd", rpose="staff", lpose="down")),
    "guard_captain": ("npcs", "Guard Captain", "M",
        H("human", outfit="armor", hat="helm", helm_crest=True, cloak=True, rhand="longsword", rpose="fwd",
          lpose="hip", beard="short")),
    "priestess": ("npcs", "Village Priestess", "M",
        H("human", outfit="robe", hat="kerchief", bust=True, rhand="book", rpose="chest", lpose="chest",
          symbol_chest=True)),
    "hooded_stranger": ("npcs", "Hooded Stranger", "M",
        H("human", outfit="leather", hat="cowl", cloak=True, rhand="staff", rpose="staff", lpose="down")),
    "wizard_mentor": ("npcs", "Old Wizard", "M",
        H("human", outfit="robe", hat="wizard", beard="long", rhand="staff", rpose="staff", lhand="book",
          lpose="chest", hunch=0.4)),
    "mayor": ("npcs", "Mayor", "M",
        H("human", outfit="tunic", hat="cap", belly=True, cloak=True, necklace=True, rhand="purse", rpose="chest",
          lpose="hip", beard="short")),
    "child": ("npcs", "Village Child", "S",
        H("child", outfit="tunic", hair="wild", rpose="out", lpose="down")),
    "herbalist": ("npcs", "Herbalist", "M",
        H("gnome", outfit="dress", hat="kerchief", rhand="basket", rpose="down", lpose="chest", hair="bun")),
    "lamplighter": ("npcs", "Lamplighter", "M",
        H("human", outfit="tunic", hat="cap", beard="short", rhand="torch", rpose="up", lhand="lantern",
          lpose="hip", pouches=True)),
    "hunter": ("npcs", "Hunter", "M",
        H("human", outfit="leather", hat="hood", lhand="bow", lpose="fwd_low", quiver=True, beard="short")),
    "beggar": ("npcs", "Beggar", "M",
        H("human", outfit="rags", hat="hood", rhand="crook", rpose="staff", lpose="fwd_low", hunch=0.9,
          boots=False)),
    # ---------------------------------------------------------------- monsters
    "goblin_scimitar": ("monsters", "Goblin (scimitar)", "S",
        H("goblin", outfit="leather", hair=None, rhand="scimitar", rpose="fwd", lhand="shield", lpose="fwd_low")),
    "goblin_archer": ("monsters", "Goblin Archer", "S",
        H("goblin", outfit="rags", hair=None, hat="kerchief", lhand="bow", lpose="fwd_low", quiver=True)),
    "goblin_boss": ("monsters", "Goblin Boss", "S",
        H("goblin", outfit="armor", hat="helm", helm_horns=True, rhand="scimitar", rpose="out", lhand="shield",
          lpose="fwd_low", w_mul=1.1, h_mul=1.1, cloak=True)),
    "kobold_spear": ("monsters", "Kobold (spear)", "S",
        H("kobold", outfit="rags", rhand="spear", rpose="staff", lpose="fwd_low")),
    "kobold_dagger": ("monsters", "Kobold (dagger)", "S",
        H("kobold", outfit="loincloth", rhand="dagger", rpose="fwd", lhand="dagger", lpose="fwd_low", boots=False)),
    "bandit_dagger": ("monsters", "Bandit (daggers)", "M",
        H("human", outfit="leather", hat="hood", mask=True, rhand="dagger", rpose="fwd", lhand="dagger",
          lpose="fwd_low")),
    "bandit_crossbow": ("monsters", "Bandit (crossbow)", "M",
        H("human", outfit="leather", hat="bandana", mask=True, rhand="crossbow", rpose="both_l", lpose="both_l")),
    "bandit_captain": ("monsters", "Bandit Captain", "M",
        H("human", outfit="leather", hat="cap", cloak=True, beard="short", rhand="scimitar", rpose="out",
          lhand="dagger", lpose="fwd_low", pouches=True)),
    "cultist": ("monsters", "Cultist", "M",
        H("human", outfit="robe", hat="cowl", rhand="sickle", rpose="fwd", lhand="book", lpose="chest")),
    "orc_warrior": ("monsters", "Orc Warrior", "M",
        H("orc", outfit="leather", hair="mohawk", rhand="greataxe", rpose="fwd", rdir=(0.0, 0.3, 1), lpose="fwd_low",
          arm_bulk=1.2)),
    "bugbear": ("monsters", "Bugbear", "M",
        H("bugbear", outfit="leather", hair=None, rhand="mace", rpose=(5, 25, 105, -10, 0), rdir=(0.0, 0.6, 1), lhand="shield", lpose=(-5, -14, 60, 13, 0),
          arm_bulk=1.3)),
    "zombie": ("monsters", "Zombie", "M", C.figure("zombie")),
    "skeleton_warrior": ("monsters", "Skeleton Warrior", "M", C.figure("skeleton_warrior")),
    "skeleton_archer": ("monsters", "Skeleton Archer", "M", C.figure("skeleton_archer")),
    "ghost": ("monsters", "Ghost", "M", C.figure("ghost")),
    "giant_rat": ("monsters", "Giant Rat", "S", C.figure("giant_rat")),
    "wolf": ("monsters", "Wolf", "M", C.figure("wolf")),
    "dire_wolf": ("monsters", "Dire Wolf", "L", C.dire_wolf),
    "boar": ("monsters", "Boar", "M", C.figure("boar")),
    "giant_bat": ("monsters", "Giant Bat", "M", C.figure("giant_bat")),
    "giant_spider": ("monsters", "Giant Spider", "L", C.figure("giant_spider")),
    "ooze": ("monsters", "Green Ooze", "M", C.figure("ooze")),
    "owlbear": ("monsters", "Owlbear", "L", C.figure("owlbear")),
    "young_dragon": ("monsters", "Young Green Dragon", "L", C.figure("young_dragon")),
    "ogre": ("monsters", "Ogre", "L", C.figure("ogre")),
    "killer_whale": ("monsters", "Killer Whale", "L", C.figure("killer_whale")),
}


DEFAULT_TEXTURE = {"heroes": "flagstone", "npcs": "cobble", "monsters": "rocky"}


def build_one(key, mode, fdm, views, do_validate=True, extra_stats=(), hp=True):
    quality.set_quality(mode, fdm)
    config.set_mode(mode, fdm)  # stroke width of the engraving
    t0 = time.time()
    from render import four_view, render_manifold
    from validate import validate
    entry = ROSTER[key]
    cat, name, size, fn = entry[:4]
    opts = entry[4] if len(entry) > 4 else {}
    quality.Q["size"] = size
    m = sdf.clean(fn())  # fill enclosed voids, drop unprintable specks
    if key in FIT_TO_BASE:  # baseline creature geometry is longer than its base; scale it to fit
        v = np.asarray(m.to_mesh().vert_properties)[:, :3]
        r = float(np.hypot(v[:, 0], v[:, 1]).max())
        lim = BASES[size] / 2 - 0.4
        if r > lim:
            m = m.scale((lim / r,) * 3)
    m = on_base(m, size, texture=opts.get("texture", DEFAULT_TEXTURE[cat]), name=name)
    m = engrave(m, key, name, BASES[size], extra_stats, hp)
    # Fill voids (robe/skirt cavities closed off by the base) and collapse sub-micron sliver edges, which
    # otherwise merge into non-manifold edges when an STL reader welds vertices.
    m0 = sdf.clean(m)
    for tol in (0.001, 0.0015, 0.002, 0.003, 0.005):
        m = sdf.clean(m0.simplify(tol))  # re-clean: simplification can leave zero-volume slivers
        if not quality.pinched(m):
            break
    print_mode = mode == "print"
    if print_mode:
        lo, hi = quality.tri_range(size)
        m = sdf.clean(quality.fit_tris(m, hi, lo))
    if quality.pinched(m):  # fit_tris / simplify can leave float32-coincident vertex pairs
        m = quality.depinch(m)
    if print_mode:
        path = os.path.join(OUT, cat, f"{key}{'_fdm' if fdm else ''}.stl")
    else:
        path = os.path.join(OUT_DRAFT, cat, f"{key}.stl")
    save_stl(m, path)
    st = stats(m)
    tagging.write_tags(path, "catalog", key, mode, fdm, triangles=st["tris"],
                       extra={"base_texture": opts.get("texture", DEFAULT_TEXTURE[cat])})  # <stem>.tags.json
    val = None
    if do_validate:
        val = validate(m, BASES[size] + 2 * opts.get("footprint_allow", 0.0), min_wall=quality.min_feature(),
                       tri_range=quality.tri_range(size) if print_mode else None)
    buf = io.BytesIO()
    render_manifold(m, size=360).save(buf, format="PNG")
    if views:
        vdir = os.path.join(PREV, "views" if print_mode else "views_draft")
        os.makedirs(vdir, exist_ok=True)
        four_view(m, size=1000, title=name).save(os.path.join(vdir, f"{key}.png"))
    return dict(key=key, cat=cat, name=name, size=size, tris=st["tris"], seconds=time.time() - t0,
                validation=val, preview=buf.getvalue())


def _work(a):
    return build_one(*a)


def main(argv=None):
    ap = argparse.ArgumentParser()
    ap.add_argument("--quality", choices=("draft", "print"), default="print")
    ap.add_argument("--fdm", action="store_true")
    ap.add_argument("--views", action="store_true")
    ap.add_argument("--no-validate", action="store_true")
    ap.add_argument("--jobs", type=int, default=1)
    ap.add_argument("keys", nargs="*")
    add_arguments(ap)
    args = ap.parse_args(argv)
    quality.set_quality(args.quality, args.fdm)
    keys = args.keys or list(ROSTER)
    bad = [k for k in keys if k not in ROSTER]
    if bad:
        sys.exit(f"unknown keys: {bad}")
    if args.stat and len(keys) != 1:
        ap.error("--stat needs exactly one figure")
    jobs = [(k, args.quality, args.fdm, args.views, not args.no_validate, args.stat, not args.no_hp) for k in keys]
    if args.jobs > 1:
        pool = mp.Pool(args.jobs)
        it = pool.imap_unordered(_work, jobs)
    else:
        it = map(_work, jobs)
    results, fails = {}, 0
    for r in it:
        results[r["key"]] = r
        v = r["validation"]
        status = "n/a" if v is None else ("OK" if v["ok"] else "FAIL " + "; ".join(v["failures"]))
        if v is not None and not v["ok"]:
            fails += 1
        print(f"{r['key']:30s} {r['cat']:9s} base {r['size']}  tris {r['tris']:7d}  {r['seconds']:6.1f}s  {status}",
              flush=True)
    if args.jobs > 1:
        pool.close()
    from PIL import Image
    from render import contact_sheet
    os.makedirs(PREV, exist_ok=True)
    for cat in dict.fromkeys(r["cat"] for r in results.values()):
        full = [k for k, e in ROSTER.items() if e[0] == cat]
        done = [k for k in full if k in results]  # roster order
        items = [(results[k]["name"], Image.open(io.BytesIO(results[k]["preview"]))) for k in done]
        complete = len(done) == len(full)
        sfx = "" if args.quality == "print" else "_draft"
        fname = f"{cat}{sfx}.png" if complete else f"partial_{cat}.png"
        contact_sheet(items, cols=5, cell=300, title=cat.capitalize()).save(os.path.join(PREV, fname))
    if fails:
        print(f"{fails} validation failure(s)")
    sys.exit(1 if fails else 0)


if __name__ == "__main__":
    main()


# /// mesh_viewer
# {"path": "dnd-minis/src/catalog.py",
#  "items": [
#   {"id": "catalog:bandit_captain", "name": "Bandit Captain", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/bandit_captain.png", "description": "Baseline figure from catalog.py.", "hp": 65, "armor_class": 15, "challenge": 2.0, "stat_block": "Bandit Captain (SRD 5.1)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["beard", "boots", "coat", "hat", "moustache", "scar"],
#     "gear": ["baldric", "belt", "sash", "scabbard", "strongbox"],
#     "pose": ["swaggering"],
#     "race": ["human"],
#     "role": ["bandit captain"],
#     "weapons": ["dagger", "scimitar"]}},
#   {"id": "catalog:bandit_crossbow", "name": "Bandit (crossbow)", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/bandit_crossbow.png", "description": "Baseline figure from catalog.py.", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["bandana", "boots", "mask"],
#     "gear": ["belt", "bolt", "pouch", "quiver"],
#     "pose": ["aiming"],
#     "race": ["human"],
#     "role": ["bandit"],
#     "weapons": ["crossbow"]}},
#   {"id": "catalog:bandit_dagger", "name": "Bandit (daggers)", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/bandit_dagger.png", "description": "Baseline figure from catalog.py.", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["boots", "hood", "mask"],
#     "gear": ["bandolier", "belt", "belt pouches"],
#     "pose": ["crouching"],
#     "race": ["human"],
#     "role": ["bandit"],
#     "weapons": ["dagger", "throwing knife"]}},
#   {"id": "catalog:barmaid", "name": "Tavern Server", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/barmaid.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bun", "skirt"],
#     "gear": ["apron", "cheese", "dishcloth", "loaf", "plate", "tankard", "tray"],
#     "pose": ["walking"],
#     "race": ["human"],
#     "role": ["tavern server"]}},
#   {"id": "catalog:beggar", "name": "Beggar", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/beggar.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["barefoot", "bread", "hood", "hunched", "patches", "puddle", "rags", "straw", "stubble"],
#     "gear": ["bowl", "coins", "crook", "rope", "sack", "tin cup"],
#     "pose": ["shuffling"],
#     "race": ["human"],
#     "role": ["beggar"]}},
#   {"id": "catalog:blacksmith", "name": "Blacksmith", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/blacksmith.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "braids", "headband", "moustache", "muscular"],
#     "gear": ["anvil", "apron", "bucket", "horseshoes", "shirt", "sword blank", "tongs"],
#     "pose": ["hammer raised"],
#     "race": ["dwarf"],
#     "role": ["blacksmith"],
#     "weapons": ["hammer"]}},
#   {"id": "catalog:boar", "name": "Boar", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/boar.png", "description": "Baseline figure from catalog.py.", "hp": 11, "armor_class": 11, "challenge": 0.25, "stat_block": "Boar (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["fur", "hooves", "mane", "tail", "tusks"],
#     "pose": ["charging"],
#     "race": ["boar"],
#     "role": ["animal"]}},
#   {"id": "catalog:bugbear", "name": "Bugbear", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/bugbear.png", "description": "Baseline figure from catalog.py.", "hp": 27, "armor_class": 16, "challenge": 1.0, "stat_block": "Bugbear (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "swamp", "underdark"],
#     "features": ["claws", "fangs", "fur", "hunched", "loincloth", "muscular"],
#     "gear": ["belt", "plank shield"],
#     "origin": ["britannic"],
#     "pose": ["creeping"],
#     "race": ["bugbear"],
#     "role": ["warrior"],
#     "weapons": ["morningstar"]}},
#   {"id": "catalog:child", "name": "Village Child", "kind": "npc", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/child.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bandage", "barefoot", "cape", "freckles", "tunic"],
#     "gear": ["ball", "marble bag", "rope belt", "sack cape", "slingshot", "spinning top", "toy sword"],
#     "pose": ["waving"],
#     "race": ["human"],
#     "role": ["child"]}},
#   {"id": "catalog:cultist", "name": "Cultist", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/cultist.png", "description": "Baseline figure from catalog.py.", "hp": 9, "armor_class": 12, "challenge": 0.125, "stat_block": "Cultist (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["slashing"],
#     "environment": ["desert", "forest", "hills", "jungle", "ruins", "sewer", "temple", "urban"],
#     "features": ["hood", "robe"],
#     "gear": ["amulet", "book", "rope belt"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["cultist"],
#     "weapons": ["sickle"]}},
#   {"id": "catalog:dire_wolf", "name": "Dire Wolf", "kind": "monster", "size": "L", "base_mm": 50.0, "preview": "dnd-minis/previews/views/dire_wolf.png", "description": "Baseline figure from catalog.py.", "hp": 37, "armor_class": 14, "challenge": 1.0, "stat_block": "Dire Wolf (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "feywild", "forest", "grassland", "hills", "mountain"],
#     "features": ["claws", "fur", "scars", "snarl", "tail"],
#     "gear": ["boulder"],
#     "pose": ["lunging"],
#     "race": ["dire wolf"],
#     "role": ["animal"]}},
#   {"id": "catalog:dragonborn_paladin", "name": "Dragonborn Paladin", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/dragonborn_paladin.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "horns", "pauldrons", "scales", "tail"],
#     "gear": ["belt", "heater shield", "tabard"],
#     "pose": ["saluting"],
#     "race": ["dragonborn"],
#     "role": ["paladin"],
#     "weapons": ["longsword"]}},
#   {"id": "catalog:dwarf_cleric", "name": "Dwarf Cleric", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/dwarf_cleric.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "braids", "greaves", "helm", "horns", "moustache", "nasal"],
#     "gear": ["belt", "chain", "heater shield", "holy symbol", "prayer book", "tabard"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["cleric"],
#     "weapons": ["mace"]}},
#   {"id": "catalog:dwarf_fighter", "name": "Dwarf Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/dwarf_fighter.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "boots", "greaves", "helm", "moustache", "nasal"],
#     "gear": ["belt", "bracer", "round shield"],
#     "pose": ["broad stance"],
#     "race": ["dwarf"],
#     "role": ["fighter"],
#     "weapons": ["axe"]}},
#   {"id": "catalog:elf_ranger", "name": "Wood Elf Ranger", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/elf_ranger.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "brooch", "cloak", "hood", "pointed ears", "spaulders"],
#     "gear": ["arrows", "belt", "bracer", "quiver"],
#     "pose": ["low ready"],
#     "race": ["elf"],
#     "role": ["ranger"],
#     "weapons": ["knife", "longbow"]}},
#   {"id": "catalog:elf_wizard", "name": "Elf Wizard", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/elf_wizard.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["long hair", "magic effect", "mantle", "pointed ears", "robe", "wizard hat"],
#     "gear": ["crystal", "crystals", "leaves", "orb", "pouch", "sash", "spell book"],
#     "pose": ["standing"],
#     "race": ["elf"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}},
#   {"id": "catalog:farmer", "name": "Farmer", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/farmer.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["boots", "patches", "straw hat", "stubble"],
#     "gear": ["bucket", "neckerchief", "pitchfork", "straw", "suspenders"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["farmer"]}},
#   {"id": "catalog:ghost", "name": "Ghost", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/ghost.png", "description": "Baseline figure from catalog.py.", "hp": 45, "armor_class": 11, "challenge": 4.0, "stat_block": "Ghost (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["arctic", "desert", "ethereal-plane", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban", "water"],
#     "features": ["bones", "claws", "ethereal", "eyes glowing", "hood", "shroud"],
#     "immunity": ["cold", "necrotic", "poison"],
#     "pose": ["gliding"],
#     "race": ["ghost"],
#     "resistance": ["acid", "bludgeoning", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["spirit"]}},
#   {"id": "catalog:giant_bat", "name": "Giant Bat", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/giant_bat.png", "description": "Baseline figure from catalog.py.", "hp": 22, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Bat (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "underdark"],
#     "features": ["claws", "fangs", "fur", "open mouth", "tail", "wings"],
#     "gear": ["stalagmite"],
#     "pose": ["swooping"],
#     "race": ["giant bat"],
#     "role": ["animal"]}},
#   {"id": "catalog:giant_rat", "name": "Giant Rat", "kind": "monster", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/giant_rat.png", "description": "Baseline figure from catalog.py.", "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Giant Rat (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["claws", "fur", "snarl", "tail", "whiskers"],
#     "pose": ["crouching"],
#     "race": ["giant rat"],
#     "role": ["animal"]}},
#   {"id": "catalog:giant_spider", "name": "Giant Spider", "kind": "monster", "size": "L", "base_mm": 50.0, "preview": "dnd-minis/previews/views/giant_spider.png", "description": "Baseline figure from catalog.py.", "hp": 26, "armor_class": 14, "challenge": 1.0, "stat_block": "Giant Spider (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "feywild", "forest", "jungle", "ruins", "shadowfell", "swamp", "underdark", "urban"],
#     "features": ["fangs", "many legs"],
#     "pose": ["crouching"],
#     "race": ["giant spider"],
#     "role": ["animal"]}},
#   {"id": "catalog:gnome_bard", "name": "Gnome Bard", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/gnome_bard.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "cap", "cape", "moustache", "pointed ears"],
#     "gear": ["lute"],
#     "pose": ["playing music"],
#     "race": ["gnome"],
#     "role": ["bard"]}},
#   {"id": "catalog:goblin_archer", "name": "Goblin Archer", "kind": "monster", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/goblin_archer.png", "description": "Baseline figure from catalog.py.", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["cowl", "fangs", "pointed ears", "warts"],
#     "gear": ["arrows", "bracer", "quiver"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["aiming"],
#     "race": ["goblin"],
#     "role": ["archer"],
#     "weapons": ["bow"]}},
#   {"id": "catalog:goblin_boss", "name": "Goblin Boss", "kind": "monster", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/goblin_boss.png", "description": "Baseline figure from catalog.py.", "hp": 21, "armor_class": 17, "challenge": 1.0, "stat_block": "Goblin Boss (SRD 5.2)",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["cape", "fangs", "fur", "helm", "horns", "pointed ears", "scars"],
#     "gear": ["belt", "necklace", "pouch", "round shield"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["commanding stance"],
#     "race": ["goblin"],
#     "role": ["boss"],
#     "weapons": ["scimitar"]}},
#   {"id": "catalog:goblin_scimitar", "name": "Goblin (scimitar)", "kind": "monster", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/goblin_scimitar.png", "description": "Baseline figure from catalog.py.", "hp": 7, "armor_class": 15, "challenge": 0.25, "stat_block": "Goblin (SRD 5.1)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["fangs", "hunched", "pointed ears", "warts"],
#     "gear": ["belt", "pauldron", "pouch", "round shield", "sack"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["crouching"],
#     "race": ["goblin"],
#     "role": ["warrior"],
#     "weapons": ["scimitar"]}},
#   {"id": "catalog:guard_captain", "name": "Guard Captain", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/guard_captain.png", "description": "Baseline figure from catalog.py.", "hp": 75, "armor_class": 18, "challenge": 4.0, "stat_block": "Guard Captain (SRD 5.2)",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["beard", "boots", "cloak", "embroidery", "helm", "moustache", "scar"],
#     "gear": ["belt", "lantern", "sash", "spurs"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["guard captain"],
#     "weapons": ["dagger", "longsword"]}},
#   {"id": "catalog:half_elf_sorcerer", "name": "Half-Elf Sorcerer", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/half_elf_sorcerer.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["coat", "lightning", "long hair", "magic effect", "pointed ears", "robe"],
#     "gear": ["arcane ring", "sash"],
#     "pose": ["casting"],
#     "race": ["half-elf"],
#     "role": ["sorcerer"],
#     "weapons": ["wand"]}},
#   {"id": "catalog:half_orc_barbarian", "name": "Half-Orc Barbarian", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/half_orc_barbarian.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "loincloth", "mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "forearm wraps"],
#     "pose": ["mid-swing"],
#     "race": ["half-orc"],
#     "role": ["barbarian"],
#     "weapons": ["greataxe"]}},
#   {"id": "catalog:halfling_rogue", "name": "Halfling Rogue", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/halfling_rogue.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "cape", "cloak", "hood", "pointed ears", "short hair"],
#     "gear": ["bandolier", "belt pouches"],
#     "pose": ["crouching"],
#     "race": ["halfling"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "throwing knife"]}},
#   {"id": "catalog:herbalist", "name": "Herbalist", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/herbalist.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["braid", "dress", "embroidery", "flower", "kerchief"],
#     "gear": ["apron", "basket", "herb bundle", "mortar and pestle", "sickle", "spectacles", "trowel", "vials"],
#     "pose": ["standing"],
#     "race": ["gnome"],
#     "role": ["herbalist"]}},
#   {"id": "catalog:hooded_stranger", "name": "Hooded Stranger", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/hooded_stranger.png", "description": "Baseline figure from catalog.py.", "hp_note": "No SRD stat block",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["urban"],
#     "features": ["boots", "cloak", "hood", "scar", "stubble", "tunic"],
#     "gear": ["brooch", "gloves", "pouch", "waterskin"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["stranger"],
#     "weapons": ["dagger", "staff", "sword"]}},
#   {"id": "catalog:human_druid", "name": "Human Druid", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/human_druid.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "beard", "braids", "robe"],
#     "gear": ["crystal", "herb bundle", "pouch", "raven", "rope", "seedling"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["druid"],
#     "weapons": ["staff"]}},
#   {"id": "catalog:human_fighter", "name": "Human Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/human_fighter.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cloak", "helm", "mail coif", "pauldrons"],
#     "gear": ["arrows", "pouch", "round shield"],
#     "pose": ["guard stance"],
#     "race": ["human"],
#     "role": ["fighter"],
#     "weapons": ["arming sword"]}},
#   {"id": "catalog:human_monk", "name": "Human Monk", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/human_monk.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bald", "barefoot", "gi"],
#     "gear": ["bandage wraps", "sash"],
#     "pose": ["horse stance"],
#     "race": ["human"],
#     "role": ["monk"]}},
#   {"id": "catalog:hunter", "name": "Hunter", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/hunter.png", "description": "Baseline figure from catalog.py.", "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "boots", "feather", "fringe", "fur", "hood", "scar"],
#     "gear": ["arrows", "bracer", "fox tail", "hunting horn", "pouch", "quiver", "rabbits"],
#     "pose": ["stalking"],
#     "race": ["human"],
#     "role": ["hunter"],
#     "weapons": ["knife", "shortbow"]}},
#   {"id": "catalog:innkeeper", "name": "Innkeeper", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/innkeeper.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bald", "beard", "boots", "moustache", "plump"],
#     "gear": ["apron", "cork", "keg", "keys", "tankard", "towel", "wooden spoon"],
#     "pose": ["toasting"],
#     "race": ["human"],
#     "role": ["innkeeper"]}},
#   {"id": "catalog:killer_whale", "name": "Killer Whale", "kind": "monster", "size": "L", "base_mm": 50.0, "preview": "dnd-minis/previews/views/killer_whale.png", "description": "Baseline figure from catalog.py.", "hp": 90, "armor_class": 12, "challenge": 3.0, "stat_block": "Killer Whale (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "ocean"],
#     "features": ["black back", "dorsal fin", "flukes", "pectoral fins", "white flanks"],
#     "pose": ["surfacing"],
#     "race": ["killer whale"],
#     "role": ["predator"]}},
#   {"id": "catalog:kobold_dagger", "name": "Kobold (dagger)", "kind": "monster", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/kobold_dagger.png", "description": "Baseline figure from catalog.py.", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Kobold (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail"],
#     "gear": ["rope belt", "sheath"],
#     "origin": ["germanic"],
#     "pose": ["lunging"],
#     "race": ["kobold"],
#     "role": ["warrior"],
#     "weapons": ["dagger"]}},
#   {"id": "catalog:kobold_spear", "name": "Kobold (spear)", "kind": "monster", "size": "S", "base_mm": 25.0, "preview": "dnd-minis/previews/views/kobold_spear.png", "description": "Baseline figure from catalog.py.", "hp": 5, "armor_class": 12, "challenge": 0.125, "stat_block": "Kobold (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail"],
#     "gear": ["bone fetish", "necklace", "rope belt"],
#     "origin": ["germanic"],
#     "pose": ["guard stance"],
#     "race": ["kobold"],
#     "role": ["warrior"],
#     "weapons": ["spear"]}},
#   {"id": "catalog:lamplighter", "name": "Lamplighter", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/lamplighter.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["beard", "belt pouches", "flat cap", "tunic"],
#     "gear": ["lantern", "pouch"],
#     "pose": ["raising torch"],
#     "race": ["human"],
#     "role": ["lamplighter"],
#     "weapons": ["torch"]}},
#   {"id": "catalog:mayor", "name": "Mayor", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/mayor.png", "description": "Baseline figure from catalog.py.", "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["cap", "coat", "fur", "garters", "moustache", "plump", "short hair", "wrinkles"],
#     "gear": ["belt", "chain of office", "inkwell", "purse", "quill", "scroll"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["mayor"]}},
#   {"id": "catalog:merchant", "name": "Merchant", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/merchant.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cap", "curly hair", "plump", "pointed ears", "shoes", "stockings"],
#     "gear": ["backpack", "bedroll", "coins", "cooking pot", "crate", "frying pan", "lantern", "ledger", "map", "purse"],
#     "pose": ["holding purse"],
#     "race": ["halfling"],
#     "role": ["merchant"]}},
#   {"id": "catalog:ogre", "name": "Ogre", "kind": "monster", "size": "L", "base_mm": 50.0, "preview": "dnd-minis/previews/views/ogre.png", "description": "Baseline figure from catalog.py.", "hp": 59, "armor_class": 11, "challenge": 2.0, "stat_block": "Ogre (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark"],
#     "features": ["hide flaps", "muscular", "scars", "tusks"],
#     "gear": ["belt", "bones", "skulls"],
#     "pose": ["lumbering"],
#     "race": ["ogre"],
#     "role": ["brute"],
#     "weapons": ["greatclub"]}},
#   {"id": "catalog:ooze", "name": "Green Ooze", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/ooze.png", "description": "Baseline figure from catalog.py.", "hp_note": "No SRD stat block",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "environment": ["ruins"],
#     "features": ["bubbles", "drips", "pseudopods"],
#     "gear": ["femur", "ribs", "skull"],
#     "pose": ["blob"],
#     "race": ["green ooze"],
#     "role": ["monster"],
#     "weapons": ["sword"]}},
#   {"id": "catalog:orc_warrior", "name": "Orc Warrior", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/orc_warrior.png", "description": "Baseline figure from catalog.py.", "hp": 15, "armor_class": 13, "challenge": 0.5, "stat_block": "Orc (SRD 5.1)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "forest", "grassland", "hills", "mountain", "swamp", "underdark"],
#     "features": ["boots", "loincloth", "mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "pauldron", "skulls"],
#     "origin": ["britannic"],
#     "pose": ["wide stance"],
#     "race": ["orc"],
#     "role": ["warrior"],
#     "weapons": ["greataxe"]}},
#   {"id": "catalog:owlbear", "name": "Owlbear", "kind": "monster", "size": "L", "base_mm": 50.0, "preview": "dnd-minis/previews/views/owlbear.png", "description": "Baseline figure from catalog.py.", "hp": 59, "armor_class": 13, "challenge": 3.0, "stat_block": "Owlbear (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "hills", "jungle", "mountain"],
#     "features": ["beak", "claws", "feathers", "fur", "open mouth"],
#     "pose": ["rearing"],
#     "race": ["owlbear"],
#     "role": ["monster"]}},
#   {"id": "catalog:priestess", "name": "Village Priestess", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/priestess.png", "description": "Baseline figure from catalog.py.", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["robe", "stole", "veil", "wimple"],
#     "gear": ["candlestick", "cord girdle", "holy book", "holy symbol", "offering bowl"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["priest"]}},
#   {"id": "catalog:skeleton_archer", "name": "Skeleton Archer", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/skeleton_archer.png", "description": "Baseline figure from catalog.py.", "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Skeleton (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "hood", "rags"],
#     "gear": ["arrows", "quiver", "rope belt"],
#     "immunity": ["poison"],
#     "pose": ["aiming"],
#     "race": ["skeleton"],
#     "role": ["archer"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["bow"]}},
#   {"id": "catalog:skeleton_warrior", "name": "Skeleton Warrior", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/skeleton_warrior.png", "description": "Baseline figure from catalog.py.", "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Skeleton (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "loincloth"],
#     "gear": ["round shield"],
#     "immunity": ["poison"],
#     "pose": ["guard stance"],
#     "race": ["skeleton"],
#     "role": ["warrior"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["arming sword"]}},
#   {"id": "catalog:tabaxi_rogue", "name": "Tabaxi Rogue", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/tabaxi_rogue.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bandana", "claws", "digitigrade", "fur", "stripes", "tail", "whiskers"],
#     "gear": ["belt", "earring", "pouch", "scabbard"],
#     "pose": ["lunging"],
#     "race": ["tabaxi"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "scimitar"]}},
#   {"id": "catalog:tabaxi_storm_cleric_hammer", "name": "Tabaxi Storm Cleric (hammer & shield)", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/tabaxi_storm_cleric_hammer.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "fur", "pointed ears", "tail"],
#     "gear": ["holy symbol", "shield", "tabard"],
#     "pose": ["striding"],
#     "race": ["tabaxi"],
#     "role": ["cleric"],
#     "weapons": ["warhammer"]}},
#   {"id": "catalog:tabaxi_storm_cleric_lightning", "name": "Tabaxi Storm Cleric (calling lightning)", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/tabaxi_storm_cleric_lightning.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["claws", "cloak", "fur", "lightning", "open mouth", "pointed ears", "tail"],
#     "gear": ["holy symbol", "tabard"],
#     "pose": ["casting"],
#     "race": ["tabaxi"],
#     "role": ["cleric"]}},
#   {"id": "catalog:tiefling_warlock", "name": "Tiefling Warlock", "kind": "hero", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/tiefling_warlock.png", "description": "Baseline figure from catalog.py.", "hp_note": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cape", "coat", "horns", "long hair", "magic effect", "pointed ears", "tail"],
#     "gear": ["orb", "pact tome"],
#     "pose": ["standing"],
#     "race": ["tiefling"],
#     "role": ["warlock"]}},
#   {"id": "catalog:town_guard_halberd", "name": "Town Guard (halberd)", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/town_guard_halberd.png", "description": "Baseline figure from catalog.py.", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["boots", "helm", "raised visor", "stubble", "tassel"],
#     "gear": ["belt", "keys", "livery badge", "pouch"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["halberd", "sword"]}},
#   {"id": "catalog:town_guard_spear", "name": "Town Guard (spear)", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/town_guard_spear.png", "description": "Baseline figure from catalog.py.", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["boots", "ears", "helm", "moustache", "stubble"],
#     "gear": ["belt", "pouch", "round shield", "tabard", "tankard"],
#     "pose": ["at attention"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["knife", "spear"]}},
#   {"id": "catalog:village_elder", "name": "Village Elder", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/village_elder.png", "description": "Baseline figure from catalog.py.", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bald", "beard", "hunched", "moustache", "robe"],
#     "gear": ["charm", "crook", "rope belt"],
#     "pose": ["stooped"],
#     "race": ["human"],
#     "role": ["elder"]}},
#   {"id": "catalog:wizard_mentor", "name": "Old Wizard", "kind": "npc", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/wizard_mentor.png", "description": "Baseline figure from catalog.py.", "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "hood", "long hair", "mantle", "moustache", "robe", "wizard hat"],
#     "gear": ["book", "candle", "crystal", "potion", "pouch", "scroll", "scroll case"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}},
#   {"id": "catalog:wolf", "name": "Wolf", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/wolf.png", "description": "Baseline figure from catalog.py.", "hp": 11, "armor_class": 13, "challenge": 0.25, "stat_block": "Wolf (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "forest", "grassland", "hills"],
#     "features": ["claws", "fur", "snarl", "tail"],
#     "pose": ["stalking"],
#     "race": ["wolf"],
#     "role": ["animal"]}},
#   {"id": "catalog:young_dragon", "name": "Young Green Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "preview": "dnd-minis/previews/views/young_dragon.png", "description": "Baseline figure from catalog.py.", "hp": 136, "armor_class": 18, "challenge": 8.0, "stat_block": "Young Green Dragon (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["forest"],
#     "features": ["claws", "horns", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["poison"],
#     "origin": ["germanic", "norse"],
#     "pose": ["rearing"],
#     "race": ["young green dragon"],
#     "role": ["dragon"]}},
#   {"id": "catalog:zombie", "name": "Zombie", "kind": "monster", "size": "M", "base_mm": 25.0, "preview": "dnd-minis/previews/views/zombie.png", "description": "Baseline figure from catalog.py.", "hp": 22, "armor_class": 8, "challenge": 0.25, "stat_block": "Zombie (SRD 5.1)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle", "urban"],
#     "features": ["barefoot", "claws", "hunched", "rags", "rot"],
#     "immunity": ["poison"],
#     "pose": ["shambling"],
#     "race": ["zombie"],
#     "role": ["monster"]}}
#  ]}
# ///
