---
title: Install on Ubuntu and Debian
searchTitle: Speech to text on Ubuntu and Debian with GNOME
description: Hold a key, talk, and the text is written where your cursor is. Free and open source dictation for Ubuntu 26.04 and Debian 13 with GNOME. How to install it.
ask: install Thula on Ubuntu or Debian
---

Thula is voice dictation for your desktop: you hold a key, you talk, you let go, and the text is written where your cursor is. With a model on your computer, or an online one.

## What you need

- **Ubuntu 26.04** or **Debian 13**, or a newer one. Not Ubuntu 24.04: its desktop gives no key to applications.
- **GNOME**, their usual desktop. On another desktop, Thula cannot dictate yet.
- A 64-bit computer with an Intel or AMD processor.

## Install

1. Download [**thula_amd64.deb**](https://github.com/toorop/thula/releases/latest/download/thula_amd64.deb), and double-click it. The software centre opens.
2. Click **Install**, and type your password. Ubuntu warns you that the package comes from a third party: this is so for all that is not in its own store.
3. **Log out, then log in.** GNOME only finds the [extension](/docs/dictation-keys/gnome/#the-extension) of Thula when your session opens: it brings the wave, and **Right Alt** as a key.
4. Open **Thula** from your applications.
5. GNOME asks if Thula can have the **F9** key: click **Add**.

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold **Right Alt**, or **F9**, to dictate. You can [choose another key](/docs/dictation-keys/gnome/).

From then on, Thula [starts with your session](/docs/app-settings/). It is installed for all the users of the computer, and each one has their own settings.

### In a terminal

Instead of the first two steps, in the folder of the file:

```bash
sudo apt install ./thula_amd64.deb
```

The `./` matters: without it, `apt` looks for Thula on the internet, and does not find it.

### If your graphics card is not used

A model on your computer goes through **Vulkan** to use the graphics card. The cards of Intel and AMD need the package `mesa-vulkan-drivers`, most often already there. For a card of NVIDIA, install its own driver. Without any of them, Thula works, with the processor.

### No icon on Debian

The GNOME of Debian shows no icon of applications in its bar, that of Thula included. Thula works without it: its window opens from your applications. To have the icon:

```bash
sudo apt install gnome-shell-extension-appindicator
```

Then log out, log in, and turn on **Ubuntu AppIndicators** in the application **Extensions**. Ubuntu has it from the start.

## Get a new version

Thula [tells you](/docs/updates/) when there is one. Open it, and click **Download it**. Then install the new file [as the first one](#install). There is no need to log out.

The Thula in memory gives its place to the new one by itself, a few seconds later. It waits for the end of a dictation. If the window of Thula is open, close it and open it again.

If the extension has changed too, the new one comes the next time you log in.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: they stay in the keyring otherwise.
2. Then, in a terminal:

```bash
sudo apt remove thula
```

The Thula in memory stops by itself. Your settings, your words and the downloaded models stay, and a new installation finds them again. To delete them too:

```bash
rm -r ~/.config/thula ~/.local/share/thula ~/.local/state/thula
rm -f ~/.config/autostart/com.dppst.thula.desktop
```
