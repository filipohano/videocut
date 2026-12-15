# FillernCut

Download, crop, trim and watermark videos on your Mac or Windows PC — everything runs locally, powered by ffmpeg.

- **Downloader** for **TikTok**, **Instagram**, **X/Twitter** and **YouTube** links. TikTok comes in source quality
  *without* the watermark (full links, `vt.tiktok.com` share links, or just the 19-digit post id), and TikTok
  **photo posts** are built into a 1080×1920 video with their sound (3 s per photo; a single photo with music lasts as long as the music, up to 60 s).
  **Instagram photo posts** work too: with music they become a 1080×1920 video of the photo(s) and the part of the
  song the post plays (3 s per photo, or as long as the music for a single photo); without music a single photo opens
  as a photo to edit and a carousel becomes a silent video. Instagram only hands out the music to a logged-in
  browser (see below). **X/Twitter posts with photos** work too, at full size: one photo opens as a photo to edit,
  several are built into a 1080×1920 video (3 s per photo). Only public tweets: Twitter doesn't show the pictures
  of deleted, protected or sensitive ones without a login.
- **YouTube** videos, Shorts and past live streams (`youtube.com/watch`, `youtu.be`, `/shorts/`, `/live/`, YouTube
  Music links) download as an H.264 mp4 with sound, up to 1080p. A video inside a playlist link is just that video;
  playlists and channels aren't downloaded. A live stream that hasn't ended yet is refused instead of downloading
  forever.
- **Telegram queue.** Share TikTok, Instagram, X and YouTube links from your phone to Telegram channels of your own,
  and they wait in queues on the start screen: one tap opens one for editing. Add as many channels as you like
  with **+ Add channel** (one queue per channel), show **1 column or 2 columns**, and pick which queue each column
  shows in its drop-down (which also shows how many links wait in every queue). The app reads every channel when
  it launches and every 30 minutes while it's open (each queue has its own **Refresh**, which reads that channel
  at once and starts its 30 minutes over). Everyone uses their own channels, so your links only ever reach your
  own copy of the app. No bot and no server, see [Telegram queue](#telegram-queue).
- **Photos too**: open a JPG, PNG or WebP and crop it, add watermarks and text, and export as JPG (with a quality
  slider) or PNG (lossless, keeps transparency). Phone photos that are stored sideways are handled.
- **Editor** with a large live preview: drag-to-crop with aspect-ratio presets, trim in/out, and an exact
  "what you see is what you get" export.
- **Watermark library.** Upload a logo once, or **add text** (any installed font, bold/italic, colour, outline,
  shadow), and it's in the **Add watermark ▾** drop-down every time you open the app. Use several at once; each
  remembers its own position, size and opacity. Drag them anywhere in the preview, even so a PNG's transparent
  margin hangs outside the picture. The visible part always stays inside the frame.
- **Text on the video.** The **Text** section (below Watermarks) works like the text tool in Instagram and TikTok
  stories, for covering or changing a caption: type new text and it is put on top of the video. It uses the
  bundled **TikTok Sans** font, and each text can have a solid background block with rounded corners that hugs
  every line (a short line under a long one gives the stepped TikTok shape), or no background at all. Pick the text
  colour and the background colour from the quick swatches (white, black, red, yellow, …) or any colour you like,
  and set the size, bold and left / centre / right alignment. Text can have several lines, and you can add several
  texts to one video. Drag a text anywhere in the preview and drag the dot at its corner to resize it. It is burned
  in on export, exactly as you see it (also in batches and on photos). **Styles ▾** keeps looks you like, so you can
  apply them to any text later.
- **Remove text (AI add-on).** Remove captions and other text from photos, and from videos where the picture
  stands still (photo posts with music, and slideshows), and fill in what was behind them, like "content-aware
  fill". It's an add-on: download it once in **Settings → Add-ons** (about 30 MB) and the **Remove text** section
  in the editor unlocks. Press **Draw a box over the text** and drag over the caption; with **Only the letters**
  on, only the white or black letters inside the box are filled and the rest of the picture stays exactly as it
  was. For a slideshow you pick the photo with **‹ ›** and the fill only covers that photo. Undo takes a fill back,
  and **Show the original** compares. It runs on your computer (MI-GAN by Picsart AI Research, run by the
  pure-Rust engine tract); nothing is uploaded. Videos that move aren't supported: every frame would have to be
  filled, which is slow and flickers.
- **Tidy folders.** Downloads are only temporary (deleted when you move on to the next video, and on the next launch); finished exports are kept in
  `~/Movies/FillernCut/Finished`, all named by date and time (`2026-10-01_15-42-07.mp4`) so they sort
  chronologically. The export folder and "ask where to save" are in Settings.
- **Sensible file sizes.** The export aims for the original's bitrate (adjusted for crop and the quality slider)
  instead of a fixed high quality, and shows the expected size before you export.
- **⌘N** (or **⌘R**) starts over with a new video or photo (it asks first if you have edits you haven't exported), **⌘O** opens
  one.
- **Undo / Redo** (⌘Z / ⇧⌘Z, or the arrows in the header) for crop, trim, quality and every watermark and text change.
  A drag or a burst of typing is one step.
- **Batch**: set up the crop, watermarks, text and quality on one video, press **Batch…**, add more videos (or drop
  several at once), and they're all exported with the same edit, one after another.
- **History** of every download and export, with preview images, "Show in Finder", "Edit again" and "Copy link".
  Removing an entry never deletes the video.
- **Preview volume** slider in the player bar (only affects what you hear in the app, never the export).
- **Fast export**: H.264 with a quality slider. You choose the encoder in Settings → Video encoding: Automatic
  (the best working one), the graphics chip (Apple VideoToolbox, NVIDIA NVENC, Intel Quick Sync or AMD AMF), or
  the CPU. If a chosen GPU encoder refuses a file, the export is retried on the CPU.
- **Updates from GitHub**: checks on every launch, shows an *out of date* banner, and can install new versions
  by itself (Settings → Updates).

Requires an Apple-silicon Mac (M1 or newer) with macOS 12+, or a 64-bit PC with Windows 10/11.

## Install

1. Download `FillernCut_<version>_aarch64.dmg` from the [latest release](../../releases/latest) and drag the
   app to *Applications*.
2. The app isn't notarized by Apple, so the first launch needs **right-click → Open** (or
   `xattr -dr com.apple.quarantine /Applications/FillernCut.app`). Updates installed by the app itself don't
   show this prompt again.

**Windows:** download `FillernCut_<version>_x64-setup.exe` from the same page and run it (no admin rights needed).
The installer isn't code-signed, so SmartScreen may say "Windows protected your PC": click **More info → Run
anyway**. Shortcuts use **Ctrl** instead of ⌘ (Ctrl+N / Ctrl+R new, Ctrl+O open, Ctrl+Z undo).

## Updates

On every launch FillernCut asks GitHub whether a newer release exists. Settings → Updates picks what happens:

| Mode | Behaviour |
| --- | --- |
| **Install automatically at launch** (default) | A splash screen checks **before the app opens**. If there is a newer version it is installed first and the app starts as the new version; otherwise it opens as normal. Offline or slow? It skips after a few seconds and opens anyway. |
| **Tell me, and let me decide** | Shows an "out of date" banner and a header badge with an **Update now** button. |
| **Only when I check** | No check at launch; use **Check now**. |

Updates are signature-checked against the key built into the app, so only builds signed by this project install.

The downloader (**yt-dlp**) isn't part of the app: it is downloaded (checksum-verified) on first launch and
refreshed in the background at launch (toggle in Settings → Downloads), because Instagram/X/TikTok break it often.

## Downloads: logins and limits

- **Instagram** (and some X posts) need you to be logged in. In *Settings → Downloads* choose the browser you're
  logged into; yt-dlp reads its cookies locally and nothing is sent anywhere else. Safari additionally needs
  *Full Disk Access* for FillernCut (System Settings → Privacy & Security).
  Instagram's **share links** (`instagram.com/share/…`, what the app's Share button copies) work as well: the app
  follows them to the post first. When Instagram refuses a request made with your browser login (HTTP 400), the
  download is tried once more without it, which works for public posts.
