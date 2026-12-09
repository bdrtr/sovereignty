# The store's pictures

What Google Play's listing and the GitHub page show, made from the game's own frames
(2026-12-09). The pictures come from the showcase (`docs/art/showcase.md`) and are composed by
`tools/ui/store.py`; the icon is drawn by `tools/ui/flat/app_icon.py` (`docs/art/icons.md`).

```bash
cargo build --release --bin showcase
python3 tools/ui/store.py     # films the stills (a few minutes), then writes this folder
```

| file | for | size |
|---|---|---|
| `icon-512.png` | Google Play's app icon (the store rounds its corners) | 512 × 512 |
| `feature-graphic.jpg` | Google Play's feature graphic | 1024 × 500 |
| `en/1–5.jpg`, `tr/1–5.jpg` | Google Play's phone screenshots, the English and the Turkish listing | 1920 × 1080 |
| `social-preview.jpg` | GitHub's social preview: Settings → General → Social preview (uploaded by hand) | 1280 × 640 |

The screenshots are the game as its first player sees it on a phone: their fog, their HUD at a
phone's scale with their army selected, the strategy camera at its starting height. In order: the
battle's lines meeting, rams at a Byzantine gate under the crossbowmen on the wall, two
locomotives on the Industrial age's rails, the battle broken into knots, the wall again.

Faults: none of the ships — from the player's camera the fleets crowd under the panels, and the
player's own fleet loses. The HUD covers the lower half, as on a phone; the cannon of the wall's
siege stand behind its panels. No picture shows the economy (villagers, farms, the town) or the
main menu: every one is a fight or the rails.
