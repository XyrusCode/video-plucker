# Changelog

All notable changes to Video Plucker (Desktop) are documented in this file.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [6.1.0] - <PII type="DATE" id="107"/>

### Added
- Native crash reporting via the Sentry Rust SDK. The DSN is compiled in from the
  repository's `SENTRY_DSN` secret (or supplied at runtime with `VP_SENTRY_DSN`); panics
  and explicit errors are captured, with release and environment tags. No cookies or
  video URLs are attached.

### Fixed
- A Saved-site filter that became invalid after cookies expired could index past the end
  of the connected-site list and crash the UI thread. The index is now bounds-checked and
  clamped when the list changes.
- Per-site Saved fetch failures are shown again instead of silently looking like an empty
  screen — this is what made a failed Twitter/X refresh look like a crash.
- The Linux desktop entry now declares `StartupWMClass=yt-plucker` so dock pins group with
  the running window. CI asserts the `.deb` contains a valid entry ID, the app icons and
  the cache-refresh `postinst`, preventing a repeat of the v5/v6.0 launcher regression.

### Note
- The `xkbcommon … en_NG` Compose message is a benign locale warning from winit (it only
  affects dead-key input), and the Mesa Bay Trail Vulkan warning comes from the Intel
  driver; neither is a crash. Rune's default adapter selection is unchanged in this release.

## [6.0.2] - 2026-11-24

### Fixed
- Upgrades now migrate the 5.x webview localStorage: the old night-owl theme
  becomes dark and previously accepted terms are honoured, without a first-run
  prompt or a theme reset.
- Linux `.deb` packages now ship the app icon at 32, 128, 256 and 256@2 sizes,
  refresh the desktop/icon caches, and restore the 5.x launcher ID
  (`video-plucker.desktop`) so pinned dock items keep their icon. The old
  `yt-plucker.desktop` remains as a hidden scheme-handler alias.
- The Windows NSIS installer and uninstaller use the app icon.

## [6.0.1] - 2026-11-24

### Fixed
- Upgrades from 5.x now keep their settings: the Rune app reads the flat
  Tauri store format again and no longer resets config when new keys are absent.
- Saved plucks and the queue stored as keyed objects by 5.x are restored.
- The History screen loads `history.json` on launch instead of showing an empty
  list until the next download finishes.

## [6.0.0] - 2026-11-24

### Changed
- **The desktop UI is now native.** Tauri and the HTML/CSS/JS frontend are
  replaced by Rune, a GPU-rendered Rust UI framework. The app no longer ships a
  webview, a JavaScript runtime or any npm dependency.
- **All six screens survive the move:** Pluck, Queue, Saved, History, Search
  and Settings, along with the tray, first-run terms, update banner and the Zorin
  visual language from 4.18.0.
- **Packaging is framework-independent.** Windows NSIS, macOS DMG and Linux DEB
  installers bundle yt-dlp, ffmpeg and the cookie-unlock plugin, and register
  the `yt-plucker://` scheme themselves. The in-app updater verifies a SHA-256
  checksum from `latest.json` and launches the platform installer.
- The download engine, extractors, ledger, history, version-3 backups and the
  `yt-plucker://` protocol are unchanged, so the browser extension and the
  Kotlin Android app keep working.

### Verified
- `cargo check`, the Rust unit tests and headless Rune snapshots for every
  screen run on every pull request in CI.

## [4.18.0] - 2026-11-23

### Added
- **A Zorin-inspired desktop look.** The shell now uses Zorin OS's published visual
  language: a deep-navy rail and title bar with a bright-sky active marker, light
  grey content on white panels, 10px control and 16px panel radii, and 150ms
  transitions. The desktop layout — rail, tables, status bar — is unchanged.
- **A categorized Linux start-menu entry.** The `.deb` declares the `Video`
  category, so its desktop entry is filed under `AudioVideo;Video;` and launchers
  list it beside the other video apps. Deep-link URL handling is preserved.

### Fixed
- **Updates are detected immediately.** The updater used the Tauri v1 response
  shape (`shouldUpdate` / `manifest`), so an available release read as "up to
  date" and no banner ever appeared. It now uses the Tauri v2 `Update` object
  returned by `check()`, installs through that object, and rechecks when the
  window becomes visible again. The updater permission is now granted in the
  window capability, so the API is reachable in the first place.

## [4.17.0] - <PII type="DATE" id="13"/>

