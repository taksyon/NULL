# Poly Haven sources

These files are derived from [Poly Haven assets released under CC0](https://polyhaven.com/license). The dedication is [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/). The credits below are retained for provenance.

| Asset | Creator | Use in The Spire |
| --- | --- | --- |
| [Asphalt 02](https://polyhaven.com/a/asphalt_02) | Rob Tuytel | Wet street, 3 m repeat |
| [Concrete Panels](https://polyhaven.com/a/concrete_panels) | Amal Kumar | Structural walls, 8 m repeat |
| [Blue Metal Plate](https://polyhaven.com/a/blue_metal_plate) | Rob Tuytel | Decks and platforms, 2.5 m repeat |
| [Brown Leather](https://polyhaven.com/a/brown_leather) | Rob Tuytel | Gloves, wrist liners and undersuits, dyed blue-black at runtime |
| [Portable Generator](https://polyhaven.com/a/portable_generator) | James Ray Cock | Street and roof equipment |
| [Barrel 03](https://polyhaven.com/a/barrel_03) | Serhii Khromov | Street equipment |
| [Concrete Wall 008](https://polyhaven.com/a/concrete_wall_008) | Dario Barresi, Charlotte Baglioni | Structural walls, station, roof |
| [Painted Plaster Wall](https://polyhaven.com/a/painted_plaster_wall) | Amal Kumar | Office walls and ceilings |
| [Marble 01](https://polyhaven.com/a/marble_01) | Rob Tuytel | Counters, columns, planters |
| [Dirty Carpet](https://polyhaven.com/a/dirty_carpet) | Rohit Seervi | Office carpet, soil, bedding |
| [Smoked Walnut Veneer](https://polyhaven.com/a/smoked_walnut_veneer) | Jenelle van Heerden | Executive floors, walls and desks |
| [Marble Tiles](https://polyhaven.com/a/marble_tiles) | Charlotte Baglioni | Laboratory floors, platform |
| [Long White Tiles](https://polyhaven.com/a/long_white_tiles) | Jenelle van Heerden, Sergej Majboroda | Station columns |
| [Brick Wall 10](https://polyhaven.com/a/brick_wall_10) | Dimitrios Savva | Station and maintenance tunnels |
| [Metal Grate Rusty](https://polyhaven.com/a/metal_grate_rusty) | Rob Tuytel, Dimitrios Savva | Catwalks and lift floors |
| [Metal Plate 02](https://polyhaven.com/a/metal_plate_02) | Rob Tuytel | Doors, frames, machines |
| [Leather White](https://polyhaven.com/a/leather_white) | Rob Tuytel | Seats and couches |
| [Corrugated Iron 02](https://polyhaven.com/a/corrugated_iron_02) | Jenelle van Heerden, Sergej Majboroda | Containers, stalls, housings |

[The catalog](../catalog.json) records source URLs, published checksums, sizes, authors and dimensions. Source assets are stored in their original form. The runtime uses repacked texture channels and baked, optimized static triangles. The generator's transparent dial cover is omitted. Material colors and lighting are adjusted in the game shaders.

## Floors, walls and dirt

Photographed materials and masks of dirt from [Poly Haven](https://polyhaven.com) and [ambientCG](https://ambientcg.com), all [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). `tools/pack_surfaces.py` packs them into `packed/skins.nsk` and `packed/soil.nsl`. The [list](../surfaces.json) holds addresses, sizes and checksums.

| Asset | Creator | Use |
| --- | --- | --- |
| [concrete floor worn 001](https://polyhaven.com/a/concrete_floor_worn_001) | Dimitrios Savva, Rico Cilliers | Concrete floors |
| [plastered wall 04](https://polyhaven.com/a/plastered_wall_04) | Rob Tuytel | Walls, plaster ceilings, glazed tiles |
| [concrete wall 009](https://polyhaven.com/a/concrete_wall_009) | Charlotte Baglioni | Concrete walls |
| [green metal rust](https://polyhaven.com/a/green_metal_rust) | Rob Tuytel | Painted metal |
| [Carpet015](https://ambientcg.com/view?id=Carpet015) | Lennart Demes (ambientCG) | Carpet tiles, cloth of partitions |
| [linoleum brown](https://polyhaven.com/a/linoleum_brown) | Rob Tuytel | Vinyl tiles, plates of the raised floor |
| [red brick 03](https://polyhaven.com/a/red_brick_03) | Rob Tuytel | Bricks, cut apart and laid anew |
| [Metal055A](https://ambientcg.com/view?id=Metal055A) | Lennart Demes (ambientCG) | Bare metal |
| [herringbone parquet](https://polyhaven.com/a/herringbone_parquet) | Jenelle van Heerden, Sergej Majboroda | Garden floor |
| [SurfaceImperfections014](https://ambientcg.com/view?id=SurfaceImperfections014) | Lennart Demes (ambientCG) | Trodden dirt |
| [SurfaceImperfections012](https://ambientcg.com/view?id=SurfaceImperfections012) | Lennart Demes (ambientCG) | Splashes |
| [SurfaceImperfections001](https://ambientcg.com/view?id=SurfaceImperfections001) | Lennart Demes (ambientCG) | Blotches |
| [SurfaceImperfections008](https://ambientcg.com/view?id=SurfaceImperfections008) | Lennart Demes (ambientCG) | Large stains, damp, pools |
| [Leaking016C](https://ambientcg.com/view?id=Leaking016C) | Lennart Demes (ambientCG) | Runs of water |
| [PaintedMetal004](https://ambientcg.com/view?id=PaintedMetal004) | Lennart Demes (ambientCG) | Chipped paint |
| [Fingerprints002](https://ambientcg.com/view?id=Fingerprints002) | Lennart Demes (ambientCG) | Greasy hands |
| [Scratches002](https://ambientcg.com/view?id=Scratches002) | Lennart Demes (ambientCG) | Scratches |
| [PaintedMetal012](https://ambientcg.com/view?id=PaintedMetal012) | Lennart Demes (ambientCG) | Flaking paint, rust |
| [Scratches003](https://ambientcg.com/view?id=Scratches003) | Lennart Demes (ambientCG) | Hair cracks |
| [Smear002](https://ambientcg.com/view?id=Smear002) | Lennart Demes (ambientCG) | Traces of wiping |
| [SurfaceImperfections013](https://ambientcg.com/view?id=SurfaceImperfections013) | Lennart Demes (ambientCG) | Crumbs |

## Furniture, cloth and litter

123 models and materials from [Poly Haven](https://polyhaven.com), all [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). `tools/pack_clutter.py` simplifies them and packs them into `packed/clutter.ncl`. The [list](../clutter.json) holds addresses, sizes and checksums. `packed/relief.ndh` is made from the displacement maps of the materials above.

| Asset | Creator |
| --- | --- |
| [BarberShopChair 01](https://polyhaven.com/a/BarberShopChair_01) | Fernando Quinn |
| [Camera 01](https://polyhaven.com/a/Camera_01) | Rajil Jose Macatangay |
| [CashRegister 01](https://polyhaven.com/a/CashRegister_01) | Joe Seabuhr |
| [CoffeeCart 01](https://polyhaven.com/a/CoffeeCart_01) | Joe Seabuhr |
| [GothicCommode 01](https://polyhaven.com/a/GothicCommode_01) | Kirill Sannikov |
| [Megaphone 01](https://polyhaven.com/a/Megaphone_01) | Ethan Simon-Law |
| [Ottoman 01](https://polyhaven.com/a/Ottoman_01) | Caspian Fortune |
| [SchoolChair 01](https://polyhaven.com/a/SchoolChair_01) | Ethan Place |
| [Television 01](https://polyhaven.com/a/Television_01) | Gabriel Radić |
| [WetFloorSign 01](https://polyhaven.com/a/WetFloorSign_01) | Fran Calvente |
| [alarm clock 01](https://polyhaven.com/a/alarm_clock_01) | Yann Kervran, James Ray Cock |
| [anthurium botany 01](https://polyhaven.com/a/anthurium_botany_01) | Rob Tuytel, Rico Cilliers |
| [antique katana 01](https://polyhaven.com/a/antique_katana_01) | Tal Swicegood |
| [barrel stove](https://polyhaven.com/a/barrel_stove) | MP |
| [binder notebook](https://polyhaven.com/a/binder_notebook) | DaDrood |
| [book encyclopedia set 01](https://polyhaven.com/a/book_encyclopedia_set_01) | John Malcolm |
| [boombox](https://polyhaven.com/a/boombox) | Thomas Paul Mouilleron |
| [brass candleholders](https://polyhaven.com/a/brass_candleholders) | Tina |
| [brass vase 02](https://polyhaven.com/a/brass_vase_02) | Rico Cilliers |
| [bronze shark statue](https://polyhaven.com/a/bronze_shark_statue) | Tina |
| [calathea orbifolia 01](https://polyhaven.com/a/calathea_orbifolia_01) | Rob Tuytel, Rico Cilliers |
| [cardboard box 01](https://polyhaven.com/a/cardboard_box_01) | Rahul Chaudhary |
| [cassette player](https://polyhaven.com/a/cassette_player) | Oday Abuzaeed |
| [cement bag](https://polyhaven.com/a/cement_bag) | PierreB3D |
| [ceramic vase 01](https://polyhaven.com/a/ceramic_vase_01) | James Ray Cock |
| [chemistry set](https://polyhaven.com/a/chemistry_set) | Jiří Ptáček |
| [chess set](https://polyhaven.com/a/chess_set) | Riley Queen |
| [chinese screen panels](https://polyhaven.com/a/chinese_screen_panels) | Kirill Sannikov |
| [circuit board](https://polyhaven.com/a/circuit_board) | Benny Weimer |
| [classic laptop](https://polyhaven.com/a/classic_laptop) | Arrangemonk |
| [clipboard](https://polyhaven.com/a/clipboard) | ProgrammerOnCoffee |
| [concrete cat statue](https://polyhaven.com/a/concrete_cat_statue) | Rico Cilliers, Riley Queen |
| [concrete road barrier](https://polyhaven.com/a/concrete_road_barrier) | Amal Kumar |
| [covered car](https://polyhaven.com/a/covered_car) | MP |
| [dartboard](https://polyhaven.com/a/dartboard) | Satyaki Mandal |
| [desk lamp arm 01](https://polyhaven.com/a/desk_lamp_arm_01) | Yann Kervran, Kuutti Siitonen |
| [dining chair 02](https://polyhaven.com/a/dining_chair_02) | James Ray Cock |
| [drawer cabinet](https://polyhaven.com/a/drawer_cabinet) | Ulan Cabanilla |
| [electric stove](https://polyhaven.com/a/electric_stove) | Kuutti Siitonen |
| [exterior aircon unit](https://polyhaven.com/a/exterior_aircon_unit) | Monsta3D |
| [fern 02](https://polyhaven.com/a/fern_02) | Rob Tuytel, Rico Cilliers |
| [fire alarm](https://polyhaven.com/a/fire_alarm) | Slinc |
| [fire hydrant](https://polyhaven.com/a/fire_hydrant) | Gonçalo Felício |
| [flood lights](https://polyhaven.com/a/flood_lights) | James Ray Cock |
| [gothic statue](https://polyhaven.com/a/gothic_statue) | Benny Weimer |
| [hand truck](https://polyhaven.com/a/hand_truck) | Mutanzom3D |
| [hanging picture frame 01](https://polyhaven.com/a/hanging_picture_frame_01) | James Ray Cock |
| [hanging picture frame 02](https://polyhaven.com/a/hanging_picture_frame_02) | James Ray Cock |
| [hanging picture frame 03](https://polyhaven.com/a/hanging_picture_frame_03) | James Ray Cock |
| [horse head](https://polyhaven.com/a/horse_head) | Tina |
| [industrial microscope](https://polyhaven.com/a/industrial_microscope) | Lukas Walzer |
| [industrial pastic container](https://polyhaven.com/a/industrial_pastic_container) | Galo Benivegna |
| [industrial storage cart](https://polyhaven.com/a/industrial_storage_cart) | Jule Bielitz |
| [katana stand 01](https://polyhaven.com/a/katana_stand_01) | Rico Cilliers |
| [korean fire extinguisher 01](https://polyhaven.com/a/korean_fire_extinguisher_01) | UM JOORIN |
| [korean public payphone 01](https://polyhaven.com/a/korean_public_payphone_01) | UM JOORIN |
| [long life food](https://polyhaven.com/a/long_life_food) | Mia Pecina Zorko |
| [marble bust 01](https://polyhaven.com/a/marble_bust_01) | Rico Cilliers |
| [medical box](https://polyhaven.com/a/medical_box) | Ulan Cabanilla |
| [metal jerrycan green](https://polyhaven.com/a/metal_jerrycan_green) | Ulan Cabanilla |
| [metal office desk](https://polyhaven.com/a/metal_office_desk) | Ulan Cabanilla |
| [metal stool 01](https://polyhaven.com/a/metal_stool_01) | Ulan Cabanilla |
| [metal stool 03](https://polyhaven.com/a/metal_stool_03) | Flo Tasser |
| [metal tool chest](https://polyhaven.com/a/metal_tool_chest) | Yann Kervran, John Hutcheson |
| [metal toolbox](https://polyhaven.com/a/metal_toolbox) | Mateusz Sadek |
| [metal trash can](https://polyhaven.com/a/metal_trash_can) | GurJas Studios |
| [mid century lounge chair](https://polyhaven.com/a/mid_century_lounge_chair) | Kuutti Siitonen |
| [modern arm chair 01](https://polyhaven.com/a/modern_arm_chair_01) | Vibrant Nordic |
| [modern coffee table 01](https://polyhaven.com/a/modern_coffee_table_01) | Amin |
| [modified thermos](https://polyhaven.com/a/modified_thermos) | Alex Weber |
| [mousetrap](https://polyhaven.com/a/mousetrap) | GreenPixel |
| [office notepads](https://polyhaven.com/a/office_notepads) | Ulan Cabanilla |
| [old bed frame](https://polyhaven.com/a/old_bed_frame) | Luca B |
| [old drill press](https://polyhaven.com/a/old_drill_press) | Harsh Vardhan Singh |
| [old gas mask](https://polyhaven.com/a/old_gas_mask) | Michał Wiśniewski |
| [old military compressor](https://polyhaven.com/a/old_military_compressor) | Brian Speight |
| [old tyre](https://polyhaven.com/a/old_tyre) | MP |
| [ornate mirror 01](https://polyhaven.com/a/ornate_mirror_01) | James Ray Cock |
| [pachira aquatica 01](https://polyhaven.com/a/pachira_aquatica_01) | Rob Tuytel, Rico Cilliers |
| [plastic broom](https://polyhaven.com/a/plastic_broom) | L |
| [plastic crate 02](https://polyhaven.com/a/plastic_crate_02) | Fabi_G |
| [plastic monobloc chair 01](https://polyhaven.com/a/plastic_monobloc_chair_01) | Kuutti Siitonen |
| [poly wool herringbone](https://polyhaven.com/a/poly_wool_herringbone) | colormass, Rico Cilliers |
| [portable searchlight](https://polyhaven.com/a/portable_searchlight) | Elijah Cragg |
| [potted plant 01](https://polyhaven.com/a/potted_plant_01) | Rico Cilliers |
| [potted plant 02](https://polyhaven.com/a/potted_plant_02) | Rico Cilliers |
| [power box 01](https://polyhaven.com/a/power_box_01) | Rico Cilliers, Yann Kervran |
| [projector screen](https://polyhaven.com/a/projector_screen) | PeterM |
| [propane tank](https://polyhaven.com/a/propane_tank) | Slinc |
| [retro multimeter](https://polyhaven.com/a/retro_multimeter) | elli moeller |
| [rough linen](https://polyhaven.com/a/rough_linen) | colormass, Rico Cilliers |
| [rubber boots](https://polyhaven.com/a/rubber_boots) | L |
| [rubber duck toy](https://polyhaven.com/a/rubber_duck_toy) | Plat251 |
| [security camera 02](https://polyhaven.com/a/security_camera_02) | Garrison Gager, Yann Kervran |
| [side table 01](https://polyhaven.com/a/side_table_01) | James Ray Cock |
| [sofa 02](https://polyhaven.com/a/sofa_02) | Kirill Sannikov |
| [spray paint bottles 02](https://polyhaven.com/a/spray_paint_bottles_02) | Riley Queen |
| [standing picture frame 01](https://polyhaven.com/a/standing_picture_frame_01) | James Ray Cock |
| [stationery supplies](https://polyhaven.com/a/stationery_supplies) | Mateusz Sadek |
| [steel frame shelves 01](https://polyhaven.com/a/steel_frame_shelves_01) | James Ray Cock |
| [street rat](https://polyhaven.com/a/street_rat) | Sean Buckley |
| [tea set 01](https://polyhaven.com/a/tea_set_01) | James Ray Cock, Rico Cilliers, Jurita Burger |
| [television 02](https://polyhaven.com/a/television_02) | Benny Weimer |
| [throw pillows 01](https://polyhaven.com/a/throw_pillows_01) | Serhii Khromov |
| [tool cart](https://polyhaven.com/a/tool_cart) | Savva Zakharov |
| [trashbag](https://polyhaven.com/a/trashbag) | Benny Weimer |
| [utility box 01](https://polyhaven.com/a/utility_box_01) | James Ray Cock |
| [utility box 02](https://polyhaven.com/a/utility_box_02) | James Ray Cock |
| [velour velvet](https://polyhaven.com/a/velour_velvet) | colormass, Rico Cilliers |
| [vintage day bed](https://polyhaven.com/a/vintage_day_bed) | Aron Łyczek |
| [vintage electric kettle](https://polyhaven.com/a/vintage_electric_kettle) | SV Garip |
| [vintage grandfather clock 01](https://polyhaven.com/a/vintage_grandfather_clock_01) | Yann Kervran, James Ray Cock |
| [vintage microwave](https://polyhaven.com/a/vintage_microwave) | Adam Nekola |
| [vintage suitcase](https://polyhaven.com/a/vintage_suitcase) | Maximilian Schuster |
| [wall clock](https://polyhaven.com/a/wall_clock) | PierreB3D |
| [water manhole cover](https://polyhaven.com/a/water_manhole_cover) | Raunox |
| [wheelchair 01](https://polyhaven.com/a/wheelchair_01) | Garreth Dean |
| [wine bottles 01](https://polyhaven.com/a/wine_bottles_01) | Rico Cilliers, Jurita Burger |
| [wooden bookshelf worn](https://polyhaven.com/a/wooden_bookshelf_worn) | Ulan Cabanilla |
| [wooden ladder](https://polyhaven.com/a/wooden_ladder) | Miroslav Turura |
| [wooden military crate](https://polyhaven.com/a/wooden_military_crate) | Prabhjinder Singh |
| [wooden picnic table](https://polyhaven.com/a/wooden_picnic_table) | Ulan Cabanilla |
| [worn metal rack](https://polyhaven.com/a/worn_metal_rack) | Luca B |

## Façades

8 façade materials by [Lennart Demes, ambientCG](https://ambientcg.com), [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/): [Facade023B](https://ambientcg.com/view?id=Facade023B), [Facade023C](https://ambientcg.com/view?id=Facade023C), [Facade021C](https://ambientcg.com/view?id=Facade021C), [Facade022B](https://ambientcg.com/view?id=Facade022B), [Facade022C](https://ambientcg.com/view?id=Facade022C), [Facade024C](https://ambientcg.com/view?id=Facade024C), [Facade025C](https://ambientcg.com/view?id=Facade025C), [Facade009](https://ambientcg.com/view?id=Facade009). They are packed into `packed/facade_*.nfc`.

## Paintings

Photographs published by the [Metropolitan Museum of Art](https://www.metmuseum.org/about-the-met/policies-and-documents/open-access) as Open Access, [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).

| Painting | Artist | Date |
| --- | --- | --- |
| [Island of the Dead](https://www.metmuseum.org/art/collection/search/435683) | Arnold Böcklin | 1880 |
| [Two Men Contemplating the Moon](https://www.metmuseum.org/art/collection/search/438417) | Caspar David Friedrich | ca. 1825–30 |
| [Still Life with a Skull and a Writing Quill](https://www.metmuseum.org/art/collection/search/435904) | Pieter Claesz | 1628 |
| [Vanitas Still Life](https://www.metmuseum.org/art/collection/search/436485) | Jacques de Gheyn II | 1603 |
| [Self-Portrait](https://www.metmuseum.org/art/collection/search/437397) | Rembrandt (Rembrandt van Rijn) | 1660 |
| [View of Toledo](https://www.metmuseum.org/art/collection/search/436575) | El Greco (Domenikos Theotokopoulos) | ca. 1599–1600 |
| [The Death of Socrates](https://www.metmuseum.org/art/collection/search/436105) | Jacques Louis David | 1787 |
| [Moonlight, Strandgade 30](https://www.metmuseum.org/art/collection/search/441933) | Vilhelm Hammershøi | 1900–1906 |
| [The Fortune-Teller](https://www.metmuseum.org/art/collection/search/436838) | Georges de La Tour | probably 1630s |
| [Juan de Pareja (ca. 1608–1670)](https://www.metmuseum.org/art/collection/search/437869) | Velázquez (Diego Rodríguez de Silva y Velázquez) | 1650 |
| [Wheat Fields](https://www.metmuseum.org/art/collection/search/437549) | Jacob van Ruisdael | ca. 1670 |

## Lettering

Posters, graffiti and neon signs are our own drawings, and so are the papers, screens and signs of the lobby and the offices (`tools/shape_ground.py`). The typefaces in them, and Barlow Condensed on the screen displays, are open:

- [SIL Open Font License 1.1](fonts-OFL.txt): Barlow Condensed, Anton, Bebas Neue, Rubik Wet Paint, Sedgwick Ave Display, Tilt Neon, Monoton, Sacramento, Dela Gothic One, Michroma. Ship the licence with `packed/font.nfn`.
- [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0): Permanent Marker and Rock Salt by Font Diner, Special Elite by Astigmatic.
- [Bitstream Vera licence](https://dejavu-fonts.github.io/License.html): DejaVu Sans Mono, on screens and labels of the laboratories and the archive. The game contains only pictures of it.

## Voices

Conversations are spoken by [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M) by hexgrad, [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0). Short calls of the guards come from [Piper](https://huggingface.co/rhasspy/piper-voices) voices trained on public domain or CC0 recordings. The [list](../voices.json) names each one. The game contains only the finished recordings, not the voice models.

## Sound effects

Every recording listed here is dedicated to the public domain under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/), so no credit is owed. The people who made them are listed anyway. NULL trims, retimes, filters and layers the recordings. The [audio manifest](../sounds.json) holds the page, download address, size and checksum of each file. The checksums prove that a file is the one listed here. They are not signatures by the authors.

### The grand piano

66 notes of [Grand Piano, Steinway B](https://github.com/sgossner/VCSL/tree/master/Chordophones/Zithers/Grand%20Piano%2C%20Steinway%20B) from the Versilian Community Sample Library by Versilian Studios, [CC0 1.0](https://github.com/sgossner/VCSL/blob/master/LICENSE). `tools/pack_piano.py` packs them into `sfx/piano.bin`. The [list](../piano.json) holds addresses, sizes and checksums. The instrument in the game has a maker of its own, who never existed.

### Freesound

These 160 recordings are by users of [Freesound](https://freesound.org). The files come from [FSD50K](https://zenodo.org/records/4060432), a collection of Freesound recordings published by the site's own research group, through a [file by file copy](https://huggingface.co/datasets/Fhrozen/FSD50k). Titles, authors and the CC0 dedication are taken from the collection's official metadata, which records the licence of every clip. The files were compared with the checksums in the original archives.

| Recording | Author | File in `source/sounds/freesound` | Heard in |
| --- | --- | --- | --- |
| [Adding Machine Hand Crank](https://freesound.org/people/weaveofkev/sounds/396467/) | weaveofkev | `adding_machine` | lure |
| [Air Explosion.wav](https://freesound.org/people/1histori/sounds/401609/) | 1histori | `air_burst` | blink, boost |
| [Bundeswehr Bag, Light, Heavy Movement, PROCESSED, 24bit96kHz_003.wav](https://freesound.org/people/Michael%20Klier/sounds/264653/) | Michael Klier | `bag_movement` | heave, mantle, pickup, tackle, plunge, draw |
| [Balloon-Burst-01.wav](https://freesound.org/people/Gniffelbaf/sounds/82109/) | Gniffelbaf | `balloon_1` | blink, glitch, well_push, well_pull |
| [Balloon-Burst-04.wav](https://freesound.org/people/Gniffelbaf/sounds/82116/) | Gniffelbaf | `balloon_4` | blink, rift, well_push |
| [Fast Sword Swing Sound](https://freesound.org/people/qubodup/sounds/60004/) | qubodup | `bamboo_swing_1` | blink, power, toss, kindle, well_push, well_pull |
| [Swosh Sword Swing](https://freesound.org/people/qubodup/sounds/59992/) | qubodup | `bamboo_swing_2` | blink |
| [Swoosh 15 Windy](https://freesound.org/people/qubodup/sounds/60002/) | qubodup | `bamboo_swing_3` | blink, power, toss, overclock_off |
| [bike_click2.wav](https://freesound.org/people/ChemiCatz/sounds/267908/) | ChemiCatz | `bike_click` | switch, arc_off, objective, denied |
| [Explosive.flac](https://freesound.org/people/qubodup/sounds/189778/) | qubodup | `blast_ied` | blast, well_push |
| [Explosive](https://freesound.org/people/qubodup/sounds/162265/) | qubodup | `blast_ordnance` | blast |
| [Body fall_02.wav](https://freesound.org/people/Adam_N/sounds/346694/) | Adam_N | `body_fall_2` | body |
| [Body fall_04.wav](https://freesound.org/people/Adam_N/sounds/346692/) | Adam_N | `body_fall_4` | slam, body |
| [BodyFall.wav](https://freesound.org/people/000600/sounds/187136/) | 000600 | `body_thump` | slam, body, tackle |
| [SingleBullet1.wav](https://freesound.org/people/BMacZero/sounds/94122/) | BMacZero | `bullet_load` | vector |
| [thump (on carpet)](https://freesound.org/people/animationIsaac/sounds/133282/) | animationIsaac | `carpet_fall` | body |
| [charger_port_insert.wav](https://freesound.org/people/vacuumfan7072/sounds/265755/) | vacuumfan7072 | `charger_insert` | pickup |
| [metal clips and climbing gear handling ext rattling strap dummy victim to gurney for air lift rescue.flac](https://freesound.org/people/kyles/sounds/405043/) | kyles | `climbing_gear` | slam, body |
| [38.wav](https://freesound.org/people/adcbicycle/sounds/14186/) | adcbicycle | `cloth_slide` | slide, pickup |
| [Factory_Crane_Bang.wav](https://freesound.org/people/mickyman5000/sounds/340632/) | mickyman5000 | `crane_bang` | lift_stop |
| [Factory_Crane_Roll.wav](https://freesound.org/people/mickyman5000/sounds/340634/) | mickyman5000 | `crane_roll` | lift_go, lift_stop |
| [Dull Decompression Punch Impact Explodes 96kHz](https://freesound.org/people/qubodup/sounds/71274/) | qubodup | `decompression` | blink, overclock_off, rift, well_push, well_pull |
| [Deep Thumps.wav](https://freesound.org/people/eardeer/sounds/400997/) | eardeer | `deep_thumps` | blink, guard, power, vector, arc_on, powder, burst, overclock_on, overclock_off, blackout_on, blackout_off, blast, glitch, rift, well_push, well_pull, boost |
| [Drill_Hammer_Mode_Switch.wav](https://freesound.org/people/mickyman5000/sounds/340520/) | mickyman5000 | `drill_switch` | switch, power, arc_on, overclock_off, blackout_on, blackout_off |
| [elevator door close 1](https://freesound.org/people/Yoyodaman234/sounds/257900/) | Yoyodaman234 | `elevator_door` | door_shut |
| [VSH-43-fist-kick-short.wav](https://freesound.org/people/newagesoup/sounds/369084/) | newagesoup | `fist_kick_1` | contact, slam, dent, thud, mantle, parry, hurt, body, tackle |
| [VSH-44-fist-kick-short.wav](https://freesound.org/people/newagesoup/sounds/369104/) | newagesoup | `fist_kick_2` | contact, slam, dent, thud, mantle, parry, hurt, tackle |
| [Camera Flash_Crackle_Near_Mono.wav](https://freesound.org/people/_stubb/sounds/406614/) | _stubb | `flash_crackle` | arc_on, arc_off, spark |
| [vivitar 2800d flash - moving parts.wav](https://freesound.org/people/Anthousai/sounds/337230/) | Anthousai | `flash_switches` | switch, lens |
| [glass-shattering_01.ogg](https://freesound.org/people/C_Rogers/sounds/203375/) | C_Rogers | `glass_shatter_1` | glass |
| [glass-shattering_02.ogg](https://freesound.org/people/C_Rogers/sounds/203374/) | C_Rogers | `glass_shatter_2` | glass |
| [glass-shattering_04.ogg](https://freesound.org/people/C_Rogers/sounds/203372/) | C_Rogers | `glass_shatter_4` | glass |
| [Glass_Smash.wav](https://freesound.org/people/Brokenphono/sounds/343756/) | Brokenphono | `glass_smashes` | glass |
| [PUNCH-BOXING-02.wav](https://freesound.org/people/newagesoup/sounds/348243/) | newagesoup | `glove_punch` | clang, seize, slam, hurt, plunge, draw |
| [Thump; close.wav](https://freesound.org/people/TylerAM/sounds/389665/) | TylerAM | `ground_thump` | slam, body |
| [Gym Lights Powering Up](https://freesound.org/people/OBXJohn/sounds/262510/) | OBXJohn | `gym_lights` | power, overclock_on, breaker_on, loop_mains, loop_tubes |
| [Siren ( Carpeted Hallway Direct ).wav](https://freesound.org/people/JohnLaVine333/sounds/405592/) | JohnLaVine333 | `hallway_siren` | alarm |
| [Hand_Crane_On_Off_1.wav](https://freesound.org/people/mickyman5000/sounds/340709/) | mickyman5000 | `hand_crane_switch` | lift_go |
| [hand slides- zipper](https://freesound.org/people/morganveilleux/sounds/389995/) | morganveilleux | `hand_slides` | haul, slide, rung, step_duct_soft |
| [Power_Hose_Gen_Turn_On_Off.wav](https://freesound.org/people/mickyman5000/sounds/340718/) | mickyman5000 | `hose_generator` | power, overclock_on, overclock_off, breaker_on, breaker_off |
| [Hydrophone drain sink metal kitchen suck.wav](https://freesound.org/people/JavierZumer/sounds/422655/) | JavierZumer | `hydrophone_drain` | blackout_on |
| [inhale](https://freesound.org/people/inseedee/sounds/394732/) | inseedee | `inhale` | overclock_on, blackout_off |
| [Lock rattle 1.wav](https://freesound.org/people/Adam_N/sounds/164649/) | Adam_N | `lock_rattle` | denied |
| [Laser_Machine_Lateral_Shift.wav](https://freesound.org/people/mickyman5000/sounds/340645/) | mickyman5000 | `machine_shift_1` | door_open, door_shut |
| [Laser_Machine_Diagonal_Shift.wav](https://freesound.org/people/mickyman5000/sounds/340697/) | mickyman5000 | `machine_shift_2` | door_open |
| [Laser_Machine_Diagonal_Shift_2.wav](https://freesound.org/people/mickyman5000/sounds/340696/) | mickyman5000 | `machine_shift_3` | door_shut |
| [Knife Stab.wav](https://freesound.org/people/neilsher/sounds/411743/) | neilsher | `melon_stabs` | contact, slam |
| [door metal big heavy close kinda slam thud echo offmic.wav](https://freesound.org/people/kyles/sounds/406197/) | kyles | `metal_door` | power, door_shut, lift_go, lift_stop, breaker_on, breaker_off |
| [Metal Object Soft Hits.aif](https://freesound.org/people/RutgerMuller/sounds/104364/) | RutgerMuller | `metal_taps` | lure |
| [Nail_Gun.wav](https://freesound.org/people/tec%20studios/sounds/362329/) | tec studios | `nail_gun` | vector |
| [telephone_hang up_near.wav](https://freesound.org/people/_stubb/sounds/406240/) | _stubb | `phone_hang_up` | pickup, denied |
| [telephone_pick up_near_mono.wav](https://freesound.org/people/_stubb/sounds/406244/) | _stubb | `phone_pick_up` | pickup |
| [big smash with glass break.wav](https://freesound.org/people/drewkelly/sounds/171996/) | drewkelly | `printer_smash` | wreck_glass, glass |
| [Unknown Gun Firing](https://freesound.org/people/AugustSandberg/sounds/231247/) | AugustSandberg | `range_shots` | guard |
| [Single Shots, Bursts at Shooting Range 01](https://freesound.org/people/qubodup/sounds/161969/) | qubodup | `range_single_shots` | guard |
| [Ratchet_Triple_Click_Slow.wav](https://freesound.org/people/mickyman5000/sounds/340577/) | mickyman5000 | `ratchet` | lure |
| [singing bowl - single strike 4](https://freesound.org/people/s-light/sounds/411481/) | s-light | `singing_bowl` | objective |
| [splat.ogg](https://freesound.org/people/gprosser/sounds/360942/) | gprosser | `splat` | contact |
| [staple gun shooting.wav](https://freesound.org/people/aerror/sounds/328768/) | aerror | `staple_gun` | vector |
| [Bathtub Submerge.wav](https://freesound.org/people/Glitchedtones/sounds/322391/) | Glitchedtones | `submerge` | blackout_on, blackout_off |
| [Sword_Clash (12).wav](https://freesound.org/people/JohnBuhr/sounds/326782/) | JohnBuhr | `sword_clash_12` | clang, parry |
| [Sword_Clash (22).wav](https://freesound.org/people/JohnBuhr/sounds/326838/) | JohnBuhr | `sword_clash_22` | clang, parry |
| [Sword_Clash (38).wav](https://freesound.org/people/JohnBuhr/sounds/326851/) | JohnBuhr | `sword_clash_38` | clang, parry |
| [Sword_Clash (46).wav](https://freesound.org/people/JohnBuhr/sounds/326795/) | JohnBuhr | `sword_clash_46` | clang, parry |
| [train door open 1a](https://freesound.org/people/Yoyodaman234/sounds/341198/) | Yoyodaman234 | `train_door` | door_open, door_shut |
| [Ventilation shut down.wav](https://freesound.org/people/jokallset/sounds/395881/) | jokallset | `ventilation_off` | overclock_on, breaker_off |
| [Welding_Electric Sparks.wav](https://freesound.org/people/weaveofkev/sounds/396240/) | weaveofkev | `welding_sparks` | blink, arc_on, arc_off, breaker_on, spark, loop_arc |
| [Wing Flap (Flag Flapping) 4a](https://freesound.org/people/ani_music/sounds/244976/) | ani_music | `wing_flap` | blink |
| [ratSqueak.wav](https://freesound.org/people/Zabuhailo/sounds/143125/) | Zabuhailo | `rat_squeak` | squeak |
| [Chuột07.wav](https://freesound.org/people/SieuAmThanh/sounds/397651/) | SieuAmThanh | `rat_angry` | squeak |
| [writing - chalk - center 01.wav](https://freesound.org/people/Anthousai/sounds/398491/) | Anthousai | `chalk_scribble` | patter |
| [howl.wav](https://freesound.org/people/taure/sounds/369589/) | taure | `werewolf_howl` | howl |
| [Snar_Sniffl.wav](https://freesound.org/people/taure/sounds/369590/) | taure | `snarl_sniffle` | sniff |
| [Sniffing Dog.wav](https://freesound.org/people/ritaclare/sounds/353107/) | ritaclare | `dog_sniffing` | sniff |
| [Angry Growl](https://freesound.org/people/Matvej/sounds/157890/) | Matvej | `robot_growl` | howl, snarl |
| [Slowmo Voice Growl.wav](https://freesound.org/people/Stereo%20Surgeon/sounds/261336/) | Stereo Surgeon | `slow_growl` | snarl |
| [splat.ogg](https://freesound.org/people/gprosser/sounds/360942/) | gprosser | `wet_splat` | glue |
| [Rip quickly](https://freesound.org/people/baryy/sounds/409142/) | baryy | `quick_rip` | contact, unglue |
| [toy ratchet.wav](https://freesound.org/people/monotraum/sounds/376195/) | monotraum | `toy_ratchet` | reel |
| [bottle break.wav](https://freesound.org/people/DeezSoundzTho/sounds/407431/) | DeezSoundzTho | `bottle_break` | bottle |
| [breaking_glass.wav](https://freesound.org/people/Mystikuum/sounds/376462/) | Mystikuum | `breaking_glass` | bottle |
| [Smash.wav](https://freesound.org/people/Yin_Yang_Jake007/sounds/406112/) | Yin_Yang_Jake007 | `bottle_smash` | bottle |
| [Bottle hitting a table](https://freesound.org/people/Mikirog/sounds/331646/) | Mikirog | `bottle_on_table` | clink |
| [Small_Glass_Bottle_Wood_Floor.wav](https://freesound.org/people/tcrocker68/sounds/235602/) | tcrocker68 | `bottle_on_wood` | clink |
| [pbr_can 12 woodblock.wav](https://freesound.org/people/Ayavaron/sounds/126481/) | Ayavaron | `can_hit` | can, douse, powder, burst |
| [20131119_Tapping Beer Can_ZoomH6XY.wav](https://freesound.org/people/Soundscape_Leuphana/sounds/210083/) | Soundscape_Leuphana | `can_taps` | can |
| [Aluminum Can 3.wav](https://freesound.org/people/ingudios/sounds/119462/) | ingudios | `can_crinkle` | can |
| [Steam](https://freesound.org/people/altfuture/sounds/174628/) | altfuture | `steam_leak` | loop_steam |
| [Air Hiss](https://freesound.org/people/josepharaoh99/sounds/367125/) | josepharaoh99 | `air_hiss` | vector, burst, boost |
| [fire_crackling_oven.WAV](https://freesound.org/people/Fasolt/sounds/91114/) | Fasolt | `fire_oven` | kindle, loop_fire |
| [sizzle1-water-into-hot-pan.wav](https://freesound.org/people/davidh4976/sounds/405756/) | davidh4976 | `water_on_hot_pan` | douse |
| [DSV1_SuspensfulRhodes05_G_77bpm.wav](https://freesound.org/people/Djeuphoria/sounds/428299/) | Djeuphoria | `rhodes_1` | loop_tape |
| [DSV1_SuspensfulRhodes06_G_77bpm.wav](https://freesound.org/people/Djeuphoria/sounds/428300/) | Djeuphoria | `rhodes_2` | loop_tape |
| [Car Alarm in Parking Structure.wav](https://freesound.org/people/erkanozan/sounds/51747/) | erkanozan | `car_alarm` | honk, chirp |
| [alarm bell.mp3](https://freesound.org/people/Mrtenant/sounds/418705/) | Mrtenant | `ship_bell` | loop_bell |
| [Shower running.mp3](https://freesound.org/people/Caitlin_100/sounds/365657/) | Caitlin_100 | `shower_running` | loop_shower |
| [FireExtinguisher.wav](https://freesound.org/people/Planet-Leader/sounds/155516/) | Planet-Leader | `extinguisher` | powder, puff |
| [Whoosh.wav](https://freesound.org/people/kingsrow/sounds/181577/) | kingsrow | `gas_whoosh` | ignite |
| [fire-whoosh.wav](https://freesound.org/people/hnhnh/sounds/244926/) | hnhnh | `fire_whoosh` | ignite |
| [Vending machine](https://freesound.org/people/Emma7073/sounds/250194/) | Emma7073 | `vending` | vend |
| [vendingmachine](https://freesound.org/people/Emma7073/sounds/250195/) | Emma7073 | `vending_2` | dent |
| [0005_Crystal Lamp with Swing Front.wav](https://freesound.org/people/Andreas.Mustola/sounds/84526/) | Andreas.Mustola | `chandelier_swing` | creak |
| [Steel - Chain drop](https://freesound.org/people/ldezem/sounds/386213/) | ldezem | `steel_chain_drop` | snap, wreck_scrap |
| [Steel - Combination drop short](https://freesound.org/people/ldezem/sounds/386218/) | ldezem | `steel_junk_drop` | wreck_cargo, wreck_scrap, wreck_glass |
| [Wood_Metal_Chain_Smash_Hall.aif](https://freesound.org/people/RutgerMuller/sounds/104003/) | RutgerMuller | `plank_chain_smash` | wreck_cargo |
| [guitar-twang-muted-a.wav](https://freesound.org/people/JoostDev/sounds/340293/) | JoostDev | `string_twang` | snap |
| [cemeterygate3.aif](https://freesound.org/people/celadon_noise/sounds/399453/) | celadon_noise | `iron_gate` | creak |
| [Metallic_Chain_Dropping_Onto_Wood.wav](https://freesound.org/people/mickyman5000/sounds/340534/) | mickyman5000 | `chain_on_wood` | snap, wreck_cargo |
| [modem_dial.wav](https://freesound.org/people/0ktober/sounds/188828/) | 0ktober | `modem` | glitch, rift |
| [Four_Voices_Whispering_6.wav](https://freesound.org/people/geoneo0/sounds/193812/) | geoneo0 | `whispers` | glitch |
| [voice_male_radio_who_to_engage_2.flac](https://freesound.org/people/qubodup/sounds/67669/) | qubodup | `radio_man` | glitch |
| [gasp.wav](https://freesound.org/people/iokera/sounds/414213/) | iokera | `gasp` | glitch |
| [Male Gasp 4.wav](https://freesound.org/people/jawbutch/sounds/344415/) | jawbutch | `gasp_male` | seize, plunge |
| [Scared Breathing 2.flac](https://freesound.org/people/TheCurlyOne/sounds/434548/) | TheCurlyOne | `breathing` | glitch, rift |
| [Ice Crack 1](https://freesound.org/people/j_p_higgins/sounds/262635/) | j_p_higgins | `ice_crack_1` | rift, well_push, well_pull |
| [Ice Crack 2](https://freesound.org/people/j_p_higgins/sounds/262634/) | j_p_higgins | `ice_crack_2` | rift, well_push, well_pull |
| [Ice Crack 8.wav](https://freesound.org/people/ecfike/sounds/177214/) | ecfike | `ice_crack_3` | rift, well_push, well_pull |
| [Ship groans in harbour.wav](https://freesound.org/people/jakobhandersen/sounds/73257/) | jakobhandersen | `ship_groan` | well_push, well_pull, groan |
| [Creaking Metal - With Metallic Reverb](https://freesound.org/people/EagleStealthTeam/sounds/172407/) | EagleStealthTeam | `metal_creak` | well_push, well_pull, groan |
| [Glass Bowed 04.wav](https://freesound.org/people/SinewaveLab/sounds/396536/) | SinewaveLab | `bowed_glass` | well_push, well_pull |
| [Knife Stab.wav](https://freesound.org/people/neilsher/sounds/411743/) | neilsher | `knife_stab` | plunge |
| [Metal sound 9 (knife unsheathed)](https://freesound.org/people/giddster/sounds/387957/) | giddster | `knife_drawn` | plunge, draw |
| [Spring loaded release](https://freesound.org/people/KieranKeegan/sounds/418229/) | KieranKeegan | `coil_release` | boost |
| [VSH-30-hand-slap-metal pipe-short.wav](https://freesound.org/people/newagesoup/sounds/369088/) | newagesoup | `pipe_slap_1` | rung |
| [VSH-32-hand-slap-metal pipe-short.wav](https://freesound.org/people/newagesoup/sounds/369132/) | newagesoup | `pipe_slap_2` | rung |
| [VSH-25-knuckle-thump-metal pipe-short.wav](https://freesound.org/people/newagesoup/sounds/369099/) | newagesoup | `pipe_knock` | rung |
| [VSH-13-fist-thump-metal pipe-short.wav](https://freesound.org/people/newagesoup/sounds/369110/) | newagesoup | `pipe_fist_1` | rung |
| [VSH-11-fist-thump-metal pipe-short.wav](https://freesound.org/people/newagesoup/sounds/369112/) | newagesoup | `pipe_fist_2` | rung |
| [Steel_Sheet_Banging.wav](https://freesound.org/people/mickyman5000/sounds/340495/) | mickyman5000 | `steel_sheet_1` | step_duct |
| [Steel_Sheet_Hitting.wav](https://freesound.org/people/mickyman5000/sounds/340494/) | mickyman5000 | `steel_sheet_2` | step_duct |
| [0129_Walking on Metal 1.wav](https://freesound.org/people/hello_flowers/sounds/39473/) | hello_flowers | `metal_walkway` | step_duct, step_duct_soft |
| [Boom_01.wav](https://freesound.org/people/Faulkin/sounds/336487/) | Faulkin | `hollow_boom` | step_duct, step_duct_soft |
| [Power Drill.wav](https://freesound.org/people/xxqmanxx/sounds/147019/) | xxqmanxx | `drill_run` | loop_winch |
| [Zoom Camera](https://freesound.org/people/sheepfilms/sounds/154795/) | sheepfilms | `zoom_motor` | optic_on, optic_off, optic_step |
| [MrM_OldAutoFocus_Nikon2020.wav](https://freesound.org/people/mrmccormack/sounds/116608/) | mrmccormack | `autofocus` | optic_on, optic_step |
| [Constant Wire spool.wav](https://freesound.org/people/bassoonrckr/sounds/329356/) | bassoonrckr | `wire_spool` | loop_spool |
| [snapping ruler vibration.aif](https://freesound.org/people/payattention/sounds/82801/) | payattention | `ruler_snap` | taut |
| [CameraFocusing.wav](https://freesound.org/people/Tony01726/sounds/362818/) | Tony01726 | `lens_focus` | lens |
| [electrified crickets](https://freesound.org/people/aerror/sounds/362443/) | aerror | `sizzling_transformer` | arc_pop, loop_sizzle |
| [Jet Plane Wind Noise Loop of a KC-135 Stratotanker 1.flac](https://freesound.org/people/qubodup/sounds/162417/) | qubodup | `airflow` | loop_rush |
| [barking across street.wav](https://freesound.org/people/Yuval/sounds/196127/) | Yuval | `dog_across_street` | far_dog |
| [Flashlight clicking.wav](https://freesound.org/people/Marissrar/sounds/366897/) | Marissrar | `flashlight_clicks` | flick |
| [Flat Button Clicks](https://freesound.org/people/Phil25/sounds/202909/) | Phil25 | `flat_button` | flick |
| [human grunts 3](https://freesound.org/people/Halgrimm/sounds/218895/) | Halgrimm | `grunts` | heave |
| [Jet Plane 6 (cleanest recording)](https://freesound.org/people/cliftonmcarlson/sounds/251962/) | cliftonmcarlson | `jet_overhead` | far_jet |
| [metal-knife-scrape-01.wav](https://freesound.org/people/Vehicle/sounds/319531/) | Vehicle | `knife_scrape` | clang |
| [8_Knife_Slash_H.wav](https://freesound.org/people/lmbubec/sounds/118799/) | lmbubec | `knives_hit` | clang |
| [Breathless Panting_2](https://freesound.org/people/Drkvixn91/sounds/317478/) | Drkvixn91 | `panting` | haul, heave |
| [pentax me - shutter 02.wav](https://freesound.org/people/Anthousai/sounds/337231/) | Anthousai | `shutter` | flick |
| [city_street_distant_siren.wav](https://freesound.org/people/Tgruber/sounds/93110/) | Tgruber | `siren_city` | siren_far |
| [Fire Truck Siren](https://freesound.org/people/contramundum/sounds/315758/) | contramundum | `siren_fire_truck` | siren_far |
| [City Street Ambience Daytime w/ Ambulance Siren Doppler [Florence - Italy] 02](https://freesound.org/people/Skjor1/sounds/321753/) | Skjor1 | `siren_florence` | siren_far |
| [Ambulence - WARNING LOUD](https://freesound.org/people/eaglechopper/sounds/238228/) | eaglechopper | `siren_passing` | siren_far |
| [Ambulance.aif](https://freesound.org/people/bwav/sounds/203720/) | bwav | `siren_two_tone` | siren_far |
| [13GVomackovaK_ambulance.wav](https://freesound.org/people/kristynavom98/sounds/380664/) | kristynavom98 | `siren_wail` | siren_far |
| [Woosh (stick swung in the air)](https://freesound.org/people/Dalesome/sounds/352719/) | Dalesome | `stick_swing` | razor |
| [Sword Swipes](https://freesound.org/people/Pinball_Wiz/sounds/380488/) | Pinball_Wiz | `sword_swipes` | razor, heave |
| [distant_train.wav](https://freesound.org/people/goinon/sounds/434714/) | goinon | `train_horn_far` | far_horn |
| [Tram going over a bridge (recorded from below)](https://freesound.org/people/Dominik_W/sounds/398683/) | Dominik_W | `tram_bridge` | far_train |
| [swish twig.wav](https://freesound.org/people/blukotek/sounds/254866/) | blukotek | `twig_swish` | razor |
| [swish whip.wav](https://freesound.org/people/blukotek/sounds/254871/) | blukotek | `whip_swish` | razor |
| [Vårjacka.wav](https://freesound.org/people/Ryding/sounds/97171/) | Ryding | `jacket_on` | razor, seize, haul, heave, slam |
| [Skinnjacka.wav](https://freesound.org/people/Ryding/sounds/97167/) | Ryding | `leather_jacket` | seize, haul, heave |
| [Fabric Flap.wav](https://freesound.org/people/akennedybrewer/sounds/389170/) | akennedybrewer | `fabric_flap` | razor, heave |
| [flapping cloth.wav](https://freesound.org/people/memuse/sounds/280205/) | memuse | `cloth_flapping` | loop_flap |

### OpenGameArt

| Pack | Author | Folder in `source/sounds` | Files used |
| --- | --- | --- | --- |
| [Metal footsteps on concrete](https://opengameart.org/content/metal-footsteps-on-concrete) | Named on the page | `boots/` | 8 |
| [75 CC0 breaking, falling and hit SFX](https://opengameart.org/content/75-cc0-breaking-falling-hit-sfx) | rubberduck | `break75/` | 9 |
| [Fantozzi's footsteps](https://opengameart.org/content/fantozzis-footsteps-grasssand-stone) | Named on the page | `fantozzi/` | 10 |
| [30 CC0 SFX loops](https://opengameart.org/content/30-cc0-sfx-loops) | rubberduck | `loops30/` | 1 |
| [100 CC0 metal and wood SFX](https://opengameart.org/content/100-cc0-metal-and-wood-sfx) | rubberduck | `metal100/` | 3 |
| [Female high pitched scream](https://opengameart.org/content/female-high-pitched-scream-sfx) | Named on the page | `scream_a/` | 1 |
| [Female scream](https://opengameart.org/content/female-scream-1) | Named on the page | `scream_b/` | 1 |
| [Girly scream](https://opengameart.org/content/girly-scream) | Named on the page | `scream_c/` | 1 |
| [100 CC0 SFX](https://opengameart.org/content/100-cc0-sfx) | rubberduck | `sfx100/` | 8 |
| [100 CC0 SFX 2](https://opengameart.org/content/100-cc0-sfx-2) | rubberduck | `sfx100v2/` | 4 |
| [Rain and long thunder](https://opengameart.org/content/rain-long-thunder) | Named on the page | `storm/` | 1 |
| [15 vocal male strain, hurt, pain and jump sounds](https://opengameart.org/content/15-vocal-male-strainhurtpainjump-sounds) | Named on the page | `strain/` | 6 |
| [40 CC0 water, splash and slime SFX](https://opengameart.org/content/40-cc0-water-splash-slime-sfx) | rubberduck | `water40/` | 11 |

### Kenney

| Original pack | Source files |
| --- | --- |
| [RPG Audio](https://kenney.nl/assets/rpg-audio) | `cloth2.ogg` |

This file is checked by its Git blob ID against a [pinned mirror](https://github.com/iwenzhou/kenney/tree/b7729283e47d38f203d85560cfda5b2c1fd6fc7e).

## Patrol rig

[Cesium Man](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/main/Models/CesiumMan/README.md) © 2017 Cesium, distributed through Khronos under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Retain this attribution in distributions containing the rig.

NULL repacks the skin and samples the walk animation. The game scales and poses the lower body and adds VNS materials and armor. The original GLB includes the © 2015 Cesium mark under a [separate notice](https://github.com/KhronosGroup/glTF-Sample-Assets/blob/main/LICENSES/LicenseRef-LegalMark-Cesium.txt). The packed rig omits the logo texture. See the [source manifest](../rig.json) for the download and verification data.

## People

[Microsoft Rocketbox Avatar Library](https://github.com/microsoft/Microsoft-Rocketbox) © 2020 Microsoft, under the [MIT License](rocketbox-MIT.txt). Ship that notice with every copy of `packed/*.nac`.

NULL uses fifteen avatars and part of the motion capture. It reduces the skeleton to 34 bones, recolors some clothing, rounds off heads and collars, lays the hair closer to the skull, and derives roughness from the original specular maps. Aiming, striking, staggering, cowering, sneaking and falling are NULL's own poses built on that skeleton. The guards wear the uniforms, vests, boots and helmets of `Police_Male_02` and `Police_Female_01` with the original marks painted over. Their armor, masks, packs and weapons, the telephones, and the cameras, sentry guns and drones in `machines.nac` are NULL's own geometry and paint. Of the player only the figure under the suit comes from there: torso and arms of `Male_Adult_18`, legs, boots and gloves of `Police_Male_02`, pulled tight and painted anew. The player's mask, hood, plates, hoses, belt, coat, blade and launcher are NULL's own geometry and paint. The [actor manifest](../actors.json) pins the source commit, byte counts and SHA-256 hashes.

The faces on the big screens of the city (`assets/screens.bin`) are pictures of these avatars, taken inside the game and reduced to 160 by 240 points by `tools/screens.py`.

## Amazon Berkeley Objects

Furniture, lamps and tools in `packed/extra-*.ncl` whose model name in `assets/extras/*.json` consists of capitals and digits (such as `B00IIFW2L4`) come from the [Amazon Berkeley Objects dataset](https://amazon-berkeley-objects.s3.us-east-1.amazonaws.com/index.html), licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Credit for the data, including all images and 3D models: Amazon.com. Credit for building the dataset: Matthieu Guillaumin, Thomas Dideriksen, Kenan Deng, Himanshu Arora, Arnab Dhua, Xi (Brian) Zhang, Tomas Yago-Vicente (Amazon.com), Jasmine Collins, Shubham Goel and Jitendra Malik (UC Berkeley). Changes: simplified to fewer triangles, pictures made smaller, some of them dyed or scaled. The makers of these models do not endorse this game.

In the laboratories and the archive (`assets/extras/labs.json`) seven models are from [Poly Haven](https://polyhaven.com): [Barrel 02](https://polyhaven.com/a/Barrel_02) by Jorge Camacho, [Bunsen Burner](https://polyhaven.com/a/bunsen_burner) by BKS, [Modular Electric Cables](https://polyhaven.com/a/modular_electric_cables) by Kuutti Siitonen, [Multi Cleaner 5 Litre](https://polyhaven.com/a/multi_cleaner_5_litre) by James Ray Cock, [Plastic Bottle Gallon](https://polyhaven.com/a/plastic_bottle_gallon) by Rahul Chaudhary, [Security Camera 01](https://polyhaven.com/a/security_camera_01) by Alexander Otterbeck and Yann Kervran, [Vintage Radio Transceiver](https://polyhaven.com/a/vintage_radio_transceiver) by Mateusz Sadek.

The fronts, screens, labels, floors and marks in `packed/labs.npr` are our own drawings (`tools/draw_prints.py`).

The other models in `assets/extras/*.json` (names in small letters) come from [Poly Haven](https://polyhaven.com) and are [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/).

## Vehicles

Nine models from [Sketchfab](https://sketchfab.com), fetched through the [Objaverse](https://objaverse.allenai.org) collection, all licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). `tools/vehicles.py` makes them into `packed/extra-street.ncl`. Changes: turned, cropped and brought to their true size, simplified to fewer triangles with the lost detail written into bump pictures, names and badges of makers painted over, number plates replaced by an invented one, colours and dirt mixed in while drawing. The makers of these models do not endorse this game.

| Model | Creator | Name in `tools/vehicles.py` |
| --- | --- | --- |
| [Dirty car](https://sketchfab.com/3d-models/da77a8c75ddd4d7a8391912ba35735b8) | 3DError404 | saloon |
| [Black Modern Sedan (Free Raw Scan)](https://sketchfab.com/3d-models/9fb20dd907f747bf8cd1ddf961d8a3b9) | kryik1023 | sedan |
| [Moldering Minivan (Free Raw Scan)](https://sketchfab.com/3d-models/14acd80b35004d8b932cb6ee94dca468) | kryik1023 | minivan |
| [Abandoned 1970s Postal Truck (Free Raw Scan)](https://sketchfab.com/3d-models/ad9b0615c802466da827042bb7cf50a0) | kryik1023 | mailcar |
| [Interceptor rusty old car](https://sketchfab.com/3d-models/e226ba450c22452e9efb96adfecdab98) | alban | tricycle |
| [MOPED Derbi DS-50 Scooter](https://sketchfab.com/3d-models/5e3ba0954ffc4a8f853c86cb7fdaa91b) | jake.martinez | scooter |
| [MOPED 1978 Puch Moped Hero](https://sketchfab.com/3d-models/b6c212a12d85425bb166f43cd3d70248) | jake.martinez | moped |
| [Vintage Bicycle](https://sketchfab.com/3d-models/1795f6e907634afda88fdaf45f67b279) | vlad.neko | bicycle |
| [pallet truck](https://sketchfab.com/3d-models/0419ee072fa4427aaadc2afbcae2894d) | Kwon_Hyuk | pallet_truck |

## Streets

Asphalt, slabs, iron lids, grates, damage and leaves in `packed/street.ngd` (`tools/pack_street.py`) are made from these materials by [Lennart Demes, ambientCG](https://ambientcg.com), [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/): [Asphalt010](https://ambientcg.com/view?id=Asphalt010), [Asphalt027C](https://ambientcg.com/view?id=Asphalt027C), [Asphalt031](https://ambientcg.com/view?id=Asphalt031), [AsphaltDamage001](https://ambientcg.com/view?id=AsphaltDamage001), [Concrete049](https://ambientcg.com/view?id=Concrete049), [Grate001](https://ambientcg.com/view?id=Grate001), [Grate002](https://ambientcg.com/view?id=Grate002), [ManholeCover005](https://ambientcg.com/view?id=ManholeCover005), [ManholeCover007](https://ambientcg.com/view?id=ManholeCover007), [ManholeCover008](https://ambientcg.com/view?id=ManholeCover008), [ManholeCover010](https://ambientcg.com/view?id=ManholeCover010), [ManholeCover011](https://ambientcg.com/view?id=ManholeCover011), [PavingStones092](https://ambientcg.com/view?id=PavingStones092), [PavingStones127](https://ambientcg.com/view?id=PavingStones127), [ScatteredLeaves003](https://ambientcg.com/view?id=ScatteredLeaves003). The flattened cardboard is Poly Haven's cardboard box 01, credited above. The newspaper, the pieces of paper and the paint of the road markings are drawn by the tool.

## Goods in the shops

Fruit, pots, radios, tools, tins, bins and paper on the counters and stalls (the `street_*` models in `assets/extras/street.json`) are arranged by `tools/goods.py`. The seventy things in these heaps are models from [Poly Haven](https://polyhaven.com), all [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/); their names stand in the script. Bowls, ladles, umbrellas, scales and everything printed are made by the script itself, with the typefaces of the neon signs, credited above. All names and texts are invented.

## The window on Windows

`assets/windows/SDL2.dll` is the official build of [SDL](https://libsdl.org) 2.32.10 for 64-bit Windows, by Sam Lantinga and the SDL contributors, under the [zlib licence](https://www.libsdl.org/license.php). It travels with the Windows build (`dev/windows`).

## Music

The four pieces of the score (`assets/sfx/music.bin`: calm, noticed, searching, combat) were written for NULL by the maker of the game. `tools/pack_music.py` cut each of them to go round.
