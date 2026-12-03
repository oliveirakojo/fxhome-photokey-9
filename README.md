<h1 align="center">Fxhome Photokey 9 - Chroma Key and Compositing Software on Windows 10/11</h1>

<p align="center"><i>Fxhome Photokey 9 is a green-screen keying and compositing application for Windows. It is built for videographers, editors, and livestream producers who need clean subject extraction without leaving their editing workflow.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-2b8a3e?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Fxhome Photokey 9 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://oliveirakojo.github.io/fxhome-photokey-9/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Fxhome Photokey 9

Fxhome Photokey 9 is a dedicated chroma key and compositing tool from FXhome, now part of Artlist. Unlike general-purpose video editors that bury keying inside a plugin stack, it puts the key extraction, spill suppression, and layered compositing on the same canvas so you can see exactly what the key is doing while you tune it.

The program was built for footage shot in front of a green or blue screen, and it handles the usual formats captured by consumer and prosumer cameras: MP4, MOV, and image sequences, treated as both sources and layered elements. On a Windows machine it sits beside your NLE rather than replacing it, so you can key a shot here, export it, and drop the result into Premiere, Resolve, or whatever else is in your pipeline.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core Intel or AMD | Six-core or better, recent generation |
| RAM | 8 GB | 16 GB or more |
| GPU | Dedicated GPU with 2 GB VRAM | Discrete GPU with 4 GB VRAM |
| Storage | 2 GB free space | SSD with room for footage and exports |
| Source footage | 720p green-screen clip | 1080p or 4K clip with even lighting |

## What It Does

* Extracts a key from green or blue screen footage and generates a transparent subject layer in real time.
* Suppresses green or blue spill on the subject's edges, hair, and reflective surfaces.
* Composites multiple layers, including keyed subjects, backplates, and graphics, onto a single canvas.
* Applies preset keying effects so a usable result appears without manual tuning.
* Saves custom key settings and reuses them across shots from the same session.
* Exports the composited result as video or as an image sequence ready for editing.
* Previews output at low resolution while you edit, then renders the final pass at full quality.

## Why It's Useful

Anyone who has tried to pull a clean key inside a full video editor knows the cleanup that follows: green fringing on hair, a halo around shoulders, and edges that shimmer when the subject moves. Photokey 9 isolates that work into a single tool, so the tuning happens once against a preview that shows exactly what the export will look like.

The spill suppression matters more than it sounds. If you shoot a subject in front of a green screen and move them onto a warm background, unmixed green at the edges will show up as an obvious outline. This program handles that correction as part of the key rather than as a separate fix, which saves a round trip through another application.

It also helps when the source footage is not ideal. Amateur green screens are unevenly lit, wrinkled, or too close to the subject, and a generic keying plugin will struggle. Photokey's layered workflow and preset effects let you build a usable key from that footage without reshooting.

## Getting Started

1. Download and run the installer, then launch Photokey 9 from the Start menu.
2. Open File > New Project and set the project resolution to match your source footage.
3. Import your green-screen clip via File > Import Media and drag it onto the timeline.
4. Apply a chroma key preset from the Effects panel to the clip and inspect the result in the preview window.
5. Adjust the key color picker and spill suppression sliders until the subject edge looks clean.
6. Export the result from File > Export, choosing video or an image sequence for your editor.

## Common Tasks

**Key a subject with uneven lighting.** Import the clip and apply a key preset, then open the keyer controls and drag the tolerance slider until the background disappears while the subject stays solid. Use the spill slider to remove the green cast on the shoulders.

**Composite a keyed subject over a new background.** Drag your background image or video onto a lower timeline layer, place the keyed clip above it, and check the alignment in the preview. Adjust position and scale in the transform controls.

**Export a clip for use in Premiere Pro.** Open File > Export and choose an image sequence with alpha, or a codec that preserves transparency. Set the output folder to your project's media directory and press Export.

**Save a key preset for a multi-shot session.** Tune the key on the first clip, then click the save preset button in the keyer panel. Apply the saved preset to later clips from the same setup to skip the tuning step.

## FAQ

### Does Photokey 9 work on footage from a phone camera?

Yes, as long as the clip is a standard format like MP4 or MOV and the subject was shot against a reasonably even green or blue screen. Footage from a phone benefits most from the spill suppression controls, since phone sensors tend to pick up more green at the edges.

### Can I composite more than one keyed subject in the same project?

The timeline supports multiple layers, so you can stack two or more keyed subjects over the same background. Each layer keeps its own key settings, which is useful when the subjects were lit differently.

### What export formats keep transparency?

Image sequences with an alpha channel, such as PNG or TIFF sequences, preserve transparency for use in another editor. Video codecs vary, so check the export dialog for the alpha option before rendering.

### Does Photokey 9 replace my video editor?

No. It handles the keying and compositing step, then exports the result back to your editor. Think of it as a specialist tool that plugs into an existing workflow rather than a full editing suite.

## Notes

Fxhome Photokey is a product of FXhome, now part of Artlist. Windows is a trademark of Microsoft Corporation. Feature availability and export options may vary between versions, so check the release notes for the build you install.