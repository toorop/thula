---
title: Commands
searchTitle: Command line for voice dictation
description: Every command of Thula, to dictate, change engine or profile, manage words and transcribe a file.
---

Everything can be done from a terminal, a script or a shortcut. `thula help` shows the list, and so does `--help` after any command.

## Dictate

| Command | What it does |
|---|---|
| `thula start` | Starts to record |
| `thula stop` | Stops, and writes the text in the active window |
| `thula toggle` | One, then the other |
| `thula quit` | Stops the program kept in memory. Refused during a dictation |

`start` and `toggle` launch Thula if it is not there.

On a Mac, the command is inside the application. To type only `thula`, make a link to it once:

```bash
sudo mkdir -p /usr/local/bin
sudo ln -s /Applications/Thula.app/Contents/MacOS/Thula /usr/local/bin/thula
```

On Windows, the command is the program itself. Write its whole path instead of `thula`, here in PowerShell:

```powershell
& "$env:LOCALAPPDATA\Programs\Thula\Thula.exe" vocab
```

## The window

| Command | What it does |
|---|---|
| `thula window` | Opens it, or brings it to the front |
| `thula window vocabulary` | The same, on the page **Vocabulary** |
| `thula window home` | The same, on the page **Home** |

## Engines and profiles

| Command | What it does |
|---|---|
| `thula engine` | The engines, with a star for the one in use |
| `thula engine NAME` | Uses another one |
| `thula unload` | [Frees the memory](/docs/engines/local/#free-the-memory) of the local model, until the next dictation |
| `thula profile` | The profiles, with a star for the one in use |
| `thula profile NAME` | Uses another one |
| `thula connect` | [Connects to OpenRouter](/docs/engines/openrouter/) in the browser |

`NAME` is a name of the list, or its number: `thula profile 2`. Write it with the same capitals, and with quotes if there is a space in it.

The engines are named `gemini`, `openrouter`, then the [services that you have added](/docs/engines/another-service/) by their names, then each local model by its file. `gemini` and `openrouter` are always in the list, but need a key to be used.

## Last texts

| Command | What it does |
|---|---|
| `thula history` | The last texts, the newest first |
| `thula history copy N` | Copies one of them, whole |
| `thula history clear` | Forgets them all |

## Vocabulary

| Command | What it does |
|---|---|
| `thula vocab` | The words, and what is heard instead of them |
| `thula vocab add WORD [HEARD...]` | Adds a word, or new forms to a word that is there |
| `thula vocab remove WORD` | Forgets it |
| `thula vocab import` | The other dictation applications found here |
| `thula vocab import NAME` | Adds what one of them knows |

## Files and comparison

| Command | What it does |
|---|---|
| `thula file AUDIO` | Prints the text of a sound file, with the engine in use |
| `thula file AUDIO ENGINE` | The same with another engine: its name or its number, or `local` for the local model of the settings |
| `thula compare` | Records you until Enter, then shows what **every** engine writes, and how long it takes |
| `thula compare AUDIO` | The same with a file |

Any format that `ffmpeg` can read is accepted. This is the only thing that needs `ffmpeg` on your computer: to dictate, or to read its own recordings, Thula does without it. The vocabulary is applied.

`compare` sends the sound to all your online engines.

## In a script

A command that fails prints why, and returns a code other than 0.

```bash
# The text of every recording of a folder, one file each.
for sound in *.wav; do
  thula file "$sound" > "${sound%.wav}.txt" || echo "not done: $sound"
done
```
