<p align="center">
  <a href="https://thula.dppst.com"><img src="crates/thula-window/icons/app.svg" alt="The icon of Thula: the rune ansuz" width="96" height="96"></a>
</p>

<h1 align="center">Thula</h1>

<p align="center">
  <strong>Voice dictation for Linux, Windows and Mac, with the model of your choice:<br>on your computer, or online with your own key.</strong>
</p>

<p align="center">
  <a href="https://thula.dppst.com"><strong>Website</strong></a> ·
  <a href="https://thula.dppst.com/#get">Download</a> ·
  <a href="https://thula.dppst.com/docs/">Documentation</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

<p align="center">
  <a href="https://github.com/toorop/thula/releases/latest"><img src="https://img.shields.io/github/v/release/toorop/thula?label=release&labelColor=1e1e1e&color=a9e6bd" alt="The last version"></a>
  <a href="https://github.com/toorop/thula/releases"><img src="https://img.shields.io/github/downloads/toorop/thula/total?label=downloads&labelColor=1e1e1e&color=a9e6bd" alt="How many downloads"></a>
  <a href="https://github.com/toorop/thula/actions/workflows/linux.yml"><img src="https://img.shields.io/github/actions/workflow/status/toorop/thula/linux.yml?branch=linux&label=linux&labelColor=1e1e1e" alt="The last build for Linux"></a>
  <a href="https://github.com/toorop/thula/actions/workflows/mac.yml"><img src="https://img.shields.io/github/actions/workflow/status/toorop/thula/mac.yml?branch=mac&label=mac&labelColor=1e1e1e" alt="The last build for Mac"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL%20v3-a9e6bd?labelColor=1e1e1e" alt="License: GPL v3"></a>
</p>

> In Old Norse, a *thula* is a spoken poem. The next one is yours.

**You hold a key, you talk, you let go: the text is written where your cursor is.** In a mail, a chat, a terminal, a code editor.

- **On your computer or online**: 78 models to download, or a service such as OpenRouter, Gemini or Groq. You go from one to another in a click.
- **Your words**: a vocabulary for your names and technical words, with what is misheard instead of them.
- **Discreet**: your clipboard comes back as it was, and your speakers go silent while you talk.
- **Nothing is lost**: if something fails, the recording is kept, and can be tried again.
- **Nothing else**: no account, no notes, no meetings. Free, with nothing locked.

## Install it

