//! Perform tests against a guide with rich content, including short and
//! long entries, as well as menus.

use rstest::*;

mod fixtures;

use fixtures::*;

use norton_guide::entry::{Entry, Long, Short};
use norton_guide::magic::GuideMaker;
use norton_guide::{NortonGuide, NortonGuideError};

#[rstest]
fn test_os_lib_magic(os_lib: NortonGuide) {
    assert_eq!(os_lib.magic(), GuideMaker::NortonGuide);
}

#[rstest]
fn test_os_lib_is_valid(os_lib: NortonGuide) {
    assert!(os_lib.is_valid());
}

#[rstest]
fn test_os_lib_title(os_lib: NortonGuide) {
    assert_eq!(os_lib.title(), "OSLIB v1.06");
}

#[rstest]
fn test_os_lib_credits(os_lib: NortonGuide) {
    assert_eq!(
        os_lib.credits(),
        &[
            "│ OSLIB v1.06",
            "│ OSLIB Is Free Software with NO WARRANTY!",
            "│",
            "│ This library was compiled by Dave Pearson.",
            "│ davep@hagbard.demon.co.uk",
        ]
    );
}

#[rstest]
fn test_magic_string(os_lib: NortonGuide) {
    assert_eq!(os_lib.magic_string(), "NG");
}

#[rstest]
fn test_made_with(os_lib: NortonGuide) {
    assert_eq!(os_lib.made_with(), "Norton Guide");
}

#[rstest]
fn test_menu_count(os_lib: NortonGuide) {
    assert_eq!(os_lib.menu_count(), 1);
}

#[rstest]
fn test_menu_title(os_lib: NortonGuide) {
    assert_eq!(os_lib.menu(0).unwrap().title(), "OSLIB");
}

#[rstest]
fn test_menu_prompt_count(os_lib: NortonGuide) {
    assert_eq!(os_lib.menu(0).unwrap().prompt_count(), 5);
}

#[rstest]
fn test_menu_prompt(os_lib: NortonGuide) {
    assert_eq!(os_lib.menu(0).unwrap().prompt(0).unwrap(), "Functions");
}

#[rstest]
fn test_menu_offset(os_lib: NortonGuide) {
    assert_eq!(os_lib.menu(0).unwrap().offset(0).unwrap(), 525);
}

#[rstest]
fn test_first_entry_is_short(mut os_lib: NortonGuide) {
    assert!(matches!(os_lib.load().unwrap(), Entry::Short(_)));
}

#[rstest]
fn test_first_line_of_first_entry_is_correct(mut os_lib: NortonGuide) {
    assert_eq!(
        Short::try_from(os_lib.load().unwrap())
            .unwrap()
            .lines
            .first()
            .unwrap(),
        " OL_95AppTitle()          Set/get the Windows 95 application title."
    );
}

#[rstest]
fn test_first_entry_has_correct_line_count(mut os_lib: NortonGuide) {
    assert_eq!(
        Short::try_from(os_lib.load().unwrap()).unwrap().lines.len(),
        13
    );
}

#[rstest]
fn test_repeated_load_loads_same_entry(mut os_lib: NortonGuide) {
    assert_eq!(
        Short::try_from(os_lib.load().unwrap())
            .unwrap()
            .common
            .offset,
        Short::try_from(os_lib.load().unwrap())
            .unwrap()
            .common
            .offset
    );
}

#[rstest]
fn test_second_entry_is_long(mut os_lib: NortonGuide) {
    assert!(matches!(
        os_lib.skip().unwrap().load().unwrap(),
        Entry::Long(_)
    ));
}

#[rstest]
fn test_second_entry_has_correct_line_count(mut os_lib: NortonGuide) {
    assert_eq!(
        Long::try_from(os_lib.skip().unwrap().load().unwrap())
            .unwrap()
            .lines
            .len(),
        38
    );
}

#[rstest]
fn test_second_entry_first_line_is_correct(mut os_lib: NortonGuide) {
    assert_eq!(
        Long::try_from(os_lib.skip().unwrap().load().unwrap())
            .unwrap()
            .lines
            .first()
            .unwrap(),
        " ^bOL_95AppTitle()"
    );
}

