---
title: Local models
searchTitle: Local speech to text models for dictation
description: Download a model once, and your voice never leaves your computer. Which one to take, and how to manage them.
---

A local model runs on your computer. Your voice stays there, and it works without internet.

## Get one

1. **Settings**, **Engines**, **Add an engine**.
2. Under **On this computer**, click **Get** next to the first model: it is the one that is **recommended for this computer**.
3. When it has arrived, a profile opens. Click **Save this profile**.

Three models are suggested, the recommended one first:

| Model | Size | Languages | Why |
|---|---|---|---|
| **Cohere Transcribe 2** | 2.4 GB | 14 | The most accurate here |
| **Cohere Transcribe 2 Nano** | 528 MB | 14 | Small and fast |
| **Parakeet Ultra** | 740 MB | 25 | More languages |

Both Cohere models speak English, French, German, Italian, Spanish, Portuguese, Greek, Dutch, Polish, Chinese, Japanese, Korean, Vietnamese and Arabic.

## All the models

[Which one for your language?](/docs/engines/by-language/) has the best ones for 85 languages.

**All 78 models, by language** opens the complete list. You can:

- **find a model** by its name;
- **choose a language**: only the models that speak it stay, the most accurate first;
- keep **only what runs well on this computer**, which is the case when the page opens.

Each line tells what matters:

| You read | It means |
|---|---|
| *About 4 mistakes in 100 words* | Measured on sentences that were read, in the language you chose |
| *Not measured in Polish* | It speaks this language, but nobody measured how well |
| *slow on this computer* | Less than twice as fast as your voice |
| *too big for this computer* | It does not fit in your memory |
| *6 minutes at most* | It cannot take longer recordings |
| *not for commercial use* | Its licence forbids it: read it before using it at work |

The list and its measures come from [Handy](https://github.com/cjpais/Handy), another dictation application: see the [credits](/docs/credits/).

## What your computer can run

Thula recommends a model from your graphics card, your memory and your processor: [how it decides](/docs/engines/your-computer/).

## Downloads

- They go on when you change page, and **stop when you close the window**. Next time, click **Resume**: what is already there is kept.
- **Cancel** erases what was downloaded.
- If the connection drops, click **Try again**.
- Each file is checked when it arrives. A damaged one is erased.

The models come from [Hugging Face](https://huggingface.co).

## The first dictation is slower

The very first time, your graphics card has to prepare for the model, which can take several seconds. Thula does it **as soon as you choose the model**, without waiting for you to dictate. It may happen again after an update of the driver of your card.

You can dictate during that time. Nothing is lost: your text goes first, and only comes a little later.

After that, the model is loaded when Thula starts, and stays ready.

## Free the memory

A model that is ready takes room: about the size of its file, in the memory of your graphics card. If a game or another application needs it:

- **Settings**, **Engines**, then **Free the memory**, at the top;
- or, in a terminal: `thula unload`.

Thula goes on, and **the model comes back with your next dictation**, while you talk. Refused during a dictation.

If the other application still fills the graphics card at that moment, the model goes to the processor, which is slower, and stays there. The page says so: *on the processor*. Once there is room again, click **Free the memory**: the next dictation goes back to the graphics card.

## Delete a model

- **Settings**, **Engines**, **Delete** next to the model.
- Or delete the last profile that uses it: the model goes with it. Thula says so before, with the size.

## A model of your own

Thula can use any model in the **GGUF** format that [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) can read. There is no button for this yet: put the file in the [models folder](/docs/files/#models), and it appears in **Engines**.
