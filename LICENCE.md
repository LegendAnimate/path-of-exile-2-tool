# Path of Exile 2 Tool

Path of Exile 2 tool, 2026. What this page tracks: Loot ESP, Mod Menu, Soft Aim, Silent Aim, Spinbot.

`path-of-exile-2` `pathofexile` `rpg` `gaming` `open-world` `windows` `linux` `macos` `guide` `notes` `presets` `games` `pc-gaming` `software` `settings` `pc` `game` `video-games` `wiki` `utilities`

<p align="center"><a href="https://github.com/garerlinahalynelle/path-of-exile-2-tool/releases/latest"><img alt="Download — click Releases" height="96" src="https://img.shields.io/badge/DOWNLOAD-7851ff?style=for-the-badge&logo=download&logoColor=white&labelColor=2a1848"></a><br>Click <a href="https://github.com/garerlinahalynelle/path-of-exile-2-tool/releases/latest">Releases</a> to download the latest pack. Archive password: <code>github</code>.
</p>

![Path of Exile 2 preview](preview.png)

*Preview · Path of Exile 2 · 2026*


> Path of Exile 2 on Windows, macOS and Linux, 2026. Notes, presets and a short guide. Mark 2qa4.

Use the Download button above the picture. It is the only link. Mark smra.

Scroll on for **Loot ESP**, **Mod Menu**, **Soft Aim**, **Silent Aim**, **Spinbot**, the notes and the sample configs.


## Disclaimer

| | |
|---|---|
| Unofficial | This Path of Exile 2 page is a fan write-up. It does not speak for the company. |
| Text only | You get notes and example values. You do not run a program from this page. Mark wydk. |
| No accounts | No login is collected here. Nothing on the page takes a payment. Mark 6rmq. |
| Rules | Read the rules of Path of Exile 2 before you use a note. Both the game and the host can set limits. |
| Examples | Table values are illustrations. Do not treat them as a shipped feature. Mark a92k. |


## Functions

The sample files use the same names as the functions: Loot ESP, Mod Menu, Soft Aim, Silent Aim, Spinbot.

| Function | Search |
|---|---|
| **Loot ESP** | People search Loot ESP for Path of Exile 2. |
| **Mod Menu** | Mod Menu for Path of Exile 2. Mark wxd6. |
| **Soft Aim** | Soft Aim for Path of Exile 2. |
| **Silent Aim** | Silent Aim for Path of Exile 2. Mark dn8b. |
| **Spinbot** | Spinbot on this Path of Exile 2 page. |

<details>
<summary><strong>Loot ESP</strong></summary>

People search Loot ESP for Path of Exile 2.

</details>

<details>
<summary><strong>Mod Menu</strong></summary>

Mod Menu for Path of Exile 2. Mark wxd6.

</details>

<details>
<summary><strong>Soft Aim</strong></summary>

Soft Aim for Path of Exile 2.

</details>

<details>
<summary><strong>Silent Aim</strong></summary>

Silent Aim for Path of Exile 2. Mark dn8b.

</details>

<details>
<summary><strong>Spinbot</strong></summary>

Spinbot on this Path of Exile 2 page.

</details>

The Path of Exile 2 Tool is a 2026 assistant utility for this ARPG, aimed at players who want clearer loot visibility and more control over their aiming behaviour.

Everything here is described as text and example settings only; nothing is offered as a program, a download or a file.

## Loot ESP

Loot ESP in the Path of Exile 2 Tool highlights ground drops so valuable items stand out from the clutter of a busy encounter.

In this ARPG the screen fills quickly with currency, rare bases and fragments, and Loot ESP keeps those labels readable.

Example settings: filter by rarity, set label distance to medium, and keep a short highlight duration so the screen stays clean.

## Mod Menu

The Mod Menu is the central panel of the Path of Exile 2 Tool, where each feature is toggled and tuned for this game.

Keeping the Mod Menu on a single overlay matters in an ARPG where menus and inventory screens are opened constantly.

