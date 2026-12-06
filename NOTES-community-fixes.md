# Community fixes

Three changes on branch `fix/community-leak-hitch`, on top of the original build (`c22f002`). Each one has its own
environment switch, and each switch is **off** unless it is set to `1`, `on`, `true` or `yes`. With all three
unset, the layer takes the original's code paths. At the start of a run, `larp run` logs one line per switch
saying whether it is on (`community fix: ... is ON|off`).

| Switch | Commit | What it does |
| --- | --- | --- |
| `LARP_VIEW_PADDING_CLEANUP` | 9ecae0e | Zeroes the unused words of each view of placed memory before the view is recorded (`descriptor::without_padding`, called from `create_placed_srv`, `create_placed_uav` and `mips::view_of`). The same view created again is then reused, not kept as a new one for the whole run. |
| `LARP_SWEEP_NO_SETTLE` | 37b9f64 | With the present sent ahead, the sweep of idle views and host copies runs with flights in the air (staged views get 12 idle frames more) instead of settling every flight for it every 5 s (`host.rs` submission path, `descriptor::stage::sweep_with`). |
| `LARP_KEEP_ALL` | 76232ba | Every graphics pipeline that gets made is kept, as if a draw had asked for it (`pipeline::make`, `Pending::make`). None is released after its blob is written, so no draw has to make one again on the title's thread. Costs the memory of every pipeline made. |

## Source and credit

- Source: the public repository **geanpn/cnf-larp-amd** (`https://git.gtahub.st/geanpn/cnf-larp-amd`), branch
  `main`, commit `e381d34` (2026-12-06), directory `source/linux`, compared with its `source/original`. Its build
  notes name these three changes "placed-view padding cleanup", "sweep without settle" and `LARP_KEEP_ALL`
  ("keep_pipelines").
- Authors, as that repository credits them: its maintainer (**geanpn**), who made the memory-leak fix, the
  hitch fix and the keep-pipelines option. It credits **Darner**'s build with the lead on views that are never
  freed, and **Proudnoob4** with the measurements in larp issue #330.
- larp itself is by **gamingwithhomie** (`https://github.com/gamingwithhomie/larp`).
- License: the fork's code is GPL-3.0-or-later, as this repository's is. The ported code was adapted rather
  than copied whole: the switches are off by default here (the fork had the first two on), the fork's F6 toggle
  and its views log line were left out, and so was everything else in the fork (the AMD merge, ultrawide, the
  stall thread sampler, launchers, options.ini handling, language and input changes).
