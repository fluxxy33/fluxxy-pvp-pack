"""The Codex: a guide in the order to play, then the reference pages. (French, English) for every text."""
GOAL = ("Objectif", "Goal")
READY = ("Avant d'y aller", "Before you go")
HOW = ("Comment faire", "How")
GAIN = ("Ce que tu gagnes", "What you get")
NEXT = ("Et après ?", "What next?")
P, M = "papillon_end:", "minecraft:"


def step(name, icon, title, *parts):
    return name, icon, title, [(icon if i == 0 else None, head, text) for i, (head, text) in enumerate(parts)]


CHAPTERS = [
    ("start", P + "codex", ("Par où commencer", "Where to start"), [
        (P + "codex", ("Le parcours, dans l'ordre", "The path, in order"), (
            "1. Mine des éclats d'ender\n2. Tue l'Ender Dragon\n3. Explore les îles, ramasse les reliques\n"
            "4. Fabrique l'équipement en voidite\n5. Va dans les villages acheter des cartes\n"
            "6. Pille les cités des Bâtisseurs\n7. Passe dans l'Aurore\n8. Bats le Ver du Vide\n"
            "9. Bats la Reine Shulker\n10. Bats les 3 dragons anciens\n11. Fabrique l'équipement en écailles\n"
            "12. Bats le Gardien du Vide",
            "1. Mine ender shards\n2. Kill the Ender Dragon\n3. Explore the islands, collect the relics\n"
            "4. Make voidite gear\n5. Buy maps in the villages\n6. Loot the Builders' cities\n7. Enter the Dawn\n"
            "8. Beat the Void Worm\n9. Beat the Shulker Queen\n10. Beat the 3 ancient dragons\n"
            "11. Make dragon scale gear\n12. Beat the Void Guardian")),
        (None, ("Obligatoire ou pas ?", "Must I do it all?"), (
            "Pour finir le mod il faut les étapes 2, 4, 8, 9, 10 et 12. Les étapes 3, 6 et 7 sont en plus, mais elles rendent "
            "les boss beaucoup plus faciles.",
            "To finish the mod you need steps 2, 4, 8, 9, 10 and 12. Steps 3, 6 and 7 are extra, but they make the bosses much easier.")),
        (None, ("Bon à savoir", "Good to know"), (
            "Quand tu meurs, tu gardes 40 % de tes piles d'objets. Tes progrès (touche L, onglet Papillon End Update) montrent où tu en es. "
            "Livre perdu ? Livre + œil de l'Ender.",
            "When you die you keep 40% of your item stacks. Your advancements (L key, Papillon End Update tab) show how far you are. "
            "Lost this book? Book + eye of ender.")),
    ]),
    step("step1", P + "ender_shard", ("1. Les éclats d'ender", "1. Ender shards"),
         (GOAL, ("Avoir une trentaine d'éclats d'ender et quelques perles du vide.", "Get about thirty ender shards and a few void pearls.")),
         (READY, ("Équipement en diamant ou en netherite, arc, seau d'eau, nourriture. Une pioche en pierre suffit pour ce minerai.",
                  "Diamond or netherite gear, a bow, a water bucket, food. A stone pickaxe is enough for this ore.")),
         (HOW, ("Le minerai est partout dans l'End, même sur l'île du dragon. 4 éclats + 1 perle de l'Ender = 1 perle du vide : "
                "elle va plus loin et te téléporte sans dégâts.",
                "The ore is everywhere in the End, even on the dragon's island. 4 shards + 1 ender pearl = 1 void pearl: "
                "it flies further and teleports you without damage.")),
         (NEXT, ("Garde tes éclats : c'est la monnaie des Errants (étape 5).", "Keep your shards: they are the Wanderers' money (step 5)."))),
    step("step2", M + "dragon_egg", ("2. L'Ender Dragon", "2. The Ender Dragon"),
         (GOAL, ("Le tuer. Tant qu'il vit, les Errants te fuient et tu ne peux rien leur acheter.",
                 "Kill it. While it lives, the Wanderers flee from you and sell you nothing.")),
         (HOW, ("Casse les cristaux des tours, puis tape-le. Sous la moitié de sa vie il devient enragé : il appelle 3 raies du vide, "
                "fait tomber des météores et te repousse. Bouge sans arrêt et reste loin du bord.",
                "Break the crystals on the towers, then hit it. Below half its health it is enraged: it calls 3 void rays, "
                "rains meteors and pushes you back. Keep moving and stay away from the edge.")),
         (GAIN, ("Sur le pilier du milieu : 2 écailles de dragon et un modèle draconique. Garde-les pour l'étape 11.",
                 "On the pillar in the middle: 2 dragon scales and a draconic template. Keep them for step 11.")),
         (NEXT, ("Il ne revient pas. Jette une perle dans un des petits portails au bord de l'île pour aller sur les autres îles.",
                 "It does not come back. Throw a pearl into one of the small gateways at the island's edge to reach the other islands."))),
    step("step3", M + "elytra", ("3. Les îles et les reliques", "3. Islands and relics"),
         (GOAL, ("Trouver des élytres et 2 ou 3 reliques avant les gros combats.", "Find elytra and 2 or 3 relics before the big fights.")),
         (HOW, ("Il y a 7 biomes, chacun avec sa roche, ses monstres et sa petite structure à relique (voir les pages Biomes et Reliques). "
                "Les élytres sont dans la cale des vaisseaux, à côté des cités.",
                "There are 7 biomes, each with its rock, its monsters and its small relic structure (see Biomes and Relics). "
                "The elytra are in the hold of the ships beside the cities.")),
         (GAIN, ("À prendre en premier : l'amulette du vide (elle te sauve si tu tombes, 8 fois), la plume de raie (plus de dégâts "
                 "de chute) et l'arc de givre (il ralentit les boss).",
                 "Take these first: the void amulet (saves you from the void, 8 times), the ray feather (no fall damage) and the "
                 "frost bow.")),
         (NEXT, ("Creuse en passant : il te faut de l'aurorite et de la voidite.", "Dig on the way: you need aurorite and voidite."))),
    step("step4", P + "voidite_ingot", ("4. L'équipement en voidite", "4. Voidite gear"),
         (GOAL, ("Une armure et une épée en voidite, un cran au-dessus de la netherite.", "Voidite armour and sword, one step above netherite.")),
         (HOW, ("1. Mine l'aurorite (pioche en fer), les cristaux qui brillent.\n2. Mine la voidite (pioche en diamant). Elle est cachée "
                "à l'intérieur des îles, jamais à l'air libre. Il y en a le plus dans le désert d'obsidienne.\n"
                "3. 4 fragments de voidite + 4 éclats d'aurorite = 1 lingot.\n4. Table de forgeron : pièce en netherite + 1 lingot + "
                "1 modèle de forge voidite.",
                "1. Mine aurorite (iron pickaxe), the glowing crystals.\n2. Mine voidite (diamond pickaxe). It hides inside the islands, "
                "never in the open. The obsidian desert has the most.\n3. 4 voidite fragments + 4 aurorite shards = 1 ingot.\n"
                "4. Smithing table: netherite piece + 1 ingot + 1 voidite template.")),
         (("Le modèle", "The template"), (
             "Dans les ruines du désert (1 coffre sur 3) ou chez l'Errant forgeron. Pour le copier : 7 diamants + 1 obsidienne voilée + "
             "le modèle = 2 modèles.",
             "In the desert's ruins (1 chest in 3) or from the Wanderer smith. To copy it: 7 diamonds + 1 veiled obsidian + the "
             "template = 2 templates.")),
         (("Dégâts de l'épée", "Sword damage"), ("Netherite 8, voidite 9, écailles 10, Lame du Vide 13.",
                                                    "Netherite 8, voidite 9, dragon scale 10, Void Blade 13."))),
    step("step5", M + "filled_map", ("5. Les villages et les cartes", "5. Villages and maps"),
         (GOAL, ("Acheter les cartes qui mènent aux boss.", "Buy the maps that lead to the bosses.")),
         (HOW, ("Clic droit sur un Errant. Le cartographe (robe bleue) vend les cartes : éclats + 1 boussole. Le forgeron (rouge) vend "
                "de la voidite et le modèle. Le jardinier (vert) vend les plantes. Ils achètent aussi tes perles, membranes et "
                "fruits de chorus éclatés contre des éclats.",
                "Right-click a Wanderer. The cartographer (blue robe) sells maps: shards + 1 compass. The smith (red) sells voidite and "
                "the template. The gardener (green) sells plants. They also buy your pearls, membranes and popped chorus fruit for shards.")),
         (("Où les trouver", "Where they are"), (
             "Hameau : 4 cabanes, très courant.\nVillage : 7 à 9 maisons autour d'une fontaine.\nVille géante : rare. Une grande "
             "île avec sa tour, et 8 îles-quartiers reliées par des ponts : maisons, marché, ferme, forge, tours, port aérien, "
             "bibliothèque et théâtre.",
             "Hamlet: 4 huts, very common.\nVillage: 7 to 9 houses around a fountain.\nGiant town: rare. A great island with its tower, "
             "and 8 district islands joined by bridges: homes, market, farm, forge, towers, airship docks, library and theatre.")),
         (NEXT, ("Achète d'abord la carte du Gouffre (étape 8). Une ville géante a une dizaine de marchands : tu y trouveras presque tout.",
                 "Buy the map to the Chasm first (step 8). A giant town has a dozen traders or more: you will find nearly everything there."))),
    step("step6", P + "chiseled_builder_bricks", ("6. Les cités", "6. The cities"),
         (GOAL, ("Du butin, et le Sceptre des Bâtisseurs.", "Loot, and the Builders' Scepter.")),
         (READY, ("Équipement en voidite conseillé.", "Voidite gear advised.")),
         (HOW, ("Cité : 3 ou 4 tours reliées par des ponts. Monte par l'échelle du mur est, chaque étage est une salle avec un coffre.\n"
                "Grande cité (rare) : une ville sur une île flottante. En haut de la flèche t'attend le Colosse des Bâtisseurs (260 PV).",
                "City: 3 or 4 towers joined by bridges. Climb the ladder on the east wall, every floor is a room with a chest.\n"
                "Great city (rare): a whole city on a floating island. The Builders' Colossus (260 HP) waits at the top of its spire.")),
         (("Les gardiens", "The guards"), (
             "Sentinelle : 90 PV, elle frappe fort et t'envoie en l'air. Ne la combats pas au bord du vide.\nFantôme : il traverse les "
             "murs, fragile, mais il revient tout le temps.",
             "Sentinel: 90 HP, hits hard and throws you up. Never fight it at the edge.\nSpecter: flies through walls, weak, but keeps "
             "coming back.")),
         (GAIN, ("Diamants, voidite, élytres dans le vaisseau. Le coffre du Colosse contient toujours le Sceptre et une amulette du vide.",
                 "Diamonds, voidite, elytra in the ship. The Colossus' chest always has the Scepter and a void amulet."))),
    step("step7", P + "solarite", ("7. L'Aurore", "7. The Dawn"),
         (GOAL, ("Ramener des pommes solaires pour les boss.", "Bring back solar apples for the bosses.")),
         (HOW, ("Trouve une porte de l'Aurore (carte du cartographe) et reste 2 à 3 secondes dans le portail. Une porte t'attend de "
                "l'autre côté pour revenir : note sa position !",
                "Find a gate to the Dawn (the cartographer sells a map) and stand in the portal for 2 to 3 seconds. A gate waits on the "
                "other side to come back: note where it is!")),
         (("Sur place", "Once there"), (
             "Le jour c'est calme : aurochs, lutins et méduses. La nuit les sentinelles sortent, alors rentre avant. Les minerais "
             "normaux y sont aussi.",
             "By day it is calm: aurochs, sprites and jellyfish. At night the sentinels come out, so be back before. The usual ores "
             "are there too.")),
         (GAIN, ("Solarite (pioche en fer) : 4 solarites + 1 pomme d'or = 1 pomme solaire (régénération, force, résistance au feu). "
                 "Le palais, une grande ruine dorée, a les meilleurs coffres.",
                 "Solarite (iron pickaxe): 4 solarite + 1 golden apple = 1 solar apple (regeneration, strength, fire resistance). "
                 "The palace, a great golden ruin, has the best chests."))),
    step("step8", P + "worm_fang", ("8. Boss : le Ver du Vide", "8. Boss: the Void Worm"),
         (GOAL, ("300 PV. Il est au fond du puits, dans la Forteresse du Gouffre (marais du vide).",
                 "300 HP. It is at the bottom of the pit, in the Chasm Fortress (void marsh).")),
         (READY, ("Armure en voidite, 2 pommes d'or ou solaires, amulette du vide sur toi.",
                  "Voidite armour, 2 golden or solar apples, the void amulet on you.")),
         (("Le chemin", "The way"), (
             "1. Entre par la porte est et traverse le crâne géant.\n2. Descends l'escalier en spirale du puits.\n3. À 10 et 20 blocs de "
             "profondeur, une porte à l'est mène aux catacombes : 12 salles à chaque étage, le gros coffre est à l'opposé, à l'ouest.\n"
             "4. Tout en bas : l'arène.",
             "1. Go in by the east gate and through the giant skull.\n2. Take the spiral stair down the pit.\n3. 10 and 20 blocks down, a "
             "door on the east side leads to the catacombs: 12 rooms on each floor, the big chest is on the far side, to the west.\n"
             "4. At the very bottom: the arena.")),
         (HOW, ("Quand le sol fume sous tes pieds, bouge tout de suite : il jaillit une seconde après. Frappe la tête quand elle sort, ne "
                "touche pas le corps. À moitié de vie il crache de loin et appelle des rampants.",
                "When the ground smokes under you, move at once: it bursts out a second later. Hit the head when it is out, do not touch the "
                "body. At half health it spits from afar and calls void creepers.")),
         (GAIN, ("Le Croc du Ver (pour la clé du dernier boss) et de la voidite.", "The Worm's Fang (for the last boss' key) and voidite."))),
    step("step9", P + "queen_shell", ("9. Boss : la Reine Shulker", "9. Boss: the Shulker Queen"),
         (GOAL, ("400 PV. Elle est sous la grande Pyramide du désert d'obsidienne.", "400 HP. She is under the great Pyramid of the obsidian desert.")),
         (READY, ("Un arc pour les cristaux, un seau d'eau contre la lévitation.", "A bow for the crystals, a water bucket against levitation.")),
         (("Le chemin", "The way"), (
             "1. Entre par l'ouest, entre les obélisques.\n2. Tu es dans un labyrinthe de 49 salles. L'escalier de la Reine est dans la "
             "salle du milieu du mur est, juste en face de l'entrée. Garde toujours le même mur à ta main et tu la trouveras.\n"
             "3. Bonus : des échelles montent à deux autres labyrinthes, plus petits, puis à la chambre au trésor tout en haut.",
             "1. Go in from the west, between the obelisks.\n2. You are in a maze of 49 rooms. The Queen's stair is in the middle room of the "
             "east wall, straight across from the way in. Keep one hand on the same wall and you will find it.\n"
             "3. Extra: ladders go up to two more mazes, smaller, then to the treasure room at the top.")),
         (HOW, ("1. Casse les 4 cristaux dans les coins : sans ça elle est invincible.\n2. Cache-toi derrière un pilier quand la carapace "
                "s'ouvre et tire.\n3. Frappe pendant qu'elle est ouverte. Fermée, presque rien ne passe.\n4. À moitié de vie elle monte "
                "pour t'écraser : écarte-toi, puis frappe, elle est sonnée.",
                "1. Break the 4 crystals in the corners: until then she cannot be hurt.\n2. Hide behind a pillar when the shell opens and "
                "shoots.\n3. Hit her while it is open. Closed, almost nothing gets through.\n4. At half health she rises to crush you: "
                "step away, then hit her, she is stunned.")),
         (GAIN, ("La Carapace de la Reine (pour la clé) et de la voidite.", "The Queen's Shell (for the key) and voidite."))),
    step("step10", P + "dragon_scale", ("10. Les dragons anciens", "10. The ancient dragons"),
         (GOAL, ("3 dragons de 500 PV, chacun dans son donjon géant. Le cartographe vend les 3 cartes.",
                 "3 dragons with 500 HP, each in its giant dungeon. The cartographer sells all 3 maps.")),
         (HOW, ("Ils tournent autour du nid puis foncent sur toi. Tire à l'arc quand ils tournent, écarte-toi puis frappe quand ils plongent. "
                "Ne reste pas dans les nuages de souffle.",
                "They circle the nest, then dive at you. Shoot while they circle; when they dive, step aside and hit. Do not stand in the "
                "breath clouds.")),
         (("Dans quel ordre", "In which order"), (
             "1. Aurore, sur la Tour de cristal : des salves d'éclats, le plus simple.\n2. Obsidienne, dans le Volcan : ses piqués repoussent tout "
             "le monde, il appelle des scarabées.\n3. Vide, au Colisée : boules de souffle en éventail et noir complet, le plus dur.",
             "1. Aurora, on the Crystal Tower: volleys of shards, the easiest.\n2. Obsidian, in the Volcano: its dives push everyone away and it "
             "calls beetles.\n3. Void, in the Colosseum: fans of breath and darkness, the hardest.")),
         (GAIN, ("Chacun lâche 12 à 16 écailles, 2 à 4 lingots de voidite et 1 modèle draconique.",
                 "Each drops 12 to 16 scales, 2 to 4 voidite ingots and 1 draconic template."))),
    step("step11", P + "dragon_scale_chestplate", ("11. L'équipement en écailles", "11. Dragon scale gear"),
         (GOAL, ("Le meilleur équipement du mod, avant le dernier boss.", "The mod's best gear, before the last boss.")),
         (HOW, ("Table de forgeron : pièce en voidite + 1 écaille + 1 modèle draconique.", "Smithing table: voidite piece + 1 scale + 1 draconic template.")),
         (("Copier le modèle", "Copy the template"), (
             "4 diamants dans les coins, 4 écailles sur les côtés, le modèle au milieu = 2 modèles. Avec les 3 dragons tu as de quoi faire "
             "toute la panoplie.",
             "4 diamonds in the corners, 4 scales on the sides, the template in the middle = 2 templates. The 3 dragons give enough for "
             "the full set.")),
         (("Par quoi commencer", "What to make first"), ("Plastron, épée, jambières, casque, bottes. Garde 4 écailles pour la clé (étape 12) !",
                                                          "Chestplate, sword, leggings, helmet, boots. Keep 4 scales for the key (step 12)!"))),
    step("step12", P + "sanctuary_key", ("12. Boss final : le Gardien", "12. Final boss: the Guardian"),
         (GOAL, ("700 PV. Il est dans la Cathédrale volante, au-dessus des champs de cristaux.",
                 "700 HP. He is in the Flying Cathedral, above the crystal fields.")),
         (READY, ("La Clé du Sanctuaire : Croc du Ver + Carapace de la Reine + 1 lingot de voidite + 1 brique runique des Bâtisseurs + 4 "
                  "écailles de dragon. Prends l'équipement en écailles, 4 pommes solaires et l'amulette du vide.",
                  "The Sanctuary Key: Worm's Fang + Queen's Shell + 1 voidite ingot + 1 chiseled builder brick + 4 dragon scales. Bring "
                  "dragon scale gear, 4 solar apples and the void amulet.")),
         (HOW, ("Prends la route qui tourne dans les airs (elle part du côté est) et utilise la clé sur l'autel, au milieu. Il se téléporte dans ton dos : retourne-toi aussitôt. Tue les "
                "ombres (1 coup). À 50 % il te fait voler sous une pluie de cristaux, à 25 % il t'attire vers sa lame : cours à l'opposé.",
                "Take the road that winds through the air (it starts on the east side) and use the key on the altar in the middle. He teleports behind you: turn around at once. Kill the shades (1 "
                "hit). At 50% he lifts you under a rain of crystals, at 25% he pulls you to his blade: run the other way.")),
         (GAIN, ("Le Cœur des Bâtisseurs (+5 cœurs pour toujours) et la Lame du Vide (13 dégâts, clic droit pour te téléporter).",
                 "The Builders' Heart (+5 hearts forever) and the Void Blade (13 damage, right-click to blink forward).")),
         (NEXT, ("Le mod est fini ! Il te reste les reliques et les progrès les plus durs.", "You finished the mod! The relics and the hardest advancements are left."))),
    ("dungeons", P + "polished_veiled_obsidian", ("Les 6 donjons géants", "The 6 giant dungeons"), [
        (M + "filled_map", ("Comment les trouver", "How to find them"), (
            "Chaque boss a son donjon, large de plus de 110 blocs : tu le vois de loin. Le cartographe vend les cartes. Partout tu trouveras "
            "des salles avec des coffres et des gardiens. Les plus gros coffres ont toujours de la voidite.",
            "Each boss has its dungeon, more than 110 blocks wide: you see it from afar. The cartographer sells the maps. All of them have "
            "rooms with chests and guards. The biggest chests always hold voidite.")),
        (P + "worm_fang", ("Forteresse du Gouffre : le Ver", "Chasm Fortress: the Worm"), (
            "Marais du vide. Un mur rond, 8 tours et un squelette géant autour d'un puits. 4 portes. Dans chaque tour une échelle monte à un "
            "coffre et au chemin de ronde. Dans le puits : 2 étages de catacombes, puis l'arène.",
            "Void marsh. A round wall, 8 towers and a giant skeleton around a pit. 4 gates. In every tower a ladder goes up to a chest and the "
            "wall walk. In the pit: 2 floors of catacombs, then the arena.")),
        (P + "queen_shell", ("La Pyramide : la Reine Shulker", "The Pyramid: the Shulker Queen"), (
            "Désert d'obsidienne. Entrée à l'ouest. 3 étages de labyrinthe et un trésor au sommet ; la Reine est dessous, par l'escalier du "
            "côté est.",
            "Obsidian desert. The way in is on the west. 3 floors of maze and a treasure at the top; the Queen is below, down the stair on the "
            "east side.")),
        (P + "aurorite_shard", ("La Tour de cristal : dragon d'Aurore", "The Crystal Tower: Aurora Dragon"), (
            "Champs de cristaux. Une route tourne 6 fois autour de la tour jusqu'au nid. Elle commence à l'est, et à chaque tour une porte "
            "ouvre sur un étage de 4 salles. Le gros coffre est au dernier étage, côté ouest. Le dragon ne t'attaque qu'en haut.",
            "Crystal fields. A road winds 6 times around the tower up to the nest. It starts on the east, and at every turn a door opens on a "
            "floor of 4 rooms. The big chest is on the last floor, west side. The dragon only attacks you at the top.")),
        (P + "veiled_obsidian", ("Le Volcan : dragon d'Obsidienne", "The Volcano: Obsidian Dragon"), (
            "Désert d'obsidienne. Entre par le tunnel à l'ouest : il mène à la grande forge sous le cratère (2 gros coffres). Du côté est de "
            "la forge, une route monte en tournant jusqu'au cratère. Attention à l'anneau de lave autour du nid : passe par les 4 ponts.",
            "Obsidian desert. Go in by the west tunnel: it leads to the great forge under the crater (2 big chests). From the east side of the "
            "forge a road winds up to the crater. Mind the ring of lava around the nest: use the 4 bridges.")),
        (P + "void_mushroom", ("Le Colisée : dragon du Vide", "The Colosseum: Void Dragon"), (
            "Marais du vide. 4 tunnels mènent à l'arène. Sous les gradins, une galerie fait tout le tour avec 16 cellules (2 gros coffres) : tu "
            "y es à l'abri du dragon. Fais les cellules d'abord, le combat ensuite.",
            "Void marsh. 4 tunnels lead to the arena. Under the stands a gallery runs all the way round with 16 cells (2 big chests): the "
            "dragon leaves you alone there. Do the cells first, then the fight.")),
        (P + "sanctuary_key", ("La Cathédrale volante : le Gardien", "The Flying Cathedral: the Guardian"), (
            "Au-dessus des champs de cristaux. Une route monte dans les airs depuis le côté est. 4 ponts mènent à 4 clochers : monte à "
            "l'échelle, le gros coffre est tout en haut. Prends-les avant d'utiliser la clé sur l'autel.",
            "Above the crystal fields. A road climbs through the air from the east side. 4 bridges lead to 4 bell towers: climb the ladder, the "
            "big chest is at the top. Take them before you use the key on the altar.")),
    ]),
    ("biomes", P + "aurorite_cluster", ("Les 7 biomes", "The 7 biomes"), [
        (P + "chorus_bloom", "biomes.chorus_forest"), (P + "aurorite_cluster", "biomes.crystal_fields"), (P + "void_mushroom", "biomes.void_marsh"),
        (P + "veiled_obsidian", "biomes.obsidian_desert"), (P + "frozen_star", "biomes.star_glacier"), (P + "amber_block", "biomes.amber_grove"),
        (P + "ember_shard", "biomes.ember_wastes")]),
    ("relics", P + "star_spyglass", ("Les reliques", "The relics"), [
        (P + "void_amulet", "relics.crypt"), (P + "ray_feather", "relics.shipwreck"), (P + "frost_bow", "relics.frost_temple"),
        (P + "runic_hammer", "relics.forge"), (P + "star_spyglass", "relics.observatory"), (P + "ember_heart", "relics.ember_altar"),
        (P + "amber_honey", "relics.amber_hive"), (P + "golden_chorus_fruit", "relics.greenhouse"), (M + "arrow", "relics.watchtower")]),
    ("creatures", M + "iron_sword", ("Les monstres", "The monsters"), [
        (P + f"{name}_spawn_egg", f"creatures.{name}") for name in
        ("void_ray", "crystal_enderman", "void_creeper", "obsidian_beetle", "frost_stalker", "cinder_wraith", "amber_golem")]),
    ("building", P + "builder_bricks", ("Construire", "Building"), [
        (P + "builder_bricks", "building.builders"),
        (P + "chorus_log", ("Bois de chorus", "Chorus wood"), (
            "Un bois violet qui ne brûle pas. Coupe les chorus géants de la forêt de chorus, ou fabrique-le : 9 fruits de chorus = 2 tiges.",
            "A purple wood that does not burn. Cut the giant chorus of the chorus forest, or craft it: 9 chorus fruit = 2 logs.")),
        (P + "aurorite_lamp", "building.light"), (P + "polished_end_stone", "building.stone")]),
]
