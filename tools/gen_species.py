import sys
S = []
# Seasons founders must stay above MVP, by tier (pacing). Overrides per-species "est".
EST_BY_TIER = {1: 2, 2: 4, 3: 6, 4: 8}

def sp(**k): S.append(k)
ALL = ["Spring","Summer","Autumn","Winter"]
# ---------- Vents ----------
sp(id="sulfur_bacteria", name="Sulfur-oxidizing bacteria", branch="Vents", tier=1, role="Producer", energy="Sulfide",
   needs=[("Nitrate",0.2,0.05)], mu=0.6, k_energy=2.0, space_cap=150.0, efficiency=0.5, mortality=0.05, crowding=0.001,
   bands=["Seafloor"], temp_range=(1.0,60.0), vent=1, movement="Drifter", mass=1e-9, breed=ALL, off=1.0,
   mvp=20.0, founder=40.0, est=2, glory=0.5,
   fact="Bacteria such as Beggiatoa form white mats on vent rocks, getting their energy from hydrogen sulfide instead of sunlight.")
sp(id="vent_archaea", name="Heat-loving archaea", branch="Vents", tier=1, role="Producer", energy="Sulfide",
   needs=[("Nitrate",0.2,0.05)], mu=0.5, k_energy=3.0, space_cap=100.0, efficiency=0.5, mortality=0.05, crowding=0.001,
   bands=["Seafloor"], temp_range=(25.0,122.0), vent=0, movement="Drifter", mass=1e-9, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=2, glory=0.5,
   fact="Some vent microbes thrive above 100 °C. One, Methanopyrus kandleri, has grown at 122 °C in the lab.")
