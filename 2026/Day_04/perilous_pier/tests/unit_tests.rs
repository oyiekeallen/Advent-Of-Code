use perilous_pier::{minimum_instructions_multiline, minimum_instructions_single_line};
use std::io::Cursor;

#[test]
fn test_minimum_instructions_part2_example() {
    let input_data = "\
      rro??
      ?g
      ?g???
      ??r?????
      ??g?
      ??
      yy?v?o
      ???v
      b?g??
      ?y??v?or
      ????r?o
      ??
      ?????
      ?r??v?r
      ";
    let mut cursor = Cursor::new(input_data);
    assert_eq!(minimum_instructions_single_line(&mut cursor), 16);
}


#[test]
fn test_minimum_instructions_example() {
    let input_data = "\
      rgbrgbrgbr
      ?rv
      o??v???y
      ??bg?v??
      ??b?????
      ???
";
    let mut cursor = Cursor::new(input_data);
    assert_eq!(minimum_instructions_multiline(&mut cursor), 16);
}

#[test]
fn test_individual_barcodes() {
    let cases = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    for (barcode, expected) in cases {
        let mut cursor = Cursor::new(barcode);
        assert_eq!(
            minimum_instructions_multiline(&mut cursor),
            expected,
            "Failed on barcode: {}",
            barcode
        );
    }
}
