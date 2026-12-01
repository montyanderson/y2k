# y2k

<p align="center">
  <img src="docs/images/y2k/home.png" width="48%" alt="Home with a blue selection bar and square album artwork">
  <img src="docs/images/y2k/albums.png" width="48%" alt="Albums listed with cover thumbnails and artist names">
  <br>
  <img src="docs/images/y2k/album-tracks.png" width="48%" alt="An album opened to Play All, Shuffle All and a numbered track list">
  <img src="docs/images/y2k/scrub.png" width="48%" alt="Now Playing with a blue seek knob, elapsed time and time remaining">
</p>

## What changed from Reborn?

**y2k** is a fork of [Reborn](https://github.com/SchulzCode/Y2Reborn), the click-wheel music player for the
Innioasis Y2 running [Y2Linux](https://github.com/SchulzCode/Y2Linux). The changes below are relative to Reborn
baseline 296. The screenshots show the y2k firmware rendering the release theme with sample music.

- **Menus and artwork.** The y2k skin is selected by default. Albums open to a numbered track list with song
  durations. Home and Now Playing show the whole cover in a square frame, including the edges of wide artwork.
- **Wheel feel.** A sustained fast spin jumps between letters in long alphabetical lists. Slow down or reverse
  to step through individual rows. Fresh settings enable strong haptic ticks and audible clicks during playback,
  and turn Smooth Scrolling off.
- **Track seeking.** Hold Centre on Now Playing to bring up the seek bar. Turn the wheel to preview a position,
  press Centre to jump there, or press Back to cancel.
- **Album browsing.** Albums start in list view, with Cover Flow available in Settings. Sort by release year
  to browse chronologically. The player keeps nearby cover thumbnails in memory as you scroll.
- **Playback startup.** Cover loading runs separately from audio decoding. Starting a wired track clears
  any silence queued after the last wheel click.

## Get the y2k theme

**On y2k firmware**, the theme is built in and selected on a fresh install. After an upgrade, you can choose it
under **Settings → Skin → y2k**.

**On stock Reborn**, you can install the y2k theme (formerly Classic Light) without flashing your player.

1. [Download the y2k skin ZIP](https://github.com/montyanderson/y2k/releases/latest/download/y2k-theme.zip) and unzip it on your computer.
2. Connect the Y2 and copy the extracted `y2k` folder into `Skins` on Internal Storage or the SD card.
   Create `Skins` if needed. The file should end up at `Skins/y2k/skin.json`.
3. Open **Settings → Skin → y2k** on the player. For the album list, turn off
   **Settings → Customize → Browsing → Cover Flow**.

The standalone skin was checked with stock Reborn baselines 296 and 300. It includes the X11 edition
of Helvetica. Stock Reborn keeps its own controls and track lists. The wheel changes, hold-Centre seeking
and track durations shown above come with the y2k firmware.

## Get the y2k firmware

Already running Reborn on Y2Linux? Back up your player, download the **preserve-data update**, and follow
`INSTALL.txt` inside the ZIP. The scatter selects only the boot and system partitions. For a first installation,
follow the Y2Linux guide before applying y2k. [Download y2k firmware](https://github.com/montyanderson/y2k/releases/latest/download/y2k-preserve-data.zip) · [First-install guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/INSTALL.md)

## What it does

**Finding your music**
- Home with Now Playing, Music, Playlists, Radio, Search and Settings (choose which, and in which order).
- Artists, albums, songs, genres and folders from Internal Storage and the SD card; albums in a list by default, with optional **Cover Flow**; covers from the album folder (`cover.jpg`, `folder.jpg`, …) or from the file.
- Fast scrolling: turn the wheel quickly and long lists move several rows at a time; spin it and they jump letter
  by letter. Slow down or reverse for fine control.
- On Now Playing, hold Centre to scrub. Turn the wheel to preview a time, press Centre to seek, or Back to cancel.
- **Search** with results while you type, across artists, albums, songs and playlists, with See All per section.
- **Up Next**: Play Next and Add to Queue for songs, albums, artists, genres and folders; move or remove songs; the
  songs you heard before stay in the list.
- **Playlists** (`.m3u`/`.m3u8`) made and changed on the player or copied from a computer, and Favorites with a
  heart. Changes are written back into the playlist file.
- **Wi-Fi Share**: copy music without a cable. Settings → Library → Wi-Fi Share shows a QR code; a phone (an
  iPhone too), tablet or computer on the same Wi-Fi then has a file browser for Internal Storage and the SD card
  in its browser ([guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/WIFI-SHARE.md)).

**Listening**
- **Lyrics:** Now Playing → Lyrics shows a song's lyrics from a `.lrc` file beside it or from its
  tags; timed lyrics follow the music ([guide](docs/lyrics.md)).
- Gapless playback, crossfade up to 12 s, shuffle by song or by album, repeat and a sleep timer.
- A five-band equalizer with presets, headphone profiles for 48 headphones and IEMs (AutoEq) plus your own AutoEq
  `ParametricEQ.txt` files, Normalize Volume (ReplayGain), balance, headphone level and DAC filter. The speaker,
  the headphone jack and each Bluetooth device keep their own equalizer.
- **Bluetooth headphones** with SBC, AAC and LDAC, picked automatically; the music follows them when they connect.
- **Internet radio** from radio-browser.info: popular stations, countries, genres, search, favorites and your own
  `.m3u`/`.pls` lists, with station logos and the song that is playing.
- **FM radio** from the player's own tuner, on Y2s whose hardware receives FM (the first Y2 revision does not):
  search the band, wired headphones as the antenna, no internet needed
  ([guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/FM-RADIO.md)).
- **Audiobooks** with chapters, your place in every book, a speed per book (0.75–2×) and a sleep timer
  ([guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/AUDIOBOOKS.md)).
- **Last.fm scrobbling**: scan a QR code with your phone to sign in; plays wait on the player while offline
  ([guide](https://github.com/SchulzCode/Y2Linux/blob/main/docs/LASTFM.md)).

**Making it yours**
- **Seventeen skins** (y2k, Nano Glass, Walkman, Terminal, Winamp, Paper, Big Type, Cassette, Neon Night, Zune,
  Bunny Bow, Luna XP and five Mini colours), and more by copying a skin folder into `Skins` on the player
  ([how to make one](docs/skins.md)).
- Customize: Cover Flow on or off, how albums are sorted, lists that wrap around, a wheel click, haptic ticks, and
  Buttons: give any button, hold or turn of the wheel any command, in the menus, on Now Playing and with the screen
  off, saved as layouts with Reborn Default always there to go back to.
- A status bar with the clock, Wi-Fi, Bluetooth, a computer connection and the battery, and short messages when
  something happens.

What is known not to work yet is listed in Y2Linux's
[known issues](https://github.com/SchulzCode/Y2Linux/blob/main/readme.md#known-issues) and in
[Reborn's current state](docs/CURRENT_REBORN_STATE.md). Found a problem? Please
[open an issue](https://github.com/SchulzCode/Y2Reborn/issues) and send an error report from the player
(Settings → System → Error Reports).

## How scrobbling stays safe

- **Your password:** with the QR sign-in it is typed only into Last.fm's own page on your phone; the fallback sends
  it once over HTTPS and never stores, logs or displays it.
- **Your sign-in:** the player keeps only Last.fm's session key, in one root-only file in `/data/reborn/state` (not
  reachable over USB, never in logs, diagnostics or update images). It can scrobble but cannot read or change your
  password or e-mail; revoke it any time on last.fm (Settings → Applications).
- **The connection:** HTTPS with certificate checks only; every request is signed as Last.fm requires; keys and data
  travel in the request body on curl's standard input, never on a command line.
- **The app key** belongs to each distribution. Public y2k images omit the upstream key, so Last.fm sign-in
  requires your own app registration in `/usr/share/reborn/lastfm-api.json`.

Code: `crates/reborn-core/src/scrobble.rs` (what counts), `crates/reborn-platform/src/scrobble.rs` (offline queue,
log, clock), `crates/reborn-platform/src/lastfm.rs` (Last.fm API, signing), `app/reborn/src/scrobbling.rs` (the
player's side) and `crates/reborn-ui/src/qr.rs` (QR codes).

## Development

Use Rust **1.99.0**; `rust-toolchain.toml` pins it together with the `armv7-unknown-linux-gnueabihf` target. All
crates are vendored in `vendor/`, so builds work offline. Host builds link the system's development libraries through
`pkg-config`: FFmpeg (`libavformat`, `libavcodec`, `libavutil`, `libavfilter`, `libswresample`, `libswscale`), ALSA,
D-Bus, SQLite, libdrm, GBM, EGL and GLES v2. Code follows Y2Linux's
[coding standard](https://github.com/SchulzCode/Y2Linux/blob/main/docs/CODING-STANDARD.md).

```sh
cargo fmt --all -- --check
cargo test --workspace --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
```

For a personal build of the y2k theme with system Helvetica, run the following on a Mac
with Python and fontTools before copying the skins into the image. The script also accepts a path to
a Helvetica TTC. The two extracted faces stay in the local checkout. Builds without them use the
bundled Open Sans faces. New sessions use strong wheel and button haptics, audible wheel clicks,
and lists that jump directly between rows. Existing sessions keep their saved choices. Under
Settings → Customize, Buttons controls Haptics and Wheel Click. Browsing controls Cover Flow and
Smooth Scrolling.

```sh
python3 tools/assets/extract_classic_helvetica.py
```

UI previews render the production drawing code on the host with sample data:

```sh
cargo run --release --bin reborn-preview -- OUT [--skin skins/classic]
python3 tools/preview/render_previews.py OUT --output PNG_DIR
```

The **Release y2k** GitHub Actions workflow builds the standalone skin and the preserve-data firmware ZIP.
Pushing a tag such as `y2k-v0.1.0` publishes both ZIPs and their SHA-256 checksums to GitHub Releases.
Running the workflow manually builds and checks the same downloads as an Actions artifact. CI verifies the
public font and tool downloads, cross-compiles the player and media bridge, and tests both skins with the
ARM binaries from the stock and updated system images. The public builds use bitmap-derived Helvetica
from the X.Org font archive. [Release workflow](.github/workflows/release.yml) · [X.Org fonts](https://www.x.org/releases/individual/font/)

For a full platform build, clone y2k into a folder named `Y2Reborn` **next to** `Y2Linux`.
Y2Linux's Buildroot provides the cross toolchain and sysroot and calls `tools/build/cross.sh`.
Checking display, audio and power behaviour requires a real Y2.

| Path | Contents |
| --- | --- |
| `app/reborn` | The player binary, `rebornctl`, `reborn-bench` and `reborn-preview` |
| `crates/` | `reborn-core` (state), `reborn-ui`, `reborn-graphics`, `reborn-audio`, `reborn-media` (FFmpeg membrane), `reborn-library` (SQLite), `reborn-platform` (Y2Linux API), `reborn-control`, `reborn-observability` |
| `skins/` | The seventeen shipped skins |
| `assets/` | Fonts, UI art and media test fixtures |
| `tools/` | Cross build, previews, asset generation, qualification helpers |
| `vendor/` | Vendored, checksummed crate sources |
| `docs/` | Documentation; start at [docs/README.md](docs/README.md) |

On the device the player keeps its state in `/data/reborn` (including the Last.fm session and waiting plays in
`state/`) and plays music from `/media/internal/music` and `/media/sd`.

## Licence

MIT (see [LICENSE](LICENSE)). The Open Sans glyph data is under the SIL Open Font Licence
(`assets/fonts/OpenSans-OFL.txt`). No firmware, keys (including the Last.fm API key), Bluetooth bonds or private
device data belong in this repository.
