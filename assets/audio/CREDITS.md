# Audio credits

Everything here is built by `tools/gen_audio.py`.

## Synthesized (MIT, like the rest of the repository)

All feedback cues (`arrived_*`, `settled_*`, `left_*`, `goal`, `rumble_*`, `swirl_*`,
`sparkle_*`), the sea bed in `ambient.ogg`, and `life/vent`, `life/school` and `life/otter_*`
are synthesized. The instruments are models of ancient Greek ones: the lyre (Karplus-Strong
plucked string with a soundbox), krotala, kymbala, tympanon and a conch, in Pythagorean
tuning. Bubbles follow van den Doel, "Physically based models for liquid sounds" (ACM
Transactions on Applied Perception, 2005).

## Hydrophone recordings (public domain)

The distant animal calls in `calls/`, the `life/crackle`, `life/fish` and `life/seal_*` sounds,
and the faint humpback under `goal.ogg` come from NOAA's SanctSound project: hydrophones
moored in U.S. National Marine Sanctuaries. They are U.S. Government data in the public
domain. Clips were trimmed, band-limited, de-noised, reshuffled into loops where needed, and
given distance (high end rolled off, reverb).

> NOAA Office of National Marine Sanctuaries and U.S. Navy. SanctSound Raw Passive Acoustic
> Data. NOAA National Centers for Environmental Information. https://doi.org/10.25921/saca-sp25

Files are from `gs://noaa-passive-bioacoustic/sanctsound/products/sound_clips/` (site and
deployment are in each file name).

| Game sound | Recordings |
|---|---|
| `calls/humpback_1`–`4` | Humpback song, `SanctSound_HI03_01_humpbackwhalesong_20190130T144409Z.wav` |
| `calls/humpback_whup`, `goal` | Humpback "whup", `SanctSound_MB01_05_humpbackwhale_20200423T054612Z.wav` |
| `calls/minke_boing` | Minke whale, `SanctSound_HI03_02_minkewhale_20191210T055810Z.wav` |
| `calls/graywhale` | Gray whale, `SanctSound_CI02_02_graywhale_20190425T012924Z_33dBgain.wav` |
| `calls/toadfish` | Oyster toadfish, `SanctSound_GR01_01_toadfish_20190327T080530Z.wav` |
| `calls/grouper` | Black grouper, `SanctSound_FK01_01_blackgrouper_20190120T115740Z.wav` |
| `life/crackle` | Snapping shrimp: `SanctSound_FK02_03_snappingshrimp_20191103T014035Z.wav`, `SanctSound_GR01_01_snappingshrimp_20181228T004950Z.wav`, `SanctSound_HI06_01_snappingshrimp_20200630T151547Z.wav`, `SanctSound_CI01_01_snappingshrimp_20181101T080448Z.wav` |
| `life/fish` | Fish choruses: `SanctSound_FK02_01_fishchorus_20190416T004332Z.wav`, `SanctSound_GR01_02_fishchorus_20190902T004059Z.wav`, `SanctSound_HI06_01_fishchorus_20200615T031758Z.wav`; bocaccio, `SanctSound_MB02_04_bocaccio_20200320T101052Z.wav` |
| `life/seal_*` | Pinnipeds, `SanctSound_MB01_05_pinnipedbark_20200717T173702Z.wav`; California sea lion, `SanctSound_CI02_05_sealionbark_20200613T042112Z.wav` |
