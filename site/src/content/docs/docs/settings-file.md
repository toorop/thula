---
title: The settings file
description: Every line of config.toml, for those who prefer a file, for scripts and for AI agents.
---

**You never need this file**: everything you may want to set is in the window. It is there for scripts, for AI agents, and for those who like files.

On Linux: `~/.config/thula/config.toml`. [The other systems](/docs/files/).

- Every line is optional.
- It is read again at each dictation: there is nothing to restart. Only the [dictation keys](/docs/dictation-keys/#in-the-settings-file) wait a little longer.
- When the window changes something, your comments stay.

## A mistake in the file

A typo does not stop you. Thula tells you once, with the number of the line, and goes on with the **last good version**: the file as it was the last time that it could be read. An unknown name counts as a mistake, so that a typo does not go unnoticed.

Click the notification, or open Thula. Until the file is corrected, **Home** and **Settings** show two buttons:

- **Open the file** lets you correct it. The window comes back by itself once it is.
- **Use the last good version** goes back to it. The file with the mistake is kept next to it, as `config.mistake-1.toml`.

If there is no good version yet, because the file was wrong from the start, dictations fail until it is corrected, and **what you said is kept**. Thula does not guess: with the wrong engine, your voice could be sent where you do not want it.

## Example

```toml
engine = "service"
service = "Groq"
language = "fr"

[[services]]
name = "Groq"
url = "https://api.groq.com/openai/v1"
model = "whisper-large-v3-turbo"
key = true

[[profiles]]
name = "Fast"
engine = "service"
service = "Groq"
model = "whisper-large-v3-turbo"
language = "fr"

[[profiles]]
name = "Private"
engine = "local"
model = "~/.local/share/thula/models/cohere-transcribe-2.0-Q8_0.gguf"
```

## General

| Name | Values | Without it |
|---|---|---|
| `engine` | `"gemini"`, `"openrouter"`, `"service"`, `"local"` | `"gemini"` |
| `service` | The name of the service to use, with `engine = "service"` | |
| `language` | A code such as `"fr"`, or `"auto"` | `"auto"` |
| `style` | `"clean"`, `"verbatim"` | `"clean"` |
| `final_space` | Adds a space after the end of a sentence | `true` |
| `max_minutes` | How long a dictation can last | `10` |
| `dictation_keys` | The [keys to hold](/docs/dictation-keys/), as `["Ctrl + Windows", "F8"]`. Not used with Omarchy nor GNOME, which have the keys | `["Ctrl + Windows"]`, or `["Right Cmd"]` on a Mac |
| `history` | Remembers the last texts, in memory | `true` |
| `autostart` | Starts with the computer | `true` |
| `zoom` | The size of the window, in percent, from 60 to 150. Changed in the file, it is seen the next time that the window opens | `100` |
| `logs` | `"off"`, `"normal"`, `"detailed"` | `"normal"` |

## `[local]`

| Name | What it is | Without it |
|---|---|---|
| `model` | The GGUF file to use | Cohere Transcribe 2, in the models folder |
| `url` | Where models are downloaded from: Hugging Face, or a copy of it | `"https://huggingface.co"` |

## `[[silent_outputs]]`

One for each output to [turn off while you talk](/docs/dictating/#your-speakers). Without any, none is.

| Name | What it is |
|---|---|
| `id` | What the system calls it. With Linux, the `node.name` of PipeWire |
| `name` | What the window shows |

## `[updates]`

| Name | What it is | Without it |
|---|---|---|
| `check` | Looks for a [new version](/docs/updates/), once a day | `true` |
| `url` | Where the versions are: the releases of GitHub, or a copy of them | `"https://github.com/toorop/thula/releases"` |

A copy cannot change them: Thula refuses what it has not signed.

## `[microphone]`

Only there if you have chosen one in the window. Without it, Thula uses the default microphone of your system.

| Name | What it is |
|---|---|
| `id` | What the system calls it. With Linux, the `node.name` of PipeWire |
| `name` | What the window shows. Nothing depends on it |

Both are required. Choose it in the window: this writes them for you.

## `[openrouter]`

| Name | What it is | Without it |
|---|---|---|
| `model` | The model to use | `"mistralai/voxtral-mini-transcribe-3-1"` |
| `favorites` | A list of models, shown first | Empty |
| `url` | The address of the API | `"https://openrouter.ai/api/v1"` |

## `[gemini]`

| Name | What it is | Without it |
|---|---|---|
| `model` | The model to use | `"gemini-transcribe-1"` |
| `url` | The address of the API | `"https://generativelanguage.googleapis.com/v1beta"` |

## `[[services]]`

One block for each [service that you have added](/docs/engines/another-service/).

| Name | What it is | Without it |
|---|---|---|
| `name` | Its name, which must be unique | Required |
| `url` | What comes before `/audio/transcriptions` | Required |
| `model` | The model in use, as the service names it. Selecting a profile writes its own here | Required |
| `format` | `"openai"` or `"gemini"` | `"openai"` |
| `key` | Whether it needs a key, which is then in the keyring | `false` |

A key is never written here. If the service needs one, add it from the window: it tests the key and keeps it in the keyring. Without a key, you can write the block yourself.

## `[[profiles]]`

One block for each [profile](/docs/profiles/), in the order in which they are shown.

| Name | What it is |
|---|---|
| `name` | Its name. The only one that is required |
| `engine` | As above |
| `model` | For `"local"`, the file. For `"openrouter"` and `"service"`, the name of the model |
| `service` | For `"service"`, its name |
| `language` | As above |
| `style` | As above |

What a profile does not name stays as it is when you select it.
