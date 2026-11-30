# Classic Light on the Innioasis Y2

This personal build uses the Y2Linux baseline-296 system image. It opens albums as track lists, shows the full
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
