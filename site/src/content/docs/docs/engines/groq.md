---
title: Groq
searchTitle: Dictate with Whisper on Groq and your own key
description: "Dictate with the Whisper models on Groq: the address to write, which model to take, and what it costs."
ask: dictate with Groq in Thula
---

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

## Good to know

- Groq refuses some connections that come through a VPN: *HTTP 403*, *Access denied*. Take another server of the VPN, or leave it.
- Your voice is sent to Groq. What it keeps depends on its terms.
- Your vocabulary is not sent: your words are [corrected afterwards](/docs/vocabulary/#how-it-works), on your computer.
