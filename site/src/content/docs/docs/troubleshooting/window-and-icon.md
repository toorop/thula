---
title: The window, the icon and the notifications
description: "The icon is not there, no notification comes, or the window is the old one: where to look."
ask: solve a problem with Thula
---

## I cannot delete an engine or a profile

It is in use, or it is the only one. Select another profile, or add another engine first.

## The icon is not in the bar

Thula is not running, or the bar hides it. With Omarchy, click the arrow of the bar to see the hidden icons, and pin the one of Thula. On [Debian](/docs/install-ubuntu/#no-icon-on-debian) and [Arch Linux](/docs/install-arch/#no-icon-in-the-bar), GNOME shows no icon of this kind until you add an extension. On Windows, click the arrow **^** near the clock, and drag the icon onto the bar. On a Mac whose bar is full, the icons that do not fit are hidden: quit another application that has one.

## No notification on Windows

When something goes wrong, Thula says it in a corner of the screen. If nothing appears:

1. Click the clock: Windows keeps there the notifications that you have missed.
2. In the settings of Windows, **System**, **Notifications**: they must be on, **Do not disturb** must be off, and **Thula** must be on in the list. It is only in the list after its first notification.

The reason is also in the [logs](/docs/app-settings/#logs).

## No notification on a Mac

In **System Settings**, **Notifications**, **Thula** must be on. It is only in the list after its first notification. A **Focus** mode hides them too.

## I have updated Thula, but the window is the old one

Close it and open it again: a window that stays open keeps the version it was started with.
