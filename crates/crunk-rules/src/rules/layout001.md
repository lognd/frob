<!-- mdtest: rule=LAYOUT001 -->
# LAYOUT001 child-overflows-parent

A scene node stays inside its parent's rectangle. Each block is one scene document (`design/scenes/*.scene.html`) of a default-preset project; the scene is solved with the crunk-layout solver (T1) and every node's absolute rectangle is compared with its parent's.

## What it does

Fires for each solved node whose rectangle extends more than half a pixel beyond its parent's on any side. An absolutely positioned or fixed node (an overlay, a badge, a tooltip) is out of flow and is not judged, and neither is a child of a parent that clips (`overflow` other than `visible`), since that spill is scrolled or cut on purpose. The root has no parent and is judged by LAYOUT003 against the viewport. A project with no scene files is not judged.

## Why it matters

Content that spills out of its container is cut off, covers its neighbours or forces scrolling, and the layout that looked right at one size breaks at another.

## Remedy

Size the child to fit (shrink, wrap or scroll it), enlarge the parent, or waive the rule with a reason when the overflow is intended.

## Examples

### A child wider than its parent fires

```html expect=fire file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px">
<div data-id="panel" style="width:200px;height:100px">
<div data-id="wide" style="width:300px;height:40px;flex-shrink:0"></div>
</div>
</div>
```

### A child inside its parent is clean

```html expect=clean file=design/scenes/home.scene.html
<div data-id="root" style="width:400px;height:300px">
<div data-id="panel" style="width:200px;height:100px">
<div data-id="wide" style="width:150px;height:40px;flex-shrink:0"></div>
</div>
</div>
```

### Inputs that cannot shrink below the browser default width fire

A text input with no `width` is about 11.5em wide, like a browser's. Two `width:100%` columns of such inputs cannot shrink below that inside a padded card, so the row spills out of the card.

```html expect=fire file=design/scenes/checkout.scene.html
<div data-id="root" style="width:390px;height:300px">
<div data-id="card" style="width:390px;padding:16px;display:flex;flex-direction:column">
<div data-id="row" style="display:flex;flex-direction:row;gap:12px">
<div data-id="exp" style="display:flex;flex-direction:column;width:100%;flex-grow:1"><label data-id="exp-l">Expiry</label><input data-id="exp-in" style="height:48px;padding-left:12px;padding-right:12px;box-sizing:border-box"></input></div>
<div data-id="cvc" style="display:flex;flex-direction:column;width:100%;flex-grow:1"><label data-id="cvc-l">Security code</label><input data-id="cvc-in" style="height:48px;padding-left:12px;padding-right:12px;box-sizing:border-box"></input></div>
</div></div></div>
```

### The same row with fixed-width inputs is clean

```html expect=clean file=design/scenes/checkout.scene.html
<div data-id="root" style="width:390px;height:300px">
<div data-id="card" style="width:390px;padding:16px;display:flex;flex-direction:column">
<div data-id="row" style="display:flex;flex-direction:row;gap:12px">
<div data-id="exp" style="display:flex;flex-direction:column;width:100%;flex-grow:1"><label data-id="exp-l">Expiry</label><input data-id="exp-in" style="width:140px;height:48px;padding-left:12px;padding-right:12px;box-sizing:border-box"></input></div>
<div data-id="cvc" style="display:flex;flex-direction:column;width:100%;flex-grow:1"><label data-id="cvc-l">Security code</label><input data-id="cvc-in" style="width:140px;height:48px;padding-left:12px;padding-right:12px;box-sizing:border-box"></input></div>
</div></div></div>
```
