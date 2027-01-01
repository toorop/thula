---
title: Install on a Mac
searchTitle: Install open source dictation on macOS
description: Hold a key, talk, and the text is written where your cursor is. Free and open source dictation for Mac, with an Apple chip or an Intel processor. How to install it.
ask: install Thula on my Mac
---

## Install

1. Download Thula [for an Apple chip](https://github.com/toorop/thula/releases/latest/download/Thula-aarch64.dmg) (M1 and later) or [for an Intel processor](https://github.com/toorop/thula/releases/latest/download/Thula-x86_64.dmg), and open the file. Safari may ask whether this site may download files: click **Allow**.
2. Drag **Thula** onto the **Applications** folder next to it.
3. Open Thula from the Applications folder, not from the disk image. The first time, [macOS asks whether you are sure](#the-first-time-you-open-it): click **Open**.
4. Answer the [questions of macOS](#what-macos-asks).

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold the **Cmd** key on the **right** of the space bar to dictate. You can [choose another key](/docs/dictation-keys/).

Thula needs macOS 12 or later. To know which one you have: Apple menu, **About This Mac**.

Its icon is at the top of the screen, and [it starts with your session](/docs/app-settings/). It is not in the Dock, except while its window is open.

## The first time you open it

macOS says that Thula was downloaded from the Internet, and asks whether you want to open it. Click **Open**. It asks only once.

Thula is signed with a certificate that Apple gives to its developers, and Apple has checked each version for malicious software. This is not a review as in the App Store, which Thula is not in.

:::caution
If macOS says that it **could not verify** Thula, that it **is damaged** or that it **will damage your computer**, your copy is not the one that we made. Do not open it: download it again from this site or from [our GitHub](https://github.com/toorop/thula), and [tell us](/docs/get-help/) if it happens again.
:::

### Check it yourself

In the Terminal:

```sh
spctl --assess --type exec -vv /Applications/Thula.app
```

The answer must hold `accepted` and `source=Notarized Developer ID`.

## What macOS asks

| Question | Why Thula needs it | Without it |
|---|---|---|
| **Accessibility** | To see the key that you hold, and to press Cmd + V for you | The key does nothing |
| **Microphone** | To hear you | Nothing can be dictated |
| **Notifications**, the first time that something goes wrong | To tell you | The reason is only in the [logs](/docs/app-settings/#logs) |

For **Accessibility**, macOS opens its settings: turn **Thula** on in the list. macOS may ask for your password. The key works a second later, there is nothing to restart.

If you have missed that question, open the window of Thula. As long as the permission is missing, **Home** shows **Allow the dictation key**, with a button that opens the right list.

### Thula is not in the list

1. Click **+** below the list. macOS may ask for your password.
2. A window opens, on any folder: often not the right one. Click **Applications** on its left, or press **Cmd + Shift + A**.
3. Choose **Thula**, then click **Open**.

### Thula is on in the list, but still asks

It is the permission of another copy, such as a version that you had tried before. Select **Thula** in the list, click **−** to take it off, then add it again with **+**, as above.

What Thula does with the keys that it sees is in [Privacy](/docs/privacy/#the-keyboard).

If you have said no, change it in **System Settings**, **Privacy & Security**.

## Get a new version

Thula [tells you](/docs/updates/) when there is one. Open it, and click **Update** on **Home**, or in **Settings**, **App**. Thula downloads the new version, checks it, closes, and comes back a few seconds later. The permissions that you gave stay.

### By hand

If Thula shows **Download it** instead of **Update**, it cannot replace itself: you may not write in the folder where it is, for example because someone else manages this Mac, or it still runs from its disk image. Then:

1. Right click on the icon of Thula, then **Quit Thula**, and close its window.
2. Drag the new version onto the Applications folder, and accept to replace the old one.
3. Open it.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: they stay in the Keychain otherwise.
2. In **Settings**, **App**, turn off **Start with the computer**.
3. Right click on the icon, **Quit Thula**, then put Thula in the Trash.
4. To delete your settings and the downloaded models too, delete the folder `~/Library/Application Support/thula`. In the Finder: **Go**, **Go to Folder**.
