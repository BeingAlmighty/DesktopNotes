# DesktopNotes

A few weeks ago, I saw someone using sticky notes on their MacBook and something about it genuinely stuck with me.

The notes weren't just "open apps." They felt like part of the desktop itself. No clutter. No taskbar windows. No constantly minimized applications. Just clean little reminders living naturally on the screen.

As a Windows user, I thought: "There has to be something like this on Windows too."

## The Search

So I started searching. I tried almost every notes app I could find: Sticky Notes, Rainmeter setups, widget tools, desktop overlays. Some were too heavy. Some behaved like normal windows. Some disappeared when minimizing apps. Some didn't feel integrated into the desktop at all.

And that's when I realized something interesting: I wasn't looking for a notes app. I was looking for a feeling.

That seamless "part of the desktop" experience.

## The Solution

So I decided to build my own.

**DesktopNotes** is a desktop notes system for Windows that behaves like native desktop widgets instead of regular application windows. It's what happens when you refuse to accept the limitations of existing tools and decide to dig into how Windows actually works.

## How It's Built

This project required going deeper than typical frontend development. Making notes truly stick to the desktop meant working with Windows at a system level:

- **Rust** → Native Windows-level control and performance
- **Tauri** → Lightweight desktop shell without the bloat
- **HTML/CSS/JavaScript** → Clean, responsive UI
- **Win32 APIs** → Real desktop integration
- **Local JSON storage** → Instant persistence and restoration

I specifically chose Rust + Tauri instead of Electron because the goal was to create something lightweight that quietly lives inside the operating system. Lower RAM usage, native performance, better system-level access, and minimal background processes mattered more than rapid development.

## What Makes It Different

To make the notes truly stick to the desktop, the app works with:

- WorkerW and Progman (Windows' desktop infrastructure)
- SetParent() for window attachment
- Window styles and taskbar exclusion
- Desktop layer attachment

The result:

- Notes stay visible even after "Show Desktop"
- They don't appear in the taskbar
- Perfect restoration after reboot
- Behaves like actual desktop elements
- Runs quietly from the system tray

## The Journey

What started as "I want MacBook-style sticky notes on Windows" slowly turned into one of the most interesting operating-system-level projects I've worked on.

Sometimes the best projects don't start from startup ideas. They start from tiny daily frustrations you refuse to ignore.

## License

MIT
