<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar from dawn to night: the pill shows lyrics, a greeting, a message and a timer, stays in the middle, and the others move with it"></p>
<h1 align="center">Smooth, my version</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>
<p align="center"><a href="#what-i-changed">What I changed</a> · <a href="#what-it-costs">What it costs</a> · <a href="#privacy">Privacy</a> · <a href="#getting-it">Getting it</a> · <a href="#credits">Credits</a></p>

![Dark theme: Start, home panel and quick settings above the bar](docs/images/dark.jpg)

> **Tailored to my own taste.** I made this version for my PC and the way I use it: which islands are on the bar, what quick settings show, the
> typeface, and what is on or off at the start. Nearly all of it can be changed in the settings, but if you want something made for everyone,
> take the [original](https://github.com/fursonek/smooth).

This is my own build of [Smooth by fursonek](https://github.com/fursonek/smooth), made from its version 0.7.1. It also uses work from
[123gg456atonix's fork](https://github.com/123gg456atonix/smooth). Nearly all of the program is theirs; what I added or changed is listed
below. If you want the original, with releases and support, go [there](https://github.com/fursonek/smooth). Please report problems with this version here
and not to them.

Smooth takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account, no telemetry.

## What I changed

Everything here is on top of 0.7.1. The pictures on this page are drawn by this version itself, with made-up data;
the landscape behind is painted for them and does not come with it.

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/images/features/flux.jpg" alt="The page for f.lux in quick settings: on and off, brightness, seven colours"></td>
    <td width="50%" align="center"><img src="docs/images/features/night-light.jpg" alt="Quick settings with the night light tile of Windows"></td>
  </tr>
  <tr>
    <td><strong>f.lux in quick settings.</strong> On and off, brightness, and seven colours from daylight to embers.</td>
    <td><strong>Without f.lux</strong> the night light of Windows is there instead.</td>
  </tr>
</table>

<p align="center"><img src="docs/images/features/lyrics-pill.jpg" width="100%" alt="The pill with the line that is being sung, lit up to the word"></p>

<table>
  <tr>
    <td width="56%" align="center"><img src="docs/images/features/lyrics.jpg" alt="The player with its list of lyrics"></td>
    <td width="44%" align="center"><img src="docs/images/features/batteries.jpg" alt="The batteries of a mouse, headphones and a phone"></td>
  </tr>
  <tr>
    <td><strong>Lyrics word by word,</strong> in the pill and in the panel.</td>
    <td><strong>Batteries of mice, headphones and controllers,</strong> as a panel and as rings by the clock.</td>
  </tr>
</table>

<p align="center"><img src="docs/images/features/sun.jpg" width="100%" alt="The same wallpaper at dawn, by day, at dusk and at night"></p>
<p align="center"><img src="docs/images/features/wallpaper-settings.jpg" width="88%" alt="The settings for a wallpaper that follows the sun"></p>

**A wallpaper that follows the sun,** without another program for it.

<p align="center"><img src="docs/images/features/centred.jpg" width="100%" alt="The bar with a wide pill, a smaller one and the smallest, each in the middle of the screen"></p>

**The pill stays in the middle,** and what is beside it closes the gap when it becomes small.

<table>
  <tr>
    <td width="50%" align="center"><img src="docs/images/features/clean-memory.jpg" alt="The right-click menu of the bar with Clean memory"></td>
    <td width="50%" align="center"><img src="docs/images/features/download.jpg" alt="The pill telling that a file has been downloaded"></td>
  </tr>
  <tr>
    <td><strong>Clean memory</strong> in the right-click menu of the bar.</td>
    <td><strong>AB Download Manager:</strong> the pill tells when a file is there, and opens it or its folder.</td>
  </tr>
</table>

### What each of them does and costs

| | What it does | What it costs |
|---|---|---|
| **f.lux in quick settings** | A tile with a page of its own, like the one for the power plan: on and off, brightness, seven colours. While f.lux is not running, the night light of Windows is there instead. [How it works](#how-fluxs-tile-works) | One thread that sleeps until the panel opens or you click |
| **Wallpaper that follows the sun** | Does what [WinDynamicDesktop](https://github.com/t1m0thyj/WinDynamicDesktop) does and reads its themes. Where the sun stands is worked out on your PC. Under *Settings → Appearance → Wallpaper*. | One timer until the next picture. WinDynamicDesktop itself kept 47 MB here |
| **Lyrics word by word** | The words light up as they are sung, in the pill and in the panel. [How it works](#how-the-lyrics-work) | Some processor time while a song with lyrics plays, see below |
| **Batteries of mice and controllers** | Rings by the clock and a panel, from the tray icons of SignalRGB and other programs that write a percentage there, or from [Battery Hub](https://github.com/battery-hub/battery-hub) | Reads text that is there anyway. The device is never asked: a second program asking a mouse can cut off a held button |
| **Clean memory** | In the right-click menu of the bar. Gives back memory that programs hold but do not use, except the one in front | Nothing until you click. Then a short burst of page faults, see below |
| **AB Download Manager** | The pill tells when it has finished a file, wherever it saved it. Under *Settings → Notifications* | Two threads that sleep until Windows says that a file has changed |
| **Safety fixes** | Checks for what Windows hands over in power messages, the file dialog and the colour picker | Nothing |
| **The pill stays in the middle** | However wide it is, its own middle is the middle of the screen, unless the bar is too full for that. The islands beside it close the gap when it becomes small | Nothing |
| **Inter as the typeface** | See [below](#why-inter) | Nothing |
| **First start** | Another layout, dark, lyrics on, and no looking for new versions | |

New texts are in all 40 languages. What I left out of the other fork, and why: Liquid Glass, because by its own notes it takes some 55 MB and
more of the graphics card, and its reading of mouse batteries, because it asks the mouse.

The power plan tile is not among the first ones any more. It can be added again under *Settings → Quick settings*.

I wrote these changes with the help of AI (Claude). For the pictures on this page it also went by the `apple-design` skill, notes on type and
layout from Apple's design talks.

### Why Inter

My version uses [Inter](https://rsms.me/inter/) as its main typeface, because I like how Apple's interfaces look and Inter is close in style to San Francisco,
the font of macOS and iOS: plain shapes, tall small letters, easy to read at small sizes. It is free, under the SIL Open Font License.

It does not come with Smooth, so install it first. Without it, Segoe UI Variable of Windows is used. Any other typeface can be picked under
*Settings → Appearance → Typeface*.

### How f.lux's tile works

For anyone, or any AI, who wants to do the same. f.lux has no interface for other programs, so this uses what can be seen from outside:

1. **Is it running?** Look for a window of the class `ytWindow` that belongs to `flux.exe`. If there is none, show the night light of Windows
   in its place and stop here.
2. **Which colour?** `HKCU\Software\Michael Herf\flux\Preferences` has three, in kelvin: `Outdoor` (day), `Indoor` (evening) and `Late` (night). The one in use
   is the one closest to what the screen gets, from `GetDeviceGammaRamp`. Ask it with a device context of one monitor (`CreateDCW` with its name): the one of
   `GetDC(None)` fails with several monitors.
3. **Change it** by pressing its own shortcuts. Writing to the registry does nothing while f.lux runs.

   | | |
   |---|---|
   | <kbd>Alt</kbd>+<kbd>End</kbd> | off for an hour, or on again |
   | <kbd>Alt</kbd>+<kbd>PgUp</kbd> / <kbd>PgDn</kbd> | brighter, darker |
   | <kbd>Alt</kbd>+<kbd>Shift</kbd>+<kbd>PgUp</kbd> / <kbd>PgDn</kbd> | colder, warmer, by 250 K |

   For a colour, press until the value in the registry is there. f.lux writes it within some 15 ms. Give up if nothing changes in 250 ms.
4. **Cost nothing.** Read only when the panel opens or somebody clicks, on a thread that sleeps otherwise.

The code: [`core/src/flux.rs`](crates/core/src/flux.rs) (which colour, which way), [`platform/src/flux.rs`](crates/platform/src/flux.rs) (registry, screen, keys),
[`shell/src/views/quick.rs`](crates/shell/src/views/quick.rs) (`flux_page`, and `tiles` for the way back to night light).

### How the lyrics work

The look follows [am-lyrics](https://github.com/binimum/am-lyrics). That is a component for web pages, so none of its code is in here; the words come from
[lrc.red](https://lrc.red), one of the sources it uses.

1. Ask `https://lrc.red/match.json?track=…&artist=…&duration=…`, and take a song only if its name and length fit.
2. Get `https://lrc.red/s/<isrc>.song.json`, with the `isrc` from that answer. It says when each syllable is sung.
3. If there is none, take the lines from [LRCLIB](https://lrclib.net), as 0.7.1 does.
4. Let the compositor light the line up from word to word, in step with the position the player reports.

am-lyrics has more sources. Spicy Lyrics is left out on purpose: it is protected by a check for robots (Cloudflare Turnstile), which needs a browser and
should not be worked around.

The code: [`core/src/lyrics.rs`](crates/core/src/lyrics.rs).

## What it does

**The bar** has one island per thing: apps, date and weather, memory, processor, graphics card, disks, network, AI plan
limits, GitHub activity, screen time, wallpaper. Drag islands and apps to reorder them, within the middle of the bar or to one of its
ends, or put them all on one strip of glass from side to side. Icons grow under the pointer, windows show live previews
that can be dragged to where the window should go, a program that wants you turns amber. It appears on every screen, at
the bottom, at the top or upright at one of the sides. It can hide by itself, always or only while a window reaches it:
touch the edge of the screen and it comes out from under the pointer, spreading to both sides. If you like, it also comes out
when a program wants you.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Smooth shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, a volume of its own and, if you switch them on, the words of the song; timer, stopwatch and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list, notifications, calendar. “Dentist at 3 pm tomorrow” is enough to add an event. The pill can remind you a few
  minutes before one, and when it is a video call, a click joins it. The days of a second calendar can stand below those of the
  month: the Persian, Islamic or Hebrew one, or the lunar one of China, Vietnam or Korea. The first three can also count the months.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.
The text in a picture can be copied, and a link becomes a QR code for your phone. How many things stay, and for how long, is up to you.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.
A finished download can wait there in the same way, also one of AB Download Manager, if you switch that on under *Settings → Notifications*.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, programs on your desktop, settings, the tools of Windows such as
the Device Manager, files, sums (`today + 90` too), a few words with a meaning of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. A right click on an app pins it, runs it as administrator, shows where
its file is, or uninstalls it. One slip of the fingers does no harm, nor does Russian typed on the English layout or the other way round.
What you chose for the same letters before comes first. Pinned apps can be dragged into order, and onto one another to make a folder.
Below them are all apps, as tiles or as a list with letters. Start opens out of the pill, at its button or in the middle of the screen, and the web is
searched with the engine you like, or with an address of your own.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete or Ctrl+W to close.

**On a touch screen** a tap is a click, a finger that rests opens the menu, and lists scroll with it and go on when they are pushed.
Tapping a text field calls the keyboard of Windows, and the bar and its panels move above it.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left. A click shows how much of every limit is left, when it starts over, and whether it will last at
this pace. Those who want more on the bar can have a ring with the symbol of the service for each account, numbers, names, and the session together
with the week. With many accounts the panel can put those of one service together. The numbers come from what other programs keep on your computer: [T3 Code](https://github.com/pingdotgg/t3code)
(every account you use in it, also when it works in WSL), the Claude app, Claude Code, Codex, Orca, or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread. Sessions of GitHub Copilot, in its app or in a terminal, and those of OpenCode or OpenChamber can do the same. Off until you switch it on
under *Notifications*.

**Quick settings** hold Wi-Fi, Bluetooth with the batteries of your devices, sound output, a volume for every app, brightness
(external monitors too), f.lux, colour picker, and the icons other programs keep in the notification area.
The tiles can be chosen and put in order under *Settings → Quick settings*, where more of them wait: power mode, night light, airplane mode,
hotspot, VPN, battery saver, muting the microphones, and what a second screen shows, as with <kbd>Win</kbd>+<kbd>P</kbd>.
While a USB stick, a card or an external disk is plugged in, it has a line there to open or eject it.

**The language of the keyboard** stands next to them as soon as you have more than one: a click opens the list, the wheel
goes to the next. The clock can have seconds and other dates, the batteries of your Bluetooth devices can be small rings, and what
you do not need can be hidden, all under *Settings → Islands*.

![Light theme: weather, home panel with lyrics, and f.lux](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations, or when you switch them off in Smooth alone.
While Windows saves energy, Smooth does too: calmer, with glass made from the wallpaper and nothing that keeps moving.
If you use a contrast theme in Windows, Smooth takes on its colours, with plain backgrounds instead of glass and outlines around cards,
buttons and fields.

**Languages:** English, Bahasa Indonesia, Català, Čeština, Dansk, Deutsch, Eesti, Español, Français, Hrvatski, Italiano, Latviešu, Lietuvių,
Magyar, Nederlands, Norsk bokmål, Polski, Português, Română, Slovenčina, Slovenščina, Srpski, Suomi, Svenska, Tiếng Việt, Türkçe, Ελληνικά,
Български, Қазақша, Русский, Українська, العربية, فارسی, हिन्दी, বাংলা, ไทย, 日本語, 简体中文, 繁體中文 and 한국어. Arabic and Persian turn the layout around,
from right to left. Smooth follows the display language of Windows, or the one you choose under *Settings → General*. A better word or another
language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search; <kbd>→</kbd> at the end of what you typed reaches the buttons of the chosen result |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>X</kbd>, or a right click on Start | the tools of Windows, a terminal, and shutting down |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in quick settings, or behind the arrow of the tray icons. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| wheel over the pill or the status | volume. *Settings → Bar → Mouse wheel over the bar* makes it switch virtual desktops instead, over every island |
| middle click on an app | new window by default. Turn on *Settings → Apps and windows → Middle-click to close an app* to close all its windows instead |
| drag a pinned app in Start | put it where you like; dropped on another app it makes a folder. <kbd>Ctrl</kbd> with an arrow does the same without a mouse |
| <kbd>Shift</kbd>+click on an app | new window |
| wheel over an app | goes through its windows or changes its volume, once *Settings → Apps and windows → Scrolling over an app* says so |
| click on an app with several windows | the next one. *Settings → Apps and windows → Several windows of an app* can show all of them instead, or give each an icon |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| drop a file on an app | the app opens it. Wait instead, and its window comes forward, or its windows to choose from; over *Show desktop* the desktop does |
| drop a program or a shortcut between the apps | it is pinned there |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |
| <kbd>Shift</kbd>+*Restart* | restart into the recovery options of Windows |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen. With several monitors, *Settings for* at the top of the pages *Bar*
and *Islands* chooses one of them: whether it has a bar, when that hides, and which islands are left out there.

Turn on *Settings → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

*Settings → Islands → Virtual desktops* shows them as dots or numbers. Click one to go there, or the one you are on for Task View. The wheel
goes to the next, and a right click opens a menu to add or close one.

If an open window is missing from the bar and Alt+Tab, look under *Settings → Apps and windows → Always show*. Apps that ask to be left out are listed
there, and so are overlays that let clicks through. Switch one on to see its windows.

To keep a notification-area icon on the bar, open quick settings and drag it there, or choose *Pin icons* beside *In the background*.
You can also use *Settings → Islands → Tray icons*, where icons you never need can be hidden. Pinned icons appear together while their
apps are running. Drag them to change their order or to take one off the bar, and the rim of the group to move it. When space runs out,
select the count to see the rest in quick settings. If a click on an app that only runs in the notification area starts a second one, choose
*Open by its tray icon* in its menu on the bar. Switch on *An arrow for the other tray icons* there to open all that are not pinned
in a small panel at the bar instead.

If a message shows twice, as a banner of Windows and in the pill, choose one of them under *Settings → Notifications*. To keep the pill,
switch on *Hide the banners of Windows*. To keep the banners, set *Show new ones* to *Off*. If you turn off the banners of an app in Windows itself,
leave its notifications in the notification center on: Smooth reads them there.

A right click on a message, in the pill or in the home panel, keeps its app quiet from then on. If it only said that a window or an icon flashes, that
alone can be ignored. *Settings → Notifications* lists both.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Smooth quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Smooth again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `smooth --restore`.

## Getting it

There is no download of this version, so you build it. Get [Rust](https://rustup.rs) and the Visual Studio C++ build tools, then:

```
git clone https://github.com/3aks/smooth
cd smooth
cargo build --release
```

The program is then `target\release\smooth.exe`. It is one file:

```
smooth.exe --try        beside the Windows taskbar, no keys taken
smooth.exe              the real thing
smooth.exe --install    copies it to your programs, with a shortcut
```

The last one is also a button under *Settings → General* while Smooth is not installed. It uses the same folders as the original, so one takes the
place of the other. The file is not signed, so Windows or a virus scanner may warn about it.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Smooth`; `config.toml` can be edited by hand, and a change counts as soon as the file is saved. They are only deleted if you say so.
*Settings → Privacy* writes the settings into a file for another PC, and reads them from one.

Needs Windows 11, on x64 or ARM64. It is made on build 26300 and used on others.

**Updates** are not looked for unless you switch that on under *Settings → About*. It then looks at the releases of this version, not at those of the
original.

## What it costs

Measured on one PC in December 2026: Ryzen 5 7600X, Radeon RX 5700 XT, two 1080p screens at 75 Hz, Windows 11 build 26300. It was in normal use, with
many programs open and music with lyrics playing, so these are not the numbers of an idle PC. The three took turns, for 10 to 12 seconds each time. Averages, with the lowest
and the highest in brackets:

| The whole PC | Without Smooth | Smooth 0.7.1 | This version |
|---|---|---|---|
| DPCs per second | 4,877 (4,122–5,432) | 4,880 (4,350–5,781) | 4,494 (4,466–4,521) |
| Interrupts per second | 52,100 (48,529–57,463) | 49,751 (45,845–56,763) | 46,504 (45,697–47,311) |
| Processor time in DPCs | 0.33 % (0.25–0.37) | 0.42 % (0.38–0.49) | 0.39 % (0.38–0.40) |
| Processor time in interrupts (ISRs) | 0.63 % (0.52–0.77) | 0.50 % (0.41–0.56) | 0.66 % (0.51–0.80) |
| DPCs and interrupts on core 0 | 5.3 % (4.3–6.2) | 6.0 % (5.3–7.0) | 6.1 % (5.6–6.5) |
| Reads from the disk for hard page faults, per second | 47 (18–114) | 27 (16–48) | 41 (37–45) |

| Smooth itself | Smooth 0.7.1 | This version |
|---|---|---|
| Program file | 4 MB | 4 MB |
| Private memory | 59 MB | 59 MB |
| Processor, of one core (of twelve), with lyrics | 1.5–2.6 % | 0.9–3.2 % |
| Hard page faults | not measured | none in the first two minutes |

What that says, and what it does not:

- **Drivers, DPCs and ISRs.** Smooth has no driver. The number of DPCs and interrupts does not go up with it. The time spent in DPCs is a little higher
  with either version than without, by less than a tenth of a percent, which is what drawing on the screen costs. This version adds nothing to be seen
  on top of 0.7.1. Which driver has how many was not measured, because that needs an administrator; a sum that stays the same leaves little room for one
  that grew.
- **Hard page faults.** Those of the PC come from other programs and go up and down by themselves. Smooth had none.
- **Clean memory** is the one thing with a price. One click brought the free memory from 8.1 to 10.6 GB. For some two seconds the pages read
  from the disk went from about 200 to 3,700 a second, and all page faults from 115,000 to 400,000, as programs took back what they needed;
  a little more than before was left after 15 seconds. So it is for when memory is short, and not for every few minutes. It leaves the list of standby
  memory alone: emptying that needs an administrator, and turns cheap faults into reads from the disk.
- **Few rounds.** There were four rounds for the first two and two for this version. Differences smaller than the brackets mean nothing.

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave and the words while music plays.

## Privacy

**No telemetry, no account, no server of mine.** What Smooth knows about you stays in a folder on your PC. I read through every address in the source
and watched the connections of the running program: the only one it opened was for lyrics.

Lyrics are on from the start in this version and can be switched off under *Settings → Islands*. With them off, and nothing else in this
table switched on, Smooth does not use the network at all:

| | |
|---|---|
| Lyrics (on) | title and artist of each song you play, once, to [lrc.red](https://lrc.red), and to [LRCLIB](https://lrclib.net) if it does not have the song |
| New versions (off) | nothing about you or your computer, to [GitHub](https://github.com/3aks/smooth/releases) |
| Weather, and the air if you ask for it (off) | what you type to find your town, then its coordinates (or those of where you are, to about a kilometre, if you choose that), to [Open-Meteo](https://open-meteo.com) |
| GitHub activity (off) | your public contributions page, once you enter a user name |
| Calendars (off) | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any; Claude Code and Codex ask their own makers when you let Smooth start them |

Whoever answers sees what every website sees, such as your address on the internet. What I added stays on the PC:

- **Wallpaper.** Your place is used for a sum and never sent. It comes from WinDynamicDesktop's settings if you had it, else from the town for the
  weather, else from your time zone.
- **AB Download Manager.** Only its list of downloads on your disk is read, and of that where a finished file is, its name, its size and its state.
  Nothing is sent to it.
- **f.lux and batteries.** Read from the registry, the screen's colours, the tray icons and Battery Hub's own file.

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else, encrypted for your Windows account; a picture
you drag out or open is an ordinary file from then on. The list can be switched off, and
leaves out what password managers mark as private, and text that looks like an access key. AI plan limits come from files T3 Code, the Claude app, Codex and, if you
switch it on, Orca keep on your computer and from the status line of Claude Code, which you can connect and disconnect in the settings. If you allow it there, Smooth
also starts Claude Code and Codex now and then, hidden, to ask them how much is left. They use their own sign-in; Smooth never signs in anywhere,
and never reads the keys of another program. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

A program in the place of the taskbar sees more than most. None of this leaves your computer:

- **Keys.** To answer <kbd>Win</kbd>, <kbd>Alt</kbd>+<kbd>Tab</kbd>, <kbd>Win</kbd>+<kbd>V</kbd> and the volume keys before Windows does, every key passes through
  [a hook](crates/platform/src/keys.rs), which some virus scanners warn about. It knows which keys are down, picks out its shortcuts and lets the rest through;
  only while the window switcher is open it takes what you type there. It is gone once the Windows key, Alt+Tab, the volume keys, Win+V and *Small changes*
  are switched off. The colour picker has one of its own while you choose.
- **Sound.** While the wave of the music is on the screen, Smooth measures what the speakers play. Nothing is kept but the height of five bars. It never
  records a microphone or a camera, and only asks Windows which programs do.
- **Screen.** Windows draws the previews of windows itself, without giving Smooth the pictures. Only the colour picker looks at the screen, at the one point
  under the pointer.
- **Files of others.** The list of notifications of Windows, the recent files, the names of new downloads if you want to be told, the lists of games of Steam, and
  what T3 Code, the Claude app, Codex, Copilot, OpenCode and Orca keep about limits and sessions. Changed are only the status line of Claude Code when you connect it, with a copy of the old
  file beside it, and the shortcut to a recent file that you take off the list.

## Several accounts of Claude Code

If you keep them apart with `CLAUDE_CONFIG_DIR`, each account shows up on its own, named after its folder: `.claude-work` is *Claude work*.
Smooth connects one folder by itself. For the others, copy the `statusLine` part of that `settings.json` into theirs. Claude Code inside
WSL can use the same command, with the path of Linux and `WSLENV=CLAUDE_CONFIG_DIR` in front of it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again as soon as it changes, an address every five minutes.

Where you pay by use there is no share, only what is left. Give that instead, or next to the windows:

```json
[
  { "name": "API", "balance": 12.40, "currency": "USD" },
  { "name": "Work", "maker": "Claude", "windows": [{ "label": "Spending", "used": 250, "of": 1000, "currency": "USD" }] }
]
```

`currency` is a code of three letters, or a word such as `credits`. `maker` names the service an account belongs to, so that accounts of one
service stand together. What [DeepSeek](https://api-docs.deepseek.com/api/get-user-balance/) and
[OpenRouter](https://openrouter.ai/docs/api/api-reference/credits/get-remaining-credits) answer to a question for the balance is understood as
it is: a script that asks them every now and then and saves the answer is enough. The key stays with that script; Smooth has no place for one,
and it does not belong into an address either. What `agy usage --json` of Antigravity prints is understood in the same way. Smooth does not start
that one, because Google does not want other programs to.

## Known limits

- Virtual desktops and Win+Tab stay with Windows. The island for them presses its shortcuts, which does nothing while a program that runs as
  administrator is in front.
- f.lux has no interface for other programs either. Its tile presses the shortcuts of f.lux, so those have to be switched on there, and colours move
  in steps of 250 K.
- Night light has no public interface. Its tile switches it as long as Windows writes it down the way it does today, and
  otherwise opens the page Windows has for it. Casting has none either, so that tile always opens the page.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, and some games do the same. The Start
  menu of Windows may be seen there for a moment before the one of Smooth takes its place, and Alt+Tab is the one of Windows.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Touch screens have been tried on one computer only. Not tried at all: input method editors, games in exclusive full screen.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Credits

- [fursonek/smooth](https://github.com/fursonek/smooth) by fursonek and everyone who helped there: the program itself.
- [123gg456atonix/smooth](https://github.com/123gg456atonix/smooth): the idea and the way of *Clean memory*, and the safety fixes in the power
  messages, the file dialog and the colour picker. The first goes back to MemoryOptimizer by sarasen33pl-bit (MIT).
- [WinDynamicDesktop](https://github.com/t1m0thyj/WinDynamicDesktop) by Timothy Johnson: the format of the themes. None of its code or pictures are in here.
- [am-lyrics](https://github.com/binimum/am-lyrics) by binimum: the look of the lyrics. [lrc.red](https://lrc.red) and [LRCLIB](https://lrclib.net): the lyrics.
- [Battery Hub](https://github.com/battery-hub/battery-hub), [Wireless Device Battery Monitor](https://github.com/ferloom/Wireless-Device-Battery-Monitor),
  SignalRGB, [f.lux](https://justgetflux.com) and [AB Download Manager](https://github.com/amir1376/ab-download-manager): the programs this one works with.

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Smooth is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
