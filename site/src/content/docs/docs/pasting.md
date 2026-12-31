---
title: Pasting and the clipboard
description: How the text gets to your cursor, why your clipboard is left as it was, and the two cases where it is not.
---

To write in any application, Thula pastes: it copies the text, presses the paste keys for you, then **puts back what you had copied**.

So you can take a screenshot, dictate a sentence, then paste your screenshot. Pictures, files and formatted text all come back as they were.

## When the text stays in the clipboard

In two cases, the text would be lost. It then takes the place of what you had copied, and you can paste it yourself:

- **Nobody took it.** No field was active. Thula waits for 3 seconds before it decides so.
- **You have changed window** since you began to talk. The text is still pasted in the window you are in now, but Thula cannot know if that is where you wanted it.

It is also in your [last texts](/docs/last-texts/).

If you copy something yourself while Thula pastes, your copy is kept.

## With GNOME

GNOME lets no program press the paste keys. Thula goes through its input methods instead, the part that writes Chinese or Japanese, and **your clipboard is not touched at all**.

- **No field was active**: a notification says so, and the text is in your [last texts](/docs/last-texts/).
- **In a terminal**, a dictated new line becomes a space: it would run the command.

## Clipboard histories

Dictated texts are marked as confidential, the way password managers do. A clipboard history that respects this mark, as the one of Omarchy does, does not keep them.

On a Mac, they are not sent to your other Apple devices either, as what you copy yourself is.

## Where it does not work

- **On a Mac, without the permission** named [Accessibility](/docs/install-mac/#what-macos-asks): Thula cannot press the keys. A notification says so, and the text is in the clipboard.
- **In the window of a virtual machine or of a remote desktop**, a `v` may be written instead of your text. The text is in the clipboard all the same: press Ctrl + V, or Cmd + V on a Mac.

## A process that stays

On Linux, after a dictation, you may see a small process named `thula paste`. This is normal. On Wayland, whoever copies something must stay there to hand it over, so Thula keeps your old clipboard available. It leaves when you copy something else.
