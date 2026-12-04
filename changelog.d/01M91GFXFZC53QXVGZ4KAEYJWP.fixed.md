Converting a stamp far before 1601 to a SystemTime no longer panics on Windows; it saturates at the earliest time the platform can hold.
