//! Colours a designer sets: the eight player colours and the style guide's terrain and material
//! swatches (`data/palette.ron`).
//!
//! Player colours are checked every time the data loads: under each kind of colour blindness
//! (simulated with Machado, Oliveira & Fernandes 2009 at full severity) every pair must stay at
//! least [`MIN_PLAYER_DISTANCE`] apart in CIELAB. Terrain stays below [`MAX_TERRAIN_SATURATION`],
//! so units and buildings read over the ground (design document, section 10).

use serde::Deserialize;

/// The smallest CIE76 ΔE allowed between two player colours, in normal vision and in each
/// simulated deficiency. 25 is far past "obviously different" at a glance.
pub const MIN_PLAYER_DISTANCE: f32 = 25.0;
/// HSV saturation above which a terrain swatch competes with the units on it.
pub const MAX_TERRAIN_SATURATION: f32 = 0.35;
/// Cells in a model atlas (8 × 8, `tools/blender/atlas.py`).
pub const ATLAS_CELLS: usize = 64;
/// The atlas cell a nation's first own swatch takes: the shared materials fill the cells before it,
/// so a shared swatch sits in the same cell in every nation's atlas and a model can move between
/// them.
pub const NATION_FIRST_CELL: usize = 40;

/// An sRGB colour written as `"#RRGGBB"`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl<'de> Deserialize<'de> for Colour {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        Colour::from_hex(&text)
            .ok_or_else(|| serde::de::Error::custom(format!("\"{text}\" is not a #RRGGBB colour")))
    }
}

