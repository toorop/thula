---
title: Profiles
description: An engine, a language and a style under one name, to change everything in a click.
---

A **profile** keeps together an engine, a language and a [style](/docs/language-and-style/). For example:

| Profile | Engine | Language | Style |
|---|---|---|---|
| **Every day** | Cohere Transcribe 2 | Found by itself | Clean |
| **Mails in German** | Gemini | German | Clean |
| **Interviews** | Gemini | English | Verbatim |

## Select one

- In **Home**: click it.
- In **Settings**, **Profiles**: click **Select**.
- In a terminal: `thula profile "Mails in German"`.

The next dictation uses it. There is nothing to restart.

In **Home**, the profiles appear once there are at least two. A small **cloud** marks those that send your voice online.

## Make one

1. **Settings**, **Profiles**, **New profile**. It starts from what you use now.
2. Give it a **Name**, or keep the one that is suggested.
3. Choose the **Engine**. With OpenRouter or [another service](/docs/engines/another-service/), choose the **Model** too.
4. Choose the **Language**, and the **Style** if the engine has one.
5. Click **Save this profile**. Before that, nothing is written.

If an engine has no profile, open it in **Settings**, **Engines**: **Make a profile** prepares one with it.

After you add an engine, Thula opens a profile that is already filled in. If it is [another service](/docs/engines/another-service/) with several models, their list is open: choose one, then save.

Two profiles cannot have the same name, nor do exactly the same thing: Thula says which one is in the way.

## Change one

Click **Edit**, then **Save this profile**. As long as nothing has changed, the button is grey, with **Already saved** next to it. If you change the one in use, the next dictation follows.

## Delete one

Click **Delete**, then confirm.

- The profile **in use** cannot be deleted: select another one first.
- If nothing else uses its **local model**, the model is deleted too. Thula says so before, with its size.
- An online engine stays connected.

## None is selected?

Thula does not remember a "current profile". It marks the one that matches your settings. If you changed the [settings file](/docs/settings-file/) by hand, or used `thula engine`, maybe none matches: select one, and it is back.
