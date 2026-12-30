# Icons

- `app.svg`: the application, from 48 pixels up.
- `small.svg`: 16 to 32 pixels, such as the tab of a browser.
- `app.rgba`: the raw pixels of `app.svg`, 64 by 64, for the window.
- `app.png`: the same picture, for the notifications of Windows. After a change:

```bash
rsvg-convert -w 64 -h 64 app.svg -o app.png
rsvg-convert -w 64 -h 64 app.svg | magick - -depth 8 RGBA:app.rgba
```

- `app.ico`: both drawings in every size, for the file of the program on Windows:

```bash
for s in 16 20 24 32; do rsvg-convert -w $s -h $s small.svg -o /tmp/$s.png; done
for s in 40 48 64 128 256; do rsvg-convert -w $s -h $s app.svg -o /tmp/$s.png; done
magick /tmp/{16,20,24,32,40,48,64,128,256}.png app.ico
```

- `packaging/macos/Thula.icns`: the same two drawings for macOS, with the margin that it wants around them.

The icon in the bar has one color and is in `crates/thula/src/linux/tray.rs`. `bar.rgba` is the same drawing in black, 32 by 32, for macOS, which paints it itself and shows it half as large.
