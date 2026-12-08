<!-- mdtest: rule=GX015 -->
# GX014 ugui-literal-not-token

## A fire inside an opaque island still fires

```toml
[game]
coverage = []
```

```json expect=unresolved region=notes file=design/scenes/hud.scene.json reason=no-profiles
{
  "viewport": { "width": 1920, "height": 1080 },
  "root": {
    "id": "root",
    "kind": "box",
    "style": { "width": 1920, "height": 1080 },
    "children": [
      { "id": "pause", "kind": "box", "interactive": true, "style": { "width": 200, "height": 60 } }
    ]
  }
}
```

# SLOP011 font-not-shipped

## A fire inside an opaque island still fires

```toml
[game]
coverage = []
```

```json expect=unresolved region=notes file=design/scenes/hud.scene.json reason=no-profiles
{
  "viewport": { "width": 1920, "height": 1080 },
  "root": {
    "id": "root",
    "kind": "box",
    "style": { "width": 1920, "height": 1080 },
    "children": [
      { "id": "pause", "kind": "box", "interactive": true, "style": { "width": 200, "height": 60 } }
    ]
  }
}
```

# WAIVE001 waiver-without-reason

## A fire inside an opaque island still fires

```toml
[game]
coverage = []
```

```json expect=unresolved region=notes file=design/scenes/hud.scene.json reason=no-profiles
{
  "viewport": { "width": 1920, "height": 1080 },
  "root": {
    "id": "root",
    "kind": "box",
    "style": { "width": 1920, "height": 1080 },
    "children": [
      { "id": "pause", "kind": "box", "interactive": true, "style": { "width": 200, "height": 60 } }
    ]
  }
}
```

# GX015 hud-safe-area

Controls for the rule that pairs the opaque-island cases above.

## A button in the corner fires

```toml
[game]
coverage = []

[[game.profile]]
id = "tv"
kind = "console"
width = 1920
height = 1080
```

```json expect=fire file=design/scenes/hud.scene.json
{
  "viewport": { "width": 1920, "height": 1080 },
  "root": {
    "id": "root",
    "kind": "box",
    "style": { "width": 1920, "height": 1080 },
    "children": [
      { "id": "pause", "kind": "box", "interactive": true, "style": { "width": 200, "height": 60 } }
    ]
  }
}
```

## A padded button is clean

```toml
[game]
coverage = []

[[game.profile]]
id = "tv"
kind = "console"
width = 1920
height = 1080
```

```json expect=clean file=design/scenes/hud.scene.json
{
  "viewport": { "width": 1920, "height": 1080 },
  "root": {
    "id": "root",
    "kind": "box",
    "style": { "width": 1920, "height": 1080, "padding": 100 },
    "children": [
      { "id": "pause", "kind": "box", "interactive": true, "style": { "width": 200, "height": 60 } }
    ]
  }
}
```
