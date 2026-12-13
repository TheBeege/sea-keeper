# Audio credits

Everything here is built by `tools/gen_audio.py`.

## Synthesized (MIT, like the rest of the repository)

All feedback cues (`arrived_*`, `settled_*`, `left_*`, `goal`, `rumble_*`, `swirl_*`,
`sparkle_*`) and the sea swell in `ambient.ogg` are synthesized. Bubbles follow van den Doel,
"Physically based models for liquid sounds" (ACM Transactions on Applied Perception, 2005).

## Hydrophone recordings (public domain)

The distant animal calls in `calls/`, the reef crackle in `ambient.ogg`, and the faint humpback
under `goal.ogg` come from NOAA's SanctSound project: hydrophones moored in U.S. National
Marine Sanctuaries. They are U.S. Government data in the public domain. Clips were trimmed,
band-limited, de-noised and given distance (high end rolled off, long reverb).

> NOAA Office of National Marine Sanctuaries and U.S. Navy. SanctSound Raw Passive Acoustic
> Data. NOAA National Centers for Environmental Information. https://doi.org/10.25921/saca-sp25

Files are from `gs://noaa-passive-bioacoustic/sanctsound/products/sound_clips/`.

| Game sound | Recording | Sanctuary |
|---|---|---|
| `calls/humpback_1`–`4` | Humpback whale song, `SanctSound_HI03_01_humpbackwhalesong_20190130T144409Z.wav` | Hawaiian Islands Humpback Whale |
| `calls/humpback_whup`, `goal` | Humpback "whup" call, `SanctSound_MB01_05_humpbackwhale_20200423T054612Z.wav` | Monterey Bay |
| `calls/minke_boing` | Minke whale "boing", `SanctSound_HI03_02_minkewhale_20191210T055810Z.wav` | Hawaiian Islands Humpback Whale |
| `calls/graywhale` | Gray whale moan, `SanctSound_CI02_02_graywhale_20190425T012924Z_33dBgain.wav` | Channel Islands |
| `calls/toadfish` | Oyster toadfish boatwhistle, `SanctSound_GR01_01_toadfish_20190327T080530Z.wav` | Gray's Reef |
| `calls/grouper` | Black grouper boom, `SanctSound_FK01_01_blackgrouper_20190120T115740Z.wav` | Florida Keys |
| `ambient` | Snapping shrimp, `SanctSound_FK02_03_snappingshrimp_20191103T014035Z.wav` | Florida Keys |
