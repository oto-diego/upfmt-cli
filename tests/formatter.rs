use upfmt::{
    format_compact, format_csv_header, format_csv_row, format_verbose, parse_seconds,
    ParseError, Uptime,
};

#[test]
fn splits_known_uptime() {
    let uptime = Uptime::from_secs(93_784);
    assert_eq!(uptime.total_seconds, 93_784);
    assert_eq!(uptime.days, 1);
    assert_eq!(uptime.hours, 2);
    assert_eq!(uptime.minutes, 3);
    assert_eq!(format_compact(93_784), "1d 2h 3m");
}

#[test]
fn verbose_uses_plural_units() {
    assert_eq!(format_verbose(93_784), "1 day, 2 hours, 3 minutes");
    assert_eq!(format_verbose(60), "0 days, 0 hours, 1 minute");
}

#[test]
fn csv_header_and_row_are_stable() {
    assert_eq!(format_csv_header(), "seconds,days,hours,minutes");
    assert_eq!(format_csv_row(93_784), "93784,1,2,3");
}

#[test]
fn parser_rejects_empty_input() {
    assert_eq!(parse_seconds("   "), Err(ParseError::Empty));
}

#[test]
fn parser_rejects_non_digits() {
    assert_eq!(parse_seconds("12x"), Err(ParseError::InvalidChar('x')));
}

#[test]
fn parser_detects_overflow() {
    assert_eq!(
        parse_seconds("18446744073709551616"),
        Err(ParseError::Overflow)
    );
}
