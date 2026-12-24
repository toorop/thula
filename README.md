# Bragi

Voice dictation for Omarchy, with the model of your choice and your own key. Bragi is the Norse god of poetry and eloquence, with runes carved on his tongue.

Today, a single model: Google's **Gemini Transcribe 1**. It removes the ums and applies corrections said out loud ("to Gaillac, no wait, to Albi" becomes "to Albi").

## What happens when you dictate

1. You hold the dictation key. Omarchy reads `~/.config/omarchy/defaults/dictation` to know which engine to start. If it is `bragi`, it calls `omarchy-dictation-bragi`, which calls `bragi start`.
2. `bragi` records the default microphone with PipeWire and remembers the active window. The bar shows the wave at the bottom of that window.
3. You release the key. `bragi` compresses the audio and sends it to Google, along with Superwhisper's vocabulary.
4. The text is pasted into the window that is active at that moment, then the clipboard is put back as it was.

If Google does not answer, a notification says so and Superwhisper transcribes the same recording on your computer.

## Files

| File | Role |
|---|---|
| `bin/bragi` | All the work: record, send, paste, change the engine |
| `bin/omarchy-dictation-bragi` | The small adapter that Omarchy calls |
| `plugin/BarWidget.qml` | The button in the bar: chip = Superwhisper, star = Bragi |
| `plugin/Service.qml` | The wave shown in the window |
| `install.sh` | Installs everything. Run it again after a change in `plugin/` |

## The wave

It follows the microphone actually connected to Bragi's recorder: if it moves, it is recording.

- **Moving bars**: it hears you.
- **Flat bars**: it is recording but hears nothing.
- **Crossed-out microphone**: nothing is being recorded.
- **Three dots**: the text is on its way.

## Settings

At the top of `bin/bragi`: `MODE=smart` tidies the text, but may drop a sentence it finds useless. `MODE=verbatim` keeps everything, ums included.

The `GEMINI_API_KEY` key is read from `~/.config/api-keys/env`. It is not in this folder.

## Good to know

- Your voice is sent to Google. The audio stays in memory during the transcription, then it is deleted.
- You need Omarchy, and Superwhisper for the vocabulary and the fallback.
- If the bar still shows the old version after a change in `plugin/`: `omarchy restart shell`.

## Uninstall

```bash
echo superwhisper > ~/.config/omarchy/defaults/dictation
omarchy plugin disable toorop.bragi
rm -r ~/.config/omarchy/plugins/toorop.bragi ~/.local/state/bragi
rm ~/.local/bin/bragi ~/.local/bin/omarchy-dictation-bragi
```
