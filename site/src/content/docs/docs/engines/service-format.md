---
title: What a service must do
description: The requests that Thula sends to a service, the answer that it expects, and the format of the sound.
---

For those who run a server, or want to know whether a service works with Thula before they pay for it.

## Made like OpenAI

Thula sends a `multipart/form-data` request to `ADDRESS/audio/transcriptions`, with:

- `file`: the sound, 16 kHz, mono, in **Ogg Opus**: see [the format of the sound](#the-format-of-the-sound);
- `model`: the one of the profile;
- `language`: its code, such as `fr`, if the profile names a language;
- the key, in `Authorization: Bearer`, if there is one.

It expects JSON with the text in `text`.

The list of the models is optional. It is read at `ADDRESS/models`, as `{"data": [{"id": "..."}]}`.

## Made like Gemini

Thula sends what it sends to Google, to `ADDRESS/interactions`, with the key in `x-goog-api-key`. The [style](/docs/language-and-style/#style) and the vocabulary go with it. This is for a relay in front of Gemini, in a company for example. For Google itself, [Gemini](/docs/engines/gemini/) is simpler.

## The format of the sound

Thula compresses the sound itself before it sends it, on every system. There is nothing to install.

| | |
|---|---|
| **Format** | Opus in an Ogg file, `audio/ogg`, 32 kb/s, 16 kHz, mono |
| **Ten minutes of voice** | About 2.5 MB, instead of 19 MB |

It is made for the voice: the engine hears the same words, and a long dictation leaves much faster. The service must accept this format, as Groq and OpenAI do. A [local model](/docs/engines/local/) hears the sound as it was recorded.
