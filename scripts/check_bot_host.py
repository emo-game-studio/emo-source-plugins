"""Run from an isolated de_dust2 compatibility host with its bot_events API."""
import argparse
import json
import math
import os
import subprocess
import sys
import time

sys.path.insert(0, os.getcwd())
from bot_events import request


def main(binary):
    baseline = request({"event": "status"})
    epoch = baseline["round"] + 1
    baseline = request({"event": "round_start", "round": epoch})
    for bot in baseline["bots"]:
        if not bot["alive"]:
            baseline = request({"event": "respawn", "round": epoch,
                                "entity": bot["entity"], "expected_life": bot["life"]})
    subject = next(b for b in baseline["bots"] if b["team"] == "CT" and b["alive"])
    process = subprocess.Popen([binary, "watch-bots"], stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True)
    try:
        planted = request({"event": "bomb_planted", "round": epoch,
                           "position": [-1506, 2611, 2], "seconds": 40})
        assert planted["applied"]
        died = request({"event": "player_death", "round": epoch,
                        "entity": subject["entity"], "life": subject["life"]})
        assert died["applied"]
        start = time.monotonic()
        origin = None
        while time.monotonic() - start < 14:
            world = request({"event": "status"})
            bot = next(b for b in world["bots"] if b["entity"] == subject["entity"])
            if bot["alive"] and bot["life"] == subject["life"] + 1:
                if origin is None:
                    origin = bot["position"]
                    delay = time.monotonic() - start
                travel = math.dist(origin[:2], bot["position"][:2])
                if travel >= 32:
                    break
            if process.poll() is not None:
                raise RuntimeError(process.stderr.read() or "plugin exited before the Bot moved")
            time.sleep(.05)
        else:
            raise AssertionError("did not observe plugin respawn followed by movement")
        assert world["round"] == epoch and world["task"] == "bomb_planted"
        assert bot["task"] in ("approach_c4", "cover_defuser")
        assert delay >= 5.8
    finally:
        process.terminate()
        output, errors = process.communicate(timeout=3)
    assert not errors, errors
    applied = [row for row in map(json.loads, output.splitlines()) if row.get("applied")]
    assert len(applied) == 1 and applied[0]["action"]["plugin"] == "emo-deathmatch"
    print(json.dumps({"role": bot["task"], "life": bot["life"],
                      "respawn_seconds": round(delay, 2), "horizontal_units": round(travel, 2)}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    main(parser.parse_args().binary)
