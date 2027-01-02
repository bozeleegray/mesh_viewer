"""Folklore origins of figures whose own description does not name one. Used by build_index.py (facet "origin").

ORIGINS   article -> (origins, figure keys). The article is the page of the English Wikipedia (dump of 2023-11-01,
          huggingface.co/datasets/wikimedia/wikipedia; pages missing there read online on 2026-12-23) that places the creature in those traditions; it becomes the
          source of the tag ("theoi.com, ..." is that site instead). A figure can have several origins and several articles.
          Left out: figures that only share a word with a creature of folklore, color variants of dragons, and
          traditions an article mentions only for a comparison or in heraldry. Also left out: the peryton, which
          Borges invented for his Book of Imaginary Beings ("Peryton").
MERGED    local origin found in a description -> the origin it is filed under. The local name is kept as a "region"
          tag, so searching for "orkney" still finds the nuckelavee.
"""

MERGED = {
    "alpine": "germanic", "bavarian": "germanic", "orkney": "scottish", "shetland": "scottish",
    "east anglian": "britannic", "okinawan": "japanese", "amazonian": "latin american", "aztec": "latin american",
    "south african": "african",
}

GOBLINS = "goblin_scimitar goblin_archer goblin_boss goblin_shaman"
KOBOLDS = "kobold_spear kobold_dagger kobold_sorcerer"
ORCS = "orc_warrior orc_shaman"

# Several figures of one creature; build_index.py counts them once against the goals below.
VARIANTS = [GOBLINS, KOBOLDS, ORCS, "gynosphinx androsphinx", "vampire vampire_spawn", "minotaur minotaur_skeleton",
            "mummy mummy_lord"]

# Wanted monsters per origin (issue #9).
GOAL_OTHER = 10
GOAL = dict.fromkeys(("germanic", "norse", "scottish", "irish", "greek", "roman", "britannic"), 21)

