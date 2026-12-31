---
title: Thula and the others
searchTitle: Thula vs Handy, VoxType, OpenWhispr, Superwhisper
description: Thula, Handy, VoxType, hyprwhspr, OpenWhispr, Spokenly and Superwhisper side by side. What each does, what is open source, what is free, and which one to take.
---

All of these turn your voice into text where you type. What changes is who chooses the model, what else they do, and whether you can read their code.

*What is said of the others comes from their own sites, on 30 December 2026. They change fast: check there before you decide.*

## Models and price

| | Open source | Free | Models on your computer | Online, with your own key |
|---|---|---|---|---|
| **Thula** | Yes | All of it | Yes | Yes, any service made like OpenAI or Gemini |
| [**Handy**](#handy) | Yes | All of it | Yes | No, by choice |
| [**VoxType**](#voxtype) | Yes | All but its own cloud, beyond a limit | Yes | Yes, five services, or a Whisper server |
| [**hyprwhspr**](#hyprwhspr) | Yes | All of it | Yes | Yes, many services, or your server |
| [**OpenWhispr**](#openwhispr) | Yes | With local models or your own keys | Yes | Yes, many services, or your server |
| [**Spokenly**](#spokenly) | No | With local models or your own keys | Yes | Yes, many services, or your server |
| [**Superwhisper**](#superwhisper) | No | With local Whisper models | Yes, some in the paid plan | In the paid plan |

## What else they do, and where

| | More than dictation | Computers | Phones |
|---|---|---|---|
| **Thula** | No | Linux with Omarchy. Ubuntu, Debian, Arch Linux, Windows and Mac are being prepared | No |
| **Handy** | No | Linux, Windows, Mac | No |
| **VoxType** | Meetings | Linux, Mac | No |
| **hyprwhspr** | Long recordings, files | Linux | No |
| **OpenWhispr** | Meetings, notes, assistant | Linux, Windows, Mac | Yes |
| **Spokenly** | Meetings on Mac, files, assistant | Linux, Windows, Mac | Yes |
| **Superwhisper** | Meetings on Mac, files, AI modes | Linux, Windows, Mac | Yes |

## Handy

The closest to Thula in spirit: free, open source, one job. It works entirely on your computer. Its author has decided that it will [not use online services](https://github.com/cjpais/Handy/discussions/937), believes in local models, and does a lot to make them better. We respect that choice, and Thula uses [much of that work](/docs/credits/#handy).

**Take Handy** if local models are all you need. It is older than Thula, used by many more people, and works on more Linux desktops today.

**Take Thula** if you also want online models, for your language, for your computer, or because you like one of them.

## VoxType

[VoxType](https://voxtype.io) is the one that I used a lot before Thula, and I like its spirit: simple, and it works. It is open source, keeps your voice on your computer unless you decide otherwise, and has a very long list of local models. It is at home on Linux: Hyprland, Sway, River, Niri, GNOME, KDE.

**Take VoxType** if you are on Linux and like the terminal and settings files, or if Thula does not work on your desktop yet.

**Take Thula** if you prefer to set everything in a window, or if you want an online service that VoxType does not have.

## hyprwhspr

[hyprwhspr](https://hyprwhspr.com) is made for Linux, and at home on Omarchy. Free and open source, with local models and online ones, Gemini included. It goes deep into the settings: five ways to record, live typing, rules for each application.

**Take hyprwhspr** if you are on Linux and like to adjust everything, in a terminal and a settings file.

**Take Thula** if you prefer a window with fewer choices, or the same application on Windows and Mac.

## OpenWhispr

Open source too, with local and online models. It goes much further than dictation: meetings with the names of who speaks, notes, an assistant, spaces for teams.

**Take OpenWhispr** if you want all of that in one place. **Take Thula** if you only want to dictate.

## Spokenly

Very complete, on computers and phones. Dictation with local models or your own keys is free. The code is closed. The model that it starts with is online, so choose a local one first if your voice must stay with you.

**Take Spokenly** if you want the same application on your phone. **Take Thula** if you want to be able to read the code.

## Superwhisper

Polished, with modes that rewrite what you say. The free plan has the Whisper models on your computer. The other models, and your own keys, are in the paid plan. The code is closed.

**Take Superwhisper** if you want an AI to rewrite your mails while you dictate them. **Take Thula** if you want to choose any model without a paid plan.

## Where Thula is behind

- It is not released yet, and it is young.
- It is not signed yet: [macOS](/docs/install-mac/#the-first-time-macos-refuses-to-open-it) and [Windows](/docs/install-windows/#windows-protected-your-pc) will warn you the first time.
- On Linux, it only works with [Omarchy](/docs/install-linux/), or under GNOME, on [Ubuntu, Debian](/docs/install-ubuntu/) and [Arch Linux](/docs/install-arch/). Handy, VoxType and hyprwhspr work on many more desktops.
- There is no application for the phone, and none is planned for now.
- The text comes when you let go of the key, not while you talk.

Something wrong on this page? [Tell us](/docs/get-help/), and we will correct it.
