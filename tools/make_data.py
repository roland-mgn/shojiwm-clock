#!/usr/bin/env python3
"""Makes assets/cities.tsv and assets/land.png from Natural Earth (public domain).

    pip install numpy scipy pillow
    python3 tools/make_data.py

land.png is not a picture of the land but its distance field: 128 on the coast, more inside the
land, less in the sea, 8 levels to a texel. The coast stays sharp at any size when it is drawn from
that. It is in the plate carrée projection: x is the longitude from -180, y the latitude from 90.
"""
import json
import math
import pathlib
import sys
import urllib.request

import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt

SOURCE = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/"
ASSETS = pathlib.Path(__file__).resolve().parent.parent / "assets"
WIDTH, HEIGHT, OVER, LEVELS = 2048, 1024, 4, 8.0


def load(name):
    """A file of Natural Earth: from the folder given on the command line, or from GitHub."""
    if len(sys.argv) > 1:
        return json.loads((pathlib.Path(sys.argv[1]) / name).read_text())
    with urllib.request.urlopen(SOURCE + name) as reply:
        return json.load(reply)


def polygons(data):
    for feature in data["features"]:
        shape = feature["geometry"]
        many = shape["coordinates"] if shape["type"] == "MultiPolygon" else [shape["coordinates"]]
        for rings in many:
            yield feature["properties"], rings


def land():
    w, h = WIDTH * OVER, HEIGHT * OVER
    picture = Image.new("L", (w, h), 0)
    draw = ImageDraw.Draw(picture)

    def ring(points, value):
        draw.polygon([((x + 180) / 360 * w, (90 - y) / 180 * h) for x, y in points], fill=value)

    for _, rings in polygons(load("ne_50m_land.geojson")):
        ring(rings[0], 255)
        for hole in rings[1:]:
            ring(hole, 0)
    for about, rings in polygons(load("ne_50m_lakes.geojson")):
        if about.get("scalerank", 9) <= 1:
            ring(rings[0], 0)

    mask = np.asarray(picture) > 127
    # The map goes around, so the field does too.
    around = np.concatenate([mask[:, -256:], mask, mask[:, :256]], axis=1)
    field = distance_transform_edt(around) - distance_transform_edt(~around)
    field = field[:, 256:-256].reshape(HEIGHT, OVER, WIDTH, OVER).mean(axis=(1, 3)) / OVER
    levels = np.clip(128 + field * LEVELS, 0, 255).round().astype(np.uint8)
    Image.fromarray(levels).save(ASSETS / "land.png", optimize=True)


def cities():
    rows, unknown = [], []
    for feature in load("ne_10m_populated_places.geojson")["features"]:
        about = feature["properties"]
        zone, people = about["TIMEZONE"], max(about["POP_MAX"], 0)
        if not zone:
            unknown.append(about)
            continue
        # What people type comes without its accents, so both are kept when they differ.
        name, plain = about["NAME"].strip(), about["NAMEASCII"].strip()
        rows.append((name, plain if plain != name else "", about["ADM0NAME"], zone,
                     round(about["LATITUDE"], 3), round(about["LONGITUDE"], 3), people))
    # The big ones without a zone take that of the closest city of their country.
    for about in unknown:
        if about["POP_MAX"] < 300_000:
            continue
        near = [r for r in rows if r[2] == about["ADM0NAME"]]
        if not near:
            continue
        lat, lon = about["LATITUDE"], about["LONGITUDE"]
        close = min(near, key=lambda r: math.hypot(r[4] - lat, (r[5] - lon) * math.cos(math.radians(lat))))
        name, plain = about["NAME"].strip(), about["NAMEASCII"].strip()
        rows.append((name, plain if plain != name else "", about["ADM0NAME"], close[3],
                     round(lat, 3), round(lon, 3), about["POP_MAX"]))
    rows.sort(key=lambda r: (-r[6], r[0]))
    with open(ASSETS / "cities.tsv", "w", encoding="utf-8") as out:
        for row in rows:
            out.write("\t".join(map(str, row)) + "\n")
    print(len(rows), "cities,", len(unknown), "had no time zone")


if __name__ == "__main__":
    ASSETS.mkdir(exist_ok=True)
    land()
    cities()