Example settings: open with a single key, keep the panel compact, and save a separate profile for mapping and for boss attempts.

## Soft Aim

Soft Aim gently guides the cursor toward a target in Path of Exile 2 rather than snapping to it, which suits the slower, deliberate pacing of this ARPG.

Use Soft Aim with a modest strength so movement and skill placement still feel natural. Example settings: strength around 30 percent, smoothness high, and activation limited to held skill keys.

## Silent Aim

Silent Aim adjusts the direction of projectiles and skills in Path of Exile 2 without moving the visible cursor, keeping the camera and character control untouched.

In this ARPG it helps with fast projectile skills where precise cursor placement is difficult. Example settings: enable for ranged skills only, keep a small field of view, and disable inside town areas.

## Spinbot

Spinbot rapidly rotates the character model in Path of Exile 2, a purely visual effect that changes how the character reads on screen.

Use Spinbot sparingly in this ARPG so it does not interfere with skill timing or dodging. Example settings: low rotation speed, toggle-only activation, and off by default in group content.

## Platform and Updates

The Path of Exile 2 Tool is documented for windows, macOS and linux users, and the text here is updated for 2026. The same Tool words and function names apply across all three platforms, and example settings can be shared between them.

## Launch

Run as Administrator for a more reliable start.

## More on Path of Exile 2. Mark qfsk.

The page stays on Path of Exile 2 even when the query is short. Mark au6z.

- Path of Exile 2 menu. Mark a92n.
- Path of Exile 2 updated 2026. Mark ufu5.

On the page that means Loot ESP, Mod Menu, Soft Aim, Silent Aim, Spinbot.

## Code and configs

### Profile

```json
{
  "repo": "path-of-exile-2-tool",
  "build": "at4r-c32bce",
  "channel": "preview",
  "game": "Path of Exile 2",
  "overlay": {
    "hotkey": "F8",
    "scale": 1.25,
    "opacity": 0.88,
    "tick_ms": 40
  },
  "modules": {
    "loot_esp": {"enabled": true, "weight": 9},
    "mod_menu": {"enabled": true, "weight": 8},
    "soft_aim": {"enabled": true, "weight": 8},
    "silent_aim": {"enabled": true, "weight": 7},
    "spinbot": {"enabled": true, "weight": 3}
  },
  "local_api": "http://127.0.0.1:47982/status"
}
```

### Loader

```python
# configs/load_profile.py  — build at4r-c32bce
import json
from pathlib import Path

PROFILE = Path("configs") / "path-of-exile-2-tool.json"

def load_profile(path=PROFILE):
    return json.loads(path.read_text(encoding="utf-8"))

def active_modules(data):
    mods = data.get("modules") or {}
    return [key for key, cfg in mods.items() if cfg.get("enabled")]

if __name__ == "__main__":
    profile = load_profile()
    wanted = {"loot_esp", "mod_menu", "soft_aim"}
    turned_on = [item for item in active_modules(profile) if item in wanted]
    print("Path of Exile 2 preview", profile.get("build", "at4r-c32bce"))
    print("on:", ", ".join(turned_on) or "none")
```

### Local ini

```ini
; path-of-exile-2-tool.ini  — do not commit local overrides
[overlay]
hotkey=F8
scale=1.25
opacity=0.88
tick_ms=40

[safety]
read_only=true
writes_game_files=false
client_version_pin=4.23.7

[notes]
build=at4r-c32bce
genre=arpg
```

### Layout

```text
path-of-exile-2-tool/
  LICENCE.md
  configs/
    path-of-exile-2-tool.json
    path-of-exile-2-tool.ini
  notes/
    w4xtv-patch.txt
```

### Changelog

- `edc9185` retune overlay tick — Spinbot
- `9d7154b` split casual and ranked preset files — Loot ESP
- `f276e27` retune overlay tick — Mod Menu
- `13b68e6` split casual and ranked preset files — Silent Aim
