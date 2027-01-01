---
title: Dictating
description: The key, the wave, long dictations, and what happens to your voice when something fails.
---

## The key

| System | Key | How |
|---|---|---|
| **Windows** | **Ctrl + Windows** | Hold both, talk, let go |
| **Mac** | **Right Cmd**, on the right of the space bar | Hold it, talk, let go |
| **Linux with Omarchy** | **Right Alt** | Hold it, talk, let go |
| | **Alt + Space** | Once to start, once to stop |
| **Linux with GNOME**, being prepared | **Right Alt** or **F9** | Hold it, talk, let go |

You can use others, or a button of your mouse: see [Dictation keys](/docs/dictation-keys/).

Thula records at once, even if its model is still loading. A tap shorter than 0.3 seconds is ignored.

## The wave

At the bottom of the window you dictate into, a small picture tells where things are:

| You see | It means |
|---|---|
| **Bars that move** | Thula hears you. They follow your voice, not a drawing |
| **Flat bars** | It records, but the microphone hears nothing |
| **A cross** | Nothing is being recorded |
| **Three marks** | The text is on its way |

With GNOME, the wave needs the [extension](/docs/dictation-keys/gnome/#the-extension) that comes with Thula: log out, then log in, after the installation.

## The microphone

At first, Thula uses the **default microphone** of your system, whichever it is at that moment.

To always use the same one, a headset for example, open **Settings**, then **Dictation**, and click it under **Microphone**. The next dictation uses it, and nothing changes for your other applications. To go back, click **The default one of your system**.

One that you plug in appears in the list by itself. If yours is **not connected**, Thula takes the default one meanwhile, so that you can always dictate, and comes back to yours as soon as it is there.

The microphone is only open while you dictate.

A program that improves the sound, such as EasyEffects, can stand between your microphone and Thula. Thula records what comes out of it, and the wave still follows your voice.

## Your speakers
Your microphone also hears your music, or the person on the other side of a call. Thula can turn your speakers off while you talk.

Open **Settings**, then **Dictation**. Under **Silent while you talk**, tick your speakers. At the next dictation:

- their sound stops as soon as Thula listens, and comes back as soon as it does not;
- it also comes back if you reach the [longest dictation](#talk-normally), and if Thula was stopped in the middle of one, the next time that it starts;
- if you had turned the sound off yourself, it stays off.

**Headphones**: do not tick them, and their sound goes on. Thula looks at the output in use at each dictation: when you go from your speakers to your headphones, there is nothing to change.

At first, nothing is ticked, and Thula never touches your sound.

If your headphones are plugged **into the speakers themselves**, or into the same output as them, your system sees only one output, and Thula cannot tell them apart.

On a Mac, an output that macOS itself cannot turn off is not in the list. This is so for most screens: the sound keys of the keyboard do nothing for them either.

Music goes on without its sound: Thula does not pause it.

## Talk normally

No need to speak up, nor to separate the words. A few habits help:

- **Say whole sentences.** The engine uses the context: a rare word is better understood in the middle of a sentence.
- **Pause where you want.** Silence does not end a dictation.
- **Add your names and terms** to the [vocabulary](/docs/vocabulary/).

Punctuation comes by itself. Saying it, "comma" or "full stop", works with [Gemini](/docs/engines/gemini/). Most local models write the words instead.

After a sentence that ends with `.`, `!`, `?` or `…`, Thula adds a space, so that the next dictation follows.

## Several in a row

You can start the next dictation while the last text is still on its way. They are written in the order you said them.

## Long dictations

A dictation lasts **10 minutes** at most, in case a key was forgotten. The microphone then closes and a notification says so. **Nothing is lost**: the text comes when you end the dictation.

The limit is `max_minutes` in the [settings file](/docs/settings-file/).

## If something fails

No connection, no credit left, a key that has expired, a server that is down: a notification says what happened, and **the recording is kept**.

Click the notification, or open Thula. In **Home**, the recording is under **Not transcribed**, with its time and its length:

| Button | What it does |
|---|---|
| **Try again** | Sends the recording to the [profile](/docs/profiles/) selected **now**. If the internet does not come back, select a local model first |
| **Delete** | Deletes the recording for good, after a question |

When it works, the text is the first of the [last texts](/docs/last-texts/), where a click copies it, and the recording is deleted. It is not pasted by itself: you are no longer where you were writing. When it fails again, the reason is under the recording, which stays there.

Thula never tries again by itself. The recordings stay until you try them again or delete them, even if the computer restarts.

If the text was found but **could not be pasted**, there is nothing to try again: it is under **Last texts**. If you have [turned them off](/docs/app-settings/), the recording is kept instead, and **Try again** puts the text in the clipboard. With GNOME, where only a window can copy, it puts it under **Last texts**, until the next dictation.

[`thula file`](/docs/command-line/#files-and-comparison) also reads these recordings, without `ffmpeg`. They are in the [folder of the recordings that failed](/docs/files/).
