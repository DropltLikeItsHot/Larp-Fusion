Larp-Fusion 1.1: Hybrid Xbox Series compatibility layer combining Larp-Fusion 1.0.0 (DILIH 1.3.2 + Nerr 5.2 Ultra GI + 69 visually identical FPS optimizations + Ultra RT 2.0 + RenoDRT HDR) with GimzzyLarp V4.8 graphics, shader, water, shadow, and VRAM upgrades.
BUILD.txt says what is in this build. You need your own copy of the game; nothing of it is in here.

New here? Read HOW-TO-PLAY.txt first.

What is new in Larp-Fusion 1.1 (full list in CHANGELOG.md)
- Graphics & Shader Fixes (Gimzzy V4.8 + Nerr 5.2):
  - Cutout tree/foliage texture alpha in RT sunlight (`leaf_alpha.hlsli`) — no more solid rectangular tree shadows.
  - Updated HLSL->DXIL replacement shaders with FG glass/water/glossy flicker fixes (ray-query TMin clamp, local-shadow denoise ballot fix, cascade-shadow UINT scalar fix) and water tile list replacement (`1aa247ed3653b616`).
  - Mirror makeup dark/glossy face fix (`CB_SHADER_MASK` + `BOUNDED_SCALAR_READS`, #3260/#3261).
  - Sun-shadow min/max pyramid point-sampling fix (`ROUNDED_POINT_SAMPLES`, #4426 — removes dark 16x16 sunlit ground tiles).
  - Cube-map min-LOD preservation under sharpness bias, unfiltered plain point samplers, and water culling LDS fault fix.
  - Sky/cloud squares fix when panning (`LARP_VIEW_SLACK`), plus long-session VRAM over-target cleanup (`LARP_KEPT_OVER_DROP`).
- Live F10 & Launcher Picture Controls:
  - Live (no restart) Luma Sharpen, Vibrance, Exposure, and V4.7/V4.8 Speckle Filter in F10 > Display and the launcher.
  - Anisotropic 16x, Black Square Guard (`clamp_hdr`), Water Colour Fix (`water_colour_fix`), Water Dot Fix (`water_dot_fix`), and PostFX toggles (DoF, Vignette, Aim Vignette, Lens Flare).
  - Retains Ultra RT 2.0 (`rt_clarity`, `gi_high_plus`), Ultra GI div-by-zero & 12x16 LDS reflection cache fixes, RenoDRT HDR tone mapping, real game exposure for DLSS RR (`upscaler_auto_exposure = off`), and all 69 visually identical FPS optimizations (`LARP_FPS_OPT=1`).
- Automatic 2048 MiB+ NVIDIA Shader Heap (Zero Admin):
  - Both larp-launcher.exe and series-x.cmd/series-s.cmd automatically sync and launch bin\exoborne.exe, activating NVIDIA's built-in 2048 MiB shader heap profile (`0x80000000`) with zero admin rights (instead of larp.exe's 512 MiB default), plus optional 3072/4095 MiB override (`LARP_SHADER_HEAP_MB`) when admin is available.

Start, with the launcher
1. larp-launcher.exe   asks once for the game's exe (game_scarlett_master.exe in the game's folder).
2. Set resolution (1440p by default), frame rate, upscaler, frame generation, texture detail; Play.
   Upscaler, its quality, sharpening, frame generation, frame rate and texture detail are the same
   settings as the game's F10 menu: a change in either shows in the other. The sidebar has a page each.
   Its settings: %LOCALAPPDATA%\larp-launcher\launcher.ini; its logs: %LOCALAPPDATA%\larp-launcher\logs.

Start, the way CNF's larp does (no launcher)
1. configure.cmd   once: asks for the game's folder (the one with game_scarlett_master.exe), then
                   sets the NVIDIA shader heap (one Windows prompt for administrator rights).
2. series-x.cmd    starts the game; it sees an Xbox Series X.
   series-s.cmd    the same, as an Xbox Series S. Either keeps the intro video with -Intro.
options.ini        the frame-rate cap and the game's budget for streamed textures; read at each launch.
These write logs\play.log.

In the game: F9 shows the performance panel (frame rate and time, memory); F10 the settings menu:
the upscaler (DLSS or FSR) with its mode and sharpening, frame generation and Reflex, kept for the next launch.

What runs write stays in this folder: cache\ (translated shaders, made during the first runs, so the first
loads are slow), data\ (the game's saves and settings), logs\. To report a problem send the log (the
launcher's newest log, or logs\play.log), BUILD.txt, your card and driver version, and what you saw.

To update: unpack the new package into a new folder beside the old one and start its larp-launcher.exe. It
offers to bring over your settings and saves (data\), shaders (cache\) and your own controls.ini from the older
folder: press Yes, or later Folders > Bring over from an older version... Nothing in the old folder is deleted.
With the scripts only: move data\ (and cache\, game-dir.txt) over by hand.

Needs Windows 10/11 x64 and a current graphics driver; DLSS needs an NVIDIA RTX card. Resizable BAR on in
the BIOS is recommended.

Files and licences
- bin\larp.exe, larp-launcher.exe: GPL-3.0-or-later (LICENSE; CREDITS.md names the projects it comes from).
  The source is not in the package: SOURCE-OFFER.txt says how to get it.
  larp.exe contains D3D12 Memory Allocator (AMD, MIT) and NVIDIA Image Scaling (NVIDIA, MIT): licenses\d3d12ma, nis.
- bin\shader-replace\: compiled replacement shaders (when this package has them; BUILD.txt says).
- bin\D3D12\: Microsoft DirectX 12 Agility SDK runtime (licenses\D3D12).
- bin\dlss\: NVIDIA DLSS (licenses\dlss). bin\fsr\: AMD FidelityFX (licenses\fsr).
- bin\msvcp140.dll, vcruntime140*.dll: Microsoft Visual C++ runtime (licenses\vcruntime).
The Microsoft, NVIDIA and AMD files are not covered by the GPL: by using them you accept their own licence
terms, in licenses\ (licenses\SOURCES.txt says where each comes from).
