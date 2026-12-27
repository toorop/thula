# Thula

Voice dictation for Omarchy, with the model of your choice and your own key. In Old Norse, a thula is a spoken poem. The next one is yours.

Today, a single model: Google's **Gemini Transcribe 1**. It removes the ums and applies corrections said out loud ("to Gaillac, no wait, to Albi" becomes "to Albi").

## What happens when you dictate

1. You hold the dictation key. Omarchy reads `~/.config/omarchy/defaults/dictation` to know which engine to start. If it is `thula`, it calls `omarchy-dictation-thula`, which calls `thula start`.
2. `thula` records the default microphone with PipeWire and remembers the active window. The bar shows the wave at the bottom of that window.
3. You release the key. `thula` compresses the audio and sends it to Google, along with Superwhisper's vocabulary.
4. The text is pasted into the window that is active at that moment, then the clipboard is put back as it was.

If Google does not answer, a notification says so and Superwhisper transcribes the same recording on your computer.

## Files

| File | Role |
|---|---|
| `bin/thula` | All the work: record, send, paste, change the engine |
| `bin/omarchy-dictation-thula` | The small adapter that Omarchy calls |
| `plugin/BarWidget.qml` | The button in the bar: chip = Superwhisper, star = Thula |
| `plugin/Service.qml` | The wave shown in the window |
| `install.sh` | Installs everything. Run it again after a change in `plugin/` |

## The wave

It follows the microphone actually connected to Thula's recorder: if it moves, it is recording.

- **Moving bars**: it hears you.
- **Flat bars**: it is recording but hears nothing.
- **Crossed-out microphone**: nothing is being recorded.
- **Three dots**: the text is on its way.

## Settings

At the top of `bin/thula`: `MODE=smart` tidies the text, but may drop a sentence it finds useless. `MODE=verbatim` keeps everything, ums included.

The `GEMINI_API_KEY` key is read from `~/.config/api-keys/env`. It is not in this folder.

## Good to know

- Your voice is sent to Google. The audio stays in memory during the transcription, then it is deleted.
- You need Omarchy, and Superwhisper for the vocabulary and the fallback.
- If the bar still shows the old version after a change in `plugin/`: `omarchy restart shell`.

## Uninstall

```bash
echo superwhisper > ~/.config/omarchy/defaults/dictation
omarchy plugin disable toorop.thula
rm -r ~/.config/omarchy/plugins/toorop.thula ~/.local/state/thula
rm ~/.local/bin/thula ~/.local/bin/omarchy-dictation-thula
```
