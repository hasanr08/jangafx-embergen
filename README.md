<h1 align="center">Jangafx Embergen - Real-Time Volumetric Fluid Simulation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-e11d48?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Jangafx Embergen - volumetric fluid simulation, GPU voxel rendering, fire and smoke effects, VFX presets</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Jangafx Embergen on Windows, reference page banner" width="100%"></p>

<h2 align="center">Launch the Installer</h2>

<p align="center">
  <a href="https://hasanr08.github.io/jangafx-embergen/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Jangafx Embergen

Jangafx Embergen is a standalone volumetric simulation application from Jangafx for creating fire, smoke, and fluid effects. It runs on the GPU for real-time playback and exports voxel data and image sequences for VFX and game pipelines.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (1909 or later) | Windows 11 64-bit |
| CPU | 4-core Intel or AMD, SSE4.2 | 8-core or higher |
| RAM | 16 GB | 32 GB or more |
| GPU | NVIDIA GTX 1060 6 GB, Vulkan 1.1 | NVIDIA RTX 3060 or higher, 8 GB+ VRAM |
| Storage | 10 GB free for install and cache | SSD with 50 GB free |
| Simulation cache | 2 GB scratch space | 20 GB+ on NVMe for long sims |

## Recipes

### Recipe 1: Create a billowing smoke plume from a preset

Start from a built-in preset and adjust density to get a usable plume fast.

1. Open **File > New Project** and pick the **Smoke Plume** preset from the preset browser.
2. Select the emitter node and set **Shape** to Disc, then raise **Radius** to 1.5.
3. In the **Simulation** panel, set **Buoyancy** to 0.8 and **Dissipation** to 0.02.
4. Press **Space** to start the sim and scrub the timeline to inspect density buildup.

**Gotcha:** Presets carry their own voxel size, so lowering voxel size after loading a preset multiplies VRAM use and can stall the viewport.

### Recipe 2: Export a fire simulation as a VDB sequence

Bake a flame sim and write it out as VDB frames for Houdini or Blender.

1. Select the simulation node and open **Export > Volume Export**.
2. Set **Format** to VDB and choose the frame range under **Frame Range**.
3. Pick a destination folder and enable **Per Frame Files** so each frame gets its own file.
4. Click **Export** and wait for the progress bar to finish before closing the dialog.

**Gotcha:** Grids not marked as active in the simulation are skipped during export, so enable the density and temperature grids explicitly if downstream tools expect them.

### Recipe 3: Cache a simulation to disk for real-time playback

Bake to cache so scrubbing no longer re-simulates every frame.

1. Open the **Cache** panel and set a cache directory on a fast drive.
2. Set **Cache Mode** to Simulation and define the frame range.
3. Click **Bake** and let the sim run through the full range once.
4. Switch **Cache Mode** to Playback and scrub the timeline to verify smooth playback.

**Gotcha:** Changing any emitter or simulation parameter after baking invalidates the cache, so finalize settings before the bake pass.

### Recipe 4: Add an explosion burst with a force field

Layer a radial force onto an emitter to produce a short explosion.

1. Add a **Sphere** emitter and place it at the burst origin.
2. Right-click in the node graph and add a **Radial Force** node, then connect it to the simulation.
3. Set **Strength** to a negative value for outward push and enable **Animated Falloff**.
4. Keyframe strength from high to zero over 10 frames to shape the shockwave.

**Gotcha:** Force strength is in simulation units, so values that look right at one voxel size will be far too strong after a resolution change.

### Recipe 5: Render a preview sequence to PNG

Produce a quick PNG sequence for review without leaving the app.

1. Open **Render > Render Sequence** and set the output folder.
2. Choose **PNG** as the format and enable **Alpha** if you need transparency.
3. Set resolution and frame range, then pick the camera under **View**.
4. Click **Render** and confirm the frames appear in the target folder.

**Gotcha:** The viewport preview does not match the final render exactly, so always check the first rendered frame before committing to a long sequence.

### Recipe 6: Import an OBJ collider into the simulation

Use a mesh as an obstacle so smoke flows around geometry.

1. Open **File > Import** and select the OBJ file.
2. In the import options, choose **Collider** as the import type.
3. Position the collider with the transform gizmo and confirm it intersects the emitter volume.
4. Restart the simulation and verify the smoke deflects around the mesh.

**Gotcha:** Colliders with open or non-manifold surfaces let fluid leak through, so check the mesh is watertight in your modeling tool first.

## FAQ

### Can Embergen run without a dedicated GPU?

No, the simulation is GPU-accelerated and relies on Vulkan, so a discrete GPU with current drivers is required. Integrated graphics are not supported.
​
### What file formats can Embergen export?

Volume exports support VDB and image sequences support PNG, EXR, and JPG. VDB is the usual choice for handing sims to Houdini, Blender, or Unreal.

### Why does my simulation stop partway through a bake?

The most common cause is running out of VRAM or cache disk space. Lower the voxel resolution, shorten the frame range, or point the cache folder at a larger drive.

### Does Embergen support multiple simulations in one project?

Yes, you can add several simulation nodes to a single project and switch between them. Each keeps its own cache, so plan disk space for all of them.

## Notes

Jangafx Embergen is developed and licensed by Jangafx. Windows, NVIDIA, and other product names are trademarks of their respective owners. Feature availability and hardware behavior depend on the installed Embergen version and your GPU driver.

<!-- m:3c3a5dc0c2 -->
