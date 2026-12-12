# The nations' artworks

Behind the main menu the four nations' artworks take turns, twelve seconds each; on the match
settings the nation whose sheet is open has its work under its words and behind the panel
(`src/hud/artwork.rs`). Each is a work of the nation's own time, not a picture made for the game.

They are photographs of public-domain works that **The Metropolitan Museum of Art** gives away
under **CC0** (its Open Access programme): free for any use, a commercial game's included, with no
credit owed. The game credits them anyway, here. They are not under `ASSETS-LICENSE`: they stay in
the public domain.

| nation | file | the work | the Met |
|---|---|---|---|
| Ottomans | `assets/ui/art/ottoman.jpg` | "Ottoman Army Entering a City", a folio from a Divan of Mahmud ʿAbd al-Baqi; Istanbul, last quarter of the 16th century; ink, opaque watercolour and gold on paper. Bequest of George D. Pratt, 1935. | [450587](https://www.metmuseum.org/art/collection/search/450587) |
| Byzantium | `assets/ui/art/byzantine.jpg` | Medallion with Saint George from an icon frame; Constantinople, about 1100; gold, silver and cloisonné enamel. Gift of J. Pierpont Morgan, 1917. | [464547](https://www.metmuseum.org/art/collection/search/464547) |
| Mongols | `assets/ui/art/mongol.jpg` | "The Combat of Rustam and Ashkabus", a folio of the Great Mongol Shahnama; made for the Mongol Ilkhans in Tabriz, about 1330–40; ink, opaque watercolour, gold and silver on paper. Bequest of Monroe C. Gutman, 1974. | [452637](https://www.metmuseum.org/art/collection/search/452637) |
| England | `assets/ui/art/england.jpg` | A leaf of a royal psalter, the Agony in the Garden and the Betrayal of Christ — the lower picture, the armed men; England, about 1270; tempera and gold on parchment. Rogers Fund, 1922. | [466371](https://www.metmuseum.org/art/collection/search/466371) |

## How they are made

```bash
python3 tools/ui/artworks.py            # fetches the four from the Met, writes assets/ui/art/
python3 tools/ui/artworks.py mongol     # one
```

The script asks the Met's collection API for each object, refuses one not marked public domain,
cuts the painting out of the page (the text and the margin left out; the medallion cut out of its
white ground onto the menu's slate, wide enough for a wide window), makes it at most 1920 pixels
on its longest side, and writes a JPEG. What part of each is kept is in the script's `WORKS`.

In the game a work covers its box — the middle of it, cut to the box's shape — darkened under a
veil: behind the menu at a third of its brightness with the slate's vignette over it, on a sheet
under a veil dark at the left where the words are. A change of nation fades down and up again.
They ship in `assets.pak` (some 2 MB) and in the desktop packages.

## Why these

Each nation's own art of the game's centuries, and each a fight or a saint the nation's soldiers
called on: the Ottoman army at a city's gate, Saint George on Byzantine gold (England's saint too,
but the medallion is Constantinople's), the Shahnama's archers as the Ilkhans' painters drew their
own riders, the armed men of an English psalter. The Met has no English battle scene of the time
in its public domain; the psalter's soldiers are the nearest.
