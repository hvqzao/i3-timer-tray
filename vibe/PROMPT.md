Could you create an app for me that will act as a timer and run on tray?
Once started it should show dash ("-"), when right clicked it should show a popup menu with:
- start timer
- pause timer
- stop timer
- reset timer
- exit

start timer should show timer in format hh:mm:ss and should start from 00:00:00, after crossing 24h it should be zeroed again.

other options seems self explanatory. when paused, start should also resume timer. reset should make timer to show dash ("-" character) again. 

Please select a language that will be the most suitable for the work. Preferably I'd like to have a single binary timer-tray.

Since I use i3-wm and i3status, perhaps good option would be to store current timer value in /dev/shm/timer-tray and then use i3status to display it. Additionally, to be able to use popup menu, an additional tray icon needs to be added to enable user to steer the timer.