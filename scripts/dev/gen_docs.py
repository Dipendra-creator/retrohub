"""Generate docs/cores.md and docs/bios.md from crates/retro-common/src/system.rs.

    python3 scripts/dev/gen_docs.py .
"""
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
src = (root / "crates/retro-common/src/system.rs").read_text()

def strs(s):
    return re.findall(r'"([^"]*)"', s)

systems = []
for m in re.finditer(r'sys!\((\w+), "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)",\s*ext: \[([^\]]*)\],\s*cores: \[([^\]]*)\]', src):
    systems.append(dict(id=m[1], slug=m[2], name=m[3], short=m[4], maker=m[5], ext=strs(m[6]), cores=strs(m[7])))

cores = {}
for m in re.finditer(r'core!\("([^"]+)", "([^"]+)", \[([^\]]*)\], hw: (\w+), "([^"]*)"\)', src):
    cores[m[1]] = dict(id=m[1], name=m[2], systems=[s.strip() for s in m[3].split(",")], hw=m[4] == "true", notes=m[5])

bios = []
for m in re.finditer(r'bios!\((\w+), "([^"]+)", "([^"]+)", md5: "([^"]*)", sha1: "([^"]*)",\s*cores: \[([^\]]*)\], required: (\w+), group: "([^"]+)"\)', src):
    bios.append(dict(sys=m[1], file=m[2], desc=m[3], md5=m[4], sha1=m[5], cores=strs(m[6]), required=m[7] == "true", group=m[8]))

assert systems and cores and bios, (len(systems), len(cores), len(bios))
sys_by_id = {s["id"]: s for s in systems}

# Cores exercised with freely distributable homebrew during development.
TESTED = {
    "fceumm": "Concentration Room (the bundled game) and the user's own Super Mario Bros. dump (from .zip) — headless; NES homebrew played in the app",
    "snes9x": "Super Boss Gaiden — played in the app, save states",
    "gambatte": "Libbet and the Magic Floor, µCity — headless",
    "mgba": "Anguna — played in the app, core options",
    "genesis_plus_gx": "Break An Egg (app), 30 Years of Nintendont, Astro Force (SMS) — headless",
    "mame2003_plus": "gridlee — headless",
    "parallel_n64": "Sblobber64 — played in the app (angrylion)",
    "mupen64plus_next": "Sblobber64 — title renders; the core crashes when gameplay starts (core bug, RetroHub shows a dialog)",
    "pcsx_rearmed": "Tetrade — played in the app (HLE BIOS)",
    "vice_x64": "Captain Cloudberry — boots to the loader (headless)",
    "brambleland": "every stage finished by the solver bot, each guardian beaten by the boss bot, played headless",
}

# Cores that are part of RetroHub itself: nothing to download.
BUILTIN = {"brambleland"}

BB = "https://buildbot.libretro.com/nightly/apple/osx"
BBW = "https://buildbot.libretro.com/nightly/windows/x86_64/latest"

