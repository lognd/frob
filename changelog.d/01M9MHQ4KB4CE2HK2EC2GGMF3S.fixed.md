crunk: a colour written as the fallback of var(), as in var(--ink, #f00), is now checked against the palette like any other literal.
COLOR001's "could not be read" finding now quotes the colour literal and says why it was unreadable (for a `color-mix()` over plain colours: its value is only known at render time).
