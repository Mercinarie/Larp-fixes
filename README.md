# larp

A modified version of [VIctory](https://github.com/Marvisak/VIctory), a
compatibility layer that runs an Xbox Series title natively on Windows from
files the user supplies.

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher.

## What this repository adds

The original larp 0.1.0 source by CNF, with three fixes from the community.
Each is **off** unless its environment variable is set to `1`; with all three
unset the original code paths run.

| Fix | Switch | What it does |
|---|---|---|
| View memory leak | `LARP_VIEW_PADDING_CLEANUP` | A view of placed memory that is created again is reused, not kept as a new one for the whole run. |
| Clean-up sweep hitch | `LARP_SWEEP_NO_SETTLE` | The sweep of idle views and host copies, every 5 seconds, runs without stopping the card's queues. |
| Keep every pipeline | `LARP_KEEP_ALL` | Every graphics pipeline that gets made is kept, so no draw has to make one again in play. Costs memory and a longer start. |

One more change: output sizes below 3840x2160 can start.

Where the fixes come from and who wrote them:
[NOTES-community-fixes.md](NOTES-community-fixes.md).

## Credits

- **larp** is by **CNF**. This repository is CNF's larp 0.1.0 source with the
  changes above.
- The three fixes are by **geanpn**
  ([cnf-larp-amd](https://git.gtahub.st/geanpn/cnf-larp-amd)), ported here
  behind switches.
- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its
  contributors is the base larp is built on. Licensed GPL-3.0-or-later; so
  is this repository.
- **[XCL](https://github.com/ivall/xcl)** by ivall and its contributors
  (GPL-2.0-only) was used as a reference for how the same title behaves under
  another layer. Fixes inspired by it were written anew in VIctory's code.

## Building

Requirements: Windows 10/11 x64, Rust (pinned in `rust-toolchain.toml`), a
C++17 compiler, and `dxc` (the one `DXC` names, else the newest of the Windows
Kits, else `dxc` on the path).

```powershell
cargo build --release -p larp
target\release\larp.exe run <game dir>\<the title's exe> --execute
```

## NVIDIA setup (required)

### Resizable BAR

Resizable BAR is required. Turn on Above 4G Decoding and Resizable BAR in the
PC's firmware, and check that NVIDIA Control Panel > System Information shows
"Resizable BAR: Yes". With it on, larp puts some of its buffers in card memory
the CPU writes directly (GPU upload heaps, `crates/larp-gpu/src/host.rs`).
Every run and every figure of this build was made with it on; it has not been
run without it.

### Driver profile (NVIDIA Profile Inspector)

This build does not write driver settings itself (later larp sources do), so
they are set once by hand with
[NVIDIA Profile Inspector](https://github.com/Orbmu2k/nvidiaProfileInspector)
(tried with 3.0.2.1; no administrator rights were needed). Make a profile, or
use the one that already lists the exe, add `larp.exe` to it, and set:

| Setting (id) | Profile Inspector's name | Value |
|---|---|---|
| `0x001ABC0F` | listed by its id (the driver's shader heap) | `0xC0000000` |
| `0x000F00BA` | rBAR - Enable | `0x00000001` |
| `0x000F00BB` | rBAR - Options | `0x00000001` |
| `0x000F00FF` | rBAR - Size Limit | `0x0000000040000000` (1 GB, qword) |

- `0x001ABC0F` gives the driver a larger heap for shaders; larp's own source
  says the title is reported to crash on NVIDIA's driver without it.
  `0xC0000000` is the value this build was run with. Guides for larp use
  `0x80000000`, and later larp sources add bit `0x40000000` themselves.
- The three rBAR settings switch on the driver's own use of Resizable BAR for
  the program. They do nothing unless Resizable BAR is on for the whole PC
  (above).
- The driver matches a profile to a program by the exe's file name: a renamed
  exe loses the profile, and an exe can be in one profile only. If `larp.exe`
  is already in another profile, add the settings there.
- The settings apply at the program's next start. To check them, run
  `nvidiaProfileInspector.exe -exportCustomized` (it writes
  `CustomProfiles_<time>.nip` beside the tool) and look for the four values.
  To undo, delete the profile or the settings in Profile Inspector.

## Controls

Two keys belong to larp and are not passed to the title.

### F9: performance panel

Shows or hides a panel in the top left corner: the title's frame rate and
frame time over the last second with a graph of the last frames, the same
pair for the slowest hundredth and thousandth of the last minute's frames
and for its longest frame, how busy the card is, the process's and the
card's memory, and the pipelines made and being made.

`LARP_PERF_OVERLAY=1` shows it from the start. While it shows it is made anew
four times a second, so hide it for a run whose frame times you measure.

### F10: graphics options

Opens or hides the settings menu over the game: the title's graphics
settings, which the console build has no menu for, and larp's own options,
on two pages, Picture and Untested (settings the title reads whose effect on
this host is not known). While the menu is open the title gets no pad or
keyboard input.

| Action | Keyboard | Pad |
|---|---|---|
| Move | Up / Down | D-pad or left stick |
| Other page | Left / Right, Tab, Page Up / Page Down | Left / Right, shoulder buttons |
| Change the selected option | Enter | A |
| Choose a value (while changing) | Left / Right, then Enter | Left / Right, then A |
| Cancel a change, or close | Esc | B |
| Hide the menu | F10 | |

Each change is written at once to larp's `settings.ini` for the title, which
is kept beside its saves. The menu says for each option when a change takes
effect: at once, or at the next start. An environment variable that sets the
same thing wins over the file and the menu.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
