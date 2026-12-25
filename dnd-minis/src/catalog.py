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

import numpy as np
import sys
import time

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
        H("human", outfit="gi", hair="bald", rpose="fwd", lpose="chest", boots=False, stance=1.3)),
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
    "zombie": ("monsters", "Zombie", "M", C.zombie),
    "skeleton_warrior": ("monsters", "Skeleton Warrior", "M", C.skeleton),
    "skeleton_archer": ("monsters", "Skeleton Archer", "M", C.skeleton_archer),
    "ghost": ("monsters", "Ghost", "M", C.ghost),
    "giant_rat": ("monsters", "Giant Rat", "S", C.rat),
    "wolf": ("monsters", "Wolf", "M", C.wolf),
    "dire_wolf": ("monsters", "Dire Wolf", "L", lambda: C.wolf(1.75)),
    "boar": ("monsters", "Boar", "M", C.boar),
    "giant_bat": ("monsters", "Giant Bat", "M", C.giant_bat),
    "giant_spider": ("monsters", "Giant Spider", "L", C.giant_spider),
    "ooze": ("monsters", "Green Ooze", "M", C.ooze),
    "owlbear": ("monsters", "Owlbear", "L", C.owlbear),
    "young_dragon": ("monsters", "Young Green Dragon", "L", C.young_dragon),
    "ogre": ("monsters", "Ogre", "L", C.ogre),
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