#[rstest]
fn test_count_entries(mut os_lib: NortonGuide) {
    let mut count = 0;
    while os_lib.skip().is_ok() {
        count += 1;
    }
    assert_eq!(count, 28);
}

#[rstest]
fn test_count_entry_types(mut os_lib: NortonGuide) {
    let mut short_count = 0;
    let mut long_count = 0;
    while let Ok(entry) = os_lib.load() {
        match entry {
            Entry::Short(_) => short_count += 1,
            Entry::Long(_) => long_count += 1,
        }
        os_lib.skip().unwrap();
    }
    assert_eq!(short_count, 3);
    assert_eq!(long_count, 25);
}

#[rstest]
fn test_first_entry_normalized_offsets(mut os_lib: NortonGuide) {
    let short = Short::try_from(os_lib.load().unwrap()).unwrap();
    assert_eq!(short.common.previous, None);
    assert!(short.offsets.iter().all(Option::is_some));
}

#[rstest]
fn test_second_entry_normalized_offsets(mut os_lib: NortonGuide) {
    let long = Long::try_from(os_lib.skip().unwrap().load().unwrap()).unwrap();
    assert_eq!(long.common.previous, None);
    assert!(long.common.next.is_some());
    let see_also = long.see_also.expect("second entry should have see-also");
    assert!(see_also.offsets.iter().all(Option::is_some));
}

#[rstest]
fn test_first_entry_offset_matches_first_entry(mut os_lib: NortonGuide) {
    let first = Short::try_from(os_lib.load().unwrap()).unwrap();
    assert_eq!(os_lib.first_entry_offset(), first.common.offset);
}

#[rstest]
fn test_file_len_matches_metadata(os_lib: NortonGuide) {
    let expected = std::fs::metadata(os_lib.path()).unwrap().len();
    assert_eq!(os_lib.file_len(), expected);
}

#[rstest]
fn test_load_first_after_seeking_elsewhere(mut os_lib: NortonGuide) {
    let expected_offset = os_lib.first_entry_offset();
    os_lib.skip().unwrap().skip().unwrap();
    assert_ne!(os_lib.reader().position().unwrap(), expected_offset);

    let first = Short::try_from(os_lib.load_first().unwrap()).unwrap();
    assert_eq!(first.common.offset, expected_offset);
    assert_eq!(os_lib.reader().position().unwrap(), expected_offset);
}

#[rstest]
fn test_goto_first_resets_cursor(mut os_lib: NortonGuide) {
    let expected_offset = os_lib.first_entry_offset();
    os_lib.skip().unwrap();
    assert_ne!(os_lib.reader().position().unwrap(), expected_offset);

    os_lib.goto_first().unwrap();
    assert_eq!(os_lib.reader().position().unwrap(), expected_offset);
}

#[rstest]
fn test_load_at_menu_offset(mut os_lib: NortonGuide) {
    let menu_offset = u64::from(os_lib.menu(0).unwrap().offset(0).unwrap());
    os_lib.skip().unwrap();

    let entry = Short::try_from(os_lib.load_at(menu_offset).unwrap()).unwrap();
    assert_eq!(entry.common.offset, menu_offset);
    assert_eq!(os_lib.reader().position().unwrap(), menu_offset);
}

#[rstest]
#[case::past_eof(100)]
#[case::at_eof(0)]
fn test_load_at_out_of_bounds_fails(mut os_lib: NortonGuide, #[case] extra: u64) {
    let file_len = os_lib.file_len();
    let target = file_len + extra;
    assert!(matches!(
        os_lib.load_at(target).unwrap_err(),
        NortonGuideError::OffsetOutOfBounds {
            offset,
            file_len: reported_len
        } if offset == target && reported_len == file_len
    ));
}

#[rstest]
fn test_load_at_one_byte_before_eof_fails(mut os_lib: NortonGuide) {
    let file_len = os_lib.file_len();
    let target = file_len - 1;
    assert!(matches!(
        os_lib.load_at(target).unwrap_err(),
        NortonGuideError::OffsetOutOfBounds {
            offset,
            file_len: reported_len
        } if offset == target && reported_len == file_len
    ));
}

// test_rich_guide.rs ends here
