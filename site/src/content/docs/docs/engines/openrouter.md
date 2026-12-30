---
title: OpenRouter
searchTitle: Dictate with OpenRouter models
description: Many online models with a single account, connected in one click, without any key to copy.
---

[OpenRouter](https://openrouter.ai) gives access to many models with a single account. It is the simplest way to dictate online.

## Connect

1. **Settings**, **Engines**, **Add an engine**, **OpenRouter**.
2. Your browser opens. Sign in, or create an account, then accept.
3. Go back to Thula. A profile is ready: choose its **Model**, then click **Save this profile**.

There is no key to copy: OpenRouter gives Thula one of its own, which goes to the [keyring of your computer](/docs/files/#keys).

You pay OpenRouter directly for what you use. On its site, you can set a limit to that key, or revoke it.

From a terminal, `thula connect` does the same.

## Choose a model

Each profile has its own model. To compare two of them, make two profiles.

In **Settings**, **Engines**, **OpenRouter**, you see them all. The **heart** makes one a favorite: favorites are shown first, there and in the profiles.

## Your vocabulary

Some models accept a list of words. Thula then sends the most recent ones, as many as the model takes. With the others, your words are [corrected afterwards](/docs/vocabulary/#how-it-works), on your computer.

## What OpenRouter cannot do

OpenRouter is the simplest, not the most complete. Depending on the model and on who runs it, some settings disappear, and nothing says so.

The best example is **Gemini**: with a key from Google, you choose between a tidy text and word for word. Through OpenRouter, this choice has no effect, so Thula does not show it.

**For a model of this level, [connect directly to its maker](/docs/engines/gemini/).**

## Disconnect

**Settings**, **Engines**, **OpenRouter**, **Disconnect**. Thula forgets the key and removes the profiles that needed it, after telling you which. To make the key useless everywhere, revoke it on the site of OpenRouter too.
