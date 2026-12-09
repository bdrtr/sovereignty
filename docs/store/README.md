# The store's pictures

What the web page's link preview, Google Play's listing and the GitHub page show, made from the
game's own frames (2026-12-09). The pictures come from the showcase (`docs/art/showcase.md`) and are composed by
`tools/ui/store.py`; the icon is drawn by `tools/ui/flat/app_icon.py` (`docs/art/icons.md`).

```bash
cargo build --release --bin showcase --bin phone_shot
python3 tools/ui/store.py     # films the stills (a few minutes), then writes this folder
```

| file | for | size |
|---|---|---|
| `icon-512.png` | Google Play's app icon (the store rounds its corners) | 512 × 512 |
| `feature-graphic.jpg` | Google Play's feature graphic | 1024 × 500 |
| `en/1–7.jpg`, `tr/1–7.jpg` | the screenshots, the English and the Turkish: Google Play's phone screenshots, the web page's | 1920 × 1080 |
| `social-preview.jpg` | a link's preview: the web page's (`og:image`, `tools/web-build.sh` copies it), and GitHub's, Settings → General → Social preview (uploaded by hand) | 1280 × 640 |

The screenshots are the game as its first player sees it on a phone: their fog, their HUD at a
phone's scale with their army (or villagers, or fleet) selected, the strategy camera. In order:
the battle's lines meeting, the village at work (the town center, the fields round the mill, the
woodcutters), the Byzantine fleet closing with the Ottoman, rams at a Byzantine gate under the
crossbowmen on the wall, two locomotives on the Industrial age's rails, the battle broken into
knots, and the main menu.

Faults: the HUD covers the lower half, as on a phone; the cannon of the wall's siege stand behind
its panels. The match settings are not among them: at a phone's scale their panel fills the left
half of the screen and leaves the right empty. The village's selection counts the four villagers
at the player's distant base as well (24).
