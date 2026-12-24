"""Plays a match for the preview (asciiverse/record-preview.sh).

    python3 -I drive.py <tmux socket> <session> [seconds]

Follows the side panel (the nearest gun, the way to safety), picks up what it
steps on, and fires at anyone in its row or column.
"""
import random
import re
import subprocess
import sys
import time

SOCK, SESS = sys.argv[1:3]
LENGTH = float(sys.argv[3]) if len(sys.argv) > 3 else 45
STEP = {"N": (0, -1), "S": (0, 1), "W": (-1, 0), "E": (1, 0)}
KEY = {"N": "w", "S": "s", "W": "a", "E": "d"}


def tmux(*args):
    return subprocess.run(["tmux", "-L", SOCK, *args], capture_output=True,
                          text=True).stdout


def view():
    """The island's rows, my place, the others, and the side panel."""
    rows = tmux("capture-pane", "-p", "-t", SESS).split("\n")
    edge = rows[0].find("┐") if rows else -1
    if edge < 0 or "the island" not in rows[0]:
        return None
    grid = [r[:edge] for r in rows]
    corner = grid[1].find("┌")          # the small map covers the top right
    me, others = None, []
    for y, r in enumerate(grid):
        for m in re.finditer("@", r):
            x = m.start()
            if corner > 0 and x >= corner and y < 12:
                continue
            others.append((x, y))
    # my own glyph is the bold one in the profile's color, and my aim is next
    # to it: ^ v < >
    for x, y in others:
        near = [(x, y - 1, "^"), (x, y + 1, "v"), (x - 1, y, "<"), (x + 1, y, ">")]
        if any(0 <= b < len(grid) and 0 <= a < len(grid[b]) and grid[b][a] == c
               for a, b, c in near):
            me = (x, y)
    if me:
        others.remove(me)
    return grid, me, others, "\n".join(r[edge + 1:] for r in rows)


def free(grid, x, y):
    return (0 <= y < len(grid) and 0 <= x < len(grid[y])
            and grid[y][x] not in "#T~│┌└─┐┘")


def first_step(grid, me, goals):
    """The first step of the shortest way to the nearest goal, by flood fill."""
    came, line = {me: None}, [me]
    for at in line:
        if at in goals and at != me:
            while came[at][0] != me:
                at = came[at][0]
            return came[at][1]
        for w, (dx, dy) in STEP.items():
            to = (at[0] + dx, at[1] + dy)
            if to not in came and free(grid, *to):
                came[to] = (at, w)
                line.append(to)
    return None


def places(grid, signs):
    return {(x, y) for y, r in enumerate(grid[:-2]) for x, c in enumerate(r) if c in signs}


begin = time.time()
while time.time() - begin < LENGTH:
    seen = view()
    if not seen:
        time.sleep(0.3)
        continue
    grid, me, others, panel = seen
    if not me:
        time.sleep(0.2)
        continue
    armed = "Fists" not in panel and "NO AMMO" not in panel
    if armed and any(x == me[0] or y == me[1] for x, y in others):
        tmux("send-keys", "-t", SESS, "f")
    hp = re.search(r"HP .*?(\d+)", panel)
    if hp and int(hp[1]) < 60 and not re.search(r"medkits 0", panel):
        tmux("send-keys", "-t", SESS, "h")
    safe = re.search(r"safety:\s*(\S)", panel)
    goals = set()
    if safe or "OUTSIDE" in panel:
        goals = places(grid, "o")
    elif not armed:
        goals = places(grid, ")" if "NO AMMO" not in panel else "=)")
    elif others:
        goals = {(x + d * i, y + e * i) for x, y in others for d, e in STEP.values()
                 for i in range(3, 9)}
    way = first_step(grid, me, goals) or first_step(grid, me, places(grid, ")=+]!"))
    if not way:  # nothing in sight: towards the middle of the view, or beyond
        middle = (len(grid[1]) // 2, len(grid) // 2)
        way = first_step(grid, me, {middle}) or random.choice("NSEW")
    if not (armed and any(x == me[0] or y == me[1] for x, y in others)):
        tmux("send-keys", "-t", SESS, KEY[way])
    tmux("send-keys", "-t", SESS, "e")
    time.sleep(0.07)
print(panel[:260], file=sys.stderr)
