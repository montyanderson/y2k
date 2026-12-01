# y2k on the Innioasis Y2

The firmware uses the Y2Linux baseline-296 system image. It opens albums as track lists, shows the full
cover in a square and uses the volume bar's position and artwork for seeking. Fresh settings enable strong
wheel haptics and audible clicks. Cover Flow and Smooth Scrolling start off. Upgrades honor saved settings.

## Regression checks

- The artwork decoder checks both edges of wide and tall test images. The UI test checks that the Now Playing
  cover lands on whole pixels and the seek knob follows the preview position while playback stays in place.
- A simulated real-time output plays through a one-second stall on the artwork worker. The test checks frames
  delivered, zero underruns and one open output. A wired-output test checks that pending click silence is cleared
  before the first music frames use the same device.
- Built-in skin previews cover the album browser, album track list, queue, Sound, Wi-Fi and seek controls.
  The FFmpeg library and the player executable must both be included when building the image.

Physical wheel feel, display tearing and the reported audible interruption still need confirmation on a Y2.

## Public release checks

The release workflow builds the player and FFmpeg bridge for ARM from the tagged revision. It loads the
standalone y2k theme with the stock baseline-296 ARM player and the built-in theme with the updated player
under QEMU. Both loads must report the expected theme name and ID with no warnings. The updated player
also reports its source commit and passes its decoder and database diagnostics. The standalone skin was
separately rendered with the baseline-300 stock previewer.

The packaging check verifies that the scatter selects BOOTIMG and ANDROID, checks the system filesystem
and writes SHA-256 checksums for both downloads. Physical-device checks still apply to each release.
