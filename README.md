# Timer Tray

A simple timer application for i3-wm that runs in the system tray and integrates with i3status.

## Features

- System tray icon with timer display
- Right-click menu for timer control:
  - **Start Timer** - Starts or resumes the timer
  - **Pause Timer** - Pauses the running timer
  - **Stop Timer** - Stops the timer (keeps the time)
  - **Reset Timer** - Resets timer to dash "-" and zeroes the time
  - **Exit** - Closes the application
- Timer format: `hh:mm:ss` (00:00:00 to 23:59:59)
- Automatically resets after 24 hours
- Writes timer value to `/dev/shm/timer-tray` for i3status integration

## Building

```bash
cargo build --release
```

The binary will be created at: `target/release/timer-tray`

## Installation

Copy the binary to your PATH:

```bash
sudo cp target/release/timer-tray /usr/local/bin/
```

Or install it for your user only:

```bash
mkdir -p ~/.local/bin
cp target/release/timer-tray ~/.local/bin/
# Make sure ~/.local/bin is in your PATH
```

## Usage

### Running the application

Simply run:

```bash
timer-tray &
```

To start it automatically with i3, add this to your `~/.config/i3/config`:

```
exec --no-startup-id timer-tray
```

### Using with i3status

The timer value is written to `/dev/shm/timer-tray`. To display it in i3status, modify your i3status configuration (`~/.config/i3status/config`):

#### Option 1: Using read_file (i3status v2.13+)

```
order += "read_file timer_tray"

read_file timer_tray {
    path = "/dev/shm/timer-tray"
    format = "%content"
    max_characters = 20
    color_good = "#CCCCCC"
    format_bad = ""
}

```

#### Option 2: Using wrapper script (older i3status)

Create a wrapper script `~/.config/i3/i3status.sh`:

```bash
#!/bin/bash

i3status | while :
do
    read line
    TIMER=$(cat /dev/shm/timer-tray 2>/dev/null || echo "-")
    echo "⏱ $TIMER | $line" || exit 1
done
```

Make it executable:

```bash
chmod +x ~/.config/i3/i3status.sh
```

Then update your i3 config to use the wrapper:

```
bar {
    status_command ~/.config/i3/i3status.sh
}
```

## Tray Icon Interaction

- **Right-click** on the tray icon to open the menu
- The tray label shows the current timer value:
  - `-` when stopped/reset
  - `hh:mm:ss` when running or paused

## Notes

- The timer resets to 00:00:00 after reaching 24 hours (86400 seconds)
- When paused, clicking "Start Timer" will resume from the current time
- The file `/dev/shm/timer-tray` is deleted when the application exits
- Uses libappindicator for system tray support
