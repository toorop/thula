# Icons

- `app.svg`: the application, from 48 pixels up.
- `small.svg`: 16 to 32 pixels, such as the tab of a browser.
- `app.rgba`: the raw pixels of `app.svg`, 64 by 64, for the window.
- `app.png`: the same picture, for the notifications of Windows. After a change:

```bash
rsvg-convert -w 64 -h 64 app.svg -o app.png
rsvg-convert -w 64 -h 64 app.svg | magick - -depth 8 RGBA:app.rgba
```

The icon in the bar has one color and is in `crates/thula/src/tray.rs`.
