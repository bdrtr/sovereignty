"""Builds the ground's textures: the layers the engine's painted ground reads (src/view/ground.rs).

Five layers, in the order the game paints them: grass, dry grass, dirt, rock and sand. Each is a
512 px square that tiles both ways, laid every TILE metres over the ground. In the style of
everything else — flat colour, soft gradients, no photographic grain — and from the palette's
terrain swatches only (data/palette.ron), so a palette change reaches the ground too; each stays
near its swatch, so the ground keeps the style guide's 0.35 saturation and the eye finds units and
buildings first.

    blender --background --factory-startup --python tools/blender/ground.py

Writes assets/textures/ground_{grass,dry_grass,dirt,rock,sand}.png.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bpy  # noqa: E402
import numpy as np  # noqa: E402

import sov  # noqa: E402

SIZE = 512
#: The same tufts and stones every build.
SEED = 11
LAYERS = ("grass", "dry_grass", "dirt", "rock", "sand")


def rgb(name: str) -> np.ndarray:
    h = sov.palette()[name].lstrip("#")
    return np.array([int(h[k:k + 2], 16) / 255.0 for k in (0, 2, 4)])


def grid() -> tuple[np.ndarray, np.ndarray]:
    t = (np.arange(SIZE) + 0.5) / SIZE
    return np.meshgrid(t, t)


def tiling_noise(rng: np.random.Generator, waves: int = 5, low: int = 1) -> np.ndarray:
    """Smooth noise over the square that wraps both ways: sines of whole periods, in [-1, 1]."""
    u, v = grid()
    out = np.zeros((SIZE, SIZE))
    for k in range(low, low + waves):
        for _ in range(3):
            a, b = rng.integers(-k, k + 1, size=2)
            if a == 0 and b == 0:
                continue
            out += np.sin(2 * np.pi * (a * u + b * v + rng.random())) / k
    return out / np.abs(out).max()


def smooth(edge0: float, edge1: float, x: np.ndarray) -> np.ndarray:
    t = np.clip((x - edge0) / (edge1 - edge0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def specks(img: np.ndarray, rng: np.random.Generator, count: int, radius: tuple[float, float],
           colour: np.ndarray, shade: tuple[float, float], stretch: float = 1.0) -> np.ndarray:
    """`count` soft dots (tufts, pebbles) of `colour`, wrapping round the tile's edges; a dot is
    `stretch` times as tall as it is wide."""
    u, v = grid()
    for _ in range(count):
        cu, cv, r = rng.random(), rng.random(), rng.uniform(*radius)
        du = ((u - cu + 0.5) % 1.0 - 0.5) * SIZE
        dv = ((v - cv + 0.5) % 1.0 - 0.5) * SIZE / stretch
        dot = 1 - smooth(r - 0.8, r + 0.6, np.hypot(du, dv))
        c = colour * rng.uniform(*shade)
        img = img * (1 - dot[..., None]) + c[None, None, :] * dot[..., None]
    return img


def base(name: str, rng: np.random.Generator, depth: float) -> np.ndarray:
    """The swatch, lighter and darker over wide soft patches and finer ones, by `depth`."""
    wide, fine = tiling_noise(rng, 3, 1), tiling_noise(rng, 6, 4)
    light = 1 + depth * (0.65 * wide + 0.35 * fine)
    return rgb(name)[None, None, :] * light[..., None]


def grass() -> np.ndarray:
    rng = np.random.default_rng(SEED)
    img = base("grass", rng, 0.06)
    # Tufts: a little lighter and a little darker, taller than wide.
    img = specks(img, rng, 260, (1.5, 3.0), rgb("grass"), (0.86, 0.94), 1.8)
    img = specks(img, rng, 160, (1.2, 2.4), rgb("grass"), (1.06, 1.12), 1.8)
    # A touch toward grey: the darkest tufts must stay within the ground's 0.35 saturation.
    grey = img.mean(axis=2, keepdims=True)
    return img * 0.96 + grey * 0.04


def dry_grass() -> np.ndarray:
    rng = np.random.default_rng(SEED + 1)
    img = base("dry_grass", rng, 0.07)
    img = specks(img, rng, 220, (1.5, 3.0), rgb("dry_grass"), (0.85, 0.93), 1.8)
    img = specks(img, rng, 90, (1.4, 2.6), rgb("grass"), (0.95, 1.02), 1.8)
    return img


def dirt() -> np.ndarray:
    rng = np.random.default_rng(SEED + 2)
    img = base("dirt", rng, 0.07)
    # Pebbles, a shade of rock.
    img = specks(img, rng, 140, (1.2, 2.6), rgb("rock"), (0.85, 1.0))
    img = specks(img, rng, 120, (2.0, 4.0), rgb("dirt"), (0.88, 0.94))
    return img


def rock() -> np.ndarray:
    rng = np.random.default_rng(SEED + 3)
    img = base("rock", rng, 0.05)
    # Faces: the tile split into flat stones (the nearest of scattered points, wrapping), each lit
    # by its own slant, with a dark seam where two meet — low-poly stone, as the models are.
    u, v = grid()
    points = rng.random((60, 2))
    near = np.full((SIZE, SIZE), np.inf)
    second = np.full((SIZE, SIZE), np.inf)
    owner = np.zeros((SIZE, SIZE), dtype=int)
    for i, (pu, pv) in enumerate(points):
        du = (u - pu + 0.5) % 1.0 - 0.5
        dv = (v - pv + 0.5) % 1.0 - 0.5
        d = np.hypot(du, dv)
        closer = d < near
        second = np.where(closer, near, np.minimum(second, d))
        owner = np.where(closer, i, owner)
        near = np.where(closer, d, near)
    lit = rng.uniform(0.93, 1.05, len(points))[owner]
    seam = 1 - smooth(0.0, 0.008, second - near)
    img = img * (lit * (1 - 0.16 * seam))[..., None]
    img = specks(img, rng, 50, (1.0, 2.0), rgb("rock"), (0.8, 0.9))
    return img


def sand() -> np.ndarray:
    rng = np.random.default_rng(SEED + 4)
    img = base("sand", rng, 0.05)
    # Ripples along the wind, softly.
    u, v = grid()
    ripple = np.sin(2 * np.pi * (14 * v + 2 * u + 0.15 * tiling_noise(rng, 3, 1)))
    img = img * (1 + 0.025 * ripple)[..., None]
    img = specks(img, rng, 80, (1.0, 2.0), rgb("dirt"), (0.95, 1.05))
    return img


def save(name: str, pixels: np.ndarray) -> Path:
    image = bpy.data.images.new(name, SIZE, SIZE, alpha=True)
    rgba = np.dstack([np.clip(pixels, 0, 1), np.ones((SIZE, SIZE))])
    image.pixels.foreach_set(rgba[::-1].astype(np.float32).ravel())
    path = sov.REPO / f"assets/textures/ground_{name}.png"
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    image.save()
    print(f"ground: {path.relative_to(sov.REPO)}")
    return path


if __name__ == "__main__":
    for layer, make in zip(LAYERS, (grass, dry_grass, dirt, rock, sand)):
        save(layer, make())
