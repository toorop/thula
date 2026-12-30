---
title: Language and style
searchTitle: Dictation language and text style
description: Let the engine find your language or name it, and choose between a tidy text and word for word.
---

Both are part of a [profile](/docs/profiles/): **Settings**, **Profiles**, **Edit**.

## Language

- **Found by itself**: the engine listens and guesses. This is handy if you speak several languages.
- **A language of your choice**: safer if you always speak the same one, above all for short sentences, where there is little to guess from.

The list depends on the engine. For a local model, it only holds the languages that it knows. If you give a profile another model, and that one does not speak your language, the profile goes back to **Found by itself**.

A few local models cannot find the language. They must be told: **Found by itself** is then not in the list.

To go from one language to another in a click, make one profile for each.

## Style

| Style | What you get |
|---|---|
| **Clean** | Without the ums and false starts |
| **Verbatim** | Everything, word for word |

Few engines have this choice. The page shows it only if it changes something:

| Engine | Style |
|---|---|
| **Gemini**, with your own key | Yes |
| **Another service** made like Gemini | Sent to it |
| **Cohere Transcribe 2** and its Nano | Yes |
| Other local models | Not today |
| **OpenRouter** | No, [even with Gemini](/docs/engines/openrouter/#what-openrouter-cannot-do) |
| **Another service** made like OpenAI | No |

Without this choice, each model has its own habits: some keep the ums, others drop them.