**[Download it](https://thula.dppst.com/#get)**, or follow the guide of your system:

| System | |
|---|---|
| [Windows](https://thula.dppst.com/docs/install-windows/) | Any 64-bit Windows |
| [macOS](https://thula.dppst.com/docs/install-mac/) | With an Apple chip or an Intel processor. Signed, and checked by Apple |
| [Omarchy](https://thula.dppst.com/docs/install-linux/) | With its bar and its dictation keys |
| [Ubuntu and Debian](https://thula.dppst.com/docs/install-ubuntu/) | Ubuntu 26.04 or Debian 13, with GNOME |
| [Arch Linux](https://thula.dppst.com/docs/install-arch/) | With GNOME |

Then [your first dictation](https://thula.dppst.com/docs/first-dictation/) takes a few minutes. The whole documentation is on [thula.dppst.com](https://thula.dppst.com/docs/), and [CHANGELOG.md](CHANGELOG.md) tells what each version changes.

## Take part

- **Something does not work?** [Tell us](https://github.com/toorop/thula/issues/new?template=bug.yml).
- **You have an idea?** [Ask first](https://github.com/toorop/thula/issues/new?template=idea.yml), before you write any code: Thula wants to stay simple, and a new feature that nobody has agreed on is closed. See [CONTRIBUTING.md](CONTRIBUTING.md).
- **You like it?** One person makes it, in their free time. A small donation helps: [by card](https://donate.stripe.com/9B69ATe2p5kp2ye7CL9ws00) or on [Ko-fi](https://ko-fi.com/dppst).

**What follows is for who reads the code, or changes it.**

## The code

| Folder | What is in it |
|---|---|
| `crates/thula-core` | Engines, vocabulary, settings, corrections. Nothing that belongs to one system |
| `crates/thula` | The `thula` command, and the program kept in memory that records and pastes. What belongs to one system is in `src/linux`, `src/windows` or `src/macos`; what the last two share is in `src/shared` |
| `crates/thula-window` | The window |
| `plugin/` | The wave at the bottom of the window dictated into, for the bar of Omarchy |
| `extension/` | The same wave for GNOME, and Right Alt as a key to hold |
| `packaging/linux/` | What makes the packages for Debian, Ubuntu, Arch Linux and Omarchy, the launcher entry, and the small command that Omarchy calls |
| `packaging/windows/`, `packaging/macos/` | What makes the installer of each |
| `packaging/release.sh` | What gathers a version for the three systems, checks it and publishes it |
| `site/` | The site: the home page, and the documentation |

## What happens when you dictate, on Omarchy

1. You hold the dictation key. Omarchy reads `~/.config/omarchy/defaults/dictation`, which holds `thula`, and calls `omarchy-dictation-thula`, which calls `thula start`.
2. Thula records. If it was not in memory, this launches it.
3. You release the key. The sound goes to the engine in use, and the text is pasted.

## On GNOME

The key comes from the "global shortcuts" of the portal (`linux/portal.rs`), which wants a `com.dppst.thula.desktop` file to be installed: the package has it. The text is written through IBus (`linux/ibus.rs`): GNOME gives a program neither the paste keys nor the clipboard.

The wave and Right Alt need the extension (`linux/shell.rs`). The package has it too. To try a change, copy it, start Thula, which turns it on, then log out and log in: GNOME only reads the code of an extension when the session opens, so do it again after each change.

```bash
cp -rT extension ~/.local/share/gnome-shell/extensions/thula@dppst.com
```

## Install your own build, on Omarchy

```bash
./install.sh
```

It builds Thula and copies it: working in this folder changes nothing to the one in use. Run it again for each new version. The previous one is kept in `~/.local/state/thula/previous`. If you have the package, remove it first: `sudo pacman -R thula-bin`.

## Build the packages for Linux

```bash
packaging/linux/build.sh
```

Run it on Debian 13 or in a container of it. It makes `target/deb/thula_amd64.deb`, and the `PKGBUILD` that puts the same files on Arch Linux and Omarchy. The beginning of the script says what it needs. The engine is then built for all the processors (`--features portable`), and not for the one of this computer. GitHub builds them for each change of the `linux` branch, then installs them on Debian 13, Ubuntu 26.04 and Arch Linux, with `check.sh`: `.github/workflows/linux.yml`.

## Build, on a Mac

```bash
packaging/macos/build.sh
```

It makes `target/macos/Thula.app` and a disk image, and needs Rust, CMake and the command line tools of Xcode. GitHub builds both kinds of Mac for each change of the `mac` branch: `.github/workflows/mac.yml`.

## The site

```bash
cd site && npm install && npm run dev
```

A change comes with its page and its line in `CHANGELOG.md`, in the same commit. The changelog of the site is made from that file, and the tables of the models by language from `crates/thula-core/catalog/handy.json`.

`npm run pictures` makes the picture for sharing and the icons again. `wrangler dev`, after a build, runs the site as on Cloudflare, with `worker.js`, which gives Markdown to the assistants that ask for it. `wrangler deploy` puts it online.

## Remove your own build, on Omarchy

Choose another dictation in the menu of Omarchy first: the dictation keys need one. Then:

```bash
thula quit
omarchy plugin disable toorop.thula
rm -r ~/.config/omarchy/plugins/toorop.thula
rm ~/.local/bin/thula ~/.local/bin/omarchy-dictation-thula
rm -f ~/.config/autostart/thula.desktop ~/.local/share/applications/thula.desktop
rm ~/.local/share/icons/hicolor/scalable/apps/thula.svg
```

Your settings, your words and your models stay in `~/.config/thula`, `~/.local/share/thula` and `~/.local/state/thula`. Your keys stay in the keyring of the system.

## Licence

[GPL v3](LICENSE). What Thula contains from others keeps its own licence: see the [credits](https://thula.dppst.com/docs/credits/). `packaging/licences.sh` gathers their texts for the installers.
