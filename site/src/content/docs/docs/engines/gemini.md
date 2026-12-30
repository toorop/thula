---
title: Gemini
searchTitle: Dictate with Gemini and your own API key
description: Google's dictation model with your own key. It can leave out the ums and understands spoken corrections.
---

Thula uses **Gemini Transcribe 1**, the model that Google makes for transcription, with your own key.

## What it does well

- **It tidies.** With the [style](/docs/language-and-style/#style) **Clean**, the ums and false starts are gone, and a correction made while speaking is applied: "to Gaillac, no wait, to Albi" becomes "to Albi".
- **It understands punctuation**, when you say "comma" or "full stop".
- **It knows your words**: up to 1,000 words of your [vocabulary](/docs/vocabulary/) are sent with each dictation, the most recent first.

## Connect

1. Get a key from [Google AI Studio](https://aistudio.google.com/apikey).
2. In Thula: **Settings**, **Engines**, **Add an engine**, **Gemini**.
3. Paste the key, then click **Test**. Thula sends one second of silence to check that it works.
4. Click **Add**. A profile is ready to be saved.

**Add** stays grey until the test has passed. The key goes to the [keyring of your computer](/docs/files/#keys), never to a file of Thula.

## Clean can go too far

With **Clean**, Gemini may drop a sentence that it finds useless, or turn your points into a numbered list, mostly in a long dictation. If every word matters, choose **Verbatim**: everything stays, ums included.

## Your voice

It is sent to Google with your vocabulary. Thula asks Google not to store the exchange. What Google does with the data of your account depends on its terms: read them, above all if your key is a free one.

## Change the key, or disconnect

**Settings**, **Engines**, **Gemini Transcribe 1**, **Disconnect**. Add it again with another key if you want.

Gemini must not be in use at that moment: select another profile first.
