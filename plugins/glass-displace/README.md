# glass-displace ( AOD_GlassDisplace )

Applies map-driven glass refraction with parametric fractures and spectral dispersion.

![AOD_GlassDisplace preview](../../docs/catalog/assets/previews/glass-displace.png)

This is the After Effects plugin **AOD_GlassDisplace**, which provides the **AOD_GlassDisplace.aex** plugin file for Adobe After Effects.

## Controls

- **Height Map**: Choose a procedural shape (Sphere, Rounded Rectangle, Diamond, Ring, Broken Glass or Impact Glass), a custom layer, input luma or input alpha. Map channel, levels and inversion are configurable.
- **Broken Glass**: Cracks divide the full sheet into irregular pieces, stopping at earlier cuts. **Shard Size** sets their typical scale. **Center** and **Rotation** move the pattern.
- **Impact Glass**: **Center** locates the strike. **Size / Impact Diameter** sets the outer envelope; individual cracks usually stop short of it. **Impact Strength** extends the radial cracks, opens branches and increases the density of connecting arcs. Higher **Glass Thickness** limits spread and increases arc spacing. With **Seed** fixed, animating either control preserves the directions of the main cracks. These are relative visual controls for a stress-decay approximation, not measured material properties or a fracture simulation.
- **Both fracture shapes**: **Seed** changes the pattern. Turn **Show Cracks** off to keep the same tilted pieces without the refracting bevels, or adjust **Crack Width** to change their width. **Normal Strength** scales the tilt and bevel response. For fractures, **View → Height** shows **Relative Relief**: a visualization of the pieces and grooves, not a height map from which the normals can be reconstructed. **Normal** shows the actual orientation evaluated directly on each piece. Other shapes and image maps use central differences with **Normal Radius**.
- **Refraction**: Each camera ray is refracted from air into BK7-equivalent optical glass with the vector form of Snell's law, then projected onto the source plane. **Refraction** is calibrated in pixels at a 45-degree surface slope, so stronger slopes can produce substantially larger, nonlinear displacement. Choose nearest or bilinear sampling and transparent/clamp/tile/mirror edge handling.
- **Spectral Dispersion**: The effect integrates 380–780 nm visible light using wavelength-dependent N-BK7 Sellmeier indices and a CIE 1931 observer response converted to linear sRGB. **Auto Spectral Steps** selects 6–32 samples from the estimated spectral travel, refraction magnitude, height slope, render resolution, and sampling mode. Turn Auto off to reveal **Spectral Steps (Manual)** (3–32, default 8). The group is hidden when Chromatic Dispersion is zero.
- **Output**: Mix and alpha controls plus Height, Normal, Displacement, and Shard ID diagnostic views.
- **Antialiasing**: Final automatically checks four subpixel normals where refraction is active. Changes in slope use four refracted samples. A flat, tilted shard with identical normals uses a single bilinear lookup per wavelength to keep image detail sharp.

Controls that do not apply to the selected height source or shape are hidden dynamically.

## Compatibility

Version 0.6 reorganizes the controls and Shape menu. Reapply the effect and set up fracture controls again when upgrading older projects.

Spectral color weights account for each wavelength's alpha, so transparent samples do not darken visible colors. **Preserve Input Alpha** keeps the original matte and falls back to the original pixel when the refracted result is fully transparent. Opaque black remains black. With this option off, alpha follows the refracted samples. The same floating-point render path feeds 8, 16, and 32 bpc output conversion.

## Building the Plugin

See the [main README](../../README.md) for instructions on how to build the plugin.
