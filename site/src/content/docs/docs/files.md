---
title: Where things are
description: The settings, the words, the models, the logs and the keys, on Linux, Windows and macOS.
---

| What | Linux |
|---|---|
| Settings | `~/.config/thula/config.toml` |
| Vocabulary | `~/.config/thula/vocabulary.toml` |
| Local models | `~/.local/share/thula/models/` |
| Logs | `~/.local/state/thula/thula.log` |
| Recordings that failed | `~/.local/state/thula/failed/` |
| The output that is [silent](/docs/dictating/#your-speakers), during a dictation | `~/.local/state/thula/silent` |
| Last good versions of the settings and of the vocabulary | `~/.local/state/thula/config.good.toml` and `vocabulary.good.toml` |
| The last [version](/docs/updates/) that was found | `~/.local/state/thula/update/` |
| Start with the computer | `~/.config/autostart/thula.desktop`, or `com.dppst.thula.desktop` with GNOME |
| [Extension of GNOME](/docs/dictation-keys/gnome/#the-extension) | `gnome-shell/extensions/thula@dppst.com/`, in `~/.local/share/` or `/usr/share/` |
| Previous version of the program, kept by `install.sh` | `~/.local/state/thula/previous` |

The variables `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_STATE_HOME` are respected.

| What | Windows | macOS |
|---|---|---|
| Settings and vocabulary | `%APPDATA%\thula\` | `~/Library/Application Support/thula/` |
| Local models | `%LOCALAPPDATA%\thula\models\` | `~/Library/Application Support/thula/models/` |
| Logs | `%LOCALAPPDATA%\thula\` | `~/Library/Logs/thula/` |
| Recordings that failed | `%LOCALAPPDATA%\thula\failed\` | `~/Library/Application Support/thula/failed/` |
| The output that is [silent](/docs/dictating/#your-speakers), during a dictation | `%LOCALAPPDATA%\thula\silent` | `~/Library/Application Support/thula/silent` |
| Last good versions of both | `%LOCALAPPDATA%\thula\` | `~/Library/Application Support/thula/` |
| The last [version](/docs/updates/) that was found, and its installer until it is done | `%LOCALAPPDATA%\thula\update\` | `~/Library/Application Support/thula/update/` |
| Start with the computer | The registry: `Thula`, in `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Run` | `~/Library/LaunchAgents/com.dppst.thula.plist` |
| Icon of the notifications | `%LOCALAPPDATA%\thula\icon.png` | |

## Models

They are `.gguf` files. One that is still being downloaded ends with `.part`.

Every `.gguf` file of this folder is shown in **Engines**. You can put your own there, if [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) can read it.

## Keys

The keys of the online services are in the **keyring of your system**, never in a file of Thula:

| System | Where |
|---|---|
| Linux | The Secret Service, such as GNOME Keyring |
| Windows | The Credential Manager |
| macOS | The Keychain |

They are under the name `thula`.

A keyring is only as closed as your system makes it. On Omarchy, the default one has no password: its file can be read by your user, and it is protected by the encryption of your disk.

For Gemini and OpenRouter, an environment variable wins over the keyring: `GEMINI_API_KEY` and `OPENROUTER_API_KEY`. Thula uses such a key, but never changes it.

## Next to the program, on Windows

The [installer](/docs/install-windows/) puts the program in `%LOCALAPPDATA%\Programs\Thula`. `Thula.exe` comes with about twenty files that end with `.dll`: the engine of the [local models](/docs/engines/local/). **Keep them in the same folder** as the program: without them, it does not start.

There is one for each generation of processors, and Thula takes the right one each time it starts. `ggml-vulkan.dll` is the one for the graphics card.

## Recordings

While a dictation is being transcribed, its sound is in a folder in memory (`$XDG_RUNTIME_DIR/thula/`), in `%LOCALAPPDATA%\thula\` on Windows, or in `~/Library/Application Support/thula/run/` on macOS. It is deleted once the text is pasted. If something fails, it goes to the folder of the recordings that failed, and stays there until you [try it again or delete it](/docs/dictating/#if-something-fails).

## Save or move your settings

Copy `config.toml` and `vocabulary.toml`. On the other computer, add the keys and download the models again: they are not in these files.
