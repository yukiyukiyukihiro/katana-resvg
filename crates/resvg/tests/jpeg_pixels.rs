// Copyright 2026 the Resvg Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

#![cfg(feature = "raster-images")]

use resvg::{tiny_skia, usvg};

#[test]
fn jpeg_matches_independent_rgb_decode_before_scaling() {
    // libjpeg-turbo の整数 IDCT で得た基準値を使い、拡大時の補間と復号誤差を区別する。
    let expected = tiny_skia::Pixmap::decode_png(include_bytes!("resources/jpeg-rgb.png")).unwrap();
    let options = usvg::Options {
        resources_dir: Some(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/resources"),
        ),
        ..usvg::Options::default()
    };
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64"
        xmlns:xlink="http://www.w3.org/1999/xlink">
        <image width="64" height="64" xlink:href="image.jpg"/>
    </svg>"#;
    let tree = usvg::Tree::from_str(svg, &options).unwrap();
    let mut actual = tiny_skia::Pixmap::new(64, 64).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::identity(),
        &mut actual.as_mut(),
    );
    assert_eq!(actual.width(), expected.width());
    assert_eq!(actual.height(), expected.height());
    let different = actual
        .pixels()
        .iter()
        .zip(expected.pixels())
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(different, 0);
}