out = []
w = out.append
w("# Cores")
w("")
w("RetroHub runs [libretro](https://www.libretro.com/) cores: emulators built as dynamic")
w("libraries. It does not ship any; download them from the official libretro buildbot.")
w("")
w("## Where cores go")
w("")
w("Cores are platform-specific: macOS uses `.dylib` files, Windows uses `.dll` files.")
w("")
w("```")
w("macOS:    ~/Library/Application Support/RetroHub/cores/<core>_libretro.dylib")
w("Windows:  %APPDATA%\\RetroHub\\cores\\<core>_libretro.dll")
w("```")
w("")
w("RetroHub scans this folder on start and when you press **Settings → Cores → Rescan**.")
w("A core can be added or replaced while RetroHub is running; rescan, then pick it per")
w("console in **Settings → Cores** or per game (right-click a game → *Core*).")
w("")
w("## Downloading")
w("")
w("The easy way (recommended set: one primary and one fallback per console):")
w("")
w("```sh")
w("# macOS")
w("./scripts/download-cores.sh            # this Mac's architecture")
w("./scripts/download-cores.sh --all      # every core listed below")
w("./scripts/download-cores.sh --only mgba,snes9x")
w("```")
w("")
w("```powershell")
w("# Windows (or right-click the script → Run with PowerShell)")
w("powershell -ExecutionPolicy Bypass -File .\\scripts\\download-cores.ps1")
w("powershell -ExecutionPolicy Bypass -File .\\scripts\\download-cores.ps1 -All")
w("powershell -ExecutionPolicy Bypass -File .\\scripts\\download-cores.ps1 -Only mgba,snes9x")
w("```")
w("")
w("By hand: download `<core>_libretro.dylib.zip` (macOS) or `<core>_libretro.dll.zip` (Windows)")
w("from the buildbot folder for your machine, unzip it, and move the library into the cores folder.")
w("")
w(f"- macOS, Apple Silicon: <{BB}/arm64/latest/>")
w(f"- macOS, Intel: <{BB}/x86_64/latest/>")
w(f"- Windows, x64: <{BBW}/>")
w("")
w("macOS may quarantine files downloaded with a browser. If a core fails to load with a")
w("\"damaged\" or \"cannot be opened\" message, clear the flag:")
w("")
w("```sh")
w('xattr -dr com.apple.quarantine ~/Library/Application\\ Support/RetroHub/cores')
w("```")
w("")
w("## Cores per console")
w("")
w("The first core listed is the default; RetroHub falls back to the next installed one.")
w("✅ marks cores tested with homebrew during development (see the end of this page).")
w("")
for s in systems:
    w(f"### {s['name']} ({s['short']})")
    w("")
    builtin = all(cid in BUILTIN for cid in s["cores"])
    inside = "" if builtin else " (also inside `.zip` / `.7z`)"
    w(f"Extensions: {', '.join('`.' + e + '`' for e in s['ext'])}{inside}")
    w("")
    w("| Core | File | Notes | Download (macOS arm64 · macOS x86_64 · Windows x64) |")
    w("|---|---|---|---|")
    for cid in s["cores"]:
        c = cores.get(cid, dict(name=cid, notes="", hw=False))
        f = f"{cid}_libretro.dylib"
        fw = f"{cid}_libretro.dll"
        mark = " ✅" if cid in TESTED else ""
        if cid in BUILTIN:
            w(f"| {c['name']}{mark} | built in | {c['notes']}. | Nothing to download: it is part of RetroHub. |")
            continue
        hw = " Uses OpenGL." if c["hw"] and cid not in ("parallel_n64", "mupen64plus_next") else ""
        w(f"| {c['name']}{mark} | `{cid}_libretro` | {c['notes']}.{hw} | [arm64]({BB}/arm64/latest/{f}.zip) · [x86_64]({BB}/x86_64/latest/{f}.zip) · [x64]({BBW}/{fw}.zip) |")
    w("")

