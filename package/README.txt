Larp-Fusion 1.2 (Pre-release): Graphics & Water Update — Shoreline Fringe & Waterline Dot Fixes, Live Pre-HUD Cinematic Grading & Micro-Clarity, 16x AF, Live Draw Distance & Mip Bias, DLSS Presets, Heat Haze & Dark Edges Toggles, Automatic 2048 MiB+ Shader Heap, and all 69 FPS Optimizations.
BUILD.txt says what is in this build. You need your own copy of the game; nothing of it is in here.

New here? Read HOW-TO-PLAY.txt first.

What is new in Larp-Fusion 1.2 (full list in CHANGELOG.md)
- Water Graphics Fixes:
  - Shoreline blue-fringe separation (poolheap.rs, vodka PR #443): keeps partially overlapping RGBA32F shoreline UAV and R11G11B10_FLOAT RT+UAV disjoint in the alias heap.
  - Water dot fix ON by default (LARP_ALIAS_OWN=26) to keep the R11G11B10 water scene copy in private VRAM.
  - Console level-4 ocean colour protection on water_quality & volumetrics_quality.
  - DLSS Ray Reconstruction reset/fallback/exposure fixes ON by default (LARP_RR_FIXES=all) + oct24 normal NaN guard.
- Live Pre-HUD Cinematic Grading & Micro-Clarity (F10 > Display & Launcher, 0 GPU cost when off):
  - Visual presets: off, natural, crisp_cinema, golden_sunset, photoreal.
  - Individual live sliders: Micro-Clarity, Filmic Contrast, Colour Warmth, Luma Sharpen, Vibrance, Exposure.
- Engine Sharpness & Atmosphere Upgrades:
  - 16x Anisotropic Filtering ON by default (anisotropy_16x), Live Texture Mip Bias (manual_mip_bias), Live Draw Distance Scale (draw_scale: 75%-200%), DLSS Model & RR Presets, Remove Heat Haze, and Remove Dark Edges.
- Retains everything from Larp-Fusion 1.1 & 1.0.0:
  - Automatic bin\exoborne.exe 2048 MiB+ NVIDIA shader heap (zero admin), Gimzzy V4.8 compiled HLSL replacements (leaf cutout alpha in RT sun shadows, FG glass/water flicker fixes), all 69 visually identical FPS optimizations (LARP_FPS_OPT=1), Nerr 5.2 Ultra GI fixes, Ultra RT 2.0, RenoDRT HDR, and real game exposure for DLSS RR.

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
