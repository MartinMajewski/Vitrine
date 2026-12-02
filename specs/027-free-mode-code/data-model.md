# Data Model: Name the Free mode "Free" in code too

`navigation::Mode` = { Free, Turntable, Game } (was Orbit, Turntable, Game). Runtime state only, not saved. Transitions unchanged: keys 1/2/3; Tab cycles Free → Turntable → Game → Free; start-up mode Free.
