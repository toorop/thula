---
title: Privacy
searchTitle: 'Private voice dictation: where your voice goes'
description: What stays on your computer, what goes online and to whom, and what Thula writes to the disk.
---

**There is no account, no server of Thula, and no tracking.** Your voice goes to the engine that you have chosen, and nowhere else.

## Where your voice goes

| Engine | Your voice |
|---|---|
| **A local model** | Stays on this computer |
| **Gemini** | Sent to Google |
| **OpenRouter** | Sent to OpenRouter, which passes it to whoever runs the model |
| **Another service** | Sent to the address that you wrote |

Under **Home**, a small cloud marks the profiles that go online. Leave the mouse on it to read to whom.

With an online engine, some of your [vocabulary](/docs/vocabulary/#how-it-works) can be sent with your voice, so that your names are understood. Think of it if they are confidential.

What a service keeps depends on its terms and on your account. Thula asks Gemini not to store the exchange.

## When Thula goes online

- When you dictate with an online engine, or test one.
- When you open a page that lists the models of OpenRouter, or of a service that you have added.
- When you connect to OpenRouter.
- When you download a model from Hugging Face.
- Once a day, to look on GitHub for a [new version](/docs/updates/). Nothing about you is sent, and you can [turn it off](/docs/updates/#turn-it-off).

With a local model, a dictation needs no connection at all.

## What is written to the disk

| | |
|---|---|
| **Your texts** | Never. The [last ones](/docs/last-texts/) are in memory only |
| **Your voice** | Only if a dictation fails, so that it is not lost: [see where](/docs/files/#recordings) |
| **Your keys** | In the [keyring of your system](/docs/files/#keys) |
| **Logs** | Errors and durations. [Never a text nor a key](/docs/app-settings/#logs) |

## The clipboard

Your text goes through it for a moment. It is [marked as confidential](/docs/pasting/#clipboard-histories), so that clipboard histories do not keep it.

## The keyboard

On Windows and macOS, a program that waits for a key is told about all of them. Thula looks for [your dictation keys](/docs/dictation-keys/), and only remembers for a moment that another key came, not which one. Nothing of it is written, not even in the logs, nor sent. While you type a password, macOS often hides the keys from every program: Thula then sees nothing.

With Omarchy, Thula does not see your keys at all: Hyprland calls it. With GNOME, it is only told about its own keys. Its extension looks at Right Alt while you hold it, and only sees that another key was used, not which one.

## The microphone

It is open only while you dictate.

## This website

The site counts its visits, without cookies and without knowing who you are: see the [legal notice](/legal/). The application counts nothing.
