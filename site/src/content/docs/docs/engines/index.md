---
title: Choose an engine
searchTitle: Choose a speech to text model, local or online
description: On your computer or online, with a table to decide, and how to add or remove an engine.
ask: choose an engine
---

An **engine** is what turns your voice into text. You need at least one, and you can have as many as you like.

## Which one?

| | Your voice | What you need | Good to know |
|---|---|---|---|
| [**A local model**](/docs/engines/local/) | Stays on this computer | 0.5 to 2.4 GB of disk for the suggested ones, better with a graphics card | Works without internet |
| [**OpenRouter**](/docs/engines/openrouter/) | Sent to OpenRouter, then to the owner of the model | An account | Many models, no key to copy. The simplest online |
| [**Gemini**](/docs/engines/gemini/) | Sent to Google | A key from Google AI Studio | Can leave out the ums, understands dictated punctuation |
| [**Another service**](/docs/engines/another-service/) | Sent to the address you give | Its address, often a key | Groq, OpenAI, or a server of your own |

If you hesitate, the page **Add an engine** marks one as **Recommended for this computer**, from [what your computer can run](/docs/engines/your-computer/#the-recommended-model). Otherwise:

- **Your voice must stay private**: take a local model.
- **Your computer is old or small**: take OpenRouter.
- **You want one of the best online models, such as Gemini**: go directly to its maker. [Some settings do not go through OpenRouter](/docs/engines/openrouter/#what-openrouter-cannot-do).

Nothing beats a test with your own voice, your own words and your own microphone. [Compare them](#compare-them-with-your-voice) with one recording.

## Add an engine

**Settings**, **Engines**, **Add an engine**.

- The **very first** engine is used at once, with a profile named **Default**.
- For the next ones, Thula opens a **profile** that is ready to save. Save it, or leave: the engine stays, and nothing you use changes.
- With [another service](/docs/engines/another-service/) that has several models, the profile opens on their list, even for the very first engine.

An engine that is there already is marked **Added**.

## Use it

The **Engines** page shows what you have. What you *use* is chosen in the [profiles](/docs/profiles/).

If you left before saving its profile, the engine is there, but you cannot choose it to dictate. The page then says *No profile uses it*: open the engine and click **Make a profile**.

## Remove an engine

- A **local model**: **Delete**, in the list of engines. Its file is erased.
- **OpenRouter** and **Gemini**: open the engine, then **Disconnect**. Thula forgets the key.
- **Another service**: open the engine, then **Remove**. Thula forgets its address and its key.

Before anything goes, Thula names the profiles that would go with it. It refuses to remove:

- the engine **in use**: select another profile first;
- the **only** engine left: add another one first.

A key that comes from an [environment variable](/docs/files/#keys), or a model that Thula did not download, is never touched.

## Compare them with your voice

In a terminal:

```bash
thula compare
```

Speak, then press Enter. The same recording goes through **every** engine you have, online ones included, and you see each text with the time it took.

To use a file instead: `thula compare recording.wav`.
