# KatanA resvg maintenance scope

The current release candidate is based on upstream resvg v0.49.0
(`66ee0dc7d787d7e0b0ab3085b7849f78838cf2ba`). Its candidate package versions
are `katana-usvg` and `katana-resvg` `0.49.0-katana.4`. The Rust library names
remain `usvg` and `resvg`. This candidate is still under validation and has not
been published or adopted by KRR. The earlier v0.48 merge and publication
attempt remain historical evidence and do not establish a successful release.
The original Apache-2.0 OR MIT licenses and contributor attribution remain in
effect.

The original fork introduced three fixes for issue #1.

- Preserve primary-font glyphs when fallback-font shaping supplies missing
  glyphs.
- Include stroke bounds in path layer bounds, including axis-aligned lines.
- Resolve CSS `ex` units using metrics from the physical font selected by the
  resolver.

Upstream v0.49.0 already includes dominant-baseline inheritance through nested
text elements. That upstream behavior is retained in this candidate and is
separate from the three approved fork-specific fixes.

[Issue #1](https://github.com/yukiyukiyukihiro/katana-resvg/issues/1) tracks the original fixes.
[Issue #4](https://github.com/yukiyukiyukihiro/katana-resvg/issues/4) covers a separate
SVG compatibility fix for context paints in masks. The regression compares the
paint inherited from a `<use>` element with an explicit gradient.

## Maintenance and exit policy

At each KRR dependency update, compare the latest upstream release and main
branch with these patches. Reassess every patch before updating the base; a
clean application alone is not evidence of correctness. Preserve upstream
tests and add focused regressions for the changes above.

When an upstream release contains equivalent fixes, validate it against KRR's
rendering, font identity, performance, and memory requirements, then return to
the upstream packages. The 0.49.0 candidate has not yet passed the formal
quality and performance gates or completed publication; permission to publish
the fork does not itself establish product adoption. This fork does not
promise an independent feature roadmap or a faster upstream release schedule.

Related upstream discussion: https://github.com/linebender/resvg/issues/486
concerns shaping and fallback. It does not establish that all three changes
have already been reported or accepted upstream.

## JPEG reference verification

The nine affected structure/image cases use the same 64 by 64 progressive JPEG.
The original JPEG remains unchanged. The native-size regression compares every
channel against a separate decoder before any SVG scaling or interpolation.

To reproduce the reference from the repository root with libjpeg-turbo 3.2.1
and ImageMagick, run:

```sh
djpeg -dct int -rgb -outfile image.ppm crates/resvg/tests/resources/image.jpg
magick image.ppm -strip PNG24:jpeg-rgb.png
```

The 12,288 RGB bytes have SHA-256
`047d35a0e29320e7c702261f84255295ecd87f7128bf6acc2d773723dc2fed05`.
Version 0.5.15 differed at 90 pixels, by up to two levels per channel.
Version 0.5.19 matches all channels. To isolate scaling from decoding,
the expected 300-pixel-wide renders were generated with the previous
0.49.0-katana.3 renderer using that independent PNG as a data URI in
temporary copies of the SVG files. The tests still load the original JPEGs
and apply the same comparison tolerance as all other SVG fixtures.
