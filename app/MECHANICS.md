# SounDyh Soundboard & Live Performance Sampler Mechanics

## Overview
SounDyh is an ultra-low-latency, zero-garbage-collection live-performance QWERTY soundboard and sampler written in native Rust. Designed for keyboardists, sound designers, streamers, and live stage performers, it turns full computer keyboards (70+ keys across standard US/ANSI layout) into high-polyphony, sample-accurate instrument triggers.

---

## 1. Audio Engine & Signal Flow

```
[Key Trigger / Virtual UI Press]
                │
                ▼
      [Lock-Free Event Queue] (crossbeam-channel)
                │
                ▼
        [Audio Thread Mixer]
        ├── Voice Allocation (Up to 128 active concurrent voices)
        ├── RAM Sample Buffer Interpolation (Hermite / Linear pitch scaling)
        ├── Volume & Gain Scaling (Per-key dB gain & Master volume)
        ├── Constant-Power Stereo Panning (sin/cos or square-root law)
        ├── Envelope & Fade Processing (Attack, Release, Fade-out)
        └── Voice State Management (Active, Releasing, Finished)
                │
                ▼
       [Master Summation Bus]
                │
                ▼
     [Soft-Knee Peak Limiter & Saturation] (Rational tanh-approx soft clip)
                │
                ▼
      [Atomic Real-Time VU Meter Metrics] ────► [UI Display (60 FPS)]
                │
                ▼
  [Hardware Output Stream] (CPAL WASAPI / ASIO / CoreAudio / ALSA)
```

---

## 2. Key Playback Trigger Modes

Each of the 70+ keyboard keys can be assigned its own sample and configured in one of four distinct playback modes:

1. **Restart Mode**:
   - Pressing the key instantly cuts/re-triggers any currently playing instance of that key's sound from sample position 0.
   - Ideal for stutter effects, drum rolls, and rhythmic cueing.

2. **Overlap Mode (Polyphonic)**:
   - Every keypress spawns a new independent voice layer without cutting off the previous one.
   - Ideal for cymbals, ambient pads, melodic polyphonic chords, and soundscape layering.

3. **Toggle / Stop Mode**:
   - The first keypress starts playback; pressing the same key again immediately triggers a smooth fade-out and stops playback.
   - Ideal for background loops, backing tracks, narration stems, and sound effects that need manual cutoff.

4. **Loop Mode**:
   - The sound plays continuously in a loop from start to end until toggled off or stopped by global panic (`Esc`).
   - Ideal for drone foundations, rhythmic beats, and continuous room tone atmospheres.

---

## 3. Per-Key Customization & Parameters

Each key can be tailored with high-precision parameters:
- **Audio File Binding**: Full path to any standard audio format (`.wav`, `.mp3`, `.flac`, `.ogg`).
- **RAM Cache**: Instantly decoded on load into pre-interleaved 32-bit floating point PCM stereo memory for 0 ms disk read jitter.
- **Volume**: Linear scale (0.0 to 2.0, default 1.0; equivalent to -inf dB to +6 dB).
- **Stereo Panning**: -1.0 (Hard Left) to +1.0 (Hard Right) using equal-power panning.
- **Pitch & Speed**: 0.25x to 4.0x playback rate with sample-rate interpolation.
- **Fade In / Attack**: 0 ms to 2000 ms smoothing curve to eliminate clicks.
- **Fade Out / Release**: 0 ms to 5000 ms smooth release tail on stop.
- **UI Highlight Color**: Custom RGBA hex color for instant visual categorization on the keyboard visualizer (e.g., Drums = Red, Bass = Purple, FX = Cyan, Vocals = Yellow).

---

## 4. Master Controls & Global Safeguards

- **Master Volume**: Global fader with linear & decibel readout.
- **Master Soft-Knee Limiter**: Prevents harsh digital overs and clipping when 30+ keys are triggered simultaneously.
- **Global Panic Stop (`Esc`)**: Instantly sends kill commands to all active voices with a micro-fade to avoid speaker pops.
- **Mute All (`M`)**: Toggles master output attenuation.
- **Real-Time Stereo VU Meter**: Displays RMS and Peak decibel levels (-60 dB to 0 dBFS+).

---

## 5. Keymap Serialization & Profiles

All key mappings, audio file references, and per-key parameters are saved into portable JSON keymap profiles (`.json`). Profiles can be shared, backed up, and switched instantaneously during live performances.
