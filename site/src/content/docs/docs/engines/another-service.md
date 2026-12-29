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
   | **Key** | Leave it empty if there is none |

3. Under **Made like**, keep **OpenAI**, unless the service works like Gemini.
4. Click **Test**. Thula sends one second of silence, to be sure that you can dictate with it.
5. Click **Add**. A [profile](/docs/profiles/) opens, with the list of the models if there are several.
6. Choose the **Model**, then click **Save this profile**.

This page is only about reaching the service. Which model to use is a matter of [profile](#the-models), so that you can have several with the same service and the same key.

If a **Model** field appears after the test, the service does not say which models it has: write the name of one, exactly as its documentation does, then test again.

If this is your very first engine, its profile, **Default**, is saved already, with a model that works. Choose another one if you want, then save.

**Add** stays grey until the test has passed, so what you add is known to work. If you change something, test again.

The key goes to the [keyring of your computer](/docs/files/#keys). The rest is in the [settings file](/docs/settings-file/#services).

### Only once

The same address with the same key is the same service: Thula refuses to add it twice, and tells you the name of the one that you have. To use another of its models, make a new [profile](/docs/profiles/#make-one) with it.

These are not the same, and can be added next to each other:

- the same address with **another key**: your own account and the one of your company, for example;
- the same key at **another address**.

The key is only compared with those in the keyring of your computer. Thula never shows it.

## The models

Most services say which models they have, at `ADDRESS/models`. Thula uses this list twice:

- **For the test.** It keeps those that transcribe, tries the first three in alphabetical order, and stops at the first that works. The new profile begins with that one. This is only a start, not advice.
- **In your profiles.** Each profile chooses its own **Model** in the list. To compare two of them, make two profiles. The one that you choose there is not tested: if it does not work, your next dictation says why.

The list often holds everything the service has, chat included, and seldom says what each one is for. Thula then goes by the names: `whisper`, `transcribe`, `voxtral`, `parakeet` and so on. If no name looks right, it shows them all.

If the service has no list, or if none of the first three works, the **Model** field appears after the test. The name that you write there is the one that your profile uses. It goes away if you change the address.

## Groq

[Groq](https://groq.com) runs the Whisper models very fast. Do not mistake it for Grok, which is another company's.

Create a key in the [Groq console](https://console.groq.com/keys), then write:

| Field | Value |
|---|---|
| **Name** | `Groq` |
| **Address** | `https://api.groq.com/openai/v1` |
| **Key** | The one you have just created |
| **Made like** | OpenAI |

Then choose the model in the profile. It begins with `whisper-large-v3`. Groq gives these figures for the two:

| Model | Errors | An hour of voice |
|---|---|---|
| `whisper-large-v3` | 10.3% of the words | $0.111 |
| `whisper-large-v3-turbo` | 12% of the words | $0.04 |

Both are so fast that you will hardly see a difference in a dictation. These figures are those of December 2026: the current ones are in [their documentation](https://console.groq.com/docs/speech-to-text).

## OpenAI

| Field | Value |
|---|---|
| **Name** | `OpenAI` |
| **Address** | `https://api.openai.com/v1` |
| **Key** | A key from their platform |
| **Made like** | OpenAI |

## A server of your own

On this computer, or on another one of your network. For example:

| Field | Value |
|---|---|
| **Name** | `My server` |
| **Address** | `http://localhost:8000/v1` |
| **Key** | Empty, if it asks for none |
| **Made like** | OpenAI |

If your server does not list its models, a **Model** field appears after the test: write the one that it has loaded.

When the address is `localhost` or `127.0.0.1`, Thula writes **A server on this computer** instead of **Online**. What that server does with your voice then depends on it: some only pass it on to an online service.

:::caution[http or https?]
With `http://`, your voice and your key travel without protection. This is fine on your own computer. For anything that goes through the internet, use `https://`.
:::

## What the service must be able to do

### Made like OpenAI

Thula sends a `multipart/form-data` request to `ADDRESS/audio/transcriptions`, with:

- `file`: the sound, 16 kHz, mono, in **Ogg Opus** or in **WAV**: see [the format of the sound](#the-format-of-the-sound);
- `model`: the one of the profile;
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
| *does not list its models* | Write the name of one in the **Model** field that has just appeared |
| *no model found that transcribes* | None of the first three worked. Write the name of the right one in the **Model** field that has just appeared |
| *already has this address and this key* | Nothing is broken: you have this service already. Make a new profile with it to use another model |
| *an answer without text* | The service does not answer like OpenAI |

If you paste the complete address, with `/audio/transcriptions` at the end, Thula takes that end away by itself.

A server at home may need time to load its model the first time. If the test gives up, try again a little later.

## Change or remove it

To change the model, edit the [profile](/docs/profiles/). To change the address or the key, remove the service and add it again: **Settings**, **Engines**, open it, **Remove**. Thula forgets its address and its key, and removes the profiles that used it, after telling you which.
