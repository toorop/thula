---
title: Credits
description: The projects that Thula is built on, starting with Handy, and what comes from each.
---

Thula would not be what it is without the work of others. Here is what comes from whom.

## Handy

[Handy](https://github.com/cjpais/Handy) is another dictation application, free and open source, made by CJ Pais and its contributors. If Thula is not for you, try it.

Three things in Thula come from that team:

| What | Where you see it | Licence |
|---|---|---|
| **The catalog of the local models**: their languages and sizes, with the mistakes and the speed that Handy's team measured | [**All the models**](/docs/engines/local/#all-the-models), and [**the best one for your language**](/docs/engines/by-language/) | MIT, © 2025 CJ Pais |
| **[transcribe.cpp](https://github.com/handy-computer/transcribe.cpp)**, the engine that runs these models on your computer | Every dictation with a local model | MIT |
| **The files of the models**, prepared for that engine and [published on Hugging Face](https://huggingface.co/handy-computer) | Every download | The one of each model |

The three models that are suggested first are the choice of Thula, made from these measures.

Thula is a separate project: Handy's team has not reviewed it, and does not answer for it. If something goes wrong in Thula, it is not their fault.

## The models

Each one belongs to those who trained it, such as Cohere, NVIDIA, Mistral or OpenAI, and has its own licence. Thula says when a model is [not for commercial use](/docs/engines/local/#all-the-models).

## The rest

| Project | What it does in Thula | Licence |
|---|---|---|
| [Iced](https://github.com/iced-rs/iced) | Draws the window | MIT |
| [Archivo](https://github.com/Omnibus-Type/Archivo), by Omnibus-Type | The letters of the window and of this site | SIL OFL 1.1 |
| [minisign-verify](https://github.com/jedisct1/rust-minisign-verify) | Checks that a [new version](/docs/updates/) comes from us | MIT |
| [opus-pure](https://github.com/stephenberry/opus-pure) | Compresses the sound that goes online, in the [Opus](https://opus-codec.org) format | BSD 3-Clause |
| [cpal](https://github.com/RustAudio/cpal) | Records the microphone, on Windows and macOS | Apache 2.0 |
| [tauri-winrt-notification](https://github.com/tauri-apps/winrt-notification), by Tauri | Shows the notifications, on Windows | MIT or Apache 2.0 |
| [uds_windows](https://github.com/haraldh/rust_uds_windows) | Lets the window talk to the rest of Thula, on Windows | MIT |
| [tray-icon](https://github.com/tauri-apps/tray-icon), by Tauri | Shows the icon near the clock, on Windows and macOS | MIT or Apache 2.0 |
| [objc2](https://github.com/madsmtm/objc2), by Mads Marquart | Lets Thula talk to macOS | MIT, and others |
| [ggml](https://github.com/ggml-org/ggml) | The calculations under transcribe.cpp | MIT |

Thula is written in [Rust](https://www.rust-lang.org), and uses many smaller libraries too.