w("## Notes on specific consoles")
w("")
w("- **Nintendo 64.** On macOS, GLideN64 (Mupen64Plus-Next's OpenGL renderer) draws only a black")
w("  screen on Apple's OpenGL 4.1 driver, and ParaLLEl-RDP needs Vulkan. RetroHub therefore sets")
w("  both N64 cores to the *angrylion* software renderer there, which is accurate and runs many")
w("  times faster than real time on Apple Silicon (ParaLLEl N64 is the default N64 core on macOS).")
w("  On Windows, Mupen64Plus-Next is the default and uses GLideN64 with the internal-resolution")
w("  setting. You can change `RDP plugin` / `GFX plugin` in the pause menu → *Core options*.")
w("- **PlayStation.** Beetle PSX HW is the default and needs a BIOS (see [bios.md](bios.md)).")
w("  PCSX ReARMed has a built-in HLE BIOS, so it runs without one (with lower compatibility);")
w("  when the BIOS is missing, RetroHub uses it automatically unless you chose another core.")
w("- **PS2.** Play! is installed by default and needs no BIOS. LRPS2 (PCSX2) is more compatible")
w("  but heavier and needs a PS2 BIOS; with the BIOS in place it becomes the default. Games in")
w("  a `.zip` / `.7z` are unpacked once to a cache folder.")
w("- **PSP.** PPSSPP needs its asset folder in `bios/PPSSPP/`; `download-cores.sh` installs it.")
w("- **Arcade / Neo Geo.** ROM sets must match the core's version (e.g. MAME 2003-Plus sets for")
w("  `mame2003_plus`). Neo Geo needs `neogeo.zip` in the BIOS folder or next to the game.")
w("- **DOS.** DOSBox Pure opens `.zip` files of a DOS game directly.")
w("")
w("## When a core crashes")
w("")
w("A crash inside a core (a segfault on macOS, an access violation on Windows) does not take RetroHub down. The game stops, a dialog names the core")
w("and the signal, and offers the console's other installed cores. The crashed core is not")
w("called again until RetroHub restarts, because its memory can no longer be trusted.")
w("")
w("## Tested during development")
w("")
w("On macOS, with freely distributable homebrew; the only commercial game tried was the user's own")
w("*Super Mario Bros.* dump. The Windows build is checked by CI but has not been played yet.")
w("")
w("| Core | Game(s) |")
w("|---|---|")
for cid, what in TESTED.items():
    w(f"| {cores[cid]['name']} | {what} |")
w("")
(root / "docs/cores.md").write_text("\n".join(out))

# ---- bios.md ----
out = []
w = out.append
w("# BIOS files")
w("")
w("Some consoles need a BIOS (firmware) dump to run. RetroHub does **not** include or")
w("download BIOS files: dump them from hardware you own.")
w("")
w("## Where they go")
w("")
w("```")
w("macOS:    ~/Library/Application Support/RetroHub/bios/")
w("Windows:  %APPDATA%\\RetroHub\\bios\\")
w("```")
w("")
w("(Change the folder in **Settings → General → BIOS folder**.) File names are case-sensitive")
w("and must match exactly. **Settings → BIOS** shows what is present and whether each file's")
w("SHA-1 matches the known-good dump. RetroHub warns on first launch, and before starting a")
w("game whose core needs a missing file.")
w("")
w("Checksums come from the libretro database (`System.dat`). *Required* means the default core")
w("for that console cannot start without it (any one file of a group is enough); optional")
w("files improve compatibility or enable extra features.")
w("")
cur = None
for b in bios:
    if b["sys"] != cur:
        cur = b["sys"]
        s = sys_by_id.get(cur)
        w("")
        w(f"## {s['name'] if s else cur}")
        w("")
        w("| File | Description | Needed | Cores | SHA-1 |")
        w("|---|---|---|---|---|")
    need = "required" if b["required"] else "optional"
    sha = f"`{b['sha1']}`" if b["sha1"] else "—"
    cs = ", ".join(f"`{c}`" for c in b["cores"])
    w(f"| `{b['file']}` | {b['desc']} | {need} | {cs} | {sha} |")
w("")
w("## Notes")
w("")
w("- **PlayStation.** Beetle PSX HW needs the BIOS for the game's region: `scph5501.bin`")
w("  (USA), `scph5500.bin` (Japan) or `scph5502.bin` (Europe). PCSX ReARMed runs without one")
w("  using its HLE BIOS.")
w("- **PS2.** LRPS2 needs any PS2 BIOS dump in `bios/pcsx2/bios/`. Play! runs without one.")
w("- **Neo Geo.** `neogeo.zip` may also sit next to the game.")
w("- To check a file yourself: `shasum -a 1 ~/Library/Application\\ Support/RetroHub/bios/<file>` on")
w("  macOS, or `Get-FileHash -Algorithm SHA1 $env:APPDATA\\RetroHub\\bios\\<file>` in PowerShell.")
w("")
(root / "docs/bios.md").write_text("\n".join(out))
print(len(systems), "systems,", len(cores), "cores,", len(bios), "bios files")
