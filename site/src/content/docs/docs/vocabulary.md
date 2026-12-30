---
title: Vocabulary
description: Teach Thula your names and technical words, correct what is misheard, and import what other applications know.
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
