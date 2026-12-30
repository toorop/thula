---
title: Dictation keys
description: Choose the keys that you hold to dictate, or a button of your mouse. Which ones can be used, and why not the others.
---

You hold a key, you talk, you let go. Which key depends on your system:

| System | At first | To change it |
|---|---|---|
| **Windows** | **Ctrl + Windows**, held | In the window: **Settings**, **Dictation** |
| **macOS** | **Right Cmd**, held: the Cmd key on the right of the space bar | In the window: **Settings**, **Dictation** |
| **Linux with Omarchy** | **Right Alt**, held, or **Alt + Space**, once to start and once to stop | [In Hyprland](#with-omarchy) |

## Choose your keys, on Windows and macOS

Open **Settings**, then **Dictation**.

**To add one:**

1. Click **Add a key**.
2. Press the key, or the button on the side of your mouse. For several keys together, such as Ctrl + Windows, hold them all, then let go.

It works at once: there is nothing to save, nor to restart. While Thula waits for your key, none of them starts a dictation.

**To give up**, press **Escape** or click **Cancel**.

**To take one away**, click **Remove** next to it. Without any key, nothing starts a dictation any more.

You can have as many as you want, for example one on the keyboard and one on the mouse. Any of them works, one at a time.

## Which keys can be used, on Windows

| Key | Good to know |
|---|---|
| **Windows** with **Ctrl**, **Alt** or **Shift** | Two or more, held together. In any order, on the left or on the right |
| **F1** to **F24** | On many laptops, hold **Fn** too, or change this in the settings of the computer |
| **Right Ctrl** | Many laptops do not have it |
| **Mouse back**, **Mouse forward** | The two buttons on the side of a mouse |
| **Insert**, **Scroll Lock**, **Menu** | Insert is the key of its own, not the 0 of the digits on the right |
| **Pause** | On some keyboards, it does not say when you let it go: the dictation then stops at once. Choose another one |

Some mice have a program to choose what each button sends. Give **F13** to **F24** to a button: hardly any keyboard has them, so nothing else uses them.

## Which keys can be used, on a Mac

| Key | Good to know |
|---|---|
| **Right Cmd** | The one of a new installation. The Cmd key on the left stays as it was |
| **Cmd** with **Ctrl**, **Option** or **Shift** | Two or more, held together. In any order, on the left or on the right |
| **Fn** | Click **Use Fn**: macOS does not tell the window that it is pressed. In **System Settings**, **Keyboard**, set **Press fn key to** (or the globe) to **Do Nothing**: otherwise it also shows the emoji or changes the language |
| **F1** to **F20** | Those that change the light or the sound of a Mac need **Fn** too, or the setting **Use F1, F2, etc. keys as standard function keys** |
| **Right Ctrl**, **Insert**, **Menu** | On keyboards made for a PC |
| **Mouse back**, **Mouse forward** | The two buttons on the side of a mouse |

**Option** alone cannot be used: it writes characters such as `[`, `{` or `@` on many keyboards.

## Which keys cannot on Windows, and why

| Key | Why |
|---|---|
| Letters, digits, **Space**, **Enter** | You need them to write |
| **Right Alt** | On many keyboards it is **AltGr**, which writes `@`, `€` or `#` |
| **Ctrl + Alt** | For Windows, it is the same as AltGr |
| **Left Ctrl**, **Alt**, **Shift** alone | Too many shortcuts begin with them |
| **Windows** alone | It opens the Start menu |
| **Ctrl + F8** and the like | A key is held alone, except Windows with Ctrl, Alt or Shift |

## What happens to the key

**A key such as F8, or a button of the mouse, is only for Thula.** As long as Thula runs, the applications do not see it when you press it alone. Otherwise, the button on the side of your mouse would leave the page that you are writing in. If you choose **F5**, it does not reload pages any more.

With Ctrl, Alt, Shift or Windows, it does what it always did: **Alt + F4** still closes a window, even if you dictate with F4.

**Control keys still work.** Ctrl + Windows, Right Ctrl and Right Cmd begin shortcuts too. If another key comes within the first second, as in **Ctrl + Windows + D**, it is a shortcut: Thula forgets what it began to record, and nothing is written. The wave only comes after a fifth of a second, so a quick shortcut does not show it. If you wait before the second key, you see it for a moment. The microphone listens from the start: nothing that you say is lost.

After one second, another key changes nothing: what you are saying is not lost because of a finger in the wrong place.

The Start menu does not open when you let go.

## Before a game

The keys work in every application, games too. Before you play, quit Thula: right click on its icon, **Quit Thula**.

## With Omarchy

Omarchy already has keys for dictation, and Thula answers to them. Hyprland holds them, not Thula, so **Settings**, **Dictation** only says so.

To use another key, or a button of your mouse, bind it to these commands in the settings of Hyprland:

```bash
omarchy-dictation start    # when the key goes down
omarchy-dictation stop     # when it goes up
omarchy-dictation toggle   # or one key for both
```

If your keyboard uses Right Alt to write characters such as `@` or `€`, it starts to record only when it is held alone for a moment.

## In the settings file

The keys are in [`dictation_keys`](/docs/settings-file/#general), written as in the window:

```toml
dictation_keys = ["Ctrl + Windows", "F8", "Mouse back"]
```

The names of a Mac are understood too: `"Right Cmd"`, `"Fn"`, `"Ctrl + Cmd"`, `"Option + Cmd"`.

What you choose in the window works at once. After a change in the file, quit Thula and open it again, or dictate once with an old key.
