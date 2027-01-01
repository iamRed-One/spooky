# Spooky website

Static files in `site/`. GitHub Pages serves the `gh-pages` branch, which holds only that folder; to publish a committed change, run `git push -f origin "$(git subtree split -P site):refs/heads/gh-pages"`. To look at it locally, run `python -m http.server` in `site` (scripts do not load from `file://`).

| To change | Do this |
|---|---|
| Name | Replace `Spooky` in `index.html` and `404.html` |
| Page address, download and releases links | Replace `iamRed-One/spooky-voice` and `iamred-one.github.io/spooky-voice` in `index.html`, and `/spooky-voice/` in `404.html` |
| Mark | Replace `mark.svg`. `bird.js` lists the shapes it looks for; if they are missing, the still picture is shown |
| Bird's movement | `bird.css` |
| Page motion | `motion.css`, started by `motion.js` when a part scrolls into view |
| Recording at the top | Replace `spooky.mp4` and its first picture, `spooky.webp`; `video.js` plays it |
| Reaper scene | Drawing in `index.html`, movement in `reaper.css`. `hex.webp` and `openwhispr.webp` are those apps' own icons |

`social.png` is the picture shown when the link is shared. `inter.woff2` is the Latin part of Inter, under `inter-license.txt`.
