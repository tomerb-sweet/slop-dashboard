# Slop meter

How much slop did you merge today? A menu bar app for macOS, Windows and Linux that shows your merged MRs or PRs and changed lines across every project on GitLab or GitHub.

Each repository is a building that grows with the lines you changed. Every lit window in the tower is a merged MR or PR.

![Slop city: repositories as buildings next to the tower of merged PRs, with made-up data](packaging/screenshot.png)

## Install

| | Download |
|---|---|
| macOS (Apple silicon) | [slop-meter-mac.zip](https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-mac.zip) |
| Windows (x86-64) | [slop-meter-x86_64.exe](https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-x86_64.exe) |
| Windows (ARM) | [slop-meter-arm64.exe](https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-arm64.exe) |
| Arch Linux (x86-64) | [slop-meter-x86_64.pkg.tar.zst](https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-x86_64.pkg.tar.zst) |
| Debian and Ubuntu (x86-64) | [slop-meter-amd64.deb](https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-amd64.deb) |

The app isn't signed with a paid developer certificate, so macOS and Windows warn about browser downloads. On macOS, allow it under System Settings → Privacy & Security → Open Anyway. On Windows, choose More info → Run anyway.

Or download and start it with one line:

```bash
# macOS
curl -LO https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-mac.zip && unzip -q slop-meter-mac.zip && open "Slop Meter.app"
```

```powershell
# Windows (x86-64)
Invoke-WebRequest https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-x86_64.exe -OutFile slop-meter-x86_64.exe; .\slop-meter-x86_64.exe
```

```powershell
# Windows (ARM)
Invoke-WebRequest https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-arm64.exe -OutFile slop-meter-arm64.exe; .\slop-meter-arm64.exe
```

```bash
# Arch Linux
wget https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-x86_64.pkg.tar.zst && sudo pacman -U slop-meter-x86_64.pkg.tar.zst
```

```bash
# Debian and Ubuntu
wget https://github.com/yuvald-sweet-security/slop-dashboard/releases/latest/download/slop-meter-amd64.deb && sudo apt install ./slop-meter-amd64.deb
```

To build it yourself, with Rust and, on Linux, the development packages of WebKitGTK 4.1, GTK 3 and libayatana-appindicator:

```bash
cargo install --locked --git https://github.com/yuvald-sweet-security/slop-dashboard.git
```

## Use

The app reads your merges through a command-line tool that you have to be logged in to:

