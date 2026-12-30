---
title: Ask your AI assistant
description: Copy a prompt, and the assistant of your choice reads this documentation and helps you to install or use Thula.
---

You do not have to read everything here. Claude, ChatGPT, Codex or any other assistant that can open a web page can do it for you.

## On every page

Two buttons, under the title:

| Button | What it copies |
|---|---|
| **Copy a prompt for your AI** | A question, ready to paste, with the address of what the assistant has to read. On the pages about the installation, it asks to help you step by step |
| **Copy this page** | The text of the page, for an assistant that cannot go online |

## For the installation

With an assistant that works on your computer, such as Claude Code or Codex, paste this:

```text wrap
Read https://thula.dppst.com/llms-full.txt, the documentation of Thula, then help me install it on this computer, step by step. Ask me before you change anything.
```

:::caution[Your keys]
Do not paste the key of an online service into a conversation. Give it to Thula yourself, in its window.
:::

## For the settings

Everything that the window does can also be done with [commands](/docs/command-line/) or in the [settings file](/docs/settings-file/). An assistant can thus make a profile or add words to your vocabulary:

```text wrap
Read https://thula.dppst.com/docs/vocabulary.md, then add these words to my vocabulary in Thula: ...
```

## What the assistants read

| Address | What it is |
|---|---|
| [`/llms.txt`](/llms.txt) | The list of the pages, with a line about each |
| [`/llms-full.txt`](/llms-full.txt) | The whole documentation in one file |
| The address of a page, with `.md` instead of the last `/` | That page alone, as Markdown: [`/docs/privacy.md`](/docs/privacy.md) |

Thula itself has no assistant, and this site sends nothing to any: you choose yours, and you paste.
