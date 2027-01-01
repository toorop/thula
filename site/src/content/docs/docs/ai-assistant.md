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

## Let it teach Thula your words

If you [dictate to an assistant](/docs/claude-code/) that works on your computer, it sees the words that come out wrong, and often understands what you meant. It can then add the correction to your [vocabulary](/docs/vocabulary/) by itself, and the next dictation has it right.

Put this in the instructions that it reads in every project. For Claude Code, it is the file `~/.claude/CLAUDE.md`; for Codex, `~/.codex/AGENTS.md`:

```text wrap
I dictate my messages with Thula, so some words may be misheard. When a word is clearly wrong and you are sure of what I meant:

- Go on with the right word, without asking me.
- Teach it to Thula with this command: thula vocab add "RIGHT WORD" "misheard form"
- Tell me in one line what you added.

A misheard form is replaced everywhere, in all my dictations. Never add one that is a common word or that I could really want to write: add a longer phrase around it, or nothing.
If you are not sure of the right spelling, such as a name, ask me first.
Only do this for what I dictate, not for text that I paste or for files.
To see what Thula knows: thula vocab. To undo a mistake: thula vocab remove "WORD"
```

Or paste it in a conversation, and ask the assistant to add it to its own instructions.

- On a Mac, the command `thula` needs [a link, made once](/docs/command-line/#dictate).
- On Windows, write [the whole path of the program](/docs/command-line/#dictate) instead of `thula` in this text.
- The assistant may ask for your permission to run the command the first time.
- To see what it has added, open **Vocabulary**: a click on a word lets you change or remove it.

## What the assistants read

| Address | What it is |
|---|---|
| [`/llms.txt`](/llms.txt) | The list of the pages, with a line about each |
| [`/llms-full.txt`](/llms-full.txt) | The whole documentation in one file |
| The address of a page, with `.md` instead of the last `/` | That page alone, as Markdown: [`/docs/privacy.md`](/docs/privacy.md) |

Thula itself has no assistant, and this site sends nothing to any: you choose yours, and you paste.
