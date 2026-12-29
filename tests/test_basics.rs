mod fixtures;

use fixtures::*;

use norton_guide::entry::parent::EntryParent;
use norton_guide::entry::{Common, EntryType, Short};
use norton_guide::magic::GuideMaker;
use norton_guide::reader::Reader;
use norton_guide::{Header, NortonGuide, NortonGuideError};
use std::io::ErrorKind;
use std::path::PathBuf;

use rstest::*;

#[rstest]
fn test_open_non_existent_file_fails(missing_guide: PathBuf) {
    assert!(matches!(
        NortonGuide::open(missing_guide).unwrap_err(),
        NortonGuideError::Io(e) if e.kind() == ErrorKind::NotFound
    ));
}

#[rstest]
fn test_open_existing_file_succeeds(valid_guide: PathBuf) {
    assert!(NortonGuide::open(valid_guide).is_ok());
}

#[rstest]
fn test_path_method_returns_correct_path(valid_guide: PathBuf) {
    assert_eq!(NortonGuide::open(&valid_guide).unwrap().path(), valid_guide,);
}

#[rstest]
fn test_open_empty_file_fails(empty_guide: PathBuf) {
    assert!(matches!(
        NortonGuide::open(empty_guide).unwrap_err(),
        NortonGuideError::Io(e) if e.kind() == ErrorKind::UnexpectedEof
    ));
}

#[rstest]
fn test_is_valid(valid_guide: PathBuf) {
    assert!(NortonGuide::open(valid_guide).unwrap().is_valid());
}

#[rstest]
fn test_is_not_valid(not_a_guide: PathBuf) {
    assert!(matches!(
        NortonGuide::open(not_a_guide).unwrap_err(),
        NortonGuideError::BadMagicError { .. }
    ));
}

#[rstest]
fn test_goto_method_moves_cursor(valid_guide: PathBuf) {
    const POSITION: u64 = 10;
    assert_eq!(
        NortonGuide::open(valid_guide)
            .unwrap()
            .reader()
            .goto(POSITION)
            .unwrap(),
        POSITION
    );
}

#[rstest]
fn test_goto_method_past_end_of_file(valid_guide: PathBuf) {
    assert!(
        NortonGuide::open(valid_guide)
            .unwrap()
            .reader()
            .goto(1_000_000_000)
            .is_ok()
    );
}

#[rstest]
fn test_magic_method_returns_correct_value(valid_guide: PathBuf) {
    assert_eq!(
        NortonGuide::open(valid_guide).unwrap().magic(),
        GuideMaker::NortonGuide
    );
}

#[rstest]
fn test_magic_string_method_returns_correct_value(valid_guide: PathBuf) {
    assert_eq!(NortonGuide::open(valid_guide).unwrap().magic_string(), "NG");
}

#[rstest]
fn test_made_with(valid_guide: PathBuf) {
    assert_eq!(
        NortonGuide::open(valid_guide).unwrap().made_with(),
        "Norton Guide"
    );
}

#[rstest]
fn test_guide_title(valid_guide: PathBuf) {
    assert_eq!(
        NortonGuide::open(valid_guide).unwrap().title(),
        "Expert Guide"
    );
}

#[rstest]
fn test_menu_count(valid_guide: PathBuf) {
    assert_eq!(NortonGuide::open(valid_guide).unwrap().menu_count(), 1);
}

#[rstest]
fn test_menu_title(valid_guide: PathBuf) {
    assert_eq!(
        NortonGuide::open(valid_guide)
            .unwrap()
            .menu(0)
            .unwrap()
            .title(),
        "Expert Guide"
    );
}

#[rstest]
fn test_menu_content_count(valid_guide: PathBuf) {
    assert_eq!(
        NortonGuide::open(valid_guide)
            .unwrap()
            .menu(0)
            .unwrap()
            .prompt_count(),
        1
    );
}

#[rstest]
fn test_menu_prompt(valid_guide: PathBuf) {
    assert_eq!(
        NortonGuide::open(valid_guide)
            .unwrap()
            .menu(0)
            .unwrap()
            .prompt(0)
            .unwrap(),
        "Welcome To EG"
    );
}

#[rstest]
fn test_guide_credits(valid_guide: PathBuf) {
    let expected_credits = [
        "Expert Guide",
        "Copyright (c) 1997-2015 David A. Pearson",
        "",
        "email: davep@davep.org",
        "  web: http://www.davep.org/",
    ];
    assert_eq!(
        NortonGuide::open(valid_guide).unwrap().credits(),
        &expected_credits
    );
}

#[rstest]
fn test_common_invalid_entry_type_returns_error(valid_guide: PathBuf) {
    let mut reader = Reader::new(&valid_guide).unwrap();
    assert!(matches!(
        Common::new(&mut reader).unwrap_err(),
        NortonGuideError::UnexpectedEntryTypeError { .. }
    ));
}

