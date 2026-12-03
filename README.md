<h1 align="center">Serum 2 Synth - Wavetable Synthesizer Plugin for Windows 10/11</h1>

<p align="center"><i>Serum 2 Synth is a software synthesizer plugin that builds sounds from wavetables, pairing two oscillators with a modulation matrix and an effects rack. It is made for electronic music producers and sound designers who want to shape their own tones rather than pick from presets alone.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Serum 2 Synth on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rajeshbui.github.io/serum-2-synth/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Serum 2 Synth

Serum 2 Synth is a wavetable synthesizer plugin from Xfer Records, and its defining trait is that the wavetable itself is rendered and redrawn on screen as you play, so the timbre you hear is also the shape you see. Unlike sample-based synths that hide their internals, it puts both oscillators, the modulation routing, and the combined effects chain in one window.

It was built for people working inside a digital audio workstation on Windows, where it loads as a VST plugin alongside a sequencer, drum machine, or mixing setup. It reads and writes its own preset files and wavetable imports, so patches travel between projects and machines, and it sits in the plugin list next to the other instruments in the same session.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz with SSE2 | Quad-core 3 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | Any DirectX 9 capable display | 1920x1080 or higher resolution |
| Storage | 500 MB for plugin and factory content | 2 GB free for user wavetables and presets |
| Host | VST3 or VST2 compatible DAW | 64-bit DAW with sidechain support |

## What It Does

* Generates sound from two independent wavetable oscillators that you can morph, blend, and detune against each other.
* Routes any modulation source to almost any destination through a drag-and-drop matrix, so LFOs and envelopes can target pitch, filter cutoff, or effect depth.
* Draws envelopes and LFO shapes by hand in visual editors instead of typing numeric values.
* Applies a built-in effects rack with distortion, filtering, chorus, delay, and reverb inside the plugin, before the signal reaches your DAW mixer.
* Imports external wavetable files and lets you scrub through them with the position control.
* Saves and recalls full patches as preset files that reopen with every routing and effect setting intact.
* Displays the live waveform and filter response so you can see what each knob is doing to the sound.

## Why It's Useful

A lot of synth plugins give you a fixed set of waveforms and call it a day. Serum 2 Synth lets you build a table of shapes and slide through them while a note plays, which is how a lot of modern bass, lead, and pad sounds get their movement. If you have ever heard a patch that seems to evolve on its own, this is usually the kind of tool behind it.

The modulation matrix removes a lot of clicking. Instead of hunting through menus to connect an LFO to a filter, you drag the source onto the target and it is wired. That shortens the gap between an idea in your head and hearing it, especially when you are sketching sounds late at night and do not want to fight the interface.

Because the effects are inside the plugin, a patch sounds the same wherever you load it. That matters when you move a project to another machine or send a session to a collaborator: the sound does not depend on which external plugins they happen to own. It also keeps CPU work in one place rather than spread across a dozen separate effect inserts.

## Getting Started

1. Run the installer and choose the VST3 folder your DAW scans, then restart the DAW so it picks up the new plugin.
2. Add Serum 2 Synth as an instrument track and confirm the on-screen keyboard responds when you press a key.
3. Open the oscillator section and drag the wavetable position slider while holding a note to hear the timbre change.
4. Right-click a knob such as filter cutoff and choose a modulation source from the menu to create your first routing.
5. Save the result with File > Save Preset, give it a name, and reload it to confirm the patch comes back exactly as you left it.

## Common Tasks

**Build a moving bass patch.** Load a saw wavetable into oscillator A, set the position slider to a slow LFO in the matrix, then lower the filter cutoff and add a touch of distortion in the effects rack. Hold a low note and adjust the LFO rate until the movement sits with your track.

**Layer two oscillators for a wide lead.** Set oscillator B an octave above A, detune it slightly, and blend the two with the mix control. Pan the oscillators apart in the rack for extra width.

**Import a custom wavetable.** Open the oscillator menu, choose Import Wavetable, and pick a WAV file from your samples folder. Serum 2 Synth slices it into frames you can scrub through with the position control.

**Route an envelope to effect depth.** Drag the envelope onto the reverb mix knob in the effects rack, then shorten the envelope so the reverb swells only at the start of each note.

## FAQ

### Can Serum 2 Synth run as a standalone program without a DAW?

It is designed as a plugin and expects a VST3 or VST2 host to load it. Some DAWs offer a standalone wrapper, but the intended path is inside a sequencer.

### Does it load wavetables made by other synthesizers?

It imports standard WAV files and slices them into frames, so tables exported from other tools usually work after import. Very long files may need trimming first.

### How much CPU does a typical patch use?

A single oscillator with light filtering is modest, while heavy modulation and the full effects rack raise usage. Freezing the track in your DAW is the usual fix when a session gets busy.

### Can I share patches with someone on a Mac?

Preset files are portable, but confirm the recipient has the same plugin version installed. Wavetables bundled inside a preset travel with it.

## Notes

Serum is a product of Xfer Records. Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies. All other names belong to their respective owners.