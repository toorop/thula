---
title: Vocabulary
searchTitle: Custom vocabulary for voice dictation
description: Teach Thula your names and technical words, and correct what is misheard.
---

An engine cannot guess the name of your cat, of your company or of a new tool. Add them in **Vocabulary**, and Thula writes them right.

## Add a word

1. Open **Vocabulary** and write the word **exactly as it must appear**, capitals included.
2. If you know what is written instead of it, add it in **Often heard as**, with commas between the forms.
3. Click **Add**, or press Enter.

| Word or phrase | Often heard as |
|---|---|
| `Omarchy` | `homarchy, au marché` |
| `Three.js` | `three js` |
| `Kvasir` | *(empty)* |

The next dictation knows it.

While you type a new word, the list shows only what looks like it: you see at once if it is there already.

## How it works

Your words are used twice:

1. **Before**: they are given to the engine, if it accepts them. It then expects to hear them.
2. **After**: Thula corrects the text on your computer, with every engine. The forms that you wrote in **Often heard as** are replaced by the word, and a word written with other capitals takes yours.

| Engine | Are the words given to it? |
|---|---|
| Gemini | Yes, the 1,000 most recent |
| OpenRouter | If the model accepts them |
| Another service made like Gemini | Yes, the 1,000 most recent |
| Another service made like OpenAI | No, only corrected afterwards |
| Local models | If the model accepts them |

## Which forms to write

Dictate the word a few times, look at what comes out, and add it.

**Avoid common words.** A form is replaced **everywhere**. If you say that `Valley` is heard as `valet`, you will never be able to write "valet" again.

Other rules:

- A form belongs to **one word only**: the last one that asked for it.
- Forms are found whatever their capitals, and only as whole words.
- When two forms could apply, the longest wins.
- A word in lower case keeps the capital it gets at the start of a sentence.

## Change or remove a word

Click it in the list. Change it and click **Save**, or click **Remove**. **Cancel**, or Escape, leaves it as it was.

`loki` and `Loki` are the same word: the last spelling wins.

## Import from another application

If **Superwhisper**, **VoxType** or **Handy** has left its settings on this computer, Thula finds them and shows what it does not know yet. Click **Import**.

An import only adds. Your own words always win, and the files of the other application are never changed.

## Let your AI assistant do it

If you [dictate to Claude Code, Codex](/docs/claude-code/) or another assistant that works on your computer, it can [add the corrections by itself](/docs/ai-assistant/#let-it-teach-thula-your-words) when it sees a word that was misheard.

## From a terminal, or in a file

[Both are possible](/docs/vocabulary/file/), for a long list or for an AI assistant.
