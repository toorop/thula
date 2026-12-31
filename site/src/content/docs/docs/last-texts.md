---
title: Last texts
description: Find again what you have just dictated, copy it in a click, or ask Thula not to remember anything.
---

Thula remembers your **last 12 texts**. It is useful when no field was active, or when you want to paste the same text elsewhere.

## Copy one

Open the window. The last three are at the top of **Home**. A click **copies the whole text and closes the window**: you only have to paste.

**Show all** shows them all, in full.

From a terminal:

```bash
thula history          # the list, the newest first
thula history copy 2   # copy the second one, whole
thula history clear    # forget them all
```

With GNOME, only a window can copy: use the one of Thula instead of `thula history copy`.

## In memory only

They are **never written to the disk**. They are gone when Thula stops, when a new version starts, or when the computer is turned off.

## Do not remember anything

**Settings**, **App**, then click **Remember the last texts** to turn it off. The texts that are already there go with the next dictation. To forget them at once: `thula history clear`.

With GNOME, one exception: a recording that you [try again](/docs/dictating/#if-something-fails) puts its text there, until the next dictation. Only the window can copy it.
