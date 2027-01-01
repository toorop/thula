---
title: Install on Windows
searchTitle: Install open source dictation on Windows
description: Hold a key, talk, and the text is written where your cursor is. Free and open source dictation for any 64-bit Windows. How to install, update and remove it.
ask: install Thula on Windows
---

## Install

1. Download [**Thula-Setup.exe**](https://github.com/toorop/thula/releases/latest/download/Thula-Setup.exe), and open it.
2. Leave the folder as it is, and click **Install**.
3. Tick **Put a shortcut on the desktop** if you want one. Thula is in the Start menu in any case.
4. Click **Finish**: the window of Thula opens.

Windows may [stop you at the first step](#windows-protected-your-pc).

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold **Ctrl + Windows** to dictate. You can [choose another key](/docs/dictation-keys/).

No administrator is needed: Thula is installed for you only, in `%LOCALAPPDATA%\Programs\Thula`. It needs a 64-bit Windows. Its icon is near the clock, sometimes behind the small arrow, and [it starts with your session](/docs/app-settings/).

### "Windows protected your PC"

Thula is not signed for now: a certificate costs money each year. Windows then warns you about a program that it does not know. It does not mean that something bad was found.

If your copy comes from this site or from [our GitHub](https://github.com/toorop/thula), click **More info**, then **Run anyway**.

Near the end, the antivirus of Windows may also say that it has to scan Thula. It takes a few seconds: there is nothing to do.

If your antivirus says that Thula is dangerous, do not turn the antivirus off, and do not make an exception: [tell us](/docs/get-help/) what it says.

## Get a new version

Thula [tells you](/docs/updates/) when there is one: open it, and click **Update**.

You can also open the new **Thula-Setup.exe** yourself. It stops Thula, closes its window, and puts the new version in place of the old one. Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

If it says that Thula is still running, wait for the end of the dictation, then click **Retry**.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: the keys are kept by Windows, and stay there otherwise.
2. In the settings of Windows, open **Apps**, **Installed apps**, then **Thula**, and click **Uninstall**.
3. Thula asks whether to delete your settings, your vocabulary, the recordings that failed and the downloaded models too. Without an answer, they stay, and a new installation finds them again.

What it leaves is listed in [Where things are](/docs/files/).
