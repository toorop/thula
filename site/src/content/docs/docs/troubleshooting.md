---
title: Troubleshooting
description: Nothing is written, the wrong words, a slow text, a refused key. What to look at, case by case.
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
2. Open the window of Thula. If **Home** shows **Allow the dictation key**, click its button, and turn **Thula** on in the list that opens. It is in **System Settings**, **Privacy & Security**, **Accessibility**. If it is on and nothing happens, take it off the list with **−**, then open Thula again: it was the permission of an older version.
3. By default, the key is **Cmd**, the one on the **right** of the space bar.
4. If a password is being typed somewhere, macOS hides the keys from Thula. A window that asks for one may be behind the others.

On Linux:

1. Try `thula toggle` in a terminal, talk, then `thula toggle` again. If the text comes, Thula works and the key does not reach it.
2. With Omarchy, `~/.config/omarchy/defaults/dictation` must hold the word `thula`.

## The wave appears for a moment, and nothing is written

The key was held for less than 0.3 seconds, or another key came within the first second: Thula takes it for [a shortcut](/docs/dictation-keys/#what-happens-to-the-key). Hold only the dictation key.

## A key does nothing any more in my applications

It is one of your dictation keys: as long as Thula runs, [it is only for Thula](/docs/dictation-keys/#what-happens-to-the-key). Remove it in **Settings**, **Dictation**.

## The wave is flat, or there is a cross

- **Flat**: the microphone hears nothing. It is muted, or it is not the right one. In **Settings**, **Dictation**, see [which microphone](/docs/dictating/#the-microphone) is used, and choose another one.
- **A cross**: nothing is being recorded. Check that a microphone is connected.
- **A cross, but the text comes**: with Omarchy, the bar still has an older version of the wave. Run `omarchy restart shell`.

## The wave stays on the screen

Thula stopped in the middle of a dictation. The next one puts things right, and so does starting Thula again.

## The text is not where I want it

- **No field was active**: it is in the clipboard. Paste it.
- **You have changed window** while you were talking: it was pasted where you were, and it is in the clipboard too.
- In every case, it is in **Home**, under **Last texts**.

## A "v" is written instead of my text

You are in the window of a virtual machine or of a remote desktop. Press Ctrl + V, or Cmd + V on a Mac: the text is in the clipboard.

## A word is always wrong

Add it to the [vocabulary](/docs/vocabulary/), with what is written instead of it.

## A word that is right gets replaced

It is in the vocabulary as a misheard form of another word. Type it in **Vocabulary** to find which, then take it away.

## It writes in the wrong language

Name your language in the [profile](/docs/language-and-style/#language) instead of **Found by itself**.

## Sentences are missing

With Gemini and the style **Clean**, what seems useless is left out, sometimes too much. Choose [**Verbatim**](/docs/engines/gemini/#clean-can-go-too-far).

## The text takes time

- **Only the first time**: the model is loading, or your graphics card prepares for it. Keep **Start with the computer** on.
- **Every time, with a local model**: it is too heavy for this computer. Take a [smaller one](/docs/engines/local/).
- **Every time, online**: try another model. `thula compare` shows how long each engine takes.
- **On Windows, with a graphics card**: look in [**All models**](/docs/engines/local/#what-your-computer-can-run) if Thula has found it. If not, update its driver.

## "Could not transcribe"

The notification says why, and the recording is kept.

| You read | What to do |
|---|---|
| *no … in the system keyring* | The key is gone. Add the engine again |
| *cannot be reached* | Check your connection, or that your server is started |
| *HTTP 401* | The key is refused: it was revoked, or it has expired |
| *HTTP 403* | The key is refused, or your connection is: some services refuse those that come through a [VPN](/docs/engines/another-service/#if-the-test-fails) |
| *no local model at …* | The file is gone. Download it again |
| *no service named …* | The settings ask for a service that is not there. Select another profile |
| *in …config.toml* | There is a mistake in the [settings file](/docs/settings-file/#a-mistake-in-the-file), and Thula has no good version of it |

Then click the notification, or open Thula, and click [**Try again**](/docs/dictating/#if-something-fails).

## "No engine yet"

Thula has nothing to turn your voice into text with. Click the notification, then **Add an engine**: see [Your first dictation](/docs/first-dictation/). What you said is kept: click [**Try again**](/docs/dictating/#if-something-fails) afterwards.

## "No credit left"

The online service says that your credit is used up. Add some on its site, or select another [profile](/docs/profiles/): with a local model, you can go on at once.

## "Limit reached"

You still have access to the service, but it takes no more from you for now: too much in a minute, in an hour or in a day. This happens mostly with free accounts. It comes back by itself, and Thula says when, if the service tells it.

In both cases **what you said is kept**. Get its text later, or with another profile, with [**Try again**](/docs/dictating/#if-something-fails).

Thula only knows it when a dictation is refused: it cannot see how much is left.

## "A mistake in the settings", "A mistake in the vocabulary"

One of the two files was changed by hand, and Thula cannot read it any more. The message gives the line. You can still dictate: the last good version is used meanwhile. See [the settings](/docs/settings-file/#a-mistake-in-the-file) or [the vocabulary](/docs/vocabulary/#a-mistake-in-the-file).

## I cannot delete an engine or a profile

It is in use, or it is the only one. Select another profile, or add another engine first.

## The icon is not in the bar

Thula is not running, or the bar hides it. With Omarchy, click the arrow of the bar to see the hidden icons, and pin the one of Thula. On Windows, click the arrow **^** near the clock, and drag the icon onto the bar. On a Mac whose bar is full, the icons that do not fit are hidden: quit another application that has one.

## No notification on Windows

When something goes wrong, Thula says it in a corner of the screen. If nothing appears:

1. Click the clock: Windows keeps there the notifications that you have missed.
2. In the settings of Windows, **System**, **Notifications**: they must be on, **Do not disturb** must be off, and **Thula** must be on in the list. It is only in the list after its first notification.

The reason is also in the [logs](/docs/app-settings/#logs).

## No notification on a Mac

In **System Settings**, **Notifications**, **Thula** must be on. It is only in the list after its first notification. A **Focus** mode hides them too.

## I have updated Thula, but the window is the old one

Close it and open it again: a window that stays open keeps the version it was started with.

## Send me your logs

**Settings**, **App**, **Logs**: choose **Detailed**, click **Clear**, make the problem happen again, then **Open the file**. It never holds what you dictate, nor your keys.
