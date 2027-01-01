/*

Copyright (c) nexB Inc. and others. All rights reserved.
ScanCode is a trademark of nexB Inc.
SPDX-License-Identifier: Apache-2.0
See http://www.apache.org/licenses/LICENSE-2.0 for the license text.
See https://github.com/aboutcode-org/purl-validator-rust for support or download.
See https://aboutcode.org for more information about nexB OSS projects.

*/

use super::*;
use fst::Set;
use std::fs;
use std::path::Path;

#[test]
fn test_validate_with_custom_file() {
    let test_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/test_purls.fst");
    let data: Vec<u8> = fs::read(test_path).unwrap();
    let data_slice: &[u8] = &data;
    let validator = Set::new(data_slice).unwrap();

    let result = strip_and_check_purl("pkg:nuget/FluentUtils.EnumExtensions", &validator).unwrap();
    assert!(result);

    let result = strip_and_check_purl("pkg:example/nonexistent", &validator).unwrap();
    assert!(!result);
}

#[test]
fn test_validate_with_packageurl_trailing_slash() {
    let test_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/test_purls.fst");
    let data: Vec<u8> = fs::read(test_path).unwrap();
    let data_slice: &[u8] = &data;
    let validator = Set::new(data_slice).unwrap();

    assert!(validator.contains("pkg:nuget/FluentUtils.EnumExtensions"));
    let result = strip_and_check_purl("pkg:nuget/FluentUtils.EnumExtensions/", &validator).unwrap();
    assert!(result);
}

#[test]
fn test_validate_with_packageurl_invalid_purl() {
    let test_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/test_purls.fst");
    let data: Vec<u8> = fs::read(test_path).unwrap();
    let data_slice: &[u8] = &data;
    let validator = Set::new(data_slice).unwrap();

    let result = strip_and_check_purl("nuget/foobar", &validator);
    assert!(matches!(result, Err(ValidateError::InvalidPurl(_))));
}

#[test]
fn test_validate_with_packageurl_unsupported_purl() {
    let test_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/test_purls.fst");
    let data: Vec<u8> = fs::read(test_path).unwrap();
    let data_slice: &[u8] = &data;
    let validator = Set::new(data_slice).unwrap();

    let result = strip_and_check_purl("pkg:nuget/FluentUtils.EnumExtensions@1.0.0", &validator);
    assert!(matches!(result, Err(ValidateError::UnsupportedPurl(_))));
}

fn in_memory_validator(purls: &[&str]) -> Set<Vec<u8>> {
    let mut sorted = purls.to_vec();
    sorted.sort();
    let mut builder = fst::SetBuilder::memory();
    for purl in sorted {
        builder.insert(purl).unwrap();
    }
    Set::new(builder.into_inner().unwrap()).unwrap()
}

#[test]
fn test_validate_with_non_canonical_purl() {
    let validator = in_memory_validator(&[
        "pkg:pypi/charset-normalizer",
        "pkg:pypi/beautifulsoup4",
        "pkg:nuget/FluentValidation",
    ]);
    let validator = Set::new(validator.as_fst().as_bytes()).unwrap();

    for purl in [
        "pkg:pypi/charset-normalizer",
        // PyPI names are normalized: "_" becomes "-" and the case is folded
        "pkg:pypi/charset_normalizer",
        "pkg:pypi/BeautifulSoup4",
        // the type is case insensitive
        "pkg:NuGet/FluentValidation",
        // the "//" after the scheme is ignored
        "pkg://nuget/FluentValidation",
        "pkg:nuget/FluentValidation/",
    ] {
        assert!(strip_and_check_purl(purl, &validator).unwrap(), "{purl}");
    }

    assert!(!strip_and_check_purl("pkg:pypi/not_a_package", &validator).unwrap());
}

#[test]
fn test_validate_keeps_entries_that_are_not_in_canonical_form() {
    // A few entries of the data are not in the canonical form of the packageurl
    // crate (legacy npm names with uppercase letters, lowercase percent escapes).
    // They must keep validating when looked up exactly as they are stored.
    let validator = in_memory_validator(&["pkg:npm/3DViewerComponent", "pkg:apk/alpine/afl%2b%2b"]);
    let validator = Set::new(validator.as_fst().as_bytes()).unwrap();

    assert!(strip_and_check_purl("pkg:npm/3DViewerComponent", &validator).unwrap());
    assert!(strip_and_check_purl("pkg:apk/alpine/afl%2b%2b", &validator).unwrap());
}
