use super::*;

#[test]
fn query_font_requires_complete_metrics_and_properties() {
    // A common metric for all characters, including the replacement.
    let mut data = vec![0; 60];
    data[10] = 5;
    data[12] = 6;
    data[14] = 7;
    data[42] = 255;
    data[52] = 7;
    data[54] = 2;
    let masks = FontInfo::parse(&data).unwrap().glyphs(true).unwrap();
    assert_eq!(masks[0].1.advance_64, 6 * 64);
    assert_eq!(masks.last().unwrap().1.ch, '�');
    for end in 0..data.len() {
        assert!(FontInfo::parse(&data[..end]).is_err());
    }
    for offset in [43, 46, 49, 56] {
        data[offset] = 1;
        assert!(FontInfo::parse(&data).is_err());
        data[offset] = 0;
    }
    data[10] = 129;
    assert!(FontInfo::parse(&data).unwrap().glyphs(true).is_err());
}

#[test]
fn missing_characters_cannot_remove_the_replacement() {
    // Three rows each with one low byte, where neither the default nor '?'
    // is addressable. The remaining glyph must not yield a panicking face.
    let mut data = vec![0; 60 + 3 * 12];
    data[40] = b'A';
    data[42] = b'A';
    data[50] = 2;
    data[52] = 8;
    data[56] = 3;
    data[64] = 8;
    let info = FontInfo::parse(&data).unwrap();
    assert!(info.metric(65).is_some());
    assert!(info.metric(321).is_none());
    assert!(info.glyphs(false).is_err());
}
