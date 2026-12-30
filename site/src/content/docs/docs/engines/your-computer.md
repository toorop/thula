---
title: What your computer can run
searchTitle: Which speech to text model can your computer run?
description: Graphics card or processor, which local model is recommended for your computer, and why.
---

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

## The recommended model

It is the most accurate of the three that gives its text quickly here:

- **with a graphics card**, most often Cohere Transcribe 2;
- **without one**, or with a graphics chip that shares the memory of the computer, Cohere Transcribe 2 Nano;
- **if all of them would be slow**, none: [OpenRouter](/docs/engines/openrouter/) is recommended instead, further down the page. Your voice then goes online, so it is up to you.

It is only advice: every model can be downloaded, and you can have several. Thula does not look at your language for this. If yours is not among the 14 of Cohere, take Parakeet Ultra, or look for it in [all the models](/docs/engines/local/#all-the-models).

What Thula has found is also in **All models**, under **Only what runs well on this computer**: the name of the card and its memory, or *No graphics card*.

On Windows and Linux, the card is used through **Vulkan**, which comes with the drivers of NVIDIA, AMD and Intel. There is nothing else to install. If your card is not found, update its driver, then quit Thula and start it again.

**On a Mac with an Apple chip** (M1 and later), the graphics part of the chip is used, through Metal. **On a Mac with an Intel processor**, Thula always uses the processor, even if there is a graphics card: the engine writes false texts with the cards of these Macs. Take Cohere Transcribe 2 Nano there, or a service online.
