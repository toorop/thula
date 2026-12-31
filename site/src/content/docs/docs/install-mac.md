---
title: Install on a Mac
searchTitle: Install open source dictation on macOS
description: Install Thula on macOS, allow the microphone and the keys, get a new version, and remove it.
ask: install Thula on my Mac
---

:::note[Thula is not released yet]
There is nothing to download for now. This page describes the version in development.
:::

## Install

1. Open **Thula.dmg**.
2. Drag **Thula** onto the **Applications** folder next to it.
3. Open Thula from the Applications folder, not from the disk image. **macOS refuses the first time**: [allow it](#the-first-time-macos-refuses-to-open-it).
4. Answer the [questions of macOS](#what-macos-asks).

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold the **Cmd** key on the **right** of the space bar to dictate. You can [choose another key](/docs/dictation-keys/).

Thula needs macOS 12 or later. There is one version for the Macs with an Apple chip (M1 and later), and one for those with an Intel processor. To know which one you have: Apple menu, **About This Mac**.

Its icon is at the top of the screen, and [it starts with your session](/docs/app-settings/). It is not in the Dock, except while its window is open.

## The first time, macOS refuses to open it

Thula is not signed with an Apple certificate for now. Apple asks for a paid account, each year, before it checks an application. Without that, macOS says **"Thula" Not Opened**, and that it could not verify it. It is about the missing certificate: nothing bad was found in Thula.

You do this once:

1. Open Thula, and in the message click **Done**. Not **Move to Trash**.
2. Open **System Settings**, **Privacy & Security**, and go down to **Security**.
3. Next to the line about Thula, click **Open Anyway**.
4. macOS asks once more: click **Open Anyway**, then give your password or your fingerprint.

The button is only there after you have tried to open Thula. On macOS 14 and before, there is a shorter way: right click on Thula in the Applications folder, **Open**, then **Open** again.

:::caution
Do this only for a copy that comes from this site or from [our GitHub](https://github.com/toorop/thula). If macOS says that Thula **is damaged** or **will damage your computer**, that is another message: do not open it, and [tell us](/docs/get-help/).
:::

### With the Terminal instead

This takes away the mark that macOS puts on what you download, for Thula only:

```sh
xattr -dr com.apple.quarantine /Applications/Thula.app
```

## What macOS asks

| Question | Why Thula needs it | Without it |
|---|---|---|
| **Accessibility** | To see the key that you hold, and to press Cmd + V for you | The key does nothing |
| **Microphone** | To hear you | Nothing can be dictated |
| **Notifications**, the first time that something goes wrong | To tell you | The reason is only in the [logs](/docs/app-settings/#logs) |

For **Accessibility**, macOS opens its settings: turn **Thula** on in the list. macOS may ask for your password. The key works a second later, there is nothing to restart.

If you have missed that question, open the window of Thula. As long as the permission is missing, **Home** shows **Allow the dictation key**, with a button that opens the right list. If Thula is not in the list, click **+** and choose it in the Applications folder.

What Thula does with the keys that it sees is in [Privacy](/docs/privacy/#the-keyboard).

If you have said no, change it in **System Settings**, **Privacy & Security**.

## Get a new version

Thula [tells you](/docs/updates/) when there is one. Open it, and click **Download it**. Then:

1. Right click on the icon of Thula, then **Quit Thula**.
2. Drag the new version onto the Applications folder, and accept to replace the old one.
3. Open it. macOS refuses the first time again: [allow it](#the-first-time-macos-refuses-to-open-it), as you did before.

**If the key does nothing any more**, macOS has not recognised the new version, because it has no Apple certificate. In **System Settings**, **Privacy & Security**, **Accessibility**, choose Thula and click **−**, then add it again with **+**.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: they stay in the Keychain otherwise.
2. In **Settings**, **App**, turn off **Start with the computer**.
3. Right click on the icon, **Quit Thula**, then put Thula in the Trash.
4. To delete your settings and the downloaded models too, delete the folder `~/Library/Application Support/thula`. In the Finder: **Go**, **Go to Folder**.
