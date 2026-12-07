<!-- mdtest: rule=LAYOUT005 -->
# LAYOUT005 target-below-minimum-size

Interactive targets are large enough to hit. Each block is one scene file under `design/scenes/`. In a `*.scene.html` scene a native control (`button`, `a[href]`, `input` other than hidden, `select`, `textarea`, `summary`), a known interactive component, an element with a button-like `role` or a `tabindex` of 0 or more is a pointer or touch target; in a `*.scene.json` scene a node marked `"interactive": true` is.

## What it does

Fires for each interactive node narrower or shorter than 24 px, the WCAG 2.2 AA (2.5.8) minimum target size in CSS px. A `disabled` or `aria-disabled="true"` control, a negative-`tabindex` element, a link inside a sentence and an undersized target with a 24 px circle of clear space around its centre (the WCAG spacing exception) are exempt. A project with no scene files is not judged.

## Why it matters

Small targets are hard to hit for people with tremor, large fingers or a coarse pointer, and are easy to hit by mistake.

## Remedy

Enlarge the target (or its padding) to at least 24x24 px, or leave a 24 px circle of clear space around an undersized target (the WCAG spacing exception, applied automatically).

## Examples

### Two crowded 16 px square buttons fire

```json expect=fire file=design/scenes/home.scene.json
{
  "viewport": {
    "width": 400,
    "height": 300
  },
  "root": {
    "id": "root",
    "kind": "box",
    "style": {
      "width": 400,
      "height": 300
    },
    "children": [
      {
        "id": "ok",
        "kind": "box",
        "style": {
          "width": 16,
          "height": 16
        },
        "interactive": true
      },
      {
        "id": "next",
        "kind": "box",
        "style": {
          "width": 16,
          "height": 16
        },
        "interactive": true
      }
    ]
  }
}
```

### A 44 px square button is clean

```json expect=clean file=design/scenes/home.scene.json
{
  "viewport": {
    "width": 400,
    "height": 300
  },
  "root": {
    "id": "root",
    "kind": "box",
    "style": {
      "width": 400,
      "height": 300
    },
    "children": [
      {
        "id": "ok",
        "kind": "box",
        "style": {
          "width": 44,
          "height": 44
        },
        "interactive": true
      }
    ]
  }
}
```

### Two crowded 16 px HTML buttons fire

```html expect=fire file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px">
<button data-id="close" style="width:16px;height:16px">x</button>
<button data-id="next" style="width:16px;height:16px">y</button>
</div>
```

### A lone 16 px HTML button has room around it and is clean

```html expect=clean file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px">
<button data-id="close" style="width:16px;height:16px">x</button>
</div>
```

### A 44 px button and a small disabled one are clean

```html expect=clean file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px">
<button data-id="ok" style="width:44px;height:44px">OK</button>
<button data-id="off" disabled style="width:16px;height:16px">x</button>
</div>
```
