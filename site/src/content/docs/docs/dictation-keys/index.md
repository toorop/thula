---
title: Dictation keys
description: Choose the keys that you hold to dictate, or a button of your mouse, and what happens to them.
---

You hold a key, you talk, you let go. Which key depends on your system:

| System | At first | To change it |
|---|---|---|
| **Windows** | **Ctrl + Windows**, held | In the window: **Settings**, **Dictation** |
| **macOS** | **Right Cmd**, held: the Cmd key on the right of the space bar | In the window: **Settings**, **Dictation** |
| **Linux with Omarchy** | **Right Alt**, held, or **Alt + Space**, once to start and once to stop | [In Hyprland](/docs/dictation-keys/omarchy/) |
| **Linux with GNOME**, being prepared | **Right Alt** or **F9**, held | [In the settings of GNOME](/docs/dictation-keys/gnome/), for F9 |

## Choose your keys, on Windows and macOS

Open **Settings**, then **Dictation**.

**To add one:**

1. Click **Add a key**.
2. Press the key, or the button on the side of your mouse. For several keys together, such as Ctrl + Windows, hold them all, then let go.

It works at once: there is nothing to save, nor to restart. While Thula waits for your key, none of them starts a dictation.

**To give up**, press **Escape** or click **Cancel**.

**To take one away**, click **Remove** next to it. Without any key, nothing starts a dictation any more.

You can have as many as you want, for example one on the keyboard and one on the mouse. Any of them works, one at a time.

## Which ones?

It depends on your system: [Windows](/docs/dictation-keys/windows/), [Mac](/docs/dictation-keys/mac/), [Omarchy](/docs/dictation-keys/omarchy/), [GNOME](/docs/dictation-keys/gnome/).

## What happens to the key

**A key such as F8, or a button of the mouse, is only for Thula.** As long as Thula runs, the applications do not see it when you press it alone. Otherwise, the button on the side of your mouse would leave the page that you are writing in. If you choose **F5**, it does not reload pages any more.

With Ctrl, Alt, Shift or Windows, it does what it always did: **Alt + F4** still closes a window, even if you dictate with F4.

**Control keys still work.** Ctrl + Windows, Right Ctrl and Right Cmd begin shortcuts too. If another key comes within the first second, as in **Ctrl + Windows + D**, it is a shortcut: Thula forgets what it began to record, and nothing is written. The wave only comes after a fifth of a second, so a quick shortcut does not show it. If you wait before the second key, you see it for a moment. The microphone listens from the start: nothing that you say is lost.

After one second, another key changes nothing: what you are saying is not lost because of a finger in the wrong place.

The Start menu does not open when you let go.

## Before a game

The keys work in every application, games too. Before you play, quit Thula: right click on its icon, **Quit Thula**.

## In the settings file

The keys are in [`dictation_keys`](/docs/settings-file/#general), written as in the window:

```toml
dictation_keys = ["Ctrl + Windows", "F8", "Mouse back"]
```

The names of a Mac are understood too: `"Right Cmd"`, `"Fn"`, `"Ctrl + Cmd"`, `"Option + Cmd"`.

What you choose in the window works at once. After a change in the file, quit Thula and open it again, or dictate once with an old key.
