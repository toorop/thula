---
title: Dictate to Claude Code and Codex
searchTitle: Voice dictation for Claude Code and Codex
description: How to talk to Claude Code, Codex or another coding assistant instead of typing, what their own dictation does, and when Thula helps.
ask: dictate to my coding assistant
---

A good request to a coding assistant is long: what you want, why, and what must not change. It is faster to say than to type.

Thula writes wherever your cursor is, so there is nothing to connect, and no plugin to install.

## Dictate a request

1. Click in the prompt of your assistant, in the terminal or in its application.
2. Hold [your dictation key](/docs/dictating/#the-key), talk, let go.
3. Read the text, then press Enter.

Thula never presses Enter for you: nothing is sent before you have read it. You can dictate several times in a row, and type between two dictations.

## Claude Code can already listen

Claude Code has [its own dictation](https://code.claude.com/docs/en/voice-dictation): type `/voice`, then hold the space bar. It costs nothing more, knows the words of programming, and shows the text while you talk. If it does all you need, you do not need Thula for this.

| | Dictation of Claude Code | Thula |
|---|---|---|
| **Where it writes** | In Claude Code, in the terminal and in VS Code | In every application |
| **Your voice** | Sent to Anthropic | Stays on your computer with a local model, or goes to the service that you choose |
| **What it needs** | A Claude.ai account. Not with an API key, Amazon Bedrock, Google Cloud or Microsoft Foundry | A local model, or the key of a service |
| **Claude Code on another computer, through SSH** | No | Yes: Thula writes in the terminal of your computer |
| **Languages** | 20. The one of your settings, English if there is none | [Depends on the model](/docs/engines/by-language/). Most find it by themselves |
| **Your own words** | The names of your project and of your branch | [Your vocabulary](/docs/vocabulary/), with what is often misheard |
| **The text while you talk** | Yes | No, when you let go of the key |

You can keep both: each has its own key.

## And Codex

- **In the terminal**, `/voice` starts a [conversation](https://developers.openai.com/codex/cli/slash-commands), in the versions that have it: Codex answers with a voice. OpenAI describes no dictation there, to write a request and read it before you send it.
- **In the ChatGPT application for computers**, the button [**Dictate**](https://learn.chatgpt.com/docs/prompting#use-voice-dictation) writes what you say.

Thula works in both, with the same key as everywhere else.

## Which engine

- **Your voice must stay on your computer**: take a [local model](/docs/engines/local/). The text then goes to your assistant when you press Enter, as if you had typed it.
- **Many technical words**: try [Gemini](/docs/engines/gemini/) too. It receives your vocabulary with your voice, which not all local models can do.

## Names of files, tools and commands

They are what an engine hears the worst. Three things help:

- **Add them to your [vocabulary](/docs/vocabulary/)**, with what is written instead. For example `kubectl`, heard as `cube control`.
- **Let your assistant do it.** It sees the words that come out wrong, and can [teach them to Thula](/docs/ai-assistant/#let-it-teach-thula-your-words) by itself.
- **Describe rather than spell.** "The page that lists the models" is enough: the assistant looks for the file. Type the exact commands.

## Other assistants

Cursor, Gemini CLI, OpenCode, a chat in your browser: it is the same everywhere, as long as there is a field to write in. If the text does not come, see [Pasting and the clipboard](/docs/pasting/).

*What is said here of Claude Code and Codex comes from their own documentation, read on January 1, 2027.*
