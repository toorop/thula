---
title: The vocabulary file
description: Manage your words from a terminal or in vocabulary.toml, and what happens when there is a mistake in it.
ask: add words to my vocabulary in Thula
---

## From a terminal

```bash
thula vocab                                  # the list
thula vocab add Omarchy homarchy "au marché" # a word, and what is heard instead
thula vocab remove Omarchy
thula vocab import                           # what was found on this computer
thula vocab import handy
```

## The file

Everything is in `vocabulary.toml`, [next to the settings](/docs/files/). You can edit it, comments are kept:

```toml
words = [
    "Omarchy",
    "Three.js", # with a dot
]

[heard]
Omarchy = ["homarchy", "au marché"]

[replace]
"three js" = "Three.js"
```

| Part | What it holds |
|---|---|
| `words` | The words to know |
| `[heard]` | For each word, what is heard instead |
| `[replace]` | The same, the other way round: what is heard, then what to write |

It can be large: with 50,000 words, reading and correcting still take less than a tenth of a second.

### A mistake in the file

A missing comma does not stop you. Thula tells you once, with the number of the line, and goes on with the **last good version**.

Click the notification, or open Thula and go to **Vocabulary**:

- **Open the file** lets you correct it. On Windows, it opens in the program that you have chosen for `.toml` files, or else in Notepad.
- **Use the last good version** goes back to it. The file with the mistake is kept next to it, as `vocabulary.mistake-1.toml`, because your last words may be in it.
