---
title: Another service
description: Add Groq, OpenAI, a server at home or any service that works like OpenAI or Gemini, with its address and its key.
---

Thula does not limit you to the services that it knows. If one works like OpenAI or like Gemini, you can add it, whether it is online or on a machine of your own.

## Add it

1. **Settings**, **Engines**, **Add an engine**, **Another service**.
2. Fill in the page:

   | Field | What to write |
   |---|---|
   | **Name** | The one you like. Thula shows it everywhere |
   | **Address** | The beginning of the address of its API, with `https://` or `http://` |
   | **Model, if you know it** | Leave it empty: Thula finds one |
   | **Key** | Leave it empty if there is none |

3. Under **Made like**, keep **OpenAI**, unless the service works like Gemini.
4. Click **Test**. Thula sends one second of silence, and says which model answered.
5. Once it works, click **Add**. A [profile](/docs/profiles/) is ready: choose another **Model** there if you want, then save it.

**Add** stays grey until the test has passed, so what you add is known to work. If you change something, test again.

The key goes to the [keyring of your computer](/docs/files/#keys). The rest is in the [settings file](/docs/settings-file/#services).

## The models

Most services say which models they have, at `ADDRESS/models`. Thula uses this list twice:

- **When you test without a model.** It keeps those that transcribe, tries the first three by name, and takes the first that works.
- **In your profiles.** Each profile chooses its own **Model** in the list. To compare two of them, make two profiles.

The list often holds everything the service has, chat included, and seldom says what each one is for. Thula then goes by the names: `whisper`, `transcribe`, `voxtral`, `parakeet` and so on. If no name looks right, it shows them all.

If the service has no list, write the name of the model yourself, exactly as its documentation does.

## Groq

[Groq](https://groq.com) runs the Whisper models very fast. Do not mistake it for Grok, which is another company's.

Create a key in the [Groq console](https://console.groq.com/keys), then write:

| Field | Value |
|---|---|
| **Name** | `Groq` |
| **Address** | `https://api.groq.com/openai/v1` |
| **Model** | Empty, or `whisper-large-v3-turbo`, or `whisper-large-v3` |
| **Key** | The one you have just created |
| **Made like** | OpenAI |

The list of their models is in [their documentation](https://console.groq.com/docs/speech-to-text).

## OpenAI

| Field | Value |
|---|---|
| **Name** | `OpenAI` |
| **Address** | `https://api.openai.com/v1` |
| **Model** | Empty, or one of their transcription models |
| **Key** | A key from their platform |
| **Made like** | OpenAI |

## A server of your own

On this computer, or on another one of your network. For example:

| Field | Value |
|---|---|
| **Name** | `My server` |
| **Address** | `http://localhost:8000/v1` |
| **Model** | Empty, or the one that your server has loaded |
| **Key** | Empty, if it asks for none |
| **Made like** | OpenAI |

When the address is `localhost` or `127.0.0.1`, Thula writes **A server on this computer** instead of **Online**. What that server does with your voice then depends on it: some only pass it on to an online service.

:::caution[http or https?]
With `http://`, your voice and your key travel without protection. This is fine on your own computer. For anything that goes through the internet, use `https://`.
:::

## What the service must be able to do

### Made like OpenAI

Thula sends a `multipart/form-data` request to `ADDRESS/audio/transcriptions`, with:

- `file`: the sound, 16 kHz, mono, in **Ogg Opus** or in **WAV**: see [the format of the sound](#the-format-of-the-sound);
- `model`: the one you wrote;
- `language`: its code, such as `fr`, if the profile names a language;
- the key, in `Authorization: Bearer`, if there is one.

It expects JSON with the text in `text`.

The list of the models is optional. It is read at `ADDRESS/models`, as `{"data": [{"id": "..."}]}`.

### Made like Gemini

Thula sends what it sends to Google, to `ADDRESS/interactions`, with the key in `x-goog-api-key`. The [style](/docs/language-and-style/#style) and the vocabulary go with it. This is for a relay in front of Gemini, in a company for example. For Google itself, [Gemini](/docs/engines/gemini/) is simpler.

### The format of the sound

Thula prepares the sound with `ffmpeg`, and sends it in the first of these formats that it can make:

| Format | When | Ten minutes of voice |
|---|---|---|
| **Ogg Opus** | `ffmpeg` is on your computer | About 2.5 MB |
| **WAV** | It is not, which is usual on Windows | About 19 MB |

The words are the same. A WAV is only heavier, so a long dictation takes longer to leave on a slow connection. The service must accept the format that is sent: Groq and OpenAI accept both. In the [logs](/docs/troubleshooting/#send-me-your-logs), when they are **Detailed**, a line says when a WAV is sent.

## Your vocabulary

A service made like OpenAI does not say whether it accepts a list of words, so Thula does not send yours. Your words are still [corrected afterwards](/docs/vocabulary/#how-it-works): add what is misheard next to each word.

## If the test fails

| You read | What to look at |
|---|---|
| *cannot be reached* | The address, your connection, or a server that is not started |
| *HTTP 401* | The key |
| *HTTP 403* | The key, or your connection: some services refuse those that come through a VPN. *Access denied. Please check your network settings*, from Groq, is about the connection. Take another server of the VPN, or leave it |
| *your credit is used up* | Your account there: it needs credit |
| *takes no more from you for now* | A limit of your account. Wait, then test again |
| *HTTP 404* | The address, often `/v1` that is missing, or the name of the model |
| *unreadable answer* | The address leads to a web page, not to an API |
| *does not list its models* | Write the name of the model |
| *no model found that transcribes* | None of the first three worked. Write the name of the right one |
| *an answer without text* | The service does not answer like OpenAI |

If you paste the complete address, with `/audio/transcriptions` at the end, Thula takes that end away by itself.

A server at home may need time to load its model the first time. If the test gives up, try again a little later.

## Change or remove it

To change the model, edit the [profile](/docs/profiles/). To change the address or the key, remove the service and add it again: **Settings**, **Engines**, open it, **Remove**. Thula forgets its address and its key, and removes the profiles that used it, after telling you which.
