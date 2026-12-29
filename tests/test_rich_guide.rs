//! Perform tests against a guide with rich content, including short and
//! long entries, as well as menus.

use rstest::*;

mod fixtures;

use fixtures::*;

use norton_guide::entry::{Entry, EntryType, Link, Long, Short};
use norton_guide::magic::GuideMaker;
use norton_guide::{Header, NortonGuide, NortonGuideError};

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
    assert!(!see_also.is_empty());
    assert!(see_also.items().iter().all(|item| item.offset.is_some()));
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

#[rstest]
fn test_entries_yields_all_entries_in_order(mut os_lib: NortonGuide) {
    let entries: Vec<Entry> = os_lib
        .entries()
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();

    assert_eq!(entries.len(), 28);

    let short_count = entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Short(_)))
        .count();
    let long_count = entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Long(_)))
        .count();
    assert_eq!(short_count, 3);
    assert_eq!(long_count, 25);

    let offsets: Vec<u64> = entries
        .iter()
        .map(|entry| match entry {
            Entry::Short(short) => short.common.offset,
            Entry::Long(long) => long.common.offset,
        })
        .collect();
    assert!(offsets.windows(2).all(|pair| pair[0] < pair[1]));
}

#[rstest]
fn test_entries_starts_from_first_entry_after_seeking(mut os_lib: NortonGuide) {
    let first_offset = os_lib.first_entry_offset();

    // Seek into the middle of the guide.
    os_lib.skip().unwrap().skip().unwrap();
    let mid_entries: Vec<Entry> = os_lib
        .entries()
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(mid_entries.len(), 28);
    let first_from_mid = match &mid_entries[0] {
        Entry::Short(short) => short.common.offset,
        Entry::Long(long) => long.common.offset,
    };
    assert_eq!(first_from_mid, first_offset);

    // Seek to the end of the guide.
    let file_len = os_lib.file_len();
    os_lib.goto(file_len).unwrap();
    let end_entries: Vec<Entry> = os_lib
        .entries()
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(end_entries.len(), 28);
}

#[rstest]
#[case::single_padding_byte(&[0u8; 1])]
#[case::null_padding(&[0u8; 16])]
#[case::ff_padding(&[0xFFu8; 16])]
fn test_entries_terminates_cleanly_on_trailing_padding(
    os_lib: NortonGuide,
    #[case] padding: &[u8],
) {
    let mut bytes = std::fs::read(os_lib.path()).unwrap();
    bytes.extend_from_slice(padding);

    let temp_path = std::env::temp_dir().join(format!(
        "norton_guide_padded_{}_{}_{}.ng",
        std::process::id(),
        padding.len(),
        padding[0]
    ));
    std::fs::write(&temp_path, &bytes).unwrap();

    let result = NortonGuide::open(&temp_path)
        .unwrap()
        .entries()
        .unwrap()
        .collect::<Result<Vec<_>, _>>();
    let _ = std::fs::remove_file(&temp_path);

    let entries = result.unwrap();
    assert_eq!(entries.len(), 28);
}

#[rstest]
fn test_menus_and_menu_items(os_lib: NortonGuide) {
    assert_eq!(os_lib.menus().len(), 1);
    let menu = &os_lib.menus()[0];
    assert_eq!(menu.title(), "OSLIB");
    assert_eq!(menu.len(), 5);
    assert!(!menu.is_empty());
    assert_eq!(menu.items()[0], Link::new("Functions", Some(525)));
    assert_eq!(menu.prompt(0), Some("Functions"));
    assert_eq!(menu.offset(0), Some(525));
}

#[rstest]
fn test_short_links_and_entry_accessors(mut os_lib: NortonGuide) {
    let entry = os_lib.load_first().unwrap();
    assert!(entry.is_short());
    assert!(!entry.is_long());
    assert_eq!(entry.entry_type(), EntryType::Short);
    assert_eq!(entry.offset(), os_lib.first_entry_offset());
    assert_eq!(entry.lines().len(), 13);
    assert_eq!(entry.previous(), None);
    assert_eq!(entry.see_also(), None);

    let short = Short::try_from(entry).unwrap();
    let links: Vec<_> = short.links().collect();
    assert_eq!(links.len(), 13);
    assert_eq!(
        links[0].0,
        " OL_95AppTitle()          Set/get the Windows 95 application title."
    );
    assert!(links.iter().all(|(_, offset)| offset.is_some()));
}

#[rstest]
fn test_long_entry_accessors_and_see_also_items(mut os_lib: NortonGuide) {
    let entry = os_lib.skip().unwrap().load().unwrap();
    assert!(entry.is_long());
    assert!(!entry.is_short());
    assert_eq!(entry.entry_type(), EntryType::Long);
    assert_eq!(entry.lines().len(), 38);
    assert_eq!(entry.previous(), None);
    assert!(entry.next().is_some());
    assert!(entry.parent().exists());

    let see_also = entry.see_also().expect("second entry should have see-also");
    assert!(!see_also.is_empty());
    assert_eq!(see_also.len(), see_also.items().len());
    assert_eq!(see_also.prompt(0), Some(see_also.items()[0].text.as_str()));
    assert_eq!(see_also.offset(0), see_also.items()[0].offset);
    assert!(see_also.offset(0).is_some());
}

#[rstest]
fn test_entry_plain_text_and_source_text(mut os_lib: NortonGuide) {
    let entry = os_lib.skip().unwrap().load().unwrap();
    let source = entry.source_text();
    let plain = entry.plain_text();

    assert_eq!(source.lines().next(), Some(" ^bOL_95AppTitle()"));
    assert_eq!(plain.lines().next(), Some(" OL_95AppTitle()"));
    assert_eq!(source.lines().count(), entry.lines().len());
    assert_eq!(plain.lines().count(), entry.lines().len());
}

#[rstest]
fn test_header_open_matches_guide_metadata(os_lib: NortonGuide) {
    let header = Header::open(os_lib.path()).unwrap();
    assert_eq!(&header, os_lib.header());
    assert_eq!(header.title(), os_lib.title());
    assert_eq!(header.credits(), os_lib.credits());
    assert_eq!(header.credits_text(), os_lib.credits().join("\n"));
    assert_eq!(header.made_with(), os_lib.made_with());
    assert_eq!(header.magic_string(), os_lib.magic_string());
    assert_eq!(header.guide_maker(), os_lib.magic());
    assert_eq!(header.menu_count(), os_lib.menu_count());
    assert!(header.is_valid());
    assert!(NortonGuide::is_guide(os_lib.path()));
}

// test_rich_guide.rs ends here
