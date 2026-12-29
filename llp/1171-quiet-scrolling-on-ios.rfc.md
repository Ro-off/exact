# LLP 1171: A scroll frame that changes nothing costs nothing, and an image is drawn once

**Type:** RFC
**Status:** Rounded overflow clips on iOS
**Governs:** `apple/swift/Style.swift`, `apple/swift/ApplierMount.swift`, `apple/swift/RowRecycle.swift`, `apple/swift/GestureBridge.swift`, `apple/motion/MotionHost.swift`, `apple/transform/TransformHost.swift`

## Rounded overflow clips

A card with `border-radius=18 overflow="clip"` keeps its radius for background
and border paint. Core Animation can draw it without masking its children
when their paint already fits. The authored clip still limits hits.

For a whole box with four equal circular corners, take each child's frame
and the extent of its shadow. A child that clips contains its descendants.
Keep the mask for any paint the host cannot bound, including independent
outlines, native controls, scrolling content and moving layers.

Each rectangle must fit the box. In the corner squares, its furthest point
from the corner's centre must be at least one device pixel inside the arc.
The nearest horizontal and vertical edges give that worst corner. A row
between the corner squares may span the card's full width.

Decide during layout before the transaction commits. Placement, restyling,
reuse and motion invalidate the decision, including motion that changes
only the presentation layer. Scrolling the enclosing list leaves it alone.

## Measure

On an iPhone 18 Pro simulator running iOS 27.0, Color Off-screen Rendered
highlighted 11 of 11 padded cards with the mask and zero with it removed.
A separate masked control remained highlighted. This counts highlighted
cards. It does not measure GPU passes or frame time.

The `whole_box_clip_uses_the_layer_bounds` test checks mask changes and
compares twelve cards with a clipped reference in light and dark. On the
same simulator, the presented images differed at ten device pixels in
each appearance, all on the curves and by one level in 255.
