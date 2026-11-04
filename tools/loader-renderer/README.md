# Original Riven loading loop

Development-only renderer. Uses the existing `dist/assets/models/Riven.glb.gz`
model, texture and original idle, E, Q3 and run animation clips. It does not
ship Three.js or a second WebGL renderer to players.

1. `pnpm --dir tools/loader-renderer install --frozen-lockfile`
2. `node tools/loader-renderer/server.mjs`
3. Open `http://127.0.0.1:4175/`, inspect poses with Frame, then Export 180 frames.
4. From the repository root, encode with FFmpeg:

```sh
ffmpeg -y -framerate 30 -i tools/loader-renderer/frames/%03d.jpg -c:v libx264 -preset slow -crf 24 -pix_fmt yuv420p -movflags +faststart -an dist/assets/loader-riven.mp4
ffmpeg -y -framerate 30 -i tools/loader-renderer/frames/%03d.jpg -c:v libvpx-vp9 -crf 29 -b:v 0 -pix_fmt yuv420p -an dist/assets/loader-riven.webm
```

Copy frame `000.jpg` to `dist/assets/loader-riven-poster.jpg`. Stop the server
after exporting. Dependencies and intermediate frames are ignored by Git.

The six-second, 768×432 loop defaults to MP4 (169,721 bytes) with WebM fallback.
Only a static poster loads when reduced motion is enabled. Playback pauses
while the tab is hidden and stops on loading completion or error. Video is
decorative and never blocks game initialization.
