<!-- Template material: MPL-2.0 with the additional permission in TEMPLATE-LICENSE.txt. -->
# minimax-map ( AOD_MinimaxMap )

Applies spatially varying minimum and maximum filters using a radius map.

Choose Maximum to expand or Minimum to contract. Radius Map is optional: white
uses the full Radius, black uses zero, and intermediate values interpolate the
radius. Map Channel selects luminance, red, green, blue or alpha, and Invert Map
reverses the selected channel. An absent map always uses the full radius.
With a map, Maximum on Alpha or Color & Alpha reads the map at each source pixel
and expands outward from it, including into a black/transparent map background.
Minimum and Color-only currently use the map at each output pixel instead.

Channels selects Alpha, Color, or Color & Alpha; Shape selects Circle, Square,
Horizontal or Vertical. Map images are scaled to the source dimensions. For
predictable alignment, use a map precomposition with the same dimensions as the
source and place it at the origin. Alpha expansion propagates the color from the
strongest-alpha source pixel. Color processing operates on premultiplied channels
independently and may differ visually from Adobe's built-in Minimax.

In AE 2025, a checked-out layer can omit masks and effects. Precompose shape,
masked or effect-generated maps and select that precomp as Radius Map. Select
Luminance for an opaque black/white map or Alpha for transparency. AE 2025 tests
verified different expansion on the two sides and map inversion at 8 and 16 bpc;
a 32-bpc project also worked through the host's compatibility conversion.

Mapped Maximum skips opaque interiors when their contribution cannot change
the result. This accelerates filled black line art while retaining the original
pixel values, including the mapped edge and partially transparent areas.

This preview supports 8/16-bpc CPU rendering, not native 32-bpc or SmartFX.
Processing is restricted to the layer bounds; precompose on a larger transparent
canvas to accommodate expansion. Large radii can be slow.

This is the After Effects plugin **AOD_MinimaxMap**, which provides the **AOD_MinimaxMap.aex** plugin file for Adobe After Effects.

## Building the Plugin

See the [main README](../../README.md) for instructions on how to build the plugin.

## Licensing

This plugin is contributed under MPL-2.0. Its package inherits the workspace
license. The template-derived material also carries the additional permission
in [TEMPLATE-LICENSE.txt](TEMPLATE-LICENSE.txt); that permission does not extend
to the plugin's separately contributed effect implementation.


`utils` and code copied from existing repository plugins remain subject to the
ordinary MPL. When distributing binaries containing such code, make its
corresponding source available and tell recipients how to obtain it, including
any changes to covered files. Third-party dependencies retain their own terms
and notice requirements. Moving excluded code into a generated file does not
give it the template permission.

See the [licensing guide](../../LICENSING.md) and
[contribution terms](../../CONTRIBUTING.md) when working in the original workspace.
