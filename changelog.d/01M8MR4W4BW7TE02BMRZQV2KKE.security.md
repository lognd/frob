A setup step added by a change no longer runs under an unchanged trusted stage in check --trust-from mode; each setup line is vetted as its own stage against the base ref.
 A uv sync that frob adds before a tool stage is vetted as its own setup step, so the stage keeps its declared form.
