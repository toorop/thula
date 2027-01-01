---
title: Why Thula
searchTitle: 'Why Thula: dictation with the model of your choice'
description: Where Thula comes from, what it wants to be, and what it will not become.
---

I dictate almost everything I write. The application that I had was fast, but it chose the models for me, and the online one that I wanted was not among them. So I wrote Thula.

Four ideas hold it together.

## You choose the model

New models come out every month, and the best one for you depends on your language, your voice and your computer. An application should not decide that for you, nor make you wait until it adds yours.

Thula takes [a model on your computer](/docs/engines/local/), [an online service](/docs/engines/) with your own key, or [a server of your own](/docs/engines/own-server/). It recommends one, because nobody should need to know all this to begin. It never forbids another.

## Not everybody dictates in English

Most dictation tools are made in English, and tried in English first. That is natural. But a small model that does well in English can do badly in another language, and whoever chose it for you may never notice. I dictate in French: I did.

Mistakes in 100 words, for three sizes of the same model:

| Model | Size | English | French | Swedish | Hungarian |
|---|---|---|---|---|---|
| Whisper Base | 85 MB | 10 | 28 | 42 | 72 |
| Whisper Small | 270 MB | 7 | 13 | 23 | 42 |
| Whisper Large v3 | 1.7 GB | 4 | 5 | 8 | 13 |

*Measured by [Handy's team](/docs/credits/#handy) on sentences that were read.*

It is getting better: Cohere Transcribe 2 Nano, one of the three that Thula suggests, makes about 5 in French with 528 MB. But it knows 14 languages. Of the 85 that were measured, 36 have no local model in the list that makes fewer than 20.

So Thula shows how each model does in your language, when it was measured: [here are the best ones](/docs/engines/by-language/). And if none is good enough, or if the good one is too big for your computer, you can try an online one.

## It does one thing

You talk, the text is written. No meetings, no notes, no screenshots, no assistant that answers. Many applications do all that, some of them well. Each new feature is also one more thing to read, to set and to get wrong.

When something can be left out of the window, it is.

## You can check

- **Thula is free and open source.** What this site says about your voice, you can read in the code.
- **No account and no tracking.** Thula does not know that you exist.
- **You know where your voice goes.** There is no engine until you choose one, and a small cloud marks the profiles that go online. See [Privacy](/docs/privacy/).

## How it lives

One person makes it, [Stéphane Depierrepont](https://dppst.com), and uses it all day.

It also stands on the work of others, first of all [Handy](/docs/credits/#handy).

There are other good dictation applications, and one of them may suit you better: [here they are, side by side](/docs/compare/).

## Support it

Thula is free, and nothing is locked if you give nothing. If you like it, a small donation helps:

- [By card](https://donate.stripe.com/9B69ATe2p5kp2ye7CL9ws00), without an account.
- [On Ko-fi](https://ko-fi.com/dppst).