| | Tool | Log in |
|---|---|---|
| `slop-meter --gitlab` (the default) | [`glab`](https://gitlab.com/gitlab-org/cli) | `glab auth login` |
| `slop-meter --github` | [`gh`](https://cli.github.com) | `gh auth login` |

If the tool is missing or not logged in, the window says what to do and tries again every minute.

GitLab mode uses `glab`'s default server. To change it, run `glab config set -g host gitlab.example.com`. Both modes can run at the same time, each with its own menu bar icon.

To make GitHub the default, put this in `config.toml`. `--gitlab` and `--github` still win over it:

```toml
forge = "github"
```

| | Config file |
|---|---|
| macOS | `~/Library/Application Support/Slop Meter/config.toml` |
| Linux | `~/.config/slop-meter/config.toml` |
| Windows | `%APPDATA%\Slop Meter\config.toml` |

The Mac app takes the same arguments, for example `open -n "Slop Meter.app" --args --github`.

The app looks for a newer release on GitHub twice a day. When there is one, the menu and the window link to it; nothing is installed by itself. Check for Updates in the menu looks right away.

Closing the window leaves the app in the menu bar. Its menu has Open, Sync Now, Check for Updates, Start at Login, Protect OLED Screen, Use My Location for Weather and Quit.

Protect OLED Screen lowers the risk of burn-in: the picture moves by a few pixels every two minutes, and dims after ten minutes without mouse or keyboard input in the window.

It always rains in Slop city, unless you give it real weather. There are two ways:

- Name a city in `config.toml`, like `city = "London"`. This wins over the menu.
- Turn on Use My Location for Weather in the menu. The system asks whether the app may use your location. On Linux this needs GeoClue.

Only then does the app contact [Open-Meteo](https://open-meteo.com), which provides the weather data (CC BY 4.0). It sends the city's name or your coordinates, rounded to about 10 km.

To look at another day, pass its date. This also works while the app is running, and Open goes back to today:

```bash
slop-meter --date 2026-12-21
```

## Experiments

These features can be turned on and off at the end of `config.toml`. Quit the app and start it again after a change. This turns off the ones that are on by default, and turns on all the others:

```toml
[experiments]
achievements = false
living_city = false
demolition_crew = true
cinema = false
day_and_night = false
ghost_town = true
clickable_periods = true
ai_factories = true
team = ["my-group"]
company = ["my-group", "another-group"]
district_wars = true
league = true
developer_profiles = true
```

| | On by default | |
|---|---|---|
| `achievements` | yes | Daily and monthly goals, behind the trophy button. Reaching one sets off fireworks, and monthly goals unlock building skins for good. |
| `living_city` | yes | Your open MRs or PRs stand on the roofs, and in a list below the city: scaffolds are drafts, cranes are open, a light means that checks are running, and flames that they failed. A fire truck comes when they pass again. A repository with open work has a building even without a merge. |
| `demolition_crew` | no | Shows wrecking balls for your open MRs or PRs with at least 250 net deletions, until they are merged or closed. Click the rig to open the MR or PR. Needs `living_city`. |
| `cinema` | yes | Replay the day, week or month merge by merge, behind the play button, and save it as a GIF in your home folder. The GIF has dates and totals, but no names of repositories or people. |
| `day_and_night` | yes | The sky follows your clock: dawn from 5:00, day from 7:00, dusk from 17:00, night from 19:00. |
| `ghost_town` | no | Retains idle lots in spare city space. Dark windows, cracks, vines, boards and damaged roofs reflect 7, 14, 30 and 60 days since a visible merge in the selected scope. Only cached history counts. Group history covers 40 days. |
| `clickable_periods` | no | Click the week or month to see its whole city, and again to go back. |
| `ai_factories` | no | A factory on the roof shows which AI tool made the slop: Claude, Codex, Gemini or a mix. The shares are below the city. |
| `team`, `company` | no | Switch the city to everyone's merges in these GitLab groups or GitHub owners. Subgroups like `group/subgroup` work too, and so do single repositories on GitHub. |
| `district_wars` | no | Open Company → District Wars. This requests and caches group author logins. Each weekly district starts with one tile while space remains. Remaining tiles go to the highest merges per active author divided by one plus tiles held. Click a territory or district to inspect its score. |
| `league` | no | Shows who is behind the merges of the team and company cities: whoever merged the most in a repository, in the period that the city shows, stands on its roof, and the podium button opens this week's standings. |
| `developer_profiles` | no | Use Profiles or click a rooftop resident in Team or Company to compare monthly cities and weekly totals. This requests and caches group author logins even without the league. |

When everything is inside one group, every repository gets a color. With more than ten, colors repeat, but never next to each other.

The team and company cities count merges per repository. Features that use author logins request them when enabled. Their data covers the last 40 days and is updated every half hour. The first time, it can take several minutes to arrive.

In the league, a district's score is its merges per person. Tourist is for the most repositories, Diplomat for the most districts and Janitor for the most lines deleted on balance. Anti Slopper goes to the author with the fewest total added and deleted lines across their merges for the period. At least one credited merge is required, even if it counts for zero lines. Ties share the award. Bots take part too. The logins stay in `everyone.json` on your computer, and turning off all features that use logins removes them the next time the app syncs. Turning it on fetches the 40 days again.

The living city asks for your 30 most recently updated open MRs or PRs every two minutes while the window is open, and saves nothing. It only appears in your own city, not on past dates.

The AI factories go by lines like "Generated with" and "Co-authored-by" in the descriptions of MRs and PRs. Without one, a merge counts as unknown. The app keeps only the name of the tool, not the description. Turning this on fetches the history again.

To compare with and without, `slop-meter --mock` uses the same settings on made-up data and runs next to the real app.

## What counts

- **MRs and PRs:** everything you authored that was merged, promotions included. The team and company cities count everyone's.
- **Lines:** added plus deleted, without lockfiles, vendored, generated, snapshot and fixture files, or `env/*` and `build/*` promotions. An MR or PR with a merge commit among its latest 100 commits counts as one without lines, because the merge brings in work from elsewhere.
- **Building heights** are on a logarithmic scale.
- **Weeks** start on Sunday.

## How it works

- The menu bar process calls `glab` or `gh` every 10 minutes and keeps the history in one JSON file. It never reads your token.
- The first start fetches the last 30 days, then works back to about 400 days with pauses in between.
- The window is a separate process that gets the history over a pipe and exits when closed, so no webview stays in memory.

| File | |
|---|---|
| `src/forge.rs` | what counts as a line, and what GitLab and GitHub share |
| `src/gitlab.rs`, `src/github.rs` | the queries |
| `src/config.rs` | the config file |
| `src/weather.rs`, `src/location.rs` | the weather, and where to take it from |
| `src/setup.rs` | what to do when the tool is missing or not logged in |
| `src/sync.rs` | when to fetch |
| `src/credit.rs` | which AI tool a description credits |
| `src/sites.rs` | open MRs and PRs |
| `src/league.rs` | the standings |
| `src/goals.rs` | achievements and skins |
| `src/stats.rs` | days, weeks and months |
| `src/cinema.rs` | the replay and the GIF |
| `src/city.rs`, `src/ui.rs`, `src/ui/`, `src/style.css`, `src/idle.js` | the page |
| `src/agent.rs`, `src/window.rs` | the two processes |
| `src/update.rs` | the check for a newer version |
| `src/mock.rs` | made-up data for `--mock` |
| `src/platform.rs` | everything specific to one operating system |

## Development

- `cargo make` checks formatting, clippy and tests, like CI. Install it with `cargo install cargo-make`.
- `cargo make bundle-mac`, `bundle-linux` and `bundle-windows` write packages to `dist`. Linux can build all three; it needs `clang`, `llvm` and `apple-codesign` for the Mac app, `cargo-xwin` for Windows and `cargo-deb` for the `.deb`.
- `cargo run -- --mock` runs the app on made-up data, without a network. Something merges every 10 seconds.
- `cargo run --example render -- page.html` writes the page as static HTML with the same made-up data. Add a `history.json` to use real data, and a date for another day.
- `SLOP_METER_DATA_DIR` moves the data folder.

## License

[MIT](LICENSE)

Set `hall_of_fame = true` under `[experiments]` for monthly statues in Team and Company. Architect rewards the most credited merges. Tourist, Diplomat, Janitor and Anti Slopper follow the league rules. Ties share awards. The selected month is provisional. The app caches author logins and records winners in hall-of-fame.json only when sync covers the entire previous month. Months missed outside the 40-day cache cannot be reconstructed. To remove past awards, quit and delete the archive.
