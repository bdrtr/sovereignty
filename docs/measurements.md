# Measurements

What the game does, measured, against what the design document says it should.

## Gold from a mine 100 m away (phase 2, weeks 7–8)

Section 2's table, "Fark ne kadar büyük?": gold a second into the main stock from a mine 100 m
from the town center, counting the journey there and back and 3 s of loading. Measured by
`src/sim/transport_tests.rs` (`cargo test gold_from_a_mine -- --nocapture`): ten minutes of a
match with no raids, from the first delivery to the last.

| way | measured | document | what the data gives |
|---|---|---|---|
| villager, open ground | 0.086 | 0.11 | 10 gold / (91 s walking + 33 s digging) = 0.081 |
| villager, stone road | 0.110 | 0.16 | 10 / (61 + 33) = 0.106 |
| ox cart, stone road | 1.075 | 1.0 | 60 / (57 + 3 loading) = 1.0 over 100 m; the walk is ~84 m between the two buildings' sides, and it stands 3 s unloading too (the owner's, 2026-12-01): 60 / (48 + 3 + 3) = 1.11 |

**Reading it.** The simulation does what the data says. The table's villager rows count 3 s of
loading where a villager digs its 10 gold in 33 s (`gold_mine` rate 0.3), so a villager brings
about three quarters of the table; the cart row is the table's. A cart line is 13× a villager on
open ground (the table: 9×), a road 1.3× a villager (the table: 1.5×; the digging does not get
faster).

**Found on the way, and fixed:**

- A villager's route left the road. The engine's route straightening cut every detour that
  went out of its way for fast ground, so a villager walked beside a road 2 m off its straight
  line, as slow as with none. Fixed in Gizmo (`NavGrid::smooth_path_for` keeps a line only when it is no
  slower than the route it replaces).
