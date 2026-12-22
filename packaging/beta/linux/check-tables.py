#!/usr/bin/env python3
"""Check locally extracted tables for the packaged 2.210 release."""
import json
import math
from pathlib import Path
import sys

BUILD = "4ebc5a11f68e91db"
FORMAT = "8"
COUNTS = {"Prime": 156, "Humble": 76, "Selenea": 11, "Toxicity": 142, "Aqualis": 52, "Skeo": 98, "Magnetaris": 145}
HUMBLE = (
    ((463.19995, 222.0, 1292.3), (463.19995, 222.26420, 1292.3), "7-Herbs", "8-Trees"),
    ((1393.0, 274.42572, 567.0), (1393.0, 274.95410, 567.0), "6-Moss", "7-Herbs"),
)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def coordinates(value, expected):
    return isinstance(value, list) and len(value) == 3 and all(
        type(got) in (float, int) and math.isclose(got, wanted, abs_tol=0.01, rel_tol=0)
        for got, wanted in zip(value, expected)
    )


def stage(name):
    return "TerraformStage:TerraformStage" + name


def matches(row, expected):
    root, pose, start, end = expected
    box = row.get("box")
    position = row.get("positioning")
    return (
        row.get("active") is True
        and isinstance(box, dict) and isinstance(position, dict)
        and coordinates(row["root"]["position"], root)
        and coordinates(box.get("position"), pose)
        and coordinates(box.get("center"), (0.0, -23.389906, 0.0))
        and coordinates(box.get("size"), (100.0, 46.77979, 100.0))
        and position.get("changePosition") is True
        and position.get("hideBefore") == stage(start)
        and position.get("startTerraformStage") == stage(start)
        and position.get("endTerraformStage") == stage(end)
    )


def main(folder):
    def read(name):
        return (folder / name).read_text(encoding="utf-8")

    require(read("buildid").strip() == BUILD, "buildid")
    require(read("tables-format").strip() == FORMAT, "tables-format")
    require(json.loads(read("netdata.json"))["gameVersion"] == "2.210", "gameVersion")
    for planet, count in COUNTS.items():
        scene = json.loads(read(f"scenes/{planet}.json"))
        if planet == "Magnetaris":
            links = scene.get("linkedSpawns", [])
            require(len(links) == 19 and len({link["source"] for link in links}) == 19,
                    "Magnetaris: linkedSpawns")
        rows = scene["waterSurfaces"]
        require(len(rows) == count, f"{planet}: count")
        require(all(row.get("ignoreForEnergyDetection") is True and isinstance(row.get("box"), dict)
                    for row in rows), f"{planet}: invalid surface")
        if planet == "Humble":
            for expected in HUMBLE:
                require(sum(matches(row, expected) for row in rows) == 1, f"Humble: {expected[0]}")


if __name__ == "__main__":
    try:
        main(Path(sys.argv[1]))
    except (OSError, ValueError, KeyError, TypeError, AttributeError, IndexError) as error:
        sys.exit(f"PCDS: invalid 2.210 scene tables: {error}")