### Added
- **A History tab.** A new rail destination logs every download this install ever attempted,
  finished or failed, with title, format, date and verdict. Each row has *Download this again*
  (re-queues the stored link, no duplicate prompt), *Copy original link* and *Remove from history*,
  plus a *Clear history* button in the header. Failed entries are kept too, so a link that never
  landed is not lost. History is recorded by the backend when yt-dlp moves the finished file into
  place, so it works however the download was started; it is local to this machine and is not part
  of dumps and backups.
- **Per-source subfolders.** Downloads are now sorted into one folder per site inside the
  destination folder (`YouTube/`, `X/`, `TikTok/`, `Reddit/`, `Instagram/`, …, `Other/` for
  anything unrecognised). Playlist subfolders still nest inside those.
- **Download all on Saved and Queue.** The Saved view gains a *Download all* button (it downloads
  whatever the site filter shows), and the Queue view's *Start all* is now labelled *Download all*.
  Both, plus the batch grid's *Pluck all*, ask once for the whole batch when some of the links are
  already in the history instead of asking per link, and both work from the duplicate ledger even
  when the file is no longer on disk.
- **Clear temp files.** Settings → Downloads gains a *Clear temp files* button. All partial and
  merge-intermediate files now live in a single `.incoming` folder inside the destination folder
  instead of next to the finished files, and that folder is what gets cleaned.
- **A duplicate prompt everywhere.** The already-downloaded warning now guards every way of starting
  a download — Saved tiles, parked queue items, deep links and plain analyze — instead of only the
  Pluck card; re-downloading from History is explicit and skips the prompt. The bulk starts check
  the whole batch once instead of skipping silently.

### Fixed
- **Unlimited parallel downloads now behave as unlimited.** The pause path leaked its slot in the
  parallel scheduler (a paused job held a slot forever), which could starve the queue. A paused job
  now releases its slot; Resume re-queues through the FIFO. A cancel or pause that lands between a
  self-heal respawn and the process registration kills the new process too, not just the dead pid.
- **Pause and cancel actually stop a download.** On Linux and macOS, cancelling killed yt-dlp but
  not its ffmpeg child, so the merge kept running and the file stayed locked. The whole process
  tree is now killed (on Windows via `taskkill /T /F`).
- **Failed downloads can always be removed individually.** The *Remove from list* row action is
  offered for every job state (it used to vanish in some), and removing a live download cancels it
  first. Clear-finished remains as the bulk path.
- **Duplicate detection sees nested folders.** The destination-folder scan now recurses (playlist
  folders, per-source subfolders) and ignores the `.incoming` staging folder and `*.part` files.
- **Recording a finished download no longer happens in the frontend.** The ledger and history are
  written by the backend on yt-dlp's `after_move:DONE` line, fixing playlists being logged as one
  entry with the last item's id and a size of 0 — sizes are read from disk and every item is logged.

## [4.16.0] - 2026-11-15

### Added
- **Unlimited parallel downloads.** Parallel mode's *Max concurrent downloads* setting now
  offers *Unlimited* — every queued download starts immediately instead of waiting for a
  slot. Queue mode still downloads one at a time.
- **Copy original link.** Every download row (active, failed, parked queue) and every tile
  on the Saved tab now has a *Copy original link* action that puts the link the download
  came from back on the clipboard. Streaming-site episodes are the exception: they have no
  single URL to copy.
- **A default-quality setting.** Settings → Downloads gains a *Default quality* select that
  shares the same setting as the Pluck tab's Format select, so the two can never disagree.
  The default is now **480p**: on update every install is switched to 480p once, and any
  choice made after that is kept.

### Changed
- **Faster downloads.** yt-dlp now transfers up to 16 fragments of a video at once (was 4),
  which saturates the connection on hosts that throttle per connection, and stalled
  connections time out after 30 s instead of hanging the job.
- **A hidden window costs nothing.** Closing to the tray or minimizing now tears the
  window down after a few seconds instead of keeping the whole WebKit webview compositing
  forever. Downloads keep running in the backend; reopening (tray, deep link) rebuilds the
  window and reattaches to the live downloads, and progress events are not emitted while
  there is no window to show them.

## [4.15.2] - 2026-11-13

### Fixed
- **Restoring a phone backup now brings its browser logins with it.** The Android app keeps a
  login made in its in-app browser as a `cookies_<site>` value, and only exports *imported*
  cookie files, so a backup from a phone whose X or TikTok login came from the browser restored
  a desktop with no login for those sites — the Saved tab reported "not signed in" even though
  the phone worked. Import now turns those values into the `cookies.txt` files the desktop reads,
  for X, TikTok, YouTube and VK. A cookie file the backup does carry is left as it is.

