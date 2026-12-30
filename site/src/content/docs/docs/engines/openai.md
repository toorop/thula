---
title: OpenAI
searchTitle: Dictate with OpenAI and your own API key
description: Dictate with the models of OpenAI in Thula, with your own key and nothing in between.
ask: dictate with OpenAI in Thula
---

You need an account on the platform of OpenAI, with some credit. A ChatGPT subscription is something else, and does not give a key.

## Add it

In **Settings**, **Engines**, **Add an engine**, **Another service**, write:

| Field | Value |
|---|---|
| **Name** | `OpenAI` |
| **Address** | `https://api.openai.com/v1` |
| **Key** | A key from their platform |
| **Made like** | OpenAI |

Click **Test**, then **Add**. The profile opens: choose its **Model**, then click **Save this profile**. [Another service](/docs/engines/another-service/) explains each step.

## Good to know

- Your voice is sent to OpenAI, and you pay OpenAI directly.
- Your vocabulary is not sent: your words are [corrected afterwards](/docs/vocabulary/#how-it-works), on your computer.
