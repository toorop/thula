---
title: The key and the microphone
description: "The key does nothing, the wave is flat, or there is a cross: what to look at on each system."
ask: solve a problem with Thula
---

## Nothing happens when I press the key

On Windows:

1. Look at the icon of Thula near the clock, sometimes behind the arrow **^**. If it is not there, open Thula.
2. Open **Settings**, **Dictation**: is it the right key? On a laptop, the keys F1 to F12 often need **Fn** too.
3. Add another key, such as F8, and try it. If it works, another program keeps the first one for itself.
4. In an application that runs as an administrator, Windows may hide the keys from Thula. Try in another one.

On a Mac:

1. Look at the icon of Thula at the top of the screen. If it is not there, open Thula.
2. Open the window of Thula. If **Home** shows **Allow the dictation key**, click its button, and turn **Thula** on in the list that opens. It is in **System Settings**, **Privacy & Security**, **Accessibility**. If it is on and nothing happens, [take it off the list and add it again](/docs/install-mac/#thula-is-on-in-the-list-but-still-asks).
3. By default, the key is **Cmd**, the one on the **right** of the space bar.
4. If a password is being typed somewhere, macOS hides the keys from Thula. A window that asks for one may be behind the others.

On Linux:

1. Try `thula toggle` in a terminal, talk, then `thula toggle` again. If the text comes, Thula works and the key does not reach it.
2. With Omarchy, `~/.config/omarchy/defaults/dictation` must hold the word `thula`.
3. With GNOME, try **F9**. If it works and **Right Alt** does not, or if there is no wave, the [extension](/docs/dictation-keys/gnome/#the-extension) is missing: log out, then log in. If that changes nothing, look for **Thula** in the application **Extensions**: it must be on.

## The wave appears for a moment, and nothing is written

The key was held for less than 0.3 seconds, or another key came within the first second: Thula takes it for [a shortcut](/docs/dictation-keys/#what-happens-to-the-key). Hold only the dictation key.

## A key does nothing any more in my applications

It is one of your dictation keys: as long as Thula runs, [it is only for Thula](/docs/dictation-keys/#what-happens-to-the-key). Remove it in **Settings**, **Dictation**.

## The wave is flat, or there is a cross

- **Flat**: the microphone hears nothing. It is muted, or it is not the right one. In **Settings**, **Dictation**, see [which microphone](/docs/dictating/#the-microphone) is used, and choose another one.
- **A cross**: nothing is being recorded. Check that a microphone is connected.
- **A cross, but the text comes**: with Omarchy, the bar still has an older version of the wave. Run `omarchy restart shell`.

## The wave stays on the screen

Thula stopped in the middle of a dictation. The next one puts things right, and so does starting Thula again. With GNOME, the wave goes away by itself.

## The sound does not come back after a dictation

Thula turns [the sound off while you talk](/docs/dictating/#your-speakers), and on again at the end. If it was stopped in the middle, start it again: it does it then. You can also turn the sound on yourself, as usual.

To keep the sound in all your dictations, open **Settings**, then **Dictation**, and turn off **Silent while you talk**.

## My speakers stay on while I talk

- In **Settings**, **Dictation**, see that **Silent while you talk** is on.
- On a Mac, macOS cannot turn off some outputs, such as most screens.
- On Linux, Thula uses the command `wpctl`, which comes with WirePlumber. Install the package `wireplumber` if it is missing.
- With Omarchy, if you already had a script of your own for this, keep only one of the two.
