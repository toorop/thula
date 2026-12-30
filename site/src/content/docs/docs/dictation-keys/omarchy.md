---
title: Keys with Omarchy
searchTitle: Dictation key on Omarchy and Hyprland
description: The dictation keys on Linux with Omarchy, and how to bind another key or a mouse button in Hyprland.
---

Omarchy already has keys for dictation, and Thula answers to them. Hyprland holds them, not Thula, so **Settings**, **Dictation** only says so.

To use another key, or a button of your mouse, bind it to these commands in the settings of Hyprland:

```bash
omarchy-dictation start    # when the key goes down
omarchy-dictation stop     # when it goes up
omarchy-dictation toggle   # or one key for both
```

If your keyboard uses Right Alt to write characters such as `@` or `€`, it starts to record only when it is held alone for a moment.
