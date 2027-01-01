---
title: Install on Omarchy
searchTitle: Install voice dictation on Linux with Omarchy
description: Hold a key, talk, and the text is written where your cursor is. Free and open source dictation for Omarchy, with its bar and its dictation keys.
ask: install Thula on Linux with Omarchy
---

:::note[Another Linux?]
This page is for [Omarchy](https://omarchy.org). With GNOME, see [Ubuntu and Debian](/docs/install-ubuntu/), or [Arch Linux](/docs/install-arch/). Thula cannot dictate on the other desktops yet.
:::

Omarchy has all that is needed: there is nothing to prepare.

## Install

Thula is not in the AUR, which takes no new accounts at the moment. Its `PKGBUILD`, the recipe of its package, comes with each version instead.

1. Download the [`PKGBUILD`](https://github.com/toorop/thula/releases/latest/download/PKGBUILD) file.
2. In a terminal:

   ```bash
   mkdir -p ~/thula && mv ~/Downloads/PKGBUILD ~/thula && cd ~/thula
   makepkg -si
   ```

   It downloads Thula, checks its fingerprint, and installs it. Nothing is compiled: it takes a few seconds, and asks for your password.
3. Open **Thula** from the launcher.

The first time that it starts, Thula adds its [wave](/docs/dictating/#the-wave) to the bar of Omarchy, and becomes its dictation: the keys of Omarchy start it.

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold **Right Alt** to dictate. You can [choose another key](/docs/dictation-keys/omarchy/).

### If your graphics card is not used

A model on your computer goes through **Vulkan** to use the graphics card. It needs `vulkan-icd-loader`, and the driver of your card: `vulkan-radeon` for AMD, `vulkan-intel` for Intel, `nvidia-utils` for NVIDIA. Without them, Thula works, with the processor.

## Get a new version

Thula [tells you](/docs/updates/) when there is one. Open it, and click **Download it**. Then install the new `PKGBUILD` [as the first one](#install).

The Thula in memory gives its place to the new one by itself, a few seconds later. It waits for the end of a dictation. If the window of Thula is open, close it and open it again.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten. If you have turned the wave off, or chosen another dictation, that stays too.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: they stay in the keyring otherwise.
2. Choose another dictation in the menu of Omarchy: its keys need one.
3. Then:

```bash
omarchy plugin disable toorop.thula
rm -r ~/.config/omarchy/plugins/toorop.thula
sudo pacman -R thula-bin
```

To delete your settings, your words and the downloaded models too:

```bash
rm -r ~/.config/thula ~/.local/share/thula ~/.local/state/thula
rm -f ~/.config/autostart/thula.desktop
```

## Build it from its code

To change Thula, or to have what is not released yet. If the package is installed, remove it first: `sudo pacman -R thula-bin`.

```bash
sudo pacman -S --needed base-devel rust cmake vulkan-headers shaderc spirv-headers
git clone https://github.com/toorop/thula
cd thula
./install.sh
```

The first time, it takes a few minutes. Everything is copied in your home, and nothing in the system. For a new version, run `git pull`, then `./install.sh`, in the same folder. The version before is kept in `~/.local/state/thula/previous`.

To remove it, follow [the same steps](#remove-thula), with this in place of the last line:

```bash
thula quit
rm ~/.local/bin/thula ~/.local/bin/omarchy-dictation-thula
rm -f ~/.config/autostart/thula.desktop ~/.local/share/applications/thula.desktop
rm ~/.local/share/icons/hicolor/scalable/apps/thula.svg
```