sp(id="giant_tubeworm", name="Giant tubeworm", branch="Vents", tier=2, role="SymbiontHost",
   mu=0.08, k_energy=3.0, space_cap=80.0, efficiency=0.4, mortality=0.01, crowding=0.0005,
   bands=["Seafloor"], temp_range=(2.0,35.0), vent=0, movement=("Sessile",0.02), mass=500.0, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Riftia pachyptila has no mouth or gut. Bacteria living inside its body turn vent chemicals into food for it.")
sp(id="vent_mussel", name="Vent mussel", branch="Vents", tier=2, role="SymbiontHost",
   mu=0.06, k_energy=2.0, space_cap=100.0, efficiency=0.4, mortality=0.01, crowding=0.0005,
   bands=["Seafloor"], temp_range=(2.0,30.0), vent=1, movement=("Sessile",0.02), mass=100.0, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Bathymodiolus mussels keep bacteria in their gills that feed them, and they can still filter food from the water too.")
sp(id="vent_shrimp", name="Vent shrimp", branch="Vents", tier=2, role="Consumer",
   diet=[("sulfur_bacteria",1.0),("vent_archaea",0.5)], attack=0.1, handling=3.0, efficiency=0.25, mortality=0.02, crowding=0.001,
   bands=["Seafloor"], temp_range=(2.0,40.0), vent=0, movement="Swimmer", mass=2.0, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Rimicaris vent shrimp swarm on chimneys. Nearly blind as adults, they sense the faint infrared glow of hot vents.")
sp(id="pompeii_worm", name="Pompeii worm", branch="Vents", tier=2, role="Consumer",
   diet=[("vent_archaea",1.0),("sulfur_bacteria",0.6)], attack=0.1, handling=3.0, efficiency=0.25, mortality=0.02, crowding=0.002,
   bands=["Seafloor"], temp_range=(20.0,80.0), vent=0, movement=("Sessile",0.02), mass=1.0, breed=ALL, off=1.0,
   mvp=5.0, founder=10.0, est=3, glory=0.5,
   fact="Alvinella pompejana lives in tubes on hot chimney walls and is one of the most heat-tolerant animals known. A fleece of bacteria covers its back.")
sp(id="vent_limpet", name="Vent limpet", branch="Vents", tier=2, role="Consumer",
   diet=[("sulfur_bacteria",1.0)], attack=0.1, handling=3.0, efficiency=0.25, mortality=0.02, crowding=0.001,
   bands=["Seafloor"], temp_range=(2.0,30.0), vent=1, movement=("Sessile",0.03), mass=0.5, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Vent limpets graze films of bacteria off rocks and can carpet the surfaces around a vent.")
sp(id="yeti_crab", name="Yeti crab", branch="Vents", tier=2, role="Consumer",
   diet=[("sulfur_bacteria",1.0)], attack=0.08, handling=3.5, efficiency=0.25, mortality=0.015, crowding=0.001,
   bands=["Seafloor"], temp_range=(2.0,25.0), vent=1, movement="Swimmer", mass=30.0, breed=ALL, off=1.0,
   mvp=5.0, founder=10.0, est=3, glory=0.5,
   fact="Kiwa yeti crabs grow bacteria on their hairy arms and wave them in vent water to farm their own food.")
sp(id="vent_crab", name="Vent crab", branch="Vents", tier=3, role="Consumer",
   diet=[("giant_tubeworm",0.6),("vent_mussel",0.5),("vent_limpet",0.4),("vent_shrimp",0.3)],
   attack=0.06, handling=6.0, efficiency=0.2, mortality=0.008, crowding=0.001,
   bands=["Seafloor"], temp_range=(2.0,35.0), vent=2, movement="Swimmer", mass=200.0, breed=ALL, off=1.0,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="Bythograea vent crabs are top predators at many Pacific vents, nipping the red plumes off tubeworms.")
sp(id="vent_eelpout", name="Vent eelpout", branch="Vents", tier=3, role="Consumer",
   diet=[("vent_limpet",0.6),("vent_shrimp",0.5),("giant_tubeworm",0.3)],
   attack=0.06, handling=6.0, efficiency=0.2, mortality=0.008, crowding=0.001,
   bands=["Seafloor"], temp_range=(2.0,30.0), vent=2, movement="Swimmer", mass=150.0, breed=ALL, off=1.0,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="The vent eelpout Thermarces cerberus is named after Cerberus, the three-headed dog that guards Hades' underworld.")
sp(id="vent_octopus", name="Vent octopus", branch="Vents", tier=3, role="Consumer",
   diet=[("vent_limpet",0.6),("vent_shrimp",0.4),("yeti_crab",0.3)],
   attack=0.06, handling=6.0, efficiency=0.2, mortality=0.01, crowding=0.001,
   bands=["Seafloor"], temp_range=(2.0,25.0), vent=2, movement="Swimmer", mass=100.0, breed=ALL, off=1.0,
   mvp=4.0, founder=8.0, est=4, glory=1.5,
   fact="Vulcanoctopus hydrothermalis is a small, pale, nearly blind octopus that hunts on the vent fields of the East Pacific Rise.")
sp(id="squat_lobster", name="Squat lobster", branch="Vents", tier=3, role="Consumer",
   diet=[("detritus",0.8),("sulfur_bacteria",0.4)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.01, crowding=0.005,
   bands=["Seafloor"], temp_range=(1.0,30.0), vent=3, movement="Swimmer", mass=20.0, breed=ALL, off=1.0,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="Munidopsis squat lobsters scavenge around vents and across the deep seafloor, eating whatever drifts down.")
# ---------- Cold seeps: slow, steady methane on the continental slope ----------
sp(id="methane_archaea", name="Methane-eating archaea", branch="Seeps", tier=1, role="Producer", energy="Methane",
   needs=[("Nitrate",0.2,0.05)], mu=0.5, k_energy=3.0, space_cap=200.0, efficiency=0.4, mortality=0.02, crowding=0.001,
   bands=["Seafloor"], temp_range=(0.0,30.0), seep=1, movement="Drifter", mass=1e-9, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=2, glory=0.5,
   fact="ANME archaea team up with sulfate-reducing bacteria in tiny clumps that turn methane into sulfide. In seafloor mud they eat most of the methane before it can escape.")
sp(id="seep_tubeworm", name="Seep tubeworm", branch="Seeps", tier=2, role="SymbiontHost",
   mu=0.04, k_energy=2.0, space_cap=80.0, efficiency=0.4, mortality=0.004, crowding=0.0005,
   bands=["Seafloor"], temp_range=(1.0,25.0), seep=1, movement=("Sessile",0.02), mass=300.0, breed=ALL, off=1.0,
   mvp=8.0, founder=16.0, est=3, glory=0.5,
   fact="Lamellibrachia tubeworms at Gulf of Mexico seeps grow so slowly that the biggest are thought to be over 250 years old. Buried roots pull sulfide out of the mud.")
sp(id="seep_mussel", name="Seep mussel", branch="Seeps", tier=2, role="SymbiontHost", energy="Methane",
   mu=0.06, k_energy=2.0, space_cap=100.0, efficiency=0.4, mortality=0.008, crowding=0.0005,
   bands=["Seafloor"], temp_range=(1.0,25.0), seep=1, movement=("Sessile",0.02), mass=100.0, breed=ALL, off=1.0,
   mvp=8.0, founder=16.0, est=3, glory=0.5,
   fact="Bathymodiolus childressi mussels keep methane-eating bacteria in their gills. In effect they run on natural gas.")
sp(id="seep_clam", name="Giant white clam", branch="Seeps", tier=2, role="SymbiontHost",
   mu=0.05, k_energy=2.0, space_cap=80.0, efficiency=0.4, mortality=0.006, crowding=0.0005,
   bands=["Seafloor"], temp_range=(1.0,25.0), seep=1, movement=("Sessile",0.02), mass=200.0, breed=ALL, off=1.0,
   mvp=8.0, founder=16.0, est=3, glory=0.5,
   fact="Vesicomyid clams push a foot into the mud to soak up sulfide for the bacteria in their gills. Unlike most clams, their blood is red with hemoglobin.")
sp(id="ice_worm", name="Ice worm", branch="Seeps", tier=2, role="Consumer",
   diet=[("methane_archaea",1.0)], attack=0.1, handling=3.0, efficiency=0.25, mortality=0.015, crowding=0.002,
   bands=["Seafloor"], temp_range=(1.0,25.0), seep=1, movement=("Sessile",0.03), mass=1.0, breed=ALL, off=1.0,
   mvp=4.0, founder=8.0, est=3, glory=0.5,
   fact="Ice worms were discovered in 1997 burrowing into mounds of methane ice on the Gulf of Mexico seafloor, where they graze on microbes.")
sp(id="hagfish", name="Hagfish", branch="Seeps", tier=3, role="Consumer",
   diet=[("detritus",0.5),("ice_worm",0.5)],
   attack=0.05, handling=5.0, efficiency=0.2, mortality=0.008, crowding=0.004,
   bands=["Seafloor"], temp_range=(1.0,20.0), movement="Swimmer", mass=300.0, breed=ALL, off=1.0,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="Grab a hagfish and it releases slime that swells to about 10,000 times its volume in under half a second. It then ties itself in a knot to wipe itself clean.")
sp(id="seep_sea_star", name="Seep sea star", branch="Seeps", tier=3, role="Consumer",
   diet=[("seep_mussel",1.0),("seep_clam",0.4),("ice_worm",0.3)],
   attack=0.06, handling=6.0, efficiency=0.2, mortality=0.006, crowding=0.001,
   bands=["Seafloor"], temp_range=(1.0,20.0), seep=2, movement="Swimmer", mass=200.0, breed=ALL, off=1.0,
   mvp=4.0, founder=8.0, est=4, glory=1.5,
   fact="Sea stars eat mussels by prying the shell open a crack, pushing their own stomach inside, and digesting the mussel in its shell.")
# ---------- Open ocean ----------
LIGHT=["Sunlit"]
sp(id="diatoms", name="Diatoms", branch="OpenOcean", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",2.0,0.15),("Iron",0.05,0.005),("Silica",1.0,0.12)], mu=1.0, k_energy=0.25, space_cap=200.0,
   efficiency=1.0, mortality=0.08, crowding=0.002, bands=LIGHT, temp_range=(-2.0,25.0), movement="Drifter", mass=1e-8,
   breed=ALL, off=1.0, mvp=20.0, founder=40.0, est=2, glory=0.5,
   fact="Diatoms build glass shells from silica, and together they make roughly a fifth of the oxygen produced on Earth each year.")
sp(id="coccolithophores", name="Coccolithophores", branch="OpenOcean", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.3,0.15),("Iron",0.03,0.005)], mu=0.45, k_energy=0.3, space_cap=200.0,
   efficiency=1.0, mortality=0.08, crowding=0.002, bands=LIGHT, temp_range=(5.0,30.0), movement="Drifter", mass=1e-9,
   breed=ALL, off=1.0, mvp=20.0, founder=40.0, est=2, glory=0.5,
   fact="Coccolithophores armor themselves with chalk plates. The White Cliffs of Dover are largely made of their ancient remains.")
sp(id="dinoflagellates", name="Dinoflagellates", branch="OpenOcean", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.5,0.15),("Iron",0.03,0.005)], mu=0.35, k_energy=0.3, space_cap=200.0,
   efficiency=1.0, mortality=0.07, crowding=0.002, bands=LIGHT, temp_range=(10.0,32.0), movement="Drifter", mass=1e-8,
   breed=ALL, off=1.0, mvp=20.0, founder=40.0, est=2, glory=0.5,
   fact="Some dinoflagellates glow blue when disturbed, which is what makes waves sparkle at night.")
sp(id="prochlorococcus", name="Prochlorococcus", branch="OpenOcean", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.1,0.15),("Iron",0.01,0.005)], mu=0.3, k_energy=0.2, space_cap=40.0,
   efficiency=1.0, mortality=0.08, crowding=0.003, bands=LIGHT, temp_range=(12.0,32.0), movement="Drifter", mass=1e-12,
   breed=ALL, off=1.0, mvp=20.0, founder=40.0, est=2, glory=0.5,
   fact="Prochlorococcus is the smallest and most abundant photosynthetic organism on Earth, with an estimated 3 octillion cells.")
