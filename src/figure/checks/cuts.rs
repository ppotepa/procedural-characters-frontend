//! The cuts of hair: where the hairline runs and where the locks lie.
use super::super::cuts::style_of;
use super::super::person::Cut;

#[test]
fn a_centre_part_leaves_no_bare_strip() {
    let brow = (style_of(Cut::CentrePart).low)(0.0);
    assert!(brow <= 44.0, "{brow}");
}

#[test]
fn short_hair_recedes_at_the_temples() {
    let low = style_of(Cut::Crop).low;
    let (temple, around) = (low(38.0), (low(20.0) + low(56.0)) / 2.0);
    assert!(temple >= around + 5.0, "{temple} over {around}");
}
