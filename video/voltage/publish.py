"""Fit the master and both earlier trailers into the same Pages site."""

import argparse
import sys
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "daybreak"))
from streaming import SITE, assemble, renditions

MOVIE = HERE.parents[1] / "target/voltage/OVERSLOP-Voltage.mp4"

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--reuse", action="store_true", help="Validate all six existing streams"
    )
    if not parser.parse_args().reuse:
        renditions(MOVIE, SITE / "voltage", "voltage", frames=1800)
    assemble(extra=(("voltage", "voltage", 1800),))