- **When a download fails**, the error has a **Show log** button (also in *Settings → Troubleshooting*). The log
  shows what the app did: the link, how it was read, where an Instagram share link led, the downloader's command
  and everything it answered (verbose). **Copy log** copies it to send along. It stays on your computer and holds
  no passwords or cookies.
- **YouTube** is the site that changes the most, which is why the downloader is refreshed at every launch (Settings →
  Downloads). Some connections (VPNs, shared networks) are asked by YouTube to "confirm you're not a bot", and
  age-restricted videos need a login: choose your browser in Settings → Downloads, as for Instagram, and try again.
  Downloads are limited to 1080p because above that YouTube only has VP9/AV1, which are huge and slow to edit.
- **TikTok** uses a third-party watermark-free API first (original quality, photo posts) and falls back to yt-dlp
  for plain videos. If that service is down, ordinary videos still work through yt-dlp.
- Only download content you have the right to use.

---

## Telegram queue

Collect links on your phone and open them on your computer, without copying anything between the two.

**Set it up once (2 minutes):**

1. In Telegram, create a channel (*New Channel*) and make it **Public** with a username of your own, for example
   `my_links` (*Channel settings → Channel type → Public*).
2. In FillernCut, type that username under **Telegram queue** on the start screen and press **Add** (later
   channels: **+ Add channel**, or **Settings → Telegram queue**).
3. On your phone, share TikTok, Instagram, X and YouTube links to the channel (*Share → Telegram → your channel*, or just
   paste them there).

They appear in that channel's queue on the start screen; tap one to download it and open it in the editor.

- **When it updates.** The channel is read at launch and then every 30 minutes while the app is open. **Refresh**
  reads it straight away and restarts the 30 minutes. A refresh follows the channel back through the newest
  posts (up to about 100) until it reaches ones it has already seen.
