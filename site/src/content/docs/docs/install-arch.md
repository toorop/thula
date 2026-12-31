---
title: Install on Arch Linux
searchTitle: Install open source dictation on Arch Linux with GNOME
description: Install Thula on Arch Linux with GNOME, from its PKGBUILD, get a new version, and remove it.
ask: install Thula on Arch Linux
---

:::note[Thula is not released yet]
There is nothing to download for now. This page describes the package in development.
:::

:::caution[With Omarchy]
Omarchy is an Arch Linux too, but this package is not for it: it has neither its wave nor its dictation keys. Follow [the page of Omarchy](/docs/install-linux/).
:::

## What you need

- **Arch Linux**, up to date, with **GNOME**. On another desktop, Thula cannot dictate yet.
- A 64-bit computer with an Intel or AMD processor.
- The tools that make packages:

```bash
sudo pacman -S --needed base-devel
```

A distribution based on Arch, such as Manjaro, should do if it has GNOME 48 or newer. Nobody has tried yet: [tell us](/docs/get-help/).

## Install

Thula is not in the AUR, which takes no new accounts at the moment. Its `PKGBUILD` comes with each version instead.

1. Download the `PKGBUILD` file, and put it alone in a new folder.
2. In a terminal, in this folder:

   ```bash
   makepkg -si
   ```

   It downloads Thula, checks its fingerprint, and installs it. Nothing is compiled: it takes a few seconds.
3. **Log out, then log in.** GNOME only finds the [extension](/docs/dictation-keys/gnome/#the-extension) of Thula when your session opens: it brings the wave, and **Right Alt** as a key.
4. Open **Thula** from your applications.
5. GNOME asks if Thula can have the **F9** key: click **Add**.

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold **Right Alt**, or **F9**, to dictate. You can [choose another key](/docs/dictation-keys/gnome/).

From then on, Thula [starts with your session](/docs/app-settings/). It is installed for all the users of the computer, and each one has their own settings.

### What is in it

The same program as in the [package for Ubuntu and Debian](/docs/install-ubuntu/), with the extension of GNOME. In `pacman`, its name is `thula-bin`.

### If your graphics card is not used

A model on your computer goes through **Vulkan** to use the graphics card. It needs `vulkan-icd-loader`, and the driver of your card: `vulkan-radeon` for AMD, `vulkan-intel` for Intel, `nvidia-utils` for NVIDIA. Without them, Thula works, with the processor.

### No icon in the bar

This is normal: GNOME shows no icon of applications in its bar, whatever the application. Ubuntu has them because it adds an extension of its own. Thula works without its icon.

**To open the window of Thula without it**, any of these will do:

- press **Super**, type `thula`, then press **Enter**;
- keep it in the dash: right-click its icon there, then **Pin to Dash**;
- in a terminal, or for a shortcut of your own in the settings of GNOME, the command is `thula window`.

**To have the icon**, add the extension that shows them:

1. Install it:

   ```bash
   sudo pacman -S gnome-shell-extension-appindicator
   ```

2. Log out, then log in.
3. Turn it on:

   ```bash
   gnome-extensions enable appindicatorsupport@rgcjonas.gmail.com
   ```

The icon of Thula appears in the bar, at the top right.

## Get a new version

`pacman -Syu` does not know Thula: Thula itself [tells you](/docs/updates/) when there is a new version. Open it, and click **Download it**. Then install the new `PKGBUILD` [as the first one](#install), in a new folder. There is no need to log out.

The Thula in memory gives its place to the new one by itself, a few seconds later. It waits for the end of a dictation. If the window of Thula is open, close it and open it again.

If the extension has changed too, the new one comes the next time you log in.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: they stay in the keyring otherwise.
2. Then, in a terminal:

```bash
sudo pacman -R thula-bin
```

The Thula in memory stops by itself. Your settings, your words and the downloaded models stay, and a new installation finds them again. To delete them too:

```bash
rm -r ~/.config/thula ~/.local/share/thula ~/.local/state/thula
rm -f ~/.config/autostart/com.dppst.thula.desktop
```