## [4.15.1] - 2026-11-13

### Fixed
- **Saved lists from X no longer fail with HTTP 431.** The Saved tab sent every cookie in the
  imported `cookies.txt` to the site, and a `cookies.txt` exported from a phone browser is often a
  whole-browser dump: its hundreds of unrelated cookies pushed the request header over X's limit.
  Each site's read is now scoped to that site's own cookies, the way a browser and yt-dlp already
  scope them, so a whole-browser export works instead of being rejected. The imported file itself
  is not changed.

## [4.15.0] - 2026-10-19

### Added
- **A download ledger.** Every finished download is recorded by its video id, so the app knows
  what it already has.
- **Duplicate check.** Analyzing a video you already have now says so and skips the download
  instead of fetching it a second time. The match is on the id in the file name, so a video the
  phone already has is recognised too once the two apps share a backup. There is a *Download
  anyway* button when you want it anyway.

### Changed
- **Backups are now version 3.** A backup carries the download ledger alongside the settings,
  cookies and queue, and importing one merges the ledger rather than replacing it. Backups from
  older versions still import.

## [4.14.0] - 2026-10-19

### Added
- **A Saved tab.** The videos you saved on YouTube, X, TikTok and VK, read with the cookies you
  already imported for those sites. One tile per video, with the site, the author and a Pluck
  button. A site you have no login for is never read and never offered, so the filter cannot lead
  to an empty list that looks like a bug. One site refusing does not hide the others.
- **YouTube lists.** Watch Later, Liked videos, and your own playlists, when YouTube is
  connected.

### Notes
- Read-only, on purpose. Removing a video from these lists means calling each site's private
  endpoint, and every one of them answers with success whether or not it did anything, so a
  removal cannot be confirmed without reading the whole list again.
- The HttpOnly cookies these sites need are read out of the imported cookies.txt. They look like
  comments in that file, and a reader that skips comments skips exactly the cookies that matter.
- The version is 4.14.0 and not 4.12.0: 4.10.0, 4.12.0 and 4.13.0 are already taken by the
  releases of the old numbering, and the release workflow skips a version that has a release.

## [4.11.0] - 2026-10-19

### Added
- **Several links at once.** The link field takes one URL per line. One link is analysed into
  the detail card, as before. Several links are analysed into a grid of tiles, a few at a time,
  each carrying the thumbnail, the title, the site and the length.
- **A link that could not be fetched can be fetched again.** The tile says what went wrong in
  its own thumbnail, with a Refetch button on it.
- **Pluck all** starts every tile in the grid at once, through the same queue as everything
  else, so the app still runs one download at a time unless it is told otherwise.

### Changed
- **Plucking empties the field.** The link is in the queue now, so the field is empty again.
  In a batch, the plucked tile leaves the grid for the same reason.

## [4.10.0] - 2026-10-19

### Added
- **A failed download can be retried.** The row's primary action is now Retry. It runs the same
  download again, keeping the yt-dlp archive, so items that already finished are not downloaded a
  second time, and picking up a cookies.txt imported since the failure.
- **A dropped connection is retried by itself.** A transport failure (the network went away, the
  socket timed out, the origin answered 5xx) is run again up to three times, 2s then 5s then 12s
  apart, and the row says so while it waits. Forward progress puts the budget back, so a long
  download over a flapping connection never gives up. A login gate, a photo post and a missing
  page are not retried: running them again gets the same answer.

### Changed
- Failure text is now plain about which kind of failure it was. A transport failure says the
  network dropped instead of "Download failed."

## [4.9.1] - 2026-10-19

### Fixed
- **A cleared download took its failure text with it.** The failure notice is a sibling row of
  the download row. Removing the download row left the notice behind, so "Download failed."
  stayed on screen with nothing behind it. Clearing a download, removing it from the list, or
  parking it for later now takes the notice with it.

## [4.9.0] - 2026-10-19

### Changed
- **The desktop app is a desktop app.** The 4.8.0 mirror of the phone layout is replaced by a
  workbench: a left rail for the four destinations, Downloads and Queue as tables with a sticky
  header, Settings as two panes, and a status bar that reports engine state, active count,
  throughput, the destination folder and the version.
- **Frameless window on Windows.** The title bar carries the brand and the minimise, maximise
  and close controls. Close still hides to the tray. macOS and Linux keep their native
  decorations.