- **What stays.** A link stays in the queue until you open it or press ×, and it never comes back after that. Posting
  the same link again is a new post and is queued again. When you first connect, the channel's 50 newest
  posts are picked up.
- **Why the channel has to be public.** FillernCut reads Telegram's public web view of the channel
  (`t.me/s/<name>`) directly from your computer, with no bot, no account and no server in between. Telegram doesn't
  show private channels there. It also means anyone who knows the name can read the channel, so pick a name nobody
  would guess and only post links there. Only a channel's admins can post in it, so nobody else can fill your queue.
- **Many queues, one or two columns.** Each queue reads its own channel and keeps its own links, so they never
  mix. Choose **1 column** or **2 columns** above the queues, and pick which queue a column shows in its
  drop-down; the app remembers your choice. Every queue is read in the background, also the ones not shown,
  and a note tells you when new links arrive in one you can't see. Up to 20 channels can be read (Telegram
  would start refusing an app that reads very many every 30 minutes). **Remove queue** stops reading a channel
  and forgets its links; the channel itself isn't touched. Channels you set up in an earlier version are kept.
- **Your links are kept safe.** A copy of the queues is kept every day (two weeks back) and before upgrades,
  restores and removing a queue (`queue-backups/` in the app data folder). *Settings → Telegram queue → Backups…*
  lists them; **Restore** brings back missing channels and links (links you opened since stay opened). A queue file
  that can't be read is set aside, never written over. **Get older links** under a queue reads the channel's older
  posts again (about 300) and brings back links that went missing, and **×** on a link can be undone. Everything is
  in the log (*Settings → Troubleshooting*).
- **Everyone has their own queues.** Each person types their own channels, so a link posted to yours never reaches
  anyone else's copy of the app. (Two people who type the same channel share it.)
- **If it stops filling.** The web view is Telegram's, not a documented interface. If Telegram changes it, update
  FillernCut; the queue then keeps working again.

## Development

Prerequisites: an Apple-silicon Mac with Xcode command-line tools (or a Windows PC with the
[Visual Studio C++ build tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) and Git Bash), [Node 22](https://nodejs.org) and
[Rust](https://rustup.rs).

```bash
npm install
npm run setup          # downloads ffmpeg and ffprobe (checksum-verified) into src-tauri/binaries/
                       # (on Windows: npm run setup:windows, in Git Bash)
npm run tauri dev      # runs the real app with hot reload
```

UI work without Rust or ffmpeg — a fake backend serves sample data in a normal browser:

```bash
npm run dev:assets     # needs ffmpeg once; writes sample media to public/dev/ (git-ignored)
npm run dev            # open http://localhost:1420   (?update=1 simulates a newer release, ?mode=notify|auto|manual)
```

### Tests

```bash
npm test               # crop / watermark / spec maths (Vitest)
npm run typecheck
cargo test --workspace # Rust; needs ffmpeg + ffprobe on PATH (those tests skip themselves otherwise)
```

The Rust tests include real-ffmpeg checks of the filter graph (down to sampling pixels to verify a watermark lands
where it should), the full command layer driven through Tauri's IPC with the exact JSON the frontend sends, and
the download flows against a local stand-in for the TikTok API and a fake `yt-dlp`.

### Layout

```
crates/fillerncut-core/   pure logic: link parsing, ffmpeg argument building, watermark library, settings
src-tauri/                Tauri app: commands (download, export, preview, library, settings), updater wiring
src/                      TypeScript UI (no framework): stage + crop overlay, panels, settings, updater UI
scripts/                  fetch-binaries, setup-updater, version, dev assets
.github/workflows/        ci.yml (checks) and release.yml (build + publish)
```

Edits are described in source-pixel / fraction-of-crop terms (`src/lib/`), converted to an ffmpeg filter graph by
`crates/fillerncut-core/src/export.rs`, so the preview and the export can't drift apart.

## Releasing

One-time setup (creates the update-signing key, puts the public key into `tauri.conf.json`, stores the private
key as GitHub secrets):

```bash
bash scripts/setup-updater.sh
git commit -am "Add updater public key" && git push
```

Keep the private key (`~/.tauri/fillerncut.key`) safe — without it installed apps can't be updated.

For every release:

```bash
node scripts/version.mjs 0.2.0     # bumps package.json, tauri.conf.json and both Cargo.toml files
cargo update -w                    # refresh Cargo.lock
git commit -am "Release v0.2.0" && git tag v0.2.0 && git push && git push --tags
```

The **Release** workflow builds the signed app on a macOS runner (`.dmg`) and then a Windows runner
(`-setup.exe`), publishes both, and uploads `latest.json` — the file installed apps check at launch.

## Licensing

FillernCut is MIT-licensed (see [LICENSE](LICENSE)). It bundles ffmpeg/ffprobe (a GPL build) and yt-dlp as
separate programs it runs as subprocesses — see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
