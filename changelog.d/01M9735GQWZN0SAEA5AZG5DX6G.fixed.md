`frob land` now fetches the base branch from origin before landing and warns when the local base lacks commits origin has (a stale base whose push would be rejected), telling you to `git pull` first.
