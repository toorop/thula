---
title: Another service
searchTitle: Dictate with any OpenAI compatible service
description: Add any service that works like OpenAI or Gemini, online or at home, with its address and its key.
---

Thula does not limit you to the services that it knows. If one works like OpenAI or like Gemini, you can add it, whether it is online or on a machine of your own.

## Ready to copy

| Service | What it is |
|---|---|
| [Groq](/docs/engines/groq/) | The Whisper models, very fast |
| [OpenAI](/docs/engines/openai/) | The models of OpenAI, with your own account |
| [A server of your own](/docs/engines/own-server/) | On this computer, or on another one of your network |
| Any other | Check that it [can do what Thula needs](/docs/engines/service-format/), then follow this page |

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

## Your vocabulary

A service made like OpenAI does not say whether it accepts a list of words, so Thula does not send yours. Your words are still [corrected afterwards](/docs/vocabulary/#how-it-works): add what is misheard next to each word.

## Change or remove it

To change the model, edit the [profile](/docs/profiles/). To change the address or the key, remove the service and add it again: **Settings**, **Engines**, open it, **Remove**. Thula forgets its address and its key, and removes the profiles that used it, after telling you which.

## If the test fails

The message says why: [what each one means](/docs/engines/service-errors/).
