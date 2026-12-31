# ASCII Avatar

A desktop widget: a woman drawn in blue characters who keeps Claude Code company. She can also run in a terminal. Written in Rust, for Windows.

<p align="center">
  <img src="pictures/portrait.png" width="32%" alt="Her portrait, drawn in small blue characters">
  <img src="pictures/working-1.png" width="32%" alt="At full length, reaching for a glowing marker labelled tests.js">
  <img src="pictures/working-2.png" width="32%" alt="At full length, with a glowing marker labelled test log beside her">
</p>

## Installing

Windows 10 or 11, 64-bit, with a graphics driver that has OpenGL 3.3.

**With Claude**, so she reacts to what it does. She works in Claude Code: the Code tab of the Claude desktop app, or the terminal
(version 2.1.287 or later). She does not run in the Chat or Cowork tabs. In a Claude Code session, type:

    /plugin install ascii-avatar --marketplace Nezara/ASCII-Avatar

In the desktop app you can also use the menus: in the Code tab, **+** beside the message box, then **Plugins**, and add
`Nezara/ASCII-Avatar` as a marketplace. If she does not appear, start a new session or type `/reload-plugins`. Then `/avatar` shows her.

**On her own**, without Claude: download `ascii-avatar-windows.zip` from the
[latest release](https://github.com/Nezara/ASCII-Avatar/releases/latest), unzip it and open `avatar.exe`. Right-click her to
change her settings or send her away. She is not signed, so Windows may warn you the first time: choose **More info**, then **Run anyway**.

## What is here

| Folder | What it is |
|---|---|
| `avatar` | The program: Rust source, shaders, her model and her voice |
| `plugin/ascii-avatar` | The Claude Code plugin that tells the widget what Claude is doing, with the built program in `native` |

## Building

Needs Rust for Windows. In `avatar`:

    cargo build --release

Then copy `target/release/avatar.exe` to `plugin/ascii-avatar/native`.

## How she was made

She is an original character. Step by step: [HOW-SHE-WAS-MADE.txt](avatar/HOW-SHE-WAS-MADE.txt). The tools that measured her walk from a video
are in `avatar/fit`.

## Licence

Copyright 2026 Nezara. ASCII Avatar is under the [Apache License 2.0](LICENSE): you may use, change, share and sell it, as long as you
keep the licence and the credits. The parts made by others keep their own licences, listed below.

## Credits

She is built from the work below. What was changed in it is listed in [NOTICE.txt](avatar/NOTICE.txt) and [voice/LICENSES.txt](avatar/voice/LICENSES.txt).

### Her body

| What is used | Where it is in her | Made by | Licence |
|---|---|---|---|
| [GNM Head](https://github.com/google/GNM) | The base of her head and her 18 facial expressions | Google | Apache License 2.0 |
| Tongue shapes inside GNM Head | Her tongue | Salvador Medina | MIT License |
| [GNM Body](https://github.com/google/GNM) | The base of her body | Google | Apache License 2.0 |
| [MakeHuman base mesh](https://github.com/makehumancommunity/makehuman) | Her hands and feet | MakeHuman team | CC0 1.0 |
| [ICT-FaceKit](https://github.com/ICT-VGL/ICT-FaceKit) | The curl and fan of her eyelashes | USC Institute for Creative Technologies | MIT License |

### Her voice

| What is used | What it does | Made by | Licence |
|---|---|---|---|
| [Kitten TTS 2 Nano](https://huggingface.co/KittenML/kitten-tts-2-nano) (English, int4) | The voice model that speaks | KittenML | Apache License 2.0 |
| [misaki](https://github.com/hexgrad/misaki) 0.9.4 dictionaries | How words are pronounced | hexgrad, repacked by mesmer.tools | Apache License 2.0 |
| [mesm-tts](https://huggingface.co/mesmertech/mesm-tts) dictionary code and word guesser | Pronounces words the dictionaries lack; ported to Rust | mesmer.tools | Apache License 2.0 |

### Libraries in the program

| What is used | What it does | Made by | Licence |
|---|---|---|---|
| [serde_json](https://github.com/serde-rs/json), [serde_core](https://github.com/serde-rs/serde), [itoa](https://github.com/dtolnay/itoa) | Read her model files | David Tolnay, Erick Tryzelaar and others | MIT or Apache License 2.0 |
| [zmij](https://github.com/dtolnay/zmij) | Used by serde_json for numbers | David Tolnay | MIT License |
| [memchr](https://github.com/BurntSushi/memchr) | Used by serde_json for searching text | Andrew Gallant, bluss | MIT License or Unlicense |
| [base64](https://github.com/marshallpierce/rust-base64) | Unpacks her model files | Alice Maz, Marshall Pierce and others | MIT or Apache License 2.0 |
| [zune-jpeg, zune-core](https://github.com/etemesi254/zune-image) | Read her skin picture | Caleb Etemesi | MIT, Apache License 2.0 or Zlib |
| [windows-sys, windows-targets](https://github.com/microsoft/windows-rs) | Talk to Windows | Microsoft | MIT or Apache License 2.0 |
| [Rust standard library](https://github.com/rust-lang/rust) | The language she is written in | The Rust Project Developers | MIT or Apache License 2.0 |

### Tools used to make her, not included here

| What was used | What it was used for | Made by | Licence |
|---|---|---|---|
| [GNM landmark network](https://github.com/google/GNM) | Finding points on her face and figure in the reference videos | Google | Apache License 2.0 |
| [Photohuman](https://github.com/super3/photohuman) | The packaged version of that network | super3 | MIT License |
| [MediaPipe Pose Landmarker](https://ai.google.dev/edge/mediapipe/solutions/vision/pose_landmarker) | Finding her joints in the walking video | Google | Apache License 2.0 |

The idea for the terminal view came from [Screensavers for Claude Code](https://github.com/Druthulu/claude-code-screensavers) by Druthulu
(MIT with the Commons Clause). None of its code or drawings are used.

### Licence texts

- [Apache License 2.0](avatar/LICENSE-APACHE-2.0.txt)
- MIT License, with each copyright notice: at the end of [NOTICE.txt](avatar/NOTICE.txt)
- Her voice, including the notice that comes with mesm-tts: [voice/LICENSES.txt](avatar/voice/LICENSES.txt)
