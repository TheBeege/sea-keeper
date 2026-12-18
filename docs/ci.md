# CI notes

Workflows: `ci.yml` (sim tests, balance checks, game clippy and tests), `android.yml`,
`ios.yml`, and `release.yml` (installers and Steam builds).

## Build caches

Every Rust job uses `Swatinem/rust-cache`. GitHub keeps at most 10 GB of caches per repository
and evicts the least recently used ones past that. A warm cache makes CI about 4 to 5 minutes;
a cold Linux game job takes 20 to 28.

Rough sizes per branch: CI about 2.7 GB (less without debug info), Android 1.1 GB, iOS 1.3 GB,
and a Release run about 6.4 GB. When every pull request saved its own, a few open pull requests
were enough to evict main's caches, and about a third of jobs started cold.

So:

- Only `main` saves caches (`save-if: github.ref == 'refs/heads/main'`). Pull requests restore
  main's cache and only build what they changed.
- `release.yml` never saves caches. Releases are rare and would evict CI's.
- `ci.yml` builds tests without debug info (`CARGO_PROFILE_DEV_DEBUG: 0`), which shrinks the cache
  and speeds up the test build.

## Fewer runs

- A new push to a pull request cancels that pull request's older run of the same workflow.
  Runs on main and releases always finish.
- Android and iOS run on pull requests and on main, not also on every `claude/**` branch push
  (that ran them twice per pull request). Start them by hand from the Actions tab if needed.
- CI skips changes that only touch `website/`, `mobile/`, top-level Markdown, or the other
  workflows. It still runs for `docs/`: the tests read `docs/modding` and `docs/steam.md`.

No check is a required status check on main, so skipped workflows don't block merging. If you
make one required, drop its path filters first, or a skipped run will block the pull request.

## Phone layout check

The Linux game job also runs `tools/phone_layout_check.sh`: it renders the title screens and
the in-game screens at phone size (a Pixel 6 on its side, in a virtual X screen with software
Vulkan) in every language, and fails when anything runs off the screen, is cut off by a panel
that doesn't scroll, has text wider than its box, or draws letters past the edge of the panel
around them. Each screen is watched for over a second, so a panel that lays out wrong for a single
frame while it rebuilds still fails. The in-game screens include both side panels unfolded
(`zone`, `species`, `log`), which phones otherwise start folded. The report is in the step's log; the
screenshots are the `phone-layout` artifact. `crates/game/src/ui/layout_check.rs` explains the
rules and `crates/game/src/ui/layout.rs` the shared layout rules screens follow. Run it locally
with `cargo build -p sea-keeper && tools/phone_layout_check.sh` (`LANGS=en` for a quick pass).

Time goes to software Vulkan drawing the 3D sea (over 90% of the CPU in a profile; the game's
own code is about 3%, so an optimized build doesn't help). The check switches the sea off while
each screen settles and back on for the watch and the screenshot. With 13 languages the game
run took about 27 minutes on CI before that; each run may take up to `RUN_TIMEOUT` seconds
(default 3600).
