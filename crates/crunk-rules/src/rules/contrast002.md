<!-- mdtest: rule=CONTRAST002 -->
# CONTRAST002 scene-text-contrast-below-floor

Text in a scene document is readable against what it sits on. Each block is one scene file under `design/scenes/`.

## What it does

Reads each `design/scenes/*.scene.html` and, for every element that holds its own text, resolves the text colour and the backdrop the way a browser paints them: inline `style` attributes and the supported `<style>` rules, `var(--token)` read through the project's tokens, an unspecified colour taken as black and an unspecified backdrop as white, a translucent colour composited over what is behind it. It fires when the WCAG 2.x contrast ratio is below 4.5, or below 3.0 for large text (24 px and up, or 18.66 px and up when bold). The check is repeated for every `[palette.modes.<name>]` mode that changes a token, and the message names the mode. A `disabled` or `aria-disabled="true"` control, a `display: none` or `visibility: hidden` element and a script or style block are not judged.

A text element on a background image or gradient, or one whose colour is an undefined token, cannot be judged here; the rule reports those as unresolved and leaves them to the rendered contrast check. A project with no scene documents is not judged.

## Why it matters

Low-contrast text is hard to read for many people and unreadable for some, and the design's tokens are the one place the whole palette can be fixed.

## Remedy

Pick a text or background colour that clears the floor, or enlarge the text if it is a heading that can honestly be large.

## Examples

### Pale grey text on the default white page fires

```html expect=fire file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px">
<p data-id="note" style="color:#aaaaaa">Hard to read</p>
</div>
```

### Dark text on a light background is clean

```html expect=clean file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px;background:#ffffff">
<p data-id="note" style="color:#222222">Easy to read</p>
</div>
```

### Large text is held to the lower floor

```html expect=clean file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px;background:#ffffff">
<h1 data-id="title" style="color:#808080;font-size:32px">A big title</h1>
</div>
```

### Text over a darker backdrop inherited from a parent fires

```html expect=fire file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px;background:#333333">
<p data-id="note" style="color:#444444">Dim on dark</p>
</div>
```
