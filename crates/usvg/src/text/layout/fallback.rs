// Copyright 2022 the Resvg Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

use super::*;

/// Text shaping with font fallback.
pub(crate) fn shape_text(
    text: &str,
    font: Arc<ResolvedFont>,
    small_caps: bool,
    apply_kerning: bool,
    variations: &[crate::FontVariation],
    font_size: f32,
    font_optical_sizing: crate::FontOpticalSizing,
    resolver: &FontResolver,
    fontdb: &mut Arc<fontdb::Database>,
) -> Vec<Glyph> {
    let mut glyphs = shape_text_with_font(
        text,
        font.clone(),
        small_caps,
        apply_kerning,
        variations,
        font_size,
        font_optical_sizing,
    )
    .unwrap_or_default();

    // Remember all fonts used for shaping.
    let mut used_fonts = vec![font.id];

    // Loop until all glyphs become resolved or until no more fonts are left.
    'outer: loop {
        let mut missing = None;
        for glyph in &glyphs {
            if glyph.is_missing() {
                missing = Some(glyph.byte_idx.char_from(text));
                break;
            }
        }

        if let Some(c) = missing {
            let fallback_font = match (resolver.select_fallback)(c, &used_fonts, fontdb)
                .and_then(|id| fontdb.load_font(id, variations))
            {
                Some(v) => Arc::new(v),
                None => break 'outer,
            };

            // Shape again, using a new font.
            let fallback_glyphs = shape_text_with_font(
                text,
                fallback_font.clone(),
                small_caps,
                apply_kerning,
                variations,
                font_size,
                font_optical_sizing,
            )
            .unwrap_or_default();

            let all_matched = fallback_glyphs.iter().all(|g| !g.is_missing());
            let same_cluster_boundaries = glyphs.len() == fallback_glyphs.len()
                && glyphs
                    .iter()
                    .zip(&fallback_glyphs)
                    .all(|(primary, fallback)| primary.byte_idx == fallback.byte_idx);
            if all_matched && !same_cluster_boundaries {
                // WHY: 同じbyte境界なら主faceのcluster対応を保ち、異なる場合だけ従来の全置換を使う。
                // Replace all glyphs when all of them were matched.
                glyphs = fallback_glyphs;
                break 'outer;
            }

            // We assume, that shaping with an any font will produce the same amount of glyphs.
            // This is incorrect, but good enough for now.
            if glyphs.len() != fallback_glyphs.len() {
                break 'outer;
            }

            if all_matched && same_cluster_boundaries {
                replace_missing_clusters(&mut glyphs, &fallback_glyphs);
            } else {
                for i in 0..glyphs.len() {
                    if glyphs[i].is_missing() && !fallback_glyphs[i].is_missing() {
                        glyphs[i] = fallback_glyphs[i].clone();
                    }
                }
            }

            // Remember this font.
            used_fonts.push(fallback_font.id);
        } else {
            break 'outer;
        }
    }

    // Warn about missing glyphs.
    for glyph in &glyphs {
        if glyph.is_missing() {
            let c = glyph.byte_idx.char_from(text);
            // TODO: print a full grapheme
            log::warn!(
                "No fonts with a {}/U+{:X} character were found.",
                c,
                c as u32
            );
        }
    }

    glyphs
}

fn replace_missing_clusters(glyphs: &mut [Glyph], fallback_glyphs: &[Glyph]) {
    let mut start = 0;
    while start < glyphs.len() {
        let cluster = glyphs[start].byte_idx;
        let mut end = start + 1;
        while end < glyphs.len() && glyphs[end].byte_idx == cluster {
            end += 1;
        }
        if glyphs[start..end].iter().any(Glyph::is_missing) {
            glyphs[start..end].clone_from_slice(&fallback_glyphs[start..end]);
        }
        start = end;
    }
}
