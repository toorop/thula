---
title: New versions
searchTitle: Update Thula, and how updates are checked
description: How Thula tells you that a new version is out, how to install it, what is sent, and how to turn it off.
---

Once a day, Thula looks on GitHub for a new version. If there is one, it tells you **once**, with a notification. Nothing is downloaded nor installed without you.

## Install it

Click the notification, or open Thula. **Home** says which version is available, and **What's new** opens the [changelog](/docs/changelog/).

| Your system | What to do |
|---|---|
| **Windows** | Click **Update**. Thula downloads the installer, closes, and comes back with the new version |
| **macOS** | Click **Update**. Thula downloads the new version, closes, and comes back with it. If you may not write in the Applications folder, [do it by hand](/docs/install-mac/#by-hand) |
| **Ubuntu and Debian** | Click **Download it**, then [install the file](/docs/install-ubuntu/#get-a-new-version) |
| **Arch Linux** | Click **Download it**, then [install the new `PKGBUILD`](/docs/install-arch/#get-a-new-version) |
| **Omarchy** | Click **Download it**, then [install the new `PKGBUILD`](/docs/install-linux/#get-a-new-version). If you have built Thula yourself, it shows [the two commands](/docs/install-linux/#build-it-from-its-code) to run |

When you click **Update**, Thula looks on GitHub again: if an even newer version has come out since, you get that one.

Your settings, vocabulary and models stay. Your [last texts](/docs/last-texts/), which are in memory only, are forgotten.

An update never cuts a dictation: if there is one, Thula refuses and says so. Click **Try again** once your text is there.

### If it does not work

**Home** says why, and the version that you have goes on. Click **Try again**, or **Download it** to do it by hand. If an antivirus has stopped it, do not turn the antivirus off: [tell us](/docs/get-help/) what it says.

## Look for one now

In **Settings**, **App**, **Updates**, click **Look now**. If there is one, you can install it from there too.

The version that you have is at the bottom of the window.

## Turn it off

In **Settings**, **App**, click **Look for new versions**. Thula then never looks by itself. **Look now** still works.

## What is sent

**Nothing about you.** Thula reads a small file on GitHub, the same for everybody. It does not say which version you have, nor who you are. As any site that you visit, GitHub sees the address of your connection.

## Why you can trust an update

Each version is signed with a key that is not on GitHub. Thula checks this signature, then the fingerprint of the file that it has downloaded. It refuses whatever does not match: a file cut on the way, or one that somebody else would have put there.

On a Mac, Thula also checks that the new version is signed with [our certificate from Apple](/docs/install-mac/#the-first-time-you-open-it), before it closes the old one. If the new version does not start, the old one comes back.

This key is not the certificate that [Windows](/docs/install-windows/#windows-protected-your-pc) asks for: Windows does not know it.
