"""Stands for worker.py: same protocol, answers with its process id."""

import json
import os
import sys
import time

for line in sys.stdin:
    match json.loads(line)["op"]:
        case "die":
            sys.exit(1)
        case "garbage":
            response = "not json"
        case "refuse":
            response = json.dumps({"error": "video unavailable"})
        case "slow":
            time.sleep(0.5)
            response = json.dumps({"ok": os.getpid()})
        case _:
            response = json.dumps({"ok": os.getpid()})
    print(response, flush=True)
