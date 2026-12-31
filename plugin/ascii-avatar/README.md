# ASCII avatar

A desktop widget: a live figure made of characters who stands on your desktop and reacts to what Claude Code is doing: she thinks when you
ask something, types while files are edited, reads while files are read, winces when something fails, and speaks up when
Claude needs you. On longer jobs a dome of code opens around her,
dark on a bright background and light on a dark one. While it shows, she checks how bright the screen behind her is; no picture
of it is kept or sent.

Windows only. She is a native program (`native/avatar.exe`), not a web page. Everything stays on your PC, and she uses no tokens.

## Installing

In a Claude Code session, in the Code tab of the desktop app or in the terminal:

    /plugin install ascii-avatar --marketplace Nezara/ASCII-Avatar

## Using her

- `/avatar` shows her, `/avatar off` sends her away, `/avatar demo` plays a busy job, `/avatar say hello` makes her speak.
- She speaks out loud. `/avatar voice off` leaves captions and a soft chirp, `/avatar voice on` brings her voice back.
  Muted, she puts a finger to her lips.
- `/avatar settings` opens a panel with sliders for her size and resolution. She changes as you drag.
- Drag her to move her. Right-click for a dark backing, a calmer mode, voice, chirps, and goodbye.
- With several Claude sessions open, she follows the one you prompted last. She also tells you when another one needs you,
  finishes or fails.

She can also be drawn as text inside a terminal: run `native/avatar.exe term`, and press `q` to leave.
Add `--voice` to hear her there too.

## Her voice

Kitten TTS 2 Nano, with a voice tuned for her, runs on your processor inside `avatar.exe`. Nothing she says leaves the PC.
Speaking uses about half of one processor core and 80 MB more memory; the memory is given back after 90 quiet seconds.

## What the plugin does

`hooks/register.tsx` listens to the session and passes one short line per event to the avatar. It never changes, delays or
refuses anything Claude does.

Copyright 2026 Nezara, under the Apache License 2.0 (`LICENSE-APACHE-2.0.txt`). The parts made by others keep their own licences.

How she was made is in `HOW-SHE-WAS-MADE.txt`. Credits and licences for the model, textures and libraries she is built from are in
`NOTICE.txt`, and for her voice in `voice/LICENSES.txt`. The files named there are built into `avatar.exe`.
