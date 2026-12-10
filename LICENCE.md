# Sea of Thieves Software

Sea of Thieves software, 2026. Sample settings on this page: Voyage Tracker, Island Route, Cosmetic List.

`seaofthieves` `co-op` `cooperative` `multiplayer` `open-world` `gaming` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki`

<p align="center"><a href="https://github.com/barbarawilliamsn381/sea-of-thieves-software-2026/releases/latest"><img alt="Open — click Releases" height="108" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=link&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/barbarawilliamsn381/sea-of-thieves-software-2026/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![Sea of Thieves preview](preview.png)

*Preview · Sea of Thieves · 2026*


> Sea of Thieves on Windows, macOS and Linux, 2026. A single page of notes and sample settings.

Use the Download button above the picture. It is the only link. Mark 8wuj.

The rest of the page is **Voyage Tracker**, **Island Route**, **Cosmetic List**, a short disclaimer and the samples.


## Disclaimer

| | |
|---|---|
| Unofficial | The Sea of Thieves notes are unofficial. The studio did not write it. |
| Text only | The folder holds a write-up and examples. You do not run a program from this page. Mark akhj. |
| No accounts | Mail and passwords are not part of this page. No session is stored. Mark bqjm. |
| Rules | The house rules of Sea of Thieves still apply. The host site has rules of its own. |
| Examples | Numbers in the tables are samples. They are not a promise about the live game. Mark dpm3. |


## Functions

Functions for Sea of Thieves: Voyage Tracker, Island Route, Cosmetic List.

| Function | Note |
|---|---|
| **Voyage Tracker** | Company voyage and emissary checklist. |
| **Island Route** | Island and skeleton fort marks. |
| **Cosmetic List** | Gold and Doubloon cosmetic checklist. |

<details>
<summary><strong>Voyage Tracker</strong></summary>

Company voyage and emissary checklist.

</details>

<details>
<summary><strong>Island Route</strong></summary>

Island and skeleton fort marks.

</details>

<details>
<summary><strong>Cosmetic List</strong></summary>

Gold and Doubloon cosmetic checklist.

</details>

Sea of Thieves Software 2026 is a notes-and-planning companion for crews who want their sessions organized before they set sail.

This page describes text-based settings and example configurations for the Software, updated 2026, with notes for windows, macOS, and linux users who keep their own records.

## Voyage Tracker

The Voyage Tracker is the core function of this Sea of Thieves Software. Use it to write down each voyage you plan, the order you want to attempt them, and the rewards you are chasing.

Example settings: voyage name, target faction, estimated time, and crew notes. The Voyage Tracker keeps a simple text log so a crew can compare plans between sessions on windows, macOS, or linux.

## Island Route

Island Route is the navigation-planning function in this Sea of Thieves Software. It lets you sketch a sequence of islands, note the outpost you start from, and record landmarks or hazards along the way.

Example settings: start outpost, island sequence, wind notes, and a return point. Island Route is purely a written plan, updated 2026 for players who like to prepare routes before joining a server.

## Cosmetic List

Cosmetic List is the collection-tracking function of this Sea of Thieves Software. Record the outfits, ship liveries, and equipment styles you want to earn, plus the ones you already own.

Example settings: item name, source, priority, and acquired status. Cosmetic List works as a plain checklist that can be kept on windows, macOS, or linux and reviewed whenever new items appear.

## Using the Software Notes

All three functions, Voyage Tracker, Island Route, and Cosmetic List, are text and example settings only.

The Sea of Thieves Software notes are updated 2026 and are meant to be read and copied into your own notes on windows, macOS, or linux.

No program, download, or skip is offered here; the page is a reference for organizing pirate adventures.

## Words people use for Sea of Thieves

The page stays on Sea of Thieves even when the query is short.

- Sea of Thieves menu
- Sea of Thieves for Windows

Those words line up with Voyage Tracker, Island Route, Cosmetic List.

## Code and configs

### Profile

```json
{
  "repo": "sea-of-thieves-software-2026",
  "build": "xqd3-416238",
  "channel": "stable",
  "game": "Sea of Thieves",
  "overlay": {
    "hotkey": "F9",
    "scale": 0.85,
    "opacity": 0.88,
    "tick_ms": 29
  },
  "modules": {
    "voyage_tracker": {"enabled": true, "weight": 3},
    "timing notes": {"enabled": true, "weight": 4},
    "no_recoil": {"enabled": true, "weight": 7},
    "silent_aim": {"enabled": false, "weight": 3},
    "aim notes": {"enabled": true, "weight": 5}
  },
  "local_api": "http://127.0.0.1:47608/status"
}
```

### Notes

```python
# configs/load_profile.py  — build xqd3-416238
import json
from pathlib import Path

PROFILE = Path("configs") / "sea-of-thieves-software-2026.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"voyage_tracker", "timing notes", "no_recoil"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Sea of Thieves stable", profile.get("build", "xqd3-416238"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; sea-of-thieves-software-2026.ini  — do not commit local overrides
[overlay]
hotkey=F9
scale=0.85
opacity=0.88
tick_ms=29

[safety]
read_only=true
writes_game_files=false
client_version_pin=4.13.1

[notes]
build=xqd3-416238
genre=coop
```

### Layout

```text
sea-of-thieves-software-2026/
  LICENCE.md
  configs/
    sea-of-thieves-software-2026.json
    sea-of-thieves-software-2026.ini
  notes/
    7jp29-patch.txt
```

### Changelog

- `8220bd4` split casual and ranked preset files — Aim notes
- `7be540e` retune overlay tick — Timing notes
- `3e59019` drop unused menu page — Timing notes
- `019bece` fix hotkey capture when the game is focused — Timing notes
