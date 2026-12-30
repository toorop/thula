# Thula

Voice dictation, with the model of your choice: an online service with your own key, or a model that runs on your computer. In Old Norse, a thula is a spoken poem. The next one is yours.

It works on Linux with Omarchy, on Windows and on macOS. The first public version is being prepared: `CHANGELOG.md` tells what it does so far.

The documentation is on [thula.dppst.com](https://thula.dppst.com/docs/). Something does not work, or you have an idea? See [CONTRIBUTING.md](CONTRIBUTING.md), before you write any code.

## The code

| Folder | What is in it |
|---|---|
| `crates/thula-core` | Engines, vocabulary, settings, corrections. Nothing that belongs to one system |
| `crates/thula` | The `thula` command, and the program kept in memory that records and pastes. What belongs to one system is in `src/linux`, `src/windows` or `src/macos`; what the last two share is in `src/shared` |
| `crates/thula-window` | The window |
| `plugin/` | The wave at the bottom of the window dictated into, for the bar of Omarchy |
| `packaging/linux/` | The launcher entry, and the small command that Omarchy calls |
| `packaging/windows/`, `packaging/macos/` | What makes the installer of each |
| `site/` | The site: the home page, and the documentation |

## What happens when you dictate, on Omarchy

1. You hold the dictation key. Omarchy reads `~/.config/omarchy/defaults/dictation`, which holds `thula`, and calls `omarchy-dictation-thula`, which calls `thula start`.
2. Thula records. If it was not in memory, this launches it.
3. You release the key. The sound goes to the engine in use, and the text is pasted.

## Install, on Omarchy

```bash
./install.sh
```

It builds Thula and copies it: working in this folder changes nothing to the one in use. Run it again for each new version. The previous one is kept in `~/.local/state/thula/previous`.

## Build, on a Mac

```bash
packaging/macos/build.sh
```

It makes `target/macos/Thula.app` and a disk image, and needs Rust, CMake and the command line tools of Xcode. GitHub builds both kinds of Mac for each change of the `mac` branch: `.github/workflows/mac.yml`.

## The site

```bash
cd site && npm install && npm run dev
```

A change comes with its page and its line in `CHANGELOG.md`, in the same commit. The changelog of the site is made from that file.

`npm run pictures` makes the picture for sharing and the icons again. `wrangler dev`, after a build, runs the site as on Cloudflare, with `worker.js`, which gives Markdown to the assistants that ask for it. The site is closed to the search engines until `PUBLIC` is `true` in `src/lib/launch.mjs`.

## Uninstall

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
