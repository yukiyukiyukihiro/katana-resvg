// Copyright 2022 the Resvg Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::*;

/// Converts a text into a list of glyph IDs.
///
/// This function will do the BIDI reordering and text shaping.
pub(super) fn shape_text_with_font(
    text: &str,
    font: Arc<ResolvedFont>,
    small_caps: bool,
    apply_kerning: bool,
    variations: &[crate::FontVariation],
    font_size: f32,
    font_optical_sizing: crate::FontOpticalSizing,
) -> Option<Vec<Glyph>> {
    use crate::text::OPSZ;
    use harfrust::{Buffer, Feature, ShaperFont, Tag};
    // 明示された軸を優先し、フォントに存在しない軸はインスタンス生成時に無視される。
    let optical = (font_optical_sizing == crate::FontOpticalSizing::Auto
        && !variations.iter().any(|v| v.tag == *b"opsz"))
    .then_some((OPSZ, font_size));
    let instance = font
        .shaping
        .instance_builder()
        .variations(
            variations
                .iter()
                .map(|v| (Tag::from_be_bytes(v.tag), v.value))
                .chain(optical),
        )
        .build();
    let shaper = ShaperFont::new(&instance);
    let bidi_info = unicode_bidi::BidiInfo::new(text, Some(unicode_bidi::Level::ltr()));
    let paragraph = &bidi_info.paragraphs[0];
    let line = paragraph.range.clone();

    let mut glyphs = Vec::new();

    let mut features = Vec::new();
    if small_caps {
        features.push(Feature::new(Tag::new(b"smcp"), 1, ..));
    }
    if !apply_kerning {
        features.push(Feature::new(Tag::new(b"kern"), 0, ..));
    }

    let (levels, runs) = bidi_info.visual_runs(paragraph, line);
    for run in runs.iter() {
        let sub_text = &text[run.clone()];
        if sub_text.is_empty() {
            continue;
        }

        let ltr = levels[run.start].is_ltr();
        let direction = if ltr {
            harfrust::Direction::LeftToRight
        } else {
            harfrust::Direction::RightToLeft
        };

        let mut buffer = Buffer::new();
        buffer.push_str(sub_text);
        buffer.set_direction(direction);

        // TODO: explicitly set language?
        buffer.guess_segment_properties();

        harfrust::shape(
            &shaper,
            &mut buffer,
            ShapeOptions::new().features(&features),
        )
        .map_err(|error| log::warn!("Text shaping failed: {error:?}"))
        .ok()?;

        let positions = buffer.glyph_positions();
        let infos = buffer.glyph_infos();

        for i in 0..buffer.len() {
            let pos = positions[i];
            let info = infos[i];
            let idx = run.start + info.cluster as usize;

            let start = info.cluster as usize;

            let end = if ltr {
                i.checked_add(1)
            } else {
                i.checked_sub(1)
            }
            .and_then(|last| infos.get(last))
            .map_or(sub_text.len(), |info| info.cluster as usize);

            glyphs.push(Glyph {
                byte_idx: ByteIndex::new(idx),
                cluster_len: end.checked_sub(start).unwrap_or(0), // TODO: can fail?
                text: sub_text[start..end].to_string(),
                id: GlyphId(info.glyph_id),
                dx: pos.x_offset,
                dy: pos.y_offset,
                width: pos.x_advance,
                font: font.clone(),
            });
        }
    }

    Some(glyphs)
}