ORIGINS = {
    # Greek and Roman
    "Medusa": ("greek, roman", "medusa"),
    "Chimera (mythology)": ("greek, roman", "chimera"),
    "Lernaean Hydra": ("greek, roman", "hydra"),
    "Harpy": ("greek, roman", "harpy"),
    "Faun": ("greek, roman", "satyr"),
    "Lamia": ("greek, roman", "lamia"),
    "theoi.com, Minotauros": ("greek, roman", "minotaur minotaur_skeleton"),  # Ovid, Virgil
    "Lapiths": ("greek", "centaur"),              # the Centauromachy
    "Dryad": ("greek", "dryad"),
    "Griffin": ("greek, roman", "griffon"),
    "Basilisk": ("greek, roman", "basilisk"),
    "Manticore": ("greek, roman", "manticore"),           # Ctesias; Pliny
    "Catoblepas": ("greek, roman", "catoblepas gorgon"),  # the bull with the deadly breath: Aelian; Pliny
    "Leucrocotta": ("greek, roman", "leucrotta"),         # Pliny: it imitates the human voice
    "Cynocephaly": ("greek, roman", "cynocephalus"),      # Ctesias; Pliny: the dog-headed people of the mountains of India
    "Sciapod": ("greek, roman", "sciapod"),               # Pliny: the one-legged people who shade themselves
    "Headless men": ("greek, roman", "blemmyes"),         # Herodotus; Pliny: the face in the chest
    "Panotti": ("roman", "panotti"),                      # Pliny: the all-ears people of the northern islands
    "Bonnacon": ("greek, roman", "bonnacon"),            # Pliny's bonasus; the medieval bestiaries
    "Myrmecoleon": ("greek", "myrmecoleon"),             # the Greek Physiologus; the medieval bestiaries
    "Yale (mythical creature)": ("roman", "yale"),        # Pliny: the eale, which moves its horns one by one
    "Aspidochelone": ("greek", "aspidochelone"),         # the Greek Physiologus; the medieval bestiaries
    "Kallikantzaros": ("greek", "kallikantzaros"),       # modern Greek folklore: the goblins of the twelve days of Christmas
    "Unicorn": ("greek, roman", "unicorn"),               # Ctesias, Strabo; Pliny
    "Triton (mythology)": ("greek, roman", "merfolk"),
    "Strix (mythology)": ("greek, roman", "stirge"),
    "Lycaon (king of Arcadia)": ("greek, roman", "werewolf"),
    "Amphisbaena": ("greek, roman", "amphisbaena"),       # Lucan, Pliny
    "Siren (mythology)": ("greek, roman", "siren"),
    "Hippocampus (mythology)": ("greek, roman", "hippocampus"),
    "Cerberus": ("roman", "cerberus"),                   # Virgil, Horace
    "Erinyes": ("greek, roman", "erinyes"),              # the Furies
    "Pegasus": ("greek, roman", "pegasus"),
    "Lemures": ("roman", "lemure"),
    "Sphinx": ("greek, egyptian", "gynosphinx androsphinx"),
    # Norse and Germanic
    "Troll": ("norse", "troll"),
    "Yule cat": ("norse", "yule_cat"),                    # Iceland; read about on 2026-12-31
    "Gulon": ("norse", "gulon"),                          # Olaus Magnus, 1555: the glutton of northern Sweden
    "Nisse (folklore)": ("norse", "nisse"),               # the tomte of Sweden
    "Barrow-wight": ("norse", "wight"),
    "Dwarf (folklore)": ("norse, germanic", "duergar"),
    "Dökkálfar and Ljósálfar": ("norse", "drow"),
    "Warg": ("norse", "worg"),
    "Garmr": ("norse", "hell_hound"),
    "Mare (folklore)": ("norse, germanic, slavic", "night_hag"),
    "Merman": ("norse", "merfolk"),
    "Germanic dragon": ("norse, germanic", "young_dragon"),
    "Kobold": ("germanic", KOBOLDS),
    "Doppelgänger": ("germanic", "doppelganger"),
    "Homunculus": ("germanic", "homunculus"),            # Paracelsus
    "Elemental": ("germanic", "salamander air_elemental water_elemental deep_gnome"),  # sylph, undine, gnome
    "Imp": ("germanic", "imp"),
    "Incubus": ("germanic", "incubus"),                  # the alp
    "Jötunn": ("norse, germanic", "ettin"),
    "Headless Horseman": ("germanic, scottish", "headless_horseman"),
    "Mermaid": ("germanic, britannic, scottish", "merfolk"),
    # Britain and Ireland
    "Goblin": ("britannic, scottish, irish", GOBLINS),
    "Hobgoblin": ("britannic, scottish", "hobgoblin"),    # Scottish: the bauchan
    "Bugbear": ("britannic", "bugbear"),
    "Cockatrice": ("britannic", "cockatrice"),
    "Wyvern": ("britannic", "wyvern"),
    "Pixie": ("britannic", "sprite"),
    "Fairy": ("irish, scottish", "sprite"),
    "Gremlin": ("britannic", "gremlin"),
    "Black dog (folklore)": ("britannic", "hell_hound"),
    "Barghest": ("britannic", "barghest"),
    "Grendel": ("britannic", "grendel"),                 # Beowulf
    "Welsh Dragon": ("britannic", "young_red_dragon"),
    "Orc": ("britannic", ORCS),                          # orcneas in Beowulf
    "Mari Lwyd": ("britannic", "mari_lwyd"),
    "Redcap": ("britannic", "redcap"),
    "Púca": ("britannic", "puca"),                       # pwca, bucca, puck
    "Night hag": ("britannic", "night_hag"),
    "Will-o'-the-wisp": ("britannic, scottish, irish, germanic", "will_o_wisp"),
    "Trow (folklore)": ("scottish", "drow"),
    "Each-uisge": ("scottish, irish", "each_uisge"),
    "Fachan": ("scottish, irish", "fachan"),
    "Kelpie": ("irish", "kelpie"),
    "Dullahan": ("irish", "headless_horseman"),
    "Banshee": ("irish", "banshee"),
    "Barnacle goose": ("irish, britannic", "barnacle_goose_tree"),  # Gerald of Wales on Ireland, about 1188; John Gerard
    "Merrow": ("irish", "merrow merfolk"),
    "Cù-sìth": ("scottish, irish", "cu_sith"),
    "Cat-sìth": ("scottish, irish", "cat_sith"),
    "Cailleach": ("scottish, irish", "cailleach"),
    "Sluagh": ("scottish, irish", "sluagh"),
    "Shellycoat": ("scottish, britannic", "shellycoat"),
    "Brownie (folklore)": ("scottish", "brownie"),
    "Blue men of the Minch": ("scottish", "blue_men_of_the_minch"),
    "Baobhan sith": ("scottish", "baobhan_sith"),
    "Leprechaun": ("irish", "leprechaun"),
    "Abhartach": ("irish", "abhartach"),
    "Oilliphéist": ("irish", "oillipheist"),
    "Balor": ("irish", "balor"),
    "Fear gorta": ("irish", "fear_gorta"),
    "Knocker (folklore)": ("britannic", "knocker"),     # Cornish and Devon mine spirit
    "Grindylow": ("britannic", "grindylow"),            # Yorkshire and Lancashire pond bogey
    "Tizzie-Whizie": ("britannic", "tizzie_whizie"),     # Windermere in the Lake District; the boatmen of Bowness
    "Questing Beast": ("britannic", "questing_beast"),  # Malory, after the French romances
    "bl.uk, Knight v Snail": ("britannic", "giant_snail"), # margins of the Gorleston Psalter and other manuscripts, read about on 2026-12-30
    "Bogeyman": ("britannic", "bogeyman"),              # the hobgoblins of 16th-century England; read online on 2026-12-31
    "Buggane": ("britannic", "buggane"),                # Isle of Man, St Trinian's church; read about on 2026-12-31
    # France
    "Peluda": ("french", "peluda"),                      # La Velue of La Ferté-Bernard, on the Huisne
    "Lou Carcolh": ("french", "lou_carcolh"),            # Hastingues in the Landes; read about on 2027-01-02
    # Italy
    "Befana": ("italian", "befana"),                     # read online on 2026-12-31
    "Dahu": ("french", "dahu"),                          # the goat of the French and Swiss Alps with shorter legs on one side
    # Spain
    "Tió de Nadal": ("catalan", "tio_de_nadal"),         # read about on 2026-12-31
    # Palatinate
    "Elwetritsch": ("germanic", "elwetritsch"),           # read about on 2026-12-31
    # Bavaria and Austria
    "Habergeiß": ("germanic", "habergeiss"),             # read about on 2026-12-31
    "Perchta": ("germanic", "perchta"),                   # read about on 2026-12-31
    # Korea
    "Dokkaebi": ("korean", "dokkaebi"),                  # the goblin that grows out of old brooms and household things
    # Eastern Europe
    "Ovinnik": ("slavic", "ovinnik"),                    # spirit of the threshing barn; read about on 2026-12-31
    # Elsewhere
    "Upiór": ("slavic", "vampire vampire_spawn"),
    "Curse of the pharaohs": ("egyptian", "mummy mummy_lord"),
    "Lamassu": ("mesopotamian", "lamassu"),
    "Alicanto": ("latin american", "alicanto"),           # miners of the Atacama, Chile; read about on 2026-12-31
    "Quetzalcoatl": ("latin american", "couatl"),
    # Added for #1354; articles found through a web search of en.wikipedia.org on 2026-12-25
    "Konaki-jiji": ("japanese", "konaki_jiji"),
    "Ushi-oni": ("japanese", "ushi_oni"),
    "Yamata no Orochi": ("japanese", "yamata_no_orochi"),
    "Banchō Sarayashiki": ("japanese", "okiku"),
    "Hyōsube": ("japanese", "hyosube"),
    "Kiyohime": ("japanese", "kiyohime"),
    "Namahage": ("japanese", "namahage"),
    "Wendigo": ("native american", "wendigo"),            # Algonquian-speaking peoples
    "Thunderbird (mythology)": ("native american", "thunderbird"),
    "Flying Head": ("native american", "flying_head"),          # Haudenosaunee, Wyandot; read on 2027-01-01
    "Baykok": ("native american", "baykok"),                    # Ojibwe; read on 2027-01-01
    "Kushtaka": ("native american", "kushtaka"),                # Tlingit; read on 2027-01-01
    "Pukwudgie": ("native american", "pukwudgie"),              # Wampanoag, Ojibwe; read on 2027-01-01
    "Dzunukwa": ("native american", "dzunukwa"),                # Kwakwakaʼwakw, Nuu-chah-nulth; read on 2027-01-01
    "Gaasyendietha": ("native american", "gaasyendietha"),      # Seneca, Onondaga, Tuscarora; read on 2027-01-01
    "Piasa": ("native american", "piasa"),                      # Illinois, Miami; read on 2027-01-01
    "Wampus cat": ("native american", "wampus_cat"),            # Cherokee, Appalachia; read on 2027-01-01
    "Jersey Devil": ("american", "jersey_devil"),         # New Jersey, colonial era
    # Read online on 2026-12-29 (#174)
    "Drop bear": ("australian", "drop_bear"),
    "Tiddalik": ("australian", "tiddalik"),               # Gunaikurnai
    "Tokoloshe": ("african", "tokoloshe"),                # Nguni
    "Anansi": ("african", "anansi"),                      # Akan
    # Read in the English Wikipedia on 2026-12-29 (#174, second part)
    "Yara-ma-yha-who": ("australian", "yara_ma_yha_who"), # Aboriginal, southeastern Australia
    "Yowie": ("australian", "yowie"),                     # Aboriginal oral history
    "Mimi": ("australian", "mimi"),                       # Arnhem Land
    "Muldjewangk": ("australian", "muldjewangk"),         # Ngarrindjeri
    "Whowie": ("australian", "whowie"),                   # Ngarrindjeri / Riverina
    "Lightning bird": ("african", "lightning_bird"),      # Zulu
    "Inkanyamba": ("african", "inkanyamba"),              # Zulu and Xhosa
    "Adze": ("african", "adze"),                          # Ewe
    "Asanbosam": ("african", "asanbosam"),                # Akan
    "Ninki Nanka": ("african", "ninki_nanka"),            # Mandinka
    "Nandi bear": ("african", "nandi_bear"),              # Nandi
    "Mokele-mbembe": ("african", "mokele_mbembe"),        # Congo Basin
    # Read through a search of en.wikipedia.org on 2026-12-30 (#2582, #174)
    "Hoop snake": ("american, australian", "hoop_snake"),
    "Hodag": ("american", "hodag"),
    "Squonk": ("american", "squonk"),
    "Jackalope": ("american", "jackalope"),
    "Hidebehind": ("american", "hidebehind"),
    "Splintercat": ("american", "splintercat"),
    "Teakettler": ("american", "teakettler"),             # lumber camps of Minnesota and Wisconsin; read about on 2026-12-31
    "Gumberoo": ("american", "gumberoo"),                 # William T. Cox, 1910; read about on 2026-12-31
    "Cactus cat": ("american", "cactus_cat"),             # deserts of the Southwest
    "Axehandle hound": ("american", "axehandle_hound"),
    "Fur-bearing trout": ("american", "fur_bearing_trout"),
    "Queensland tiger": ("australian", "queensland_tiger"),
    "Mothman": ("american", "mothman"),                   # Point Pleasant, West Virginia
    # Read in search extracts of the English Wikipedia on 2026-12-30 (#174, the owner's decision to make them)
    "Rainbow Serpent": ("australian", "rainbow_serpent"), # many Aboriginal peoples
    "Adnoartina": ("australian", "adnoartina"),           # Dieri (Diyari)
    # Named in the figure's own description until a detail pass reworded it (#1311, #1315, #1323)
    "description at 36f5a08, Greek myth": ("greek", "cerberus"),
    "description at 36f5a08, Mesopotamian myth": ("mesopotamian", "bull_of_heaven humbaba"),
}
