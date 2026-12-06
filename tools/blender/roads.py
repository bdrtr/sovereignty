"""Builds the road textures: what the ribbon of a track and of a stone road samples.

A road is drawn as a ribbon along its pieces (src/view/roads.rs, the engine's MeshData::ribbon):
u runs across it, 0 at its left edge and 1 at its right, and v along it, repeating. So each
texture is a strip across and tiles along: 256 px across, 512 along, the top row meeting the
bottom one. In the style of everything else — flat colour, soft gradients — and from the palette's
swatches only (data/palette.ron), so a palette change reaches the roads too.

    blender --background --factory-startup --python tools/blender/roads.py

Writes assets/textures/road_track.png (dirt, two wheel ruts, a strip of grass between them, ragged
grass edges cut out by alpha), assets/textures/road_stone.png (flagstones in running bond
between kerbs) and assets/textures/road_rail.png (a wagonway, section 10: two wooden rails on
sleepers over a bed of beaten earth, where the horse walks).
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
import numpy as np  # noqa: E402

import sov  # noqa: E402

ACROSS = 256
ALONG = 512
#: The same stones and pebbles every build.
SEED = 7


def rgb(name: str) -> np.ndarray:
    h = sov.palette()[name].lstrip("#")
    return np.array([int(h[k:k + 2], 16) / 255.0 for k in (0, 2, 4)])


def tiling_noise(rng: np.random.Generator, n: int, waves: int = 6) -> np.ndarray:
    """Smooth noise over `n` samples that wraps: a sum of sines of whole periods, in [-1, 1]."""
    t = np.arange(n) / n
    out = np.zeros(n)
    for k in range(1, waves + 1):
        out += np.sin(2 * np.pi * (k * t + rng.random())) / k
    return out / np.abs(out).max()


def smooth(edge0: float, edge1: float, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / (edge1 - edge0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def track() -> np.ndarray:
    rng = np.random.default_rng(SEED)
    u = (np.arange(ACROSS) + 0.5) / ACROSS
    v = (np.arange(ALONG) + 0.5) / ALONG
    uu, vv = np.meshgrid(u, v)
    dirt, grass, dry = rgb("dirt"), rgb("grass"), rgb("dry_grass")
    # Lighter down the middle, where it is worn smooth.
    light = 0.94 + 0.08 * (1 - np.abs(uu - 0.5) * 2)
    img = dirt[None, None, :] * light[..., None]
    # Two wheel ruts, darker, wandering a little along the way.
    wander = tiling_noise(rng, ALONG)[:, None] * 0.015
    for centre in (0.30, 0.70):
        d = np.abs(uu - centre - wander)
        rut = 1 - smooth(0.025, 0.06, d)
        img = img * (1 - 0.16 * rut[..., None])
    # A thin strip of dry grass between them, coming and going.
    patch = smooth(-0.2, 0.6, tiling_noise(rng, ALONG, 4))[:, None]
    mid = (1 - smooth(0.02, 0.06, np.abs(uu - 0.5 - wander))) * patch * 0.55
    img = img * (1 - mid[..., None]) + dry[None, None, :] * mid[..., None]
    # Grass creeping in at both edges, then nothing: cut out by alpha.
    left = 0.10 + 0.05 * tiling_noise(rng, ALONG)[:, None]
    right = 0.90 - 0.05 * tiling_noise(rng, ALONG)[:, None]
    inside = np.minimum(uu - left, right - uu)
    verge = 1 - smooth(0.0, 0.07, inside)
    img = img * (1 - 0.6 * verge[..., None]) + grass[None, None, :] * (0.6 * verge[..., None])
    alpha = (inside > 0).astype(float)
    # Pebbles: small, a shade of rock, where they wrap round the edges of the tile.
    rock = rgb("rock")
    for _ in range(70):
        cu, cv, r = rng.uniform(0.15, 0.85), rng.random(), rng.uniform(1.2, 2.6)
        du = (uu - cu) * ACROSS
        dv = ((vv - cv + 0.5) % 1.0 - 0.5) * ALONG
        dot = 1 - smooth(r - 0.8, r + 0.4, np.hypot(du, dv))
        shade = rng.uniform(0.85, 1.05)
        img = img * (1 - dot[..., None]) + (rock * shade)[None, None, :] * dot[..., None]
    return np.dstack([np.clip(img, 0, 1), alpha])


def stone() -> np.ndarray:
    rng = np.random.default_rng(SEED + 1)
    ashlar, rock, dirt = rgb("grey_ashlar"), rgb("rock"), rgb("dirt")
    img = np.zeros((ALONG, ACROSS, 3))
    joint = dirt * 0.62
    img[:] = joint
    kerb = 18  # px each side
    gap = 3

    def lay(u0: int, u1: int, v0: int, v1: int, colour: np.ndarray):
        """A stone from u0 to u1 across, v0 to v1 along (v may wrap), lit from the top left."""
        h, w = v1 - v0 - gap, u1 - u0 - gap
        if h <= 0 or w <= 0:
            return
        y = np.arange(h)[:, None] / max(h - 1, 1)
        x = np.arange(w)[None, :] / max(w - 1, 1)
        shade = 1.04 - 0.08 * (0.5 * x + 0.5 * y)
        block = colour[None, None, :] * shade[..., None]
        rows = (np.arange(v0, v0 + h)) % ALONG
        img[rows, u0:u0 + w] = block

    # Kerbs: long dark stones along both edges.
    for u0, u1 in ((0, kerb), (ACROSS - kerb, ACROSS)):
        for v0 in range(0, ALONG, 128):
            lay(u0, u1, v0, v0 + 128, rock * rng.uniform(0.78, 0.86))
    # Flagstones in rows across, each row's joints offset from the last.
    row = 64
    for v0 in range(0, ALONG, row):
        # Joints across the row, offset from the last row's; no stone narrower than `least`.
        least = 30
        cuts = [kerb]
        u = kerb + int(rng.uniform(least, 70))
        while u < ACROSS - kerb - least:
            cuts.append(u)
            u += int(rng.uniform(46, 84))
        cuts.append(ACROSS - kerb)
        for a, b in zip(cuts, cuts[1:]):
            lay(a, b, v0, v0 + row, ashlar * rng.uniform(0.88, 1.08))
    return np.dstack([np.clip(img, 0, 1), np.ones((ALONG, ACROSS))])


def rail() -> np.ndarray:
    rng = np.random.default_rng(SEED + 2)
    u = (np.arange(ACROSS) + 0.5) / ACROSS
    v = (np.arange(ALONG) + 0.5) / ALONG
    uu, vv = np.meshgrid(u, v)
    dirt, sleeper, beam = rgb("dirt"), rgb("dark_timber"), rgb("raw_wood")
    # The bed: beaten earth, darker where the hooves wear it down the middle, ragged at its edges.
    worn = 1 - 0.10 * (1 - smooth(0.0, 0.18, np.abs(uu - 0.5)))
    img = dirt[None, None, :] * (0.92 * worn)[..., None]
    left = 0.06 + 0.03 * tiling_noise(rng, ALONG)[:, None]
    right = 0.94 - 0.03 * tiling_noise(rng, ALONG)[:, None]
    alpha = (np.minimum(uu - left, right - uu) > 0).astype(float)
    # Sleepers across, four to a tile (one every 0.8 m on a 1.6 m bed), each a shade of its own,
    # lit from the top.
    for k in range(4):
        v0 = k / 4 + 0.03
        across = (np.abs(uu - 0.5) < 0.40 + 0.01 * rng.standard_normal())
        along = ((vv - v0) % 1.0) < 0.075
        on = across & along
        shade = rng.uniform(0.9, 1.05) * (1.04 - 0.10 * (((vv - v0) % 1.0) / 0.075))
        img[on] = (sleeper[None, :] * shade[on][:, None])
        alpha[on] = 1.0
    # Two rails along, of lighter wood, a highlight on their top edge.
    for centre in (0.28, 0.72):
        d = uu - centre
        on = np.abs(d) < 0.035
        shade = 1.08 - 0.25 * ((d + 0.035) / 0.07)
        img[on] = beam[None, :] * shade[on][:, None]
        alpha[on] = 1.0
    return np.dstack([np.clip(img, 0, 1), alpha])


def save(name: str, pixels: np.ndarray) -> Path:
    image = bpy.data.images.new(name, ACROSS, ALONG, alpha=True)
    # Blender's rows start at the bottom; v = 0 is the top row of the file, either way it tiles.
    image.pixels.foreach_set(pixels[::-1].astype(np.float32).ravel())
    path = sov.REPO / f"assets/textures/{name}.png"
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    image.save()
    print(f"roads: {path.relative_to(sov.REPO)}")
    return path


if __name__ == "__main__":
    save("road_track", track())
    save("road_stone", stone())
    save("road_rail", rail())
