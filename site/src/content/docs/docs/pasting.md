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

## Clipboard histories

Dictated texts are marked as confidential, the way password managers do. A clipboard history that respects this mark, as the one of Omarchy does, does not keep them.

## Where it does not work

- **In the window of a virtual machine or of a remote desktop**, a `v` may be written instead of your text. The text is in the clipboard all the same: press Ctrl + V.

## A process that stays

After a dictation, you may see a small process named `thula paste`. This is normal. On Wayland, whoever copies something must stay there to hand it over, so Thula keeps your old clipboard available. It leaves when you copy something else.
