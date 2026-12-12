# Kept copies of the screen's npm packages (CLAUDE.md: "keep a copy of each important project")

| Package | Version | Licence | Used for | From |
|---|---|---|---|---|
| mp4box (mp4box.js) | 2.6.0 | BSD-3-Clause | reading MP4 videos (VI1 video editor) | github.com/gpac/mp4box.js |
| mp4-muxer | 5.2.2 | MIT | writing the new MP4 (VI1) | github.com/Vanilagy/mp4-muxer |

The `.tgz` files are the exact packages npm installed: their SHA-512 equals the `integrity` in `app/desktop/package-lock.json`
(checked when they were added), and `SHA256SUMS` lists them. `licenses/` holds each package's LICENSE and package.json.
Install from these alone: `npm install ./vendor/npm/mp4box-2.6.0.tgz ./vendor/npm/mp4-muxer-5.2.2.tgz`.
Not used: mediabunny (mp4-muxer's successor) is MPL-2.0, outside our licence rule.
