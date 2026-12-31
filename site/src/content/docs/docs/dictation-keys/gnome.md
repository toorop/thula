---
title: Keys with GNOME
searchTitle: Dictation key on GNOME, Ubuntu, Debian and Arch
description: The dictation keys on GNOME, Right Alt and F9, how to accept the second one the first time, and how to choose another one.
---

:::note[Being prepared]
Thula already runs on GNOME. The packages for [Ubuntu and Debian](/docs/install-ubuntu/), and for [Arch Linux](/docs/install-arch/), come with the first version.
:::

On GNOME, two keys start a dictation. Hold one of them while you talk, then let go:

| Key | What it needs |
|---|---|
| **Right Alt** | The [extension](#the-extension) that comes with Thula |
| **F9**, or another one that you choose | Nothing but your agreement, once |

## The extension

GNOME lets no program draw above the windows, nor hold a key such as Right Alt. Only an extension can. Thula comes with one, very small, which brings:

- the [wave](/docs/dictating/#the-wave), at the bottom of the window that you dictate into;
- **Right Alt** as a key to hold.

Thula turns it on by itself, once. **GNOME only finds a new extension when your session opens: after the installation, log out, then log in.** Until then, F9 works, without the wave, and **Home** reminds you of it.

You can turn it off in the application **Extensions**, or with `gnome-extensions disable thula@dppst.com`. Thula does not turn it on again. It works with GNOME 48 to 51.

It does nothing while Thula is not running, and nothing while the screen is locked. If you lock the screen while you talk, the dictation ends there.

## Right Alt still writes € and @

On many keyboards, Right Alt is **AltGr**. It keeps its work: Thula only starts to record once it has been held alone for a moment, 0.15 seconds. If another key comes within the first second, it was to write a character: Thula forgets what it began to record.

After one second, another key changes nothing: what you are saying is not lost because of a finger in the wrong place.

The extension does not know which other key you press, only that you used one.

## F9, the first time

GNOME asks you if Thula can have this key, in a window named **Add Keyboard Shortcuts**. Click **Add**. It does not ask again.

If you clicked **Cancel**, Thula says that it has no key. Log out, then log in: GNOME asks you again.

## Choose another key than F9

Before you click **Add**, click the pencil next to **F9**, press the key that you want, then click **Done**.

GNOME may then ask to **allow inhibiting shortcuts**, for `org.gnome.Settings.GlobalShortcutsProvider`. That is its own settings window, which wants to receive the key that you are about to press: click **Allow**.

Later, in Thula, open **Settings**, then **Dictation**, and click **Change the key**. The settings of GNOME open: click **Keyboard Shortcuts**, then the pencil. The same page is in GNOME under **Settings**, **Apps**, **Thula**. The new key works at once.

GNOME accepts a key such as **F8**, or several keys together, such as **Super + J**. It does not accept a letter alone, nor Ctrl or Alt alone. If the keys that you choose do nothing, GNOME already uses them for something else, as it does with **Super + D**.
