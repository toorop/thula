---
title: When the test fails
description: What each message means when a service that you add does not pass its test, and what to do.
ask: find out why my service fails its test in Thula
---

| You read | What to look at |
|---|---|
| *cannot be reached* | The address, your connection, or a server that is not started |
| *HTTP 401* | The key |
| *HTTP 403* | The key, or your connection: some services refuse those that come through a VPN. *Access denied. Please check your network settings*, from Groq, is about the connection. Take another server of the VPN, or leave it |
| *your credit is used up* | Your account there: it needs credit |
| *takes no more from you for now* | A limit of your account. Wait, then test again |
| *HTTP 404* | The address, often `/v1` that is missing, or the name of the model |
| *unreadable answer* | The address leads to a web page, not to an API |
| *does not list its models* | Write the name of one in the **Model** field that has just appeared |
| *no model found that transcribes* | None of the first three worked. Write the name of the right one in the **Model** field that has just appeared |
| *already has this address and this key* | Nothing is broken: you have this service already. Make a new profile with it to use another model |
| *an answer without text* | The service does not answer like OpenAI |

If you paste the complete address, with `/audio/transcriptions` at the end, Thula takes that end away by itself.
