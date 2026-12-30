---
title: Local models
description: Download a model once, and your voice never leaves your computer. Which one to take, and what your machine can run.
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

Thula looks at your graphics card, your memory and your processor. It is an estimate, on the careful side: **only a real dictation tells for sure**.

- **With a graphics card**, a model runs well as long as it fits in the memory of the card. Count the size of the file, plus about 1 GB.
- **If the card is too small**, Thula uses the processor instead.
- **Without a graphics card**, take a small model such as Cohere Transcribe 2 Nano.

The page **Add an engine** says, with a small picture, what will run the models that it suggests:

| You read | It means |
|---|---|
| **Runs on your graphics card** | With its name and its memory. The text comes almost at once, even with a big model |
| **Runs on your processor** | *No graphics card was found*, or yours is too small for these models |

If only one of them is too big for the card, *on the processor* is written next to it.

### The recommended model

It is the most accurate of the three that gives its text quickly here:

- **with a graphics card**, most often Cohere Transcribe 2;
- **without one**, or with a graphics chip that shares the memory of the computer, Cohere Transcribe 2 Nano;
- **if all of them would be slow**, none: [OpenRouter](/docs/engines/openrouter/) is recommended instead, further down the page. Your voice then goes online, so it is up to you.

It is only advice: every model can be downloaded, and you can have several. Thula does not look at your language for this. If yours is not among the 14 of Cohere, take Parakeet Ultra, or look for it in [all the models](#all-the-models).

What Thula has found is also in **All models**, under **Only what runs well on this computer**: the name of the card and its memory, or *No graphics card*.

On Windows and Linux, the card is used through **Vulkan**, which comes with the drivers of NVIDIA, AMD and Intel. There is nothing else to install. If your card is not found, update its driver, then quit Thula and start it again.

**On a Mac with an Apple chip** (M1 and later), the graphics part of the chip is used, through Metal. **On a Mac with an Intel processor**, Thula always uses the processor, even if there is a graphics card: the engine writes false texts with the cards of these Macs. Take Cohere Transcribe 2 Nano there, or a service online.

## Downloads

- They go on when you change page, and **stop when you close the window**. Next time, click **Resume**: what is already there is kept.
- **Cancel** erases what was downloaded.
- If the connection drops, click **Try again**.
- Each file is checked when it arrives. A damaged one is erased.

The models come from [Hugging Face](https://huggingface.co).

## The first dictation is slower

The first time, your graphics card has to prepare for the model, which can take a few seconds. After that, the model is loaded when Thula starts, and stays ready.

## Delete a model

- **Settings**, **Engines**, **Delete** next to the model.
- Or delete the last profile that uses it: the model goes with it. Thula says so before, with the size.

## A model of your own

Thula can use any model in the **GGUF** format that [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) can read. There is no button for this yet: put the file in the [models folder](/docs/files/#models), and it appears in **Engines**.
