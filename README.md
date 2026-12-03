<h1 align="center">Cinematic Studio Piano - Sampled Acoustic Piano Instrument on Windows 10/11</h1>

<p align="center"><i>Cinematic Studio Piano is a sampled acoustic piano instrument built for soundtrack work, film scoring and atmospheric music production. It pairs a deeply recorded grand piano with room ambience, sympathetic resonance and velocity shaping controls, so composers can move from an intimate close sound to a wide orchestral space without leaving the plugin.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-3fb950?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Cinematic Studio Piano on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://mahmoudd1989.github.io/cinematic-studio-piano/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Cinematic Studio Piano

Cinematic Studio Piano is a sample-based virtual instrument: a recorded grand piano packaged as a playable plugin for Windows 10 and 11 hosts. Unlike a general-purpose piano library that focuses on classical fidelity, it ships with cinematic tonal presets and a soundstage designed for scoring, so the same instrument can sit softly under dialogue or carry a full theme. The control set is deliberately narrow, centred on ambience, resonance and velocity response rather than a long list of microphones and articulations.

It was built for composers and producers who write to picture and need a piano that blends with strings, synths and percussion. On Windows it runs inside a VST3 or standalone host and reads MIDI input from a keyboard or a DAW timeline, so it slots in beside your existing sample libraries and notation tools. Presets are stored as ordinary project files, which means a cue can be reopened later with the exact same tone and room settings intact.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit), version 1809 or later | Windows 11 (64-bit), current release |
| CPU | Quad-core 2.5 GHz | Six-core 3.5 GHz or faster |
| RAM | 8 GB | 16 GB or more |
| GPU or network | Display with 1280x720 resolution; internet for download and activation | 1920x1080 display; stable broadband connection |
| Storage | 6 GB free for samples and application | 12 GB free on an SSD |
| Host | VST3-compatible DAW or the standalone player | 64-bit DAW with MIDI keyboard attached |

## What It Does

* Plays a multisampled acoustic grand piano in response to MIDI note input from a keyboard or DAW track.
* Applies cinematic tonal presets that reshape the piano's character for intimate, warm or wide-score contexts.
* Adjusts room ambience so the perceived distance and space around the instrument can be dialled from dry to hall-like.
* Simulates sympathetic resonance so undamped strings ring in response to notes played nearby.
* Shapes the velocity curve that maps how hard you play to how loud and bright the note sounds.
* Saves and recalls the full instrument state, including preset, ambience and velocity settings, with each project.
* Runs as a standalone player outside a DAW for quick practice or auditioning of presets.

## Why It's Useful

If you write music for film or games, the piano is often the first instrument an editor or director hears. A library piano recorded for close classical work tends to sound thin once strings are layered over it, and a heavily processed pop piano can fight the orchestra. Cinematic Studio Piano gives you a middle path: a real grand with enough room and resonance control to sit inside a cue without extra reverb plugins.

The velocity curve is the part people notice first. Many sampled pianos feel stiff under a weighted keyboard, and you end up fighting the instrument instead of playing it. Being able to remap the curve means a soft passage stays soft without the notes dropping out, and a loud passage opens up without clipping the top layer.

Having ambience and resonance in the same window also saves time. Instead of stacking a close piano, a room convolution and a separate resonance plugin, you make three moves and move on. That keeps a scoring session light on CPU and keeps the cue easy to hand off to another composer or mixer.

## Getting Started

1. Download the installer from the release page and run it, choosing your VST3 folder when prompted.
2. Launch the standalone player first, or open your DAW and rescan plugins so Cinematic Studio Piano appears in the instrument list.
3. Click the preset browser and load the default cinematic preset to confirm samples are found and audio plays.
4. Open the Velocity panel and drag the curve handle until soft notes respond the way your keyboard feels.
5. Set the Ambience slider to roughly a third of its range, then play a short chord to hear the room come in.
6. Save the state as your own preset so every new project starts from that sound.

## Common Tasks

**Score a quiet scene under dialogue.** Load the intimate preset, lower the Ambience slider toward dry, and play with a gentle velocity curve. The piano stays close and does not mask speech.

**Build a wide orchestral cue.** Choose the wide-score preset, push Ambience up, and raise sympathetic resonance so sustained notes bloom. Layer strings over the top and the piano sits behind them rather than on top.

**Match a keyboard that feels too heavy or too light.** Open the Velocity panel and reshape the curve until mid-strength playing produces a natural mezzo-forte. Save it as a preset so the feel follows you between projects.

**Audition presets without a DAW.** Launch the standalone player, connect your MIDI keyboard, and step through the preset list. When a sound works, note the preset name and load it in your DAW session.

## FAQ

### Can I use Cinematic Studio Piano in more than one DAW on the same machine?
Yes. The plugin installs once to the shared VST3 folder, and any 64-bit host on that Windows machine can load it.

### Does the instrument require an internet connection every time I open it?
No. The connection is needed for download and initial activation only; after that the library runs offline.

### Can I layer two instances with different presets in one project?
Yes. Load a second instance on another track, pick a different preset, and set the ambience independently on each.

### Will my velocity and ambience settings carry over when I reopen a project?
Yes. The full instrument state is saved inside the project, so the cue reopens with the same curve, room and preset.

## Notes

Cinematic Studio Piano is a commercial sampled instrument; product names and trademarks belong to their respective owners. Sample content and preset design remain the property of the publisher, and this page describes the Windows build only.