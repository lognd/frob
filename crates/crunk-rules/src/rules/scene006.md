<!-- mdtest: rule=SCENE006 -->
# SCENE006 scene-copy-element-empty

An element that names a copy key has the copy written inside it.

## What it does

Fires for an element with a `data-copy` attribute that has no text and no child elements. The scene solver measures the text written in the scene, not the content file behind the key, so such an element solves to zero size.

## Why it matters

A zero-size element hides every layout problem around it: the overflow, overlap and responsive rules judge a box that is not the one a reader will see.

## Remedy

Write the copy between the tags. `data-copy` only names the content key (CONTENT003 checks that the key exists); it is not substituted into the scene.

## Examples

### An empty element naming a copy key fires

```html expect=fire file=design/scenes/home.scene.html
<p data-id="a" data-copy="home.title"></p>
```

### An element with its copy written inside is clean

```html expect=clean file=design/scenes/home.scene.html
<p data-id="a" data-copy="home.title">Welcome</p>
```