- **`DESIGN.md` is independent.** It is no longer a mapping of the Android contract. Desktop and
  Android now each own their own design; they share only the name, logo, accent hue and dump
  format.
- **Two reds, on purpose.** `--accent` (`#FF2D55`) marks, `--accent-fill` (`#E01E45`) carries
  white text, because white on the brand red is 3.64:1 and fails AA.
- **Status is a word in a fixed column**, not a shape, and no text is uppercase.

### Fixed
- Failure text uses its own red, so a failure never reads as a button.
- Icons are drawn SVG in one stroke weight, not Unicode glyphs.
## [4.8.0] - 2026-10-18

### Added
- **Backup & Restore.** Settings can be exported to, and imported from, the same dump file the
  Android app writes. A dump moves between either machine unchanged: settings, per-site login
  cookies and the parked queue. The file contains live session cookies, so keep it private.
- **UI contract.** `DESIGN.md` pins the colour, spacing, typography, component and motion values
  this app and the Android app are both held to, so the next visual change is made once instead
  of twice. The Android repository holds the canonical copy; this repo documents how each rule
  lands in CSS.
- **UI smoke tests.** The frontend now has a test suite. It asserts the design tokens match the
  contract, that every element id `main.js` looks up on boot actually exists, and that
  downloads stay inside the Pluck tab. Wired into CI, which never ran the existing Rust tests
  either.

### Changed
- **The app is now the phone's colour.** The accent was Apple blue throughout, with a pink
  gradient hardcoded on the logo square as the only brand colour in the app. Both are gone; the
  accent is a single token now. Layout follows the shared contract too: a brand top bar, pill
  navigation, flat rows instead of translucent cards, section headers with an accent dot, and a
  Material toggle instead of a bare checkbox.
- **Downloads moved under the Pluck tab.** They sat outside the view system, so the list
  rendered on the Search and Settings tabs as well.

### Fixed
- **A cookie-manager failure is visible wherever you are.** Errors were written into the Pluck
  tab's error line, which is not rendered on any other tab.
- **"Start all" starts downloads in the order the list shows.** It iterated the store in
  insertion order while the list was sorted oldest-first.
- **A download card no longer overflows.** Its controls were laid out in a row with no wrapping,
  which broke past three visible buttons.
- **"Start all" no longer turns red on hover.** It was borrowing the styling of the destructive
  "Clear finished" button.
- **The app no longer renders a blur that blurs nothing.** Every panel asked for a backdrop
  filter over a flat background with nothing behind it, at the cost of a compositing layer.

## [4.5.1] - 2026-08-23

### Fixed

- Browser-cookie downloads no longer fail with "Could not copy Chrome cookie
  database" while Chrome is running: the bundled ChromeCookieUnlock yt-dlp
  plugin is now actually loaded (it shipped since v4.4.0 but was never passed
  to yt-dlp via `--plugin-dirs`).
- Cookie profiles saved as "x.com" now serve twitter.com links (and vice
  versa), matching how the sites share logins.
- The cookie-copy failure now shows plain-language guidance instead of the
  raw error.

### Note

Version numbering continues from the last feature release line at the
maintainer's request; v4.10–v4.13 releases contained no functional changes
over v4.5.0.

## [4.13.0] - 2026-08-22

### Added

- Queue for later: failed downloads can be parked on a dedicated Queue tab
  and restarted whenever you like — nothing auto-starts, and parked items
  survive app restarts.
- Report button on failed downloads opens a pre-filled GitHub issue, with
  automatic duplicate detection pointing you at an existing report when one
  already covers the same failure.

### Changed

- Failed downloads now show a plain-language explanation instead of raw
  yt-dlp output (e.g. login-required sites point at the Cookie Manager).
  Technical details still travel with every issue report.
- Self-healing downloader: when a site breaks because the bundled yt-dlp got
  outdated, Video Plucker updates it automatically in the background and
  retries once.
- AllAnime is greyed out in Search while broken upstream; LuciferDonghua
  remains available.

### Fixed

- In-app updater now verifies update signatures correctly (the embedded
  public key was a placeholder, which made silent updates fail).

## [4.5.0] - 2026-08-13

### Added

- Download queueing: downloads now run one at a time in first-in, first-out
  order instead of all at once.
- Pause and resume: pause an in-progress download and pick it back up later.
  Partial progress is kept, and already-finished items in a playlist are skipped
  on resume.
- Links to the XyrusCode software catalogue and to the Discord community, in the
  app footer.