- A road joined a far depot to the main stock outright, so gold left at a granary by the mine
  reached the stock at once: 5000 gold a second. A road now *connects* a depot (section 2,
  section 8's regions), and goods still have to be hauled.
- The ox cart loaded at once; it now stands its 3 s (`units.ron` `load_time`).

## The 15-minute economy (phase 2, weeks 7–8)

`--test`'s tenth check: a scripted economy (`src/selftest/economist.rs`) plays the real data alone
— no raids, no rival — and must reach the empire age within 15 minutes. It trains villagers to 30
(stopping at 14 to save once an age's requirements are met), keeps food, wood and gold workers to
shares by age (a resource held beyond what the next age and its buildings need gets a quarter of its
share), puts its camps, mill and farms inside the main stock's 30 m, and with a market trades what
it has too much of for what it lacks.

| date | kingdom age | empire age | villagers at 15:00 | |
|---|---|---|---|---|
| 2026-11-30 | 8:24 | 13:53 | 22 |
| 2026-12-02 | 8:24 | 13:27 | 21 | the Ottomans' +50 gold at the start, given from now on (`sim::nation`): it was in their data and never applied |
| 2026-12-06 | 8:24 | 12:30 | 25 | the start region's tax from now on, 0.5 gold a second (section 8: "elde tutulan her bölge"; `sim::tax`): the empire age's 300 gold comes from it sooner, and the gold the market trades for food |

**Reading it.** Food is the whole game until the empire age: 500 for the kingdom age, 800 for the
empire, 50 a villager, from six bushes (750), eight deer (800) and then farms. The scripted player
is a careful beginner, not a strong one; a player who stops training earlier, or farms sooner,
should be well ahead. A first guess, for the owner's play: the kingdom age at minute 8 with 14
villagers feels late for a 15-minute economy.

**Found on the way, and fixed in the pilot:** it sent villagers to the nearest node anywhere, and
when its own ran out they walked to the rival's base and its scout killed them (the match now has
no rival, and the pilot works within 60 m of its town center); seven villagers on one bush; a mill
put beyond 30 m would have kept its food instead of paying for the age.

## Ten balance changes, reloaded while playing (phase 2, weeks 7–8)

Each change made two minutes into the 15-minute economy through the live reload path
(`sim::replace_data`, what a saved `data/` file goes through), against the match with none
(`cargo test --release balance_probe -- --ignored --nocapture`, `src/selftest/mod.rs`).

| change, at 2:00 | kingdom age | empire age | villagers at 15:00 |
|---|---|---|---|
| none | 8:24 | 13:53 | 22 |
| villager speed 2.2 → 2.6 | 8:22 | 13:49 | 22 |
| villager carries 10 → 15 | 8:30 | 13:53 | 22 |
| villager costs 50 → 40 food | 8:07 | 13:02 | 22 |
| berry bush 0.35 → 0.45 a second | 7:48 | 13:14 | 23 |
| deer 100 → 150 food | 8:24 | 13:32 | 23 |
| farm 0.33 → 0.40 a second | 8:24 | 13:53 | 22 |
| farm costs 60 → 40 wood | 8:24 | 13:52 | 22 |
| tree 0.40 → 0.30 a second | 8:24 | 14:15 | 21 |
| kingdom age 500 → 400 food | 7:45 | 13:06 | 22 |
| empire age 800 → 650 food | 8:24 | 12:57 | 22 |

**Reading it.** The levers on the early game are food ones: the villager's price and the bushes'
rate move the kingdom age by 17–36 s, the ages' prices by 40–56 s at the age they price. Speed and
load barely matter at these distances (everything is within 20 m of the town center); a bigger load
even delays the first drop. Farms do not show: the scripted player only farms once the bushes and
deer are gone, a minute before the empire age. Wood is never short, so a slower forest only shows
late.

**Found on the way, and fixed:** a reload reached a unit's walking speed and nothing else. A node's
rate and amount, a villager's load, a cart's haul and loading time, a unit's road affinity and hit
points were copied when it appeared and kept their old values; the first run of this table showed
the resource changes doing nothing. And the speed it did reach dropped the owner's technologies
(a reload undid Wheelbarrow). `sim::reload` now brings all of them up to the new data.

## The first balance pass, from the night AI–AI report (phase 5, weeks 7–8)

`sovereignty --night` (2026-12-06): 1v1 matches between computer players at medium difficulty,
every ordered pair of different nations in turn, on plateau, steppe and coast maps made in turn, up
to 45 minutes. Almost every match ends by sovereignty points, at about 32 minutes. A nation plays
about half of the matches, so with 200 matches its win rate is good to about ±5 points (one standard
error); 100 matches give about ±7.

| run | matches | Byzantines | England | Mongols | Ottomans |
|---|---:|---:|---:|---:|---:|
| as it was | 100 | 37% | 62% | 53% | 49% |
| England's farms gather ×1.10; Byzantine region tax ×1.3, spearmen and light cavalry ×0.7 | 100 | 35% | 60% | 59% | 46% |
| the same, the Byzantine tax and prices back; the Byzantine opening advances on 11 villagers | 200 | 43% | 60% | 59% | 38% |
| and England's farms ×1.05, the Mongol hunt ×1.2 | 200 | 41% | 49% | 67% | 44% |
| the Mongol hunt back to ×1.3; the Mongol opening's militia after the advance | 200 | 45% | 63% | 46% | 46% |
| **and England's farms 15% cheaper (not 25%)** | 200 | **48%** | **51%** | **56%** | **45%** |

What the report showed: the side that reaches the empire age more often wins (it holds more regions
longer), and food decides that. England's cheap and quick farms, and the Mongols' four militia
before they advanced (regions taken early), put them on top; the Byzantine region tax and cheaper
counter units moved nothing, and nor did the Mongol hunt.

Kept, the last row:

- England: farms 15% cheaper (document: 25%) and gathered 5% faster (document: 15%). A change to the
  design document's values, noted in `data/nations/england.ron`, for the owner to settle.
- The Byzantine opening (chosen values) advances on 11 villagers with a house before, not 10.
- The Mongol opening (chosen values) trains its militia after advancing, not before.

What it does not tell: the computer players build no walls or towers and do not trade, so the
Byzantines' defence and trade bonuses go unused; an opening's steps after its advance are seldom
played (it ends once the advance starts past its five minutes). The Ottomans, at 45%, are next if
the nightly runs keep them there.

## Match length with the Industrial Age (phase 7, weeks 1–4)

`sovereignty --night 100` (2026-12-08), the Industrial Age on as by default (sovereignty target
8,000), the rest as in the balance pass above. The roadmap's target: 28–32 minutes.

| run | mean length | undecided (45 min) | Empire | Sovereignty age | Industrial age | nations |
|---|---:|---:|---:|---:|---:|---|
| **as it is** | **37.7 min** | **2** | **27–30 min** | **2 of 200 players** | **none** | **39–62%** |
| the Age priority's curves gentler | 38.7 min | 27 | 19–21 min | 42 of 200, at 33–36 min | 3 of 200, at 44–45 min | 47–54% |
| and villagers trained before the plan's steps | 40.4 min | 29 | 24 min | 32 of 200 | none | 44–55% |

What the first run showed: the computer players hardly ever pursued the next age. Its priority's
score halved while the age's buildings were missing and fell with the stock, and pursuing it is what
raises those buildings and saves for it; the army spent the stock first, and through the Kingdom
age the villagers stood at 20–25 of its 35, trained last with what the army and the saving left.
Neither change is kept. The gentler curves (Age: the price `Linear(m: 0.5, b: 0.5)`, the
requirements `Linear(m: 0.3, b: 0.7)`, the villagers `Linear(m: -0.6, b: 1.0)`) brought the ages
about eight minutes sooner and every nation into the aim, but a quarter of the matches ran out the
45 minutes, the length did not come down, and a computer player alone no longer had a mining camp by
its tenth minute (it advanced first: `ai::tests`, the 15-minute economy). Training villagers first
made the ages later, not sooner.

Still outside 28–32 minutes. What sets the length is the target (8,000, the document's number), the
points a region gives in each age, and how slowly the computer players climb the ages (the Empire at
about 20 minutes against the document's good player's 9–10, the Industrial at about 44 against
21–22). The first two are the owner's numbers; the third is the computer opponent's work of weeks
5–7 (difficulty levels, personalities) and the balance pass of weeks 8–10.

## Match length: the scout and the next age beside the priority (phase 7, 2026-12-08)

The owner's call: bring the length down through the computer players, not the design document's
numbers. The night report now notes each player's regions and points every five minutes, and that
table showed where the time went: the computer players held nothing but their start region for the
first ten minutes, and never more than three and a half regions after.

| run (100 matches each) | mean length | undecided | Empire | regions at 5 / 10 / 20 min | nations |
|---|---:|---:|---:|---|---|
| as it was | 38.1 min | 4 | 28–30 min | 1.0 / 1.0 / 3.1 | 47–55% |
| the next age beside the priority, at 80% of the villagers | 37.5 min | 3 | 26–27 min | 1.0 / 1.0 / 3.1 | 44–54% |
| the scout claiming the open regions | 31.1 min | 3 | 26–28 min | 2.6 / 2.6 / 3.3 | 41–69% |
| **both, the next age at 60%** | **30.7 min** | **3** | **23–25 min** | **2.6 / 2.6 / 3.2** | **36–72%** |

Kept, the last row (`data/ai/plan.ron`, `age_up` and `claim`):

- **The scout claims** (`ai::claim`): from the start, each of a computer player's scouts rides to
  the nearest neutral region no one holds that it can walk to, stands on the flag until it is its
  owner's, and goes on to the next. A region a rival holds is left to the army.
- **The next age beside the priority** (`ai::age_up`): once its villagers are 60% of the age's
  target, the buildings the next age asks for are raised and the advance is made as soon as it is
  paid, ahead of every other step — so the stock is kept for it.

Neither changes a number of the design document. What they unbalance: the Mongols start with two
scouts (the document's "2 izci") and their riders are 15% faster, so they claim the most regions
early: 72% in the kept run, the Ottomans 36%. That is the balance round's (the owner's call: Claude
tunes the nations' bonuses after the computer opponent's work, noting every departure from the
document).

## The balance round, and the first seat's lead (phase 7, 2026-12-08)

With the scout claiming, the Mongols won 72%: they start with two scouts (the document's "2 izci")
and their riders are 15% faster. Over 200 matches each:

| run | Byzantines | England | Mongols | Ottomans | first seat |
|---|---:|---:|---:|---:|---:|
| both scouts claim | 49% | 43% | 72% | 36% | 58% |
| one scout claims (the computer's choice) | 46% | 50% | 59% | 45% | 61% |
| the Mongols start with one scout (against the document) | 47% | 50% | 56% | 47% | 60% |

The computer's own choice is kept: one scout claims, whatever the nation starts with; the
document's two scouts stand.

The first seat then won three matches in five. The regions, the nodes, the forests and the hills
are placed alike for both bases (checked over 40 seeds a template), and two of the same unit fight
each other to a draw; with the two bases swapped in the scenario the lead went with the base
(62% → 44% for the first seat). The cause: the computer player looked for free ground for a
building ring by ring starting from the east, so on a map turned about its middle one base built
toward the middle and the other toward its edge. Its search now starts from the side away from the
map's middle — behind the base — and steps either side in turn, the same for every base; and of two
regions as near, its scout takes the one farther from its rivals.

That moved two things the old order had hidden:

- **boarding**: soldiers waiting on the shore for a transport that stood by its harbour (whose
  quay keeps the land a few metres off) or was stuck on its way to a landing it could not reach
  waited for ever; the transport now comes alongside those waiting
  (`sim::transport`);
- **the rail line**: the home station, now behind the base, could not be joined to the outpost
  within the placement grid's search budget (eight times its limit of steps tried); the station
  goes on the base's side toward the outpost, and the way is searched four times as far and held
  to its length (`ai::rails`).

| run (200 matches) | mean length | Byzantines | England | Mongols | Ottomans | first seat |
|---|---:|---:|---:|---:|---:|---:|
| **as kept** | **32.3 min** (32.0 decided) | **45%** | **48%** | **55%** | **53%** | **54%** |

Every nation inside the aim of 45–55%. What is left: the first seat still wins 54% (another
asymmetry, smaller, not found yet); the conqueror personality wins 65% and the architect 37%; and
the night logs about one failed route for each match (as before the round) and some 3.5 GOAP plans
that found no goal (fewer than before: 25 a match).

