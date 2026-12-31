---
title: The messages of Thula
description: "What each notification means, from \"Could not transcribe\" to \"No credit left\", and what to do."
ask: solve a problem with Thula
---

## "Could not transcribe"

The notification says why, and the recording is kept.

| You read | What to do |
|---|---|
| *no … in the system keyring* | The key is gone. Add the engine again |
| *cannot be reached* | Check your connection, or that your server is started |
| *HTTP 401* | The key is refused: it was revoked, or it has expired |
| *HTTP 403* | The key is refused, or your connection is: some services refuse those that come through a [VPN](/docs/engines/service-errors/) |
| *no local model at …* | The file is gone. Download it again |
| *no service named …* | The settings ask for a service that is not there. Select another profile |
| *in …config.toml* | There is a mistake in the [settings file](/docs/settings-file/#a-mistake-in-the-file), and Thula has no good version of it |

Then click the notification, or open Thula, and click [**Try again**](/docs/dictating/#if-something-fails).

## "Could not paste the text"

With GNOME, *there was no text field to write in*: click where you want to write, then dictate. The text is in your [last texts](/docs/last-texts/). If you have turned them off, the recording is kept instead: click [**Try again**](/docs/dictating/#if-something-fails).

## "Transcribed"

A recording that you tried again has its text, and you do not keep the last texts. It is in the clipboard. With GNOME, it is under **Last texts**, until the next dictation: click it to copy it.

## "Thula has no key"

GNOME did not give one, most often because you clicked **Cancel**. See [F9, the first time](/docs/dictation-keys/gnome/#f9-the-first-time). **Right Alt** does not need it, if you have the [extension](/docs/dictation-keys/gnome/#the-extension).

## "Thula … is available"

A new version is out. Click the notification, or open Thula, to [get it](/docs/updates/). It is said once for each version.

## "No engine yet"

Thula has nothing to turn your voice into text with. Click the notification, then **Add an engine**: see [Your first dictation](/docs/first-dictation/). What you said is kept: click [**Try again**](/docs/dictating/#if-something-fails) afterwards.

## "No credit left"

The online service says that your credit is used up. Add some on its site, or select another [profile](/docs/profiles/): with a local model, you can go on at once.

## "Limit reached"

You still have access to the service, but it takes no more from you for now: too much in a minute, in an hour or in a day. This happens mostly with free accounts. It comes back by itself, and Thula says when, if the service tells it.

In both cases **what you said is kept**. Get its text later, or with another profile, with [**Try again**](/docs/dictating/#if-something-fails).

Thula only knows it when a dictation is refused: it cannot see how much is left.

## "A mistake in the settings", "A mistake in the vocabulary"

One of the two files was changed by hand, and Thula cannot read it any more. The message gives the line. You can still dictate: the last good version is used meanwhile. See [the settings](/docs/settings-file/#a-mistake-in-the-file) or [the vocabulary](/docs/vocabulary/file/#a-mistake-in-the-file).
