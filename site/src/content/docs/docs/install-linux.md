---
title: Install on Linux
searchTitle: Install voice dictation on Linux with Omarchy
description: Install Thula on Linux with Omarchy, get a new version, and remove it. What is missing for the other desktops.
ask: install Thula on Linux with Omarchy
---

:::note[With Omarchy only, for now]
On Linux, Thula needs [Omarchy](https://omarchy.org): it goes through it for the dictation keys, for pasting, for the wave and for the notifications. Ubuntu and Debian, [with GNOME](/docs/dictation-keys/gnome/), are being prepared: the dictation, the wave and the keys work there, the package is missing. KDE will follow. There is no package yet: you build Thula from its [code](https://github.com/toorop/thula).
:::

## What you need

```bash
sudo pacman -S --needed base-devel rust cmake vulkan-headers shaderc spirv-headers
```

They are only used to build Thula. The last three are for the graphics card, through Vulkan.

## Install

```bash
git clone https://github.com/toorop/thula
cd thula
./install.sh
```

The first time, it takes a few minutes. The script:

1. builds Thula, and copies it to `~/.local/bin`;
2. adds it to the launcher, with its icon;
3. adds the [wave](/docs/dictating/#the-wave) to the bar of Omarchy;
4. makes Thula the dictation of Omarchy, so that its keys start it;
5. starts it.

Everything is copied: you can then move the folder of the code. Keep it: it is what you update for a new version.

Then [add an engine](/docs/first-dictation/#2-add-an-engine), and hold **Right Alt** to dictate. You can [choose another key](/docs/dictation-keys/omarchy/).

## Get a new version

Thula [tells you](/docs/updates/) when there is one. In the folder of the code:

```bash
git pull
./install.sh
```

It waits for the end of a dictation before it replaces the old version. If the window of Thula is open, close it and open it again.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

The version before is kept in `~/.local/state/thula/previous`. To go back to it:

```bash
thula quit
cp ~/.local/state/thula/previous ~/.local/bin/thula
```

The next dictation starts it.

## Remove Thula

1. If you gave keys to Thula, remove their engines first, in **Settings**, **Engines**: they stay in the keyring otherwise.
2. Choose another dictation in the menu of Omarchy: its keys need one.
3. Then:

```bash
thula quit
omarchy plugin disable toorop.thula
rm -r ~/.config/omarchy/plugins/toorop.thula
rm ~/.local/bin/thula ~/.local/bin/omarchy-dictation-thula
rm -f ~/.config/autostart/thula.desktop ~/.local/share/applications/thula.desktop
rm ~/.local/share/icons/hicolor/scalable/apps/thula.svg
```

To delete your settings, your words and the downloaded models too:

```bash
rm -r ~/.config/thula ~/.local/share/thula ~/.local/state/thula
```
