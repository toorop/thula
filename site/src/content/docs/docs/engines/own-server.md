---
title: A server of your own
searchTitle: Dictate with your own speech to text server
description: Point Thula at a transcription server on your computer or on your network, and keep your voice at home.
ask: connect Thula to my own transcription server
---

If you already run a server that turns voice into text, Thula can use it, as long as it [works like OpenAI](/docs/engines/service-format/). It is also the way to a model that Thula cannot read by itself.

## Add it

In **Settings**, **Engines**, **Add an engine**, **Another service**. The server can be on this computer, or on another one of your network. For example:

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

## When it is slow to start

A server may need time to load its model the first time. If the test gives up, try again a little later.
