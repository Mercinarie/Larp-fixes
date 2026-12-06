# larp

A modified version of [VIctory](https://github.com/Marvisak/VIctory), a
compatibility layer that runs an Xbox Series title natively on Windows from
files the user supplies.

**This repository contains no game files, code or assets.** You need your own
copy of the game. It is not affiliated with or endorsed by the game's
developer or publisher.

## Credits

- **[VIctory](https://github.com/Marvisak/VIctory)** by Marvisak and its
  contributors is the base of everything here. Licensed GPL-3.0-or-later; so
  is this fork.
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

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