impl Colour {
    pub fn from_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
        Some(Colour {
            r: byte(0)?,
            g: byte(2)?,
            b: byte(4)?,
        })
    }

    /// Linear-light RGB, `0..=1`: what a renderer's albedo wants.
    pub fn linear(self) -> [f32; 3] {
        [self.r, self.g, self.b].map(|c| srgb_to_linear(f32::from(c) / 255.0))
    }

    /// HSV saturation, `0..=1`.
    pub fn saturation(self) -> f32 {
        let (max, min) = (
            self.r.max(self.g).max(self.b),
            self.r.min(self.g).min(self.b),
        );
        if max == 0 {
            0.0
        } else {
            f32::from(max - min) / f32::from(max)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerColour {
    pub name: String,
    pub colour: Colour,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swatch {
    pub name: String,
    pub colour: Colour,
}

/// `data/palette.ron`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// In player order: player 0 takes the first.
    pub players: Vec<PlayerColour>,
    /// Ground swatches, low in saturation.
    pub terrain: Vec<Swatch>,
    /// Building and unit materials, more saturated than the ground.
    pub materials: Vec<Swatch>,
    /// Each nation's own materials, added to the shared ones in that nation's atlas.
    #[serde(default)]
    pub nations: Vec<NationSwatches>,
}

/// One nation's own swatches (`atlas_<nation>.png`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NationSwatches {
    /// The nation's id (`data/nations/<id>.ron`).
    pub nation: String,
    /// Its materials, from cell [`NATION_FIRST_CELL`] on.
    pub materials: Vec<Swatch>,
}

impl Palette {
    /// What is wrong with the palette, if anything.
    pub fn problem(&self) -> Option<String> {
        if self.players.len() < 8 {
            return Some(format!(
                "8 player colours are needed, {} are given",
                self.players.len()
            ));
        }
        for swatch in &self.terrain {
            if swatch.colour.saturation() > MAX_TERRAIN_SATURATION {
                return Some(format!(
                    "terrain \"{}\" is too saturated ({:.2} > {MAX_TERRAIN_SATURATION}); units would not stand out",
                    swatch.name,
                    swatch.colour.saturation()
                ));
            }
        }
        if self.materials.len() > NATION_FIRST_CELL {
            return Some(format!("{} shared materials do not fit the {NATION_FIRST_CELL} atlas cells before the nations'", self.materials.len()));
        }
        for nation in &self.nations {
            if nation.materials.len() > ATLAS_CELLS - NATION_FIRST_CELL {
                return Some(format!(
                    "nation \"{}\" has {} materials; its atlas holds {}",
                    nation.nation,
                    nation.materials.len(),
                    ATLAS_CELLS - NATION_FIRST_CELL
                ));
            }
            if let Some(clash) = nation
                .materials
                .iter()
                .find(|s| self.materials.iter().any(|m| m.name == s.name))
            {
                return Some(format!(
                    "nation \"{}\" swatch \"{}\" is also a shared one",
                    nation.nation, clash.name
                ));
            }
        }
        let (distance, vision, a, b) = closest_players(&self.players);
        if distance < MIN_PLAYER_DISTANCE {
            return Some(format!(
                "player colours \"{a}\" and \"{b}\" are only {distance:.1} ΔE apart in {vision} vision (at least {MIN_PLAYER_DISTANCE})"
            ));
        }
        None
    }
}

/// The two player colours closest together in any vision: `(ΔE, vision, name, name)`.
pub fn closest_players(players: &[PlayerColour]) -> (f32, &'static str, String, String) {
    let mut closest = (f32::INFINITY, "normal", String::new(), String::new());
    for (vision, matrix) in VISIONS {
        let lab: Vec<[f32; 3]> = players
            .iter()
            .map(|p| to_lab(simulate(p.colour.linear(), &matrix)))
            .collect();
        for i in 0..players.len() {
            for j in i + 1..players.len() {
                let d = distance(lab[i], lab[j]);
                if d < closest.0 {
                    closest = (d, vision, players[i].name.clone(), players[j].name.clone());
                }
            }
        }
    }
    closest
}

type Matrix = [[f32; 3]; 3];

/// Machado et al. 2009, severity 1.0, in linear RGB.
const VISIONS: [(&str, Matrix); 4] = [
    (
        "normal",
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    ),
    (
        "protanopia",
        [
            [0.152286, 1.052583, -0.204868],
            [0.114503, 0.786281, 0.099216],
            [-0.003882, -0.048116, 1.051998],
        ],
    ),
    (
        "deuteranopia",
        [
            [0.367322, 0.860646, -0.227968],
            [0.280085, 0.672501, 0.047413],
            [-0.011820, 0.042940, 0.968881],
        ],
    ),
    (
        "tritanopia",
        [
            [1.255528, -0.076749, -0.178779],
            [-0.078411, 0.930809, 0.147602],
            [0.004733, 0.691367, 0.303900],
        ],
    ),
];

fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn simulate(rgb: [f32; 3], m: &Matrix) -> [f32; 3] {
    let row = |r: [f32; 3]| (r[0] * rgb[0] + r[1] * rgb[1] + r[2] * rgb[2]).clamp(0.0, 1.0);
    [row(m[0]), row(m[1]), row(m[2])]
}

/// Linear sRGB → CIELAB (D65).
fn to_lab([r, g, b]: [f32; 3]) -> [f32; 3] {
    let x = (0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.95047;
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let z = (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.08883;
    let f = |t: f32| {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn players(hexes: &[&str]) -> Vec<PlayerColour> {
        hexes
            .iter()
            .map(|h| PlayerColour {
                name: (*h).into(),
                colour: Colour::from_hex(h).unwrap(),
            })
            .collect()
    }

    #[test]
    fn hex_parses_and_rejects() {
        assert_eq!(
            Colour::from_hex("#0443FF"),
            Some(Colour {
                r: 4,
                g: 0x43,
                b: 255
            })
        );
        assert_eq!(Colour::from_hex("0443FF"), None);
        assert_eq!(Colour::from_hex("#04G3FF"), None);
    }

    #[test]
    fn a_nation_swatch_may_not_shadow_a_shared_one() {
        let swatch = |name: &str| Swatch {
            name: name.into(),
            colour: Colour::from_hex("#808080").unwrap(),
        };
        let palette = |nation: Vec<Swatch>| Palette {
            players: players(&[
                "#0443FF", "#B20303", "#05995A", "#F1D85F", "#51D9FF", "#B33A98", "#E16902",
                "#FFFFFF",
            ]),
            terrain: vec![],
            materials: vec![swatch("plaster")],
            nations: vec![NationSwatches {
                nation: "ottoman".into(),
                materials: nation,
            }],
        };
        assert_eq!(palette(vec![swatch("ottoman_lead")]).problem(), None);
        assert!(palette(vec![swatch("plaster")])
            .problem()
            .unwrap()
            .contains("also a shared one"));
        assert!(palette((0..25).map(|i| swatch(&format!("s{i}"))).collect())
            .problem()
            .unwrap()
            .contains("atlas holds 24"));
    }

    #[test]
    fn red_and_green_collapse_for_a_deuteranope() {
        // The classic pair: plainly different in normal vision, close without green cones.
        let (d, vision, ..) = closest_players(&players(&["#D62728", "#2CA02C"]));
        assert!(d < MIN_PLAYER_DISTANCE, "{d} in {vision}");
        assert_ne!(vision, "normal");
    }
}
