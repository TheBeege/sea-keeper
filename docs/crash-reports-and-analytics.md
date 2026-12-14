# Crash reports and play statistics

Sea Keeper can send two things, and only if the player says yes:

- **Crash reports** go to [Sentry](https://sentry.io) (or any service that accepts Sentry's
  envelope format, such as GlitchTip or Bugsink).
- **Anonymous play statistics** go to [PostHog](https://posthog.com) (EU cloud by default), or
  to [Aptabase](https://aptabase.com).

Whatever the player chooses, every crash also writes a plain-text **crash log** to a `crashes`
folder next to the saves (for example `~/.local/share/sea-keeper/crashes` on Linux,
`%APPDATA%\sea-keeper\crashes` on Windows, `~/Library/Application Support/sea-keeper/crashes`
on macOS). Settings > Privacy has a button that opens it, and the title screen points to a new
one after a crash.

## What the player sees

The first launch of a build that has a service set up shows a question with one switch per
service. Both start at "No". "No thanks" or "Continue" without switching anything on sends
nothing. Settings > Privacy changes the answer at any time. A build with no service set up
never asks and never sends.

## What is sent

**Crash report:** the panic message and where it happened, the stack trace (function names
and file paths inside the source tree only), the game's version, OS and CPU architecture, the
graphics card name, vendor and device ids, driver and backend (Vulkan, Metal, DX12), what the
game was doing (menu or playing, the start, map size, year, speed), the language, and the last
few warnings the game logged. The player's home folder is replaced by `~` in messages.

**Play statistics:** a random install id (in `analytics-id.txt`, renewable from Settings), a
random id per launch, the game's version, OS, architecture and language, and these events:

| event | sent when | main properties |
|---|---|---|
| `app_started` | the game starts | |
| `game_started` | a new or loaded game begins | start, map size, new game, laurels, tier, Triton's lesson or not |
| `tier_reached` | the first species of a higher tier settles | tier |
| `power_unlocked` | a power becomes available | power |
| `power_first_used` | a power is used for the first time in a game | power |
| `goal_completed` | one of Olympus's challenges is done | goal id |
| `endgame_won` | an endgame is won | endgame id |
| `progress` | every 5 minutes of unpaused play | tier, species settled, Glory, challenges done, uses of each power, speed |
| `lesson_step` | a step of Triton's lesson shows | step name and number |
| `lesson_left` | the lesson is finished, left, or its sea quit | step reached, finished or not |
| `game_left` | back to the title, or the game closed | the same as `progress`, and why |

Every event also has the start, year, tick, `game_minutes` (game time at 1x speed, so pacing
compares across players who fast-forward) and `play_minutes` (real unpaused minutes in this
session). Nothing else: no names, world names, file paths, hardware serials or typed text.
PostHog events are sent as anonymous events (no person profiles, GeoIP off).

## Setting up the services

Keys are read when the game is **built**, from environment variables, so they never live in
the source. The release workflow passes them from the repository's Actions *variables*
(Settings > Secrets and variables > Actions > Variables; secrets with the same names work too). Pull request builds never get them.

| variable | what |
|---|---|
| `SEA_KEEPER_CRASH_DSN` | the Sentry DSN, `https://<key>@<host>/<project>` |
| `SEA_KEEPER_ANALYTICS_KEY` | the PostHog project API key (`phc_...`), or an Aptabase app key (`A-EU-...`) |
| `SEA_KEEPER_ANALYTICS_HOST` | optional: `https://us.i.posthog.com` for PostHog's US cloud, or a self-hosted Aptabase |

Both keys are public by design (they only allow sending), which is why they are variables and
not secrets.

**Sentry**

1. Sign up at sentry.io (the free Developer plan takes 5,000 errors a month). Choose the EU
   data region if you want data kept in Frankfurt.
2. Create a project with the platform **Rust**, then copy its DSN from Project Settings >
   Client Keys.
3. In Project Settings > Security & Privacy, turn on **Prevent Storing of IP Addresses**.
4. Add the DSN as the `SEA_KEEPER_CRASH_DSN` variable.

**PostHog**

1. Sign up at eu.posthog.com (EU cloud; 1M events a month free).
2. In Project settings, turn on **Discard client IP data**.
3. Copy the project API key (`phc_...`) and add it as `SEA_KEEPER_ANALYTICS_KEY`.

## Testing

Set the same variables at run time to point a debug build at a service, and
`SEA_KEEPER_CRASH_TEST=<seconds>` to crash on purpose after that many seconds:

```sh
SEA_KEEPER_CRASH_DSN=https://<key>@<host>/<project> SEA_KEEPER_CRASH_TEST=20 cargo run -p sea-keeper
```

`SEA_KEEPER_CRASH_DIR` moves the crash log folder.