#[rstest]
fn test_short_truncated_stream_returns_io_error(empty_guide: PathBuf) {
    let mut reader = Reader::new(&empty_guide).unwrap();
    let common = Common {
        offset: 0,
        entry_type: EntryType::Short,
        size: 10,
        line_count: 1,
        has_see_also: false,
        parent: EntryParent::default(),
        previous: None,
        next: None,
    };
    assert!(matches!(
        Short::new(common, &mut reader).unwrap_err(),
        NortonGuideError::Io(e) if e.kind() == ErrorKind::UnexpectedEof
    ));
}

#[rstest]
fn test_reader_len_and_is_empty(valid_guide: PathBuf, empty_guide: PathBuf) {
    let empty_reader = Reader::new(&empty_guide).unwrap();
    assert_eq!(empty_reader.len().unwrap(), 0);
    assert!(empty_reader.is_empty().unwrap());

    let valid_reader = Reader::new(&valid_guide).unwrap();
    let expected_len = std::fs::metadata(&valid_guide).unwrap().len();
    assert_eq!(valid_reader.len().unwrap(), expected_len);
    assert!(!valid_reader.is_empty().unwrap());
}

#[rstest]
fn test_guide_file_len(valid_guide: PathBuf) {
    let expected_len = std::fs::metadata(&valid_guide).unwrap().len();
    let guide = NortonGuide::open(&valid_guide).unwrap();
    assert_eq!(guide.file_len(), expected_len);
}

#[rstest]
fn test_guide_goto_out_of_bounds_fails(valid_guide: PathBuf) {
    let mut guide = NortonGuide::open(&valid_guide).unwrap();
    let file_len = guide.file_len();
    let target = file_len + 1;
    assert!(matches!(
        guide.goto(target).unwrap_err(),
        NortonGuideError::OffsetOutOfBounds {
            offset,
            file_len: reported_len
        } if offset == target && reported_len == file_len
    ));
}

#[rstest]
fn test_guide_load_at_eof_returns_out_of_bounds(valid_guide: PathBuf) {
    let mut guide = NortonGuide::open(&valid_guide).unwrap();
    let file_len = guide.file_len();
    guide.goto(file_len).unwrap();
    assert!(matches!(
        guide.load().unwrap_err(),
        NortonGuideError::OffsetOutOfBounds {
            offset,
            file_len: reported_len
        } if offset == file_len && reported_len == file_len
    ));
}

#[rstest]
fn test_entries_iterator_on_basic_guide(valid_guide: PathBuf) {
    let mut guide = NortonGuide::open(&valid_guide).unwrap();
    let entries: Vec<_> = guide
        .entries()
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert!(!entries.is_empty());
}

#[rstest]
fn test_menus_slice_on_basic_guide(valid_guide: PathBuf) {
    let guide = NortonGuide::open(&valid_guide).unwrap();
    assert_eq!(guide.menus().len(), 1);
    let menu = &guide.menus()[0];
    assert_eq!(menu.title(), "Expert Guide");
    assert_eq!(menu.len(), 1);
    assert!(!menu.is_empty());
    assert_eq!(menu.items().len(), 1);
    assert_eq!(menu.items()[0].text, "Welcome To EG");
    assert!(menu.items()[0].offset.is_some());
}

#[rstest]
fn test_header_open_valid_guide(valid_guide: PathBuf) {
    let header = Header::open(&valid_guide).unwrap();
    let guide = NortonGuide::open(&valid_guide).unwrap();
    assert_eq!(&header, guide.header());
    assert_eq!(header.title(), "Expert Guide");
    assert_eq!(header.menu_count(), 1);
    assert_eq!(header.guide_maker(), GuideMaker::NortonGuide);
    assert!(header.is_valid());
    assert_eq!(header.magic_string(), "NG");
    assert_eq!(header.made_with(), "Norton Guide");
}

#[rstest]
fn test_header_open_not_a_guide_fails(not_a_guide: PathBuf) {
    assert!(matches!(
        Header::open(&not_a_guide).unwrap_err(),
        NortonGuideError::BadMagicError { .. }
    ));
}

#[rstest]
fn test_header_open_missing_file_fails(missing_guide: PathBuf) {
    assert!(matches!(
        Header::open(&missing_guide).unwrap_err(),
        NortonGuideError::Io(e) if e.kind() == ErrorKind::NotFound
    ));
}

#[rstest]
fn test_header_open_empty_file_fails(empty_guide: PathBuf) {
    assert!(matches!(
        Header::open(&empty_guide).unwrap_err(),
        NortonGuideError::Io(e) if e.kind() == ErrorKind::UnexpectedEof
    ));
}

#[rstest]
fn test_is_guide(
    valid_guide: PathBuf,
    not_a_guide: PathBuf,
    empty_guide: PathBuf,
    missing_guide: PathBuf,
) {
    assert!(NortonGuide::is_guide(&valid_guide));
    assert!(!NortonGuide::is_guide(&not_a_guide));
    assert!(!NortonGuide::is_guide(&empty_guide));
    assert!(!NortonGuide::is_guide(&missing_guide));
}

// test_basics.rs ends here