sp(id="copepods", name="Copepods", branch="OpenOcean", tier=2, role="Consumer",
   diet=[("diatoms",1.0),("dinoflagellates",0.8),("coccolithophores",0.6),("prochlorococcus",0.5)],
   attack=0.2, handling=2.0, efficiency=0.3, mortality=0.04, crowding=0.001,
   bands=LIGHT, temp_range=(-2.0,32.0), movement="Drifter", mass=0.001, breed=["Spring","Summer","Autumn"], off=0.5,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Copepods, tiny crustaceans about the size of a grain of rice, may be the most numerous animals on Earth.")
sp(id="krill", name="Krill", branch="OpenOcean", tier=2, role="Consumer",
   diet=[("diatoms",1.0),("copepods",0.3),("dinoflagellates",0.4)],
   attack=0.15, handling=2.5, efficiency=0.3, mortality=0.02, crowding=0.001,
   bands=LIGHT, temp_range=(-2.0,24.0), movement="Drifter", mass=1.0, breed=["Spring","Summer"], off=0.4,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Antarctic krill may make up the largest total weight of any wild animal species, hundreds of millions of tonnes.")
sp(id="salps", name="Salps", branch="OpenOcean", tier=2, role="Consumer",
   diet=[("prochlorococcus",1.0),("coccolithophores",0.8),("diatoms",0.6),("dinoflagellates",0.5)],
   attack=0.25, handling=1.5, efficiency=0.25, mortality=0.1, crowding=0.001,
   bands=["Sunlit","Twilight"], temp_range=(4.0,30.0), movement="Drifter", mass=5.0, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=3, glory=0.5,
   fact="Salps bud off long chains of clones, so a swarm can explode across huge stretches of ocean in weeks.")
sp(id="anchovy", name="Anchovy", branch="OpenOcean", tier=3, role="Consumer",
   diet=[("copepods",1.0),("krill",0.5),("diatoms",0.3)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.01, crowding=0.0005,
   bands=LIGHT, temp_range=(8.0,26.0), movement="Swimmer", mass=20.0, breed=["Spring","Summer"], off=0.3,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="The Peruvian anchoveta supports one of the largest single-species fisheries on Earth.")
sp(id="sardine", name="Sardine", branch="OpenOcean", tier=3, role="Consumer",
   diet=[("copepods",0.8),("diatoms",0.6),("krill",0.3)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.01, crowding=0.0005,
   bands=LIGHT, temp_range=(10.0,26.0), movement="Swimmer", mass=50.0, breed=["Spring","Summer"], off=0.3,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="Every winter, billions of sardines run up South Africa's east coast in the Sardine Run, chased by dolphins, sharks and seabirds.")
sp(id="lanternfish", name="Lanternfish", branch="OpenOcean", tier=3, role="Consumer",
   diet=[("copepods",1.0),("krill",0.7)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.01, crowding=0.0005,
   bands=["Twilight"], temp_range=(3.0,20.0), movement="Migrator", mass=5.0, breed=["Spring","Summer","Autumn"], off=0.4,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="Lanternfish make the largest daily migration on Earth, rising hundreds of meters to feed at night and sinking by day.")
sp(id="moon_jelly", name="Moon jellyfish", branch="OpenOcean", tier=3, role="Consumer",
   diet=[("copepods",1.0),("krill",0.3),("salps",0.3)],
   attack=0.12, handling=4.0, efficiency=0.25, mortality=0.04, crowding=0.001,
   bands=LIGHT, temp_range=(6.0,30.0), movement="Drifter", mass=100.0, breed=["Spring","Summer"], off=0.3,
   mvp=5.0, founder=10.0, est=4, glory=1.5,
   fact="Moon jellyfish have no brain, heart or blood, yet they thrive in seas where fish have been overfished.")

# ---------- Tier 4: where the routes start to converge ----------
T4 = dict(attack=0.05, handling=8.0, efficiency=0.2, mortality=0.004, crowding=0.0003,
          mvp=2.0, founder=4.0, est=8, glory=2.0)
sp(id="humboldt_squid", name="Humboldt squid", branch="OpenOcean", tier=4, role="Consumer",
   diet=[("lanternfish",1.0),("anchovy",0.6),("sardine",0.5),("krill",0.3)],
   bands=["Twilight"], temp_range=(4.0,28.0), movement="Migrator", mass=10000.0, breed=ALL, off=1.0,
   fact="Humboldt squid flash their skin red and white in rapid patterns, which is why Mexican fishermen call them diablos rojos, red devils.", **T4)
sp(id="bluefin_tuna", name="Bluefin tuna", branch="OpenOcean", tier=4, role="Consumer",
   diet=[("anchovy",1.0),("sardine",1.0),("lanternfish",0.3)],
   bands=LIGHT, temp_range=(3.0,30.0), movement="Swimmer", mass=200000.0, breed=["Spring","Summer"], off=0.3,
   fact="Bluefin tuna keep their swimming muscles warmer than the water around them, a rare trick among fish that lets them hunt in cold seas.", **T4)
sp(id="leatherback", name="Leatherback turtle", branch="OpenOcean", tier=4, role="Consumer",
   diet=[("moon_jelly",1.0),("salps",0.3)],
   bands=LIGHT, temp_range=(4.0,32.0), movement="Swimmer", mass=400000.0, breed=["Summer"], off=0.5,
   fact="Leatherback turtles live almost entirely on jellyfish, and they can dive more than 1,000 meters deep to find them.", **T4)
sp(id="grenadier", name="Grenadier", branch="Vents", tier=4, role="Consumer",
   diet=[("squat_lobster",1.0),("vent_eelpout",0.5),("vent_octopus",0.3),("hagfish",0.6),("seep_sea_star",0.3)],
   bands=["Seafloor"], temp_range=(1.0,20.0), movement="Swimmer", mass=2000.0, breed=ALL, off=1.0,
   fact="Grenadiers, also called rattails, are among the most abundant fishes on the deep seafloor, and they find food partly by smell.", **T4)

# ---------- Kelp forest (coastal route): the shallow, cool, nutrient-fed western shelf ----------
SHALLOW = 50.0  # giant kelp rarely grows deeper than about 40 m
sp(id="giant_kelp", name="Giant kelp", branch="Kelp", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.5,0.03),("Iron",0.01,0.002)], mu=0.3, k_energy=0.3, space_cap=400.0,
   efficiency=1.0, mortality=0.005, crowding=0.0003, bands=LIGHT, temp_range=(5.0,22.0),
   movement=("Sessile",0.02), mass=50000.0, breed=ALL, off=1.0, mvp=30.0, founder=60.0, est=2, glory=0.5,
   max_depth=SHALLOW,
   fact="Giant kelp can grow about 60 centimeters in a single day, one of the fastest growth rates of any living thing.")
sp(id="sea_lettuce", name="Sea lettuce", branch="Kelp", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.5,0.15),("Iron",0.02,0.005)], mu=0.5, k_energy=0.3, space_cap=60.0,
   efficiency=1.0, mortality=0.08, crowding=0.002, bands=LIGHT, temp_range=(4.0,28.0),
   movement=("Sessile",0.05), mass=10.0, breed=ALL, off=1.0, mvp=10.0, founder=20.0, est=2, glory=0.5,
   max_depth=SHALLOW,
   fact="Sea lettuce is a green alga as thin as tissue paper: its sheets are only two cells thick.")
sp(id="purple_urchin", name="Purple sea urchin", branch="Kelp", tier=2, role="Consumer",
   diet=[("giant_kelp",1.0),("sea_lettuce",0.6),("detritus",0.3)],
   attack=0.06, handling=3.0, efficiency=0.25, mortality=0.01, crowding=0.0005,
   bands=LIGHT, temp_range=(4.0,26.0), movement=("Sessile",0.05), mass=80.0, breed=["Spring","Summer"], off=0.4,
   mvp=10.0, founder=20.0, est=3, glory=0.5, max_depth=SHALLOW,
   fact="With no predators around, purple urchins can mow a kelp forest down to bare rock, an urchin barren that can last for decades.")
sp(id="red_abalone", name="Red abalone", branch="Kelp", tier=2, role="Consumer",
   diet=[("giant_kelp",1.0),("detritus",0.5)],
   attack=0.05, handling=3.0, efficiency=0.25, mortality=0.01, crowding=0.0008,
   bands=LIGHT, temp_range=(6.0,22.0), movement=("Sessile",0.03), mass=1500.0, breed=["Spring","Summer"], off=0.4,
   mvp=10.0, founder=20.0, est=3, glory=0.5, max_depth=SHALLOW,
   fact="Abalone line their shells with mother-of-pearl, built from microscopic tiles of chalk stacked like bricks in mortar.")
sp(id="sea_otter", name="Sea otter", branch="Kelp", tier=3, role="Consumer",
   diet=[("purple_urchin",1.0),("red_abalone",0.6)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.004, crowding=0.0005,
   bands=LIGHT, temp_range=(2.0,22.0), movement="Swimmer", mass=30000.0, breed=ALL, off=1.0,
   mvp=2.0, founder=4.0, est=4, glory=1.5, max_depth=100.0,
   fact="Sea otters have the densest fur of any animal, up to about a million hairs per square inch, because they have no blubber.")
sp(id="sheephead", name="California sheephead", branch="Kelp", tier=3, role="Consumer",
   diet=[("purple_urchin",1.0),("red_abalone",0.3)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.004, crowding=0.0005,
   bands=LIGHT, temp_range=(9.0,26.0), movement="Swimmer", mass=3000.0, breed=["Spring","Summer"], off=0.3,
   mvp=2.0, founder=4.0, est=4, glory=1.5, max_depth=100.0,
   fact="California sheephead are all born female. The biggest females later turn into males, complete with a new color scheme.")
sp(id="harbor_seal", name="Harbor seal", branch="Kelp", tier=4, role="Consumer",
   diet=[("sheephead",1.0),("sardine",0.5),("anchovy",0.5)],
   bands=LIGHT, temp_range=(0.0,24.0), movement="Swimmer", mass=90000.0, breed=["Spring"], off=0.5,
   fact="When harbor seals dive, their heart rate can drop to around a tenth of its resting rate to save oxygen.", **T4)

# ---------- Coral reef: warm, clear, shallow water in the south ----------
REEF_DEPTH = 40.0
sp(id="reef_coral", name="Reef-building coral", branch="Reef", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.1,0.02),("Iron",0.005,0.001)], mu=0.08, k_energy=0.3, space_cap=300.0,
   efficiency=1.0, mortality=0.003, crowding=0.0002, bands=LIGHT, temp_range=(18.0,30.5),
   movement=("Sessile",0.01), mass=100000.0, breed=["Summer"], off=0.2, mvp=30.0, founder=60.0, est=2, glory=0.5,
   max_depth=REEF_DEPTH,
   fact="Reef corals are animals that farm algae inside their own cells. In water just a degree or two too warm they expel the algae and turn white, which is coral bleaching.")
sp(id="turf_algae", name="Turf algae", branch="Reef", tier=1, role="Producer", energy="Light",
   needs=[("Nitrate",0.3,0.15),("Iron",0.01,0.005)], mu=0.5, k_energy=0.3, space_cap=60.0,
   efficiency=1.0, mortality=0.08, crowding=0.003, bands=LIGHT, temp_range=(12.0,33.0),
   movement=("Sessile",0.05), mass=1.0, breed=ALL, off=1.0, mvp=10.0, founder=20.0, est=2, glory=0.5,
   max_depth=REEF_DEPTH,
   fact="Turf algae are short, fast-growing algal lawns. If nothing grazes them, they smother young corals.")
sp(id="parrotfish", name="Parrotfish", branch="Reef", tier=2, role="Consumer",
   diet=[("turf_algae",1.0),("reef_coral",0.2)],
   attack=0.12, handling=3.0, efficiency=0.25, mortality=0.02, crowding=0.0008,
   bands=LIGHT, temp_range=(18.0,32.0), movement="Swimmer", mass=2000.0, breed=ALL, off=1.0,
   mvp=10.0, founder=20.0, est=3, glory=0.5, max_depth=60.0,
   fact="Parrotfish scrape algae off coral with beak-like teeth and grind up the rock with it. A large one can poop out hundreds of kilograms of fine white sand a year.")
sp(id="crown_of_thorns", name="Crown-of-thorns starfish", branch="Reef", tier=2, role="Consumer",
   diet=[("reef_coral",1.0)],
   attack=0.05, handling=4.0, efficiency=0.25, mortality=0.01, crowding=0.0005,
   bands=LIGHT, temp_range=(18.0,32.0), movement=("Sessile",0.05), mass=3000.0, breed=["Summer"], off=0.3,
   mvp=10.0, founder=20.0, est=3, glory=0.5, max_depth=REEF_DEPTH,
   fact="Crown-of-thorns starfish eat coral by pushing their stomach out through their mouth and digesting the living tissue in place.")
sp(id="sea_cucumber", name="Sea cucumber", branch="Reef", tier=2, role="Consumer",
   diet=[("detritus",1.0),("turf_algae",0.2)],
   attack=0.08, handling=3.0, efficiency=0.25, mortality=0.006, crowding=0.0008,
   bands=LIGHT, temp_range=(18.0,32.0), movement=("Sessile",0.05), mass=500.0, breed=["Summer"], off=0.3,
   mvp=10.0, founder=20.0, est=3, glory=0.5, max_depth=60.0,
   fact="Some sea cucumbers defend themselves by squirting out sticky threads, or even their own guts, and then grow them back.")
sp(id="reef_sponge", name="Reef sponge", branch="Reef", tier=2, role="Consumer",
   diet=[("detritus",1.0),("turf_algae",0.3),("prochlorococcus",0.4)],
   attack=0.1, handling=3.0, efficiency=0.25, mortality=0.006, crowding=0.0008,
   bands=LIGHT, temp_range=(14.0,32.0), movement=("Sessile",0.02), mass=800.0, breed=["Summer"], off=0.3,
   mvp=10.0, founder=20.0, est=3, glory=0.5, max_depth=60.0,
   fact="Sponges are animals with no muscles, nerves or organs. They pump seawater through tiny pores, strain out bacteria and crumbs, and many lace their bodies with foul-tasting chemicals so almost nothing eats them.")
sp(id="sea_bunny", name="Sea bunny", branch="Reef", tier=3, role="Consumer",
   diet=[("reef_sponge",1.0)],
   attack=0.1, handling=4.0, efficiency=0.25, mortality=0.008, crowding=0.002,
   bands=LIGHT, temp_range=(14.0,31.0), movement=("Sessile",0.04), mass=0.5, breed=ALL, off=1.0,
   mvp=3.0, founder=6.0, est=4, glory=1.5, max_depth=REEF_DEPTH,
   fact="Jorunna parva is a sea slug under 2.5 cm long. Its bunny ears are rhinophores that smell the water, its fur is a pile of tiny rod-studded knobs called caryophyllidia, and its fluffy tail is a ring of gills around its bottom. It borrows toxins from the sponges it eats, so this bunny is not a snack.")
sp(id="giant_triton", name="Giant triton", branch="Reef", tier=3, role="Consumer",
   diet=[("crown_of_thorns",1.0),("sea_cucumber",0.7)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.003, crowding=0.0005,
   bands=LIGHT, temp_range=(18.0,31.0), movement=("Sessile",0.03), mass=2000.0, breed=["Summer"], off=0.3,
   mvp=2.0, founder=3.0, est=4, glory=1.5, max_depth=REEF_DEPTH,
   fact="The giant triton is one of the few animals that eats crown-of-thorns starfish, and people have blown its shell as a trumpet for thousands of years.")
sp(id="humphead_wrasse", name="Humphead wrasse", branch="Reef", tier=3, role="Consumer",
   diet=[("crown_of_thorns",1.0),("parrotfish",0.8),("sea_cucumber",0.3)],
   attack=0.08, handling=5.0, efficiency=0.2, mortality=0.003, crowding=0.0005,
   bands=LIGHT, temp_range=(18.0,31.0), movement="Swimmer", mass=50000.0, breed=["Summer"], off=0.3,
   mvp=2.0, founder=3.0, est=4, glory=1.5, max_depth=60.0,
   fact="Humphead wrasse can grow to about two meters long, and they are among the few fish that will eat toxic crown-of-thorns starfish.")
sp(id="reef_shark", name="Blacktip reef shark", branch="Reef", tier=4, role="Consumer",
   diet=[("parrotfish",1.0),("humphead_wrasse",0.2),("sardine",0.3)],
   bands=LIGHT, temp_range=(18.0,32.0), movement="Swimmer", mass=15000.0, breed=["Summer"], off=0.5,
   fact="Blacktip reef sharks hunt in lagoons so shallow that their black-tipped dorsal fins often stick out of the water.", **T4)

def f(x):
    if isinstance(x,float): return repr(x) if 'e' not in repr(x) else repr(x)
    return str(x)
out = ["// MVP species. Numbers are tunable starting values, not measurements.","// Facts are real; see the technical design for sources.","(","    species: ["]
for s in S:
    L=[]
    L.append(f'id: "{s["id"]}"'); L.append(f'name: "{s["name"]}"'); L.append(f'branch: {s["branch"]}')
    L.append(f'tier: {s["tier"]}'); L.append(f'role: {s["role"]}')
    if "energy" in s: L.append(f'energy: Some({s["energy"]})')
    if s.get("needs"): L.append('needs: [' + ", ".join(f'(nutrient: {n}, k: {k}, stoich: {st})' for n,k,st in s["needs"]) + ']')
    for key in ["mu","k_energy","space_cap"]:
        if key in s: L.append(f'{key}: {float(s[key])}')
    if s.get("diet"): L.append('diet: [' + ", ".join(f'(food: "{a}", preference: {b})' for a,b in s["diet"]) + ']')
    for key in ["attack","handling"]:
        if key in s: L.append(f'{key}: {s[key]}')
    for key in ["efficiency","mortality","crowding"]: L.append(f'{key}: {s[key]}')
    L.append('bands: [' + ", ".join(s["bands"]) + ']')
    L.append(f'temp_range: ({float(s["temp_range"][0])}, {float(s["temp_range"][1])})')
    if "vent" in s: L.append(f'needs_vent_within: Some({s["vent"]})')
    if "seep" in s: L.append(f'needs_seep_within: Some({s["seep"]})')
    if "max_depth" in s: L.append(f'max_depth: Some({float(s["max_depth"])})')
    m=s["movement"]
    L.append('movement: ' + (f'Sessile(larval_share: {m[1]})' if isinstance(m,tuple) else m))
    L.append(f'body_mass_g: {float(s["mass"])}')
    L.append('breeding_seasons: [' + ", ".join(s["breed"]) + ']')
    L.append(f'off_season_factor: {float(s["off"])}')
    L.append(f'mvp: {s["mvp"]}'); L.append(f'founder_biomass: {s["founder"]}'); L.append(f'establish_seasons: {EST_BY_TIER.get(s["tier"], s["est"])}')
    L.append(f'glory: {s["glory"]}'); L.append('fact: "' + s["fact"].replace('"','\\"') + '"')
    out.append("        (\n" + ",\n".join("            "+x for x in L) + ",\n        ),")
out.append("    ],"); out.append(")")
open(sys.argv[1],"w").write("\n".join(out)+"\n")
print(len(S))
