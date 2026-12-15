# Audio credits

Everything here is built by `tools/gen_audio.py`, except the soundtrack in `music/`, which
`tools/gen_music.py` builds.

## Synthesized (MIT, like the rest of the repository)

All feedback cues (`arrived`, `settled`, `left`, `goal`, `rumble`, `swirl_*`,
`sparkle`), the sea bed in `ambient.ogg`, and `life/vent`, `life/school` and `life/otter_*`
are synthesized. The instruments are models of ancient Greek ones: the lyre (Karplus-Strong
plucked string with a soundbox), krotala, kymbala, tympanon and a conch, in Pythagorean
tuning. Bubbles follow van den Doel, "Physically based models for liquid sounds" (ACM
Transactions on Applied Perception, 2005).

The soundtrack in `music/` is synthesized too, with no samples: the same lyre, krotala,
kymbala, tympanon and syrinx, plus a hydraulis (Ctesibius's water organ) and an aulos (double
reed with a drone pipe). Each biome plays in its own ancient Greek harmonia over the same
Pythagorean pitch set, so the music stays in tune with the cues.

## Hydrophone recordings (public domain)

The distant animal calls in `calls/`, the `life/crackle`, `life/fish`, `life/seal_*`,
`life/dolphin_*`, `life/sperm_*` and `life/orca_*` sounds,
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
| `calls/bluewhale_1`–`2` | Blue whale B call, sped up 8x by NOAA so it can be heard, `SanctSound_MB01_04_bluewhaleBcall_20200118T042613Z_8xSpeed.wav` |
| `life/dolphin_*` | Dolphin whistles: `SanctSound_MB01_05_odontocetewhistle_20200423T003211Z.wav`, `SanctSound_CI04_05_dolphins_20200921T232749Z.wav` |
| `life/sperm_*` | Sperm whale clicks, `SanctSound_HI03_02_spermwhale_20191216T115715Z.wav`, `SanctSound_HI03_02_spermwhale2_20191216T115715Z.wav` |
| `life/orca_*` | Killer whale calls: `SanctSound_MB01_05_killerwhale_20200423T164427Z.wav`, `SanctSound_MB02_04_killerwhales_20200414T081659Z.wav`, `SanctSound_OC03_02_killerwhale_20191128T091339Z.wav` |

### Arctic recordings (beluga and bowhead)

SanctSound has no Arctic site, so `calls/bowhead_*` and `life/beluga_*` come from the Scripps
Whale Acoustics Lab HARP moorings in Barrow Canyon, off Utqiagvik, Alaska (U.S. Navy-funded,
archived by NOAA NCEI in the same public bucket; U.S. Government data in the public domain).
The script reads a 60-second window from each long file. The calls were picked out by eye in
spectrograms: bowhead down- and upsweeps at 100-200 Hz during the October fall migration, and
beluga whistles and pulsed calls at 1-8 kHz during the May spring migration.

> NOAA National Centers for Environmental Information. Passive acoustic data, MBARC_LMR_ARCTIC04-B
> (Scripps Institution of Oceanography; J. Hildebrand, S. Wiggins). Files from
> `gs://noaa-passive-bioacoustic/mbarc_arctic/audio/`.

| Game sound | Recordings |
|---|---|
| `calls/bowhead_1`–`3` | Bowhead whale calls, `ARCTIC04B_DL07_091008_052441.x.flac` from 1040 s; played an octave up (2x speed) so they can be heard on small speakers |
| `life/beluga_*` | Beluga whistles and pulsed calls, `ARCTIC04B_DL07_100502_195230.x.flac` from 9000 s |
