"""Run local games on an isolated release host and report measured resource use.

From the game root after building the page and release binaries, run
    python3 server/benchmark.py 1 32 128
    python3 server/benchmark.py --arena teams 1 32 128
Values are JSON lines. The host and clients use separate processes.
"""
import argparse
import json
import os
from pathlib import Path
import re
import resource
import signal
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parent
BIN = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve() / "release"


def child_cpu():
    usage = resource.getrusage(resource.RUSAGE_CHILDREN)
    return usage.ru_utime + usage.ru_stime


def run(rooms, warmup, ticks, players):
    env = dict(os.environ, OVERSLOP_ADDR="127.0.0.1:0", OVERSLOP_ROOMS=str(rooms))
    env.pop("OVERSLOP_ORIGIN", None)
    env.setdefault("OVERSLOP_DIST", str(ROOT.parent / "web/dist"))
    start = time.monotonic()
    host = subprocess.Popen([BIN / "overslop-server"], env=env, stdout=subprocess.PIPE, text=True)
    try:
        address = re.search(r"at http://127\.0\.0\.1:(\d+)", host.stdout.readline())
        if not address:
            raise SystemExit("host did not start; fix: build the page and set OVERSLOP_DIST")
        before = child_cpu()
        output = subprocess.check_output(
            [BIN / "examples/load", address[1], str(rooms), str(warmup), str(ticks), str(players)],
            timeout=60 + (ticks + warmup) / 30,
            text=True,
        )
        # Only the load driver has exited. Collect the server separately below.
        driver_cpu = child_cpu() - before
    except subprocess.CalledProcessError as error:
        # The driver already printed the room, operation and recovery advice.
        raise SystemExit(error.returncode) from None
    except subprocess.TimeoutExpired:
        raise SystemExit(f"{rooms} rooms timed out; fix: retry with fewer rooms") from None
    finally:
        host.send_signal(signal.SIGINT)
        _, status, usage = os.wait4(host.pid, 0)
        host.returncode = os.waitstatus_to_exitcode(status)
        elapsed = time.monotonic() - start
        host.stdout.close()
    result = json.loads(output)
    if host.returncode != 0:
        raise SystemExit("host failed; fix: check the host log before measuring again")
    peak = usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024)
    cpu = usage.ru_utime + usage.ru_stime
    result.update(
        host_peak_mib=round(peak / 2**20, 2),
        host_average_cores=round(cpu / elapsed, 4),
        driver_average_cores=round(driver_cpu / elapsed, 4),
        elapsed_seconds=round(elapsed, 3),
    )
    print(json.dumps(result, sort_keys=True), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rooms", type=int, nargs="+")
    parser.add_argument("--ticks", type=int, default=900)
    parser.add_argument("--warmup", type=int, default=120)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--players", type=int, choices=[2,3,4], default=4)
    mode.add_argument("--arena", choices=["teams", "free"], help="eight private arena seats per room")
    args = parser.parse_args()
    if not (all(1 <= n <= 512 for n in args.rooms)
            and 120 <= args.ticks <= 18000 and 1 <= args.warmup <= 600):
        parser.error("out of range; fix: use 1–512 rooms, 120–18000 ticks and 1–600 warmup ticks")
    if args.arena and (args.ticks % 2 or args.warmup % 2):
        parser.error("partial arena update; fix: use even --ticks and --warmup")
    for count in args.rooms:
        run(count, args.warmup, args.ticks, args.arena or args.players)
