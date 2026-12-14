// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 taylanot
//
// This file is part of dfaudit.
//
// dfaudit is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// dfaudit is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with dfaudit.  If not, see <https://www.gnu.org/licenses/>.

//! ============================================================
//! File: e2e.rs
//! Author: taylanot
//! ============================================================

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::PathBuf;
use std::process::Command as StdCommand;

fn bin() -> Command {
  Command::cargo_bin("dfaudit").expect("binary should be built by cargo")
}

fn no_panic() -> impl Predicate<str> {
  predicate::str::contains("panicked at").not()
}

/// Absolute path to tests/fixtures/a, resolved relative to the crate
/// root so this works regardless of the directory `cargo test` is
/// invoked from.
fn fixture_dir() -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .join("tests")
    .join("fixtures")
    .join("a")
}

fn cleanup_image(image_name: &str) {
  let _ = StdCommand::new("podman").args(["rmi", "-f", image_name]).output();
}

#[test]
#[ignore = "requires podman; run with `cargo test -- --ignored`"]
fn e2e_podman() {
  let fixture = fixture_dir();

  assert!(
    fixture.join("Containerfile").exists(),
    "expected {:?} to contain a Containerfile — check the fixture path",
    fixture
  );

  let output_dir =
    tempfile::tempdir().expect("failed to create temp output dir");

  let image_name = "dfaudit-e2e-fixture-a";

  cleanup_image(image_name);

  let result = std::panic::catch_unwind(|| {
    bin()
      .arg("--path")
      .arg(&fixture)
      .arg("--image-name")
      .arg(image_name)
      .arg("--output")
      .arg(output_dir.path())
      .arg("--html")
      .arg("--build")
      .arg("--engine")
      .arg("podman")
      .assert()
      .success()
      .stderr(no_panic());

    let json_pattern = output_dir.path().join("**/*.json");
    let html_pattern = output_dir.path().join("**/*.html");

    let json_reports: Vec<_> = glob::glob(json_pattern.to_str().unwrap())
      .expect("invalid glob pattern")
      .filter_map(Result::ok)
      .collect();

    let html_reports: Vec<_> = glob::glob(html_pattern.to_str().unwrap())
      .expect("invalid glob pattern")
      .filter_map(Result::ok)
      .collect();

    if json_reports.is_empty() || html_reports.is_empty() {
      eprintln!("Files written to {}:", output_dir.path().display());

      for entry in walkdir::WalkDir::new(output_dir.path()) {
        eprintln!("{:?}", entry.unwrap().path());
      }
    }

    assert!(
      !json_reports.is_empty(),
      "expected at least one .json report in {:?}, found none",
      output_dir.path()
    );

    assert!(
      !html_reports.is_empty(),
      "expected at least one .html report in {:?}, found none",
      output_dir.path()
    );

    let json_content = std::fs::read_to_string(&json_reports[0])
      .expect("failed to read json report");

    let parsed: serde_json::Value = serde_json::from_str(&json_content)
      .expect("json report is not valid JSON");

    assert!(!parsed.is_null(), "json report parsed to null");
  });

  cleanup_image(image_name);

  if let Err(err) = result {
    std::panic::resume_unwind(err);
  }
}

#[test]
#[ignore = "requires docker; run with `cargo test -- --ignored`"]
fn e2e_docker() {
  let fixture = fixture_dir();

  assert!(
    fixture.join("Containerfile").exists(),
    "expected {:?} to contain a Containerfile — check the fixture path",
    fixture
  );

  let output_dir =
    tempfile::tempdir().expect("failed to create temp output dir");

  let image_name = "dfaudit-e2e-fixture-a";

  cleanup_image(image_name);

  let result = std::panic::catch_unwind(|| {
    bin()
      .arg("--path")
      .arg(&fixture)
      .arg("--image-name")
      .arg(image_name)
      .arg("--output")
      .arg(output_dir.path())
      .arg("--html")
      .arg("--build")
      .arg("--engine")
      .arg("docker")
      .assert()
      .success()
      .stderr(no_panic());

    let json_pattern = output_dir.path().join("**/*.json");
    let html_pattern = output_dir.path().join("**/*.html");

    let json_reports: Vec<_> = glob::glob(json_pattern.to_str().unwrap())
      .expect("invalid glob pattern")
      .filter_map(Result::ok)
      .collect();

    let html_reports: Vec<_> = glob::glob(html_pattern.to_str().unwrap())
      .expect("invalid glob pattern")
      .filter_map(Result::ok)
      .collect();

    if json_reports.is_empty() || html_reports.is_empty() {
      eprintln!("Files written to {}:", output_dir.path().display());

      for entry in walkdir::WalkDir::new(output_dir.path()) {
        eprintln!("{:?}", entry.unwrap().path());
      }
    }

    assert!(
      !json_reports.is_empty(),
      "expected at least one .json report in {:?}, found none",
      output_dir.path()
    );

    assert!(
      !html_reports.is_empty(),
      "expected at least one .html report in {:?}, found none",
      output_dir.path()
    );

    let json_content = std::fs::read_to_string(&json_reports[0])
      .expect("failed to read json report");

    let parsed: serde_json::Value = serde_json::from_str(&json_content)
      .expect("json report is not valid JSON");

    assert!(!parsed.is_null(), "json report parsed to null");
  });

  cleanup_image(image_name);

  if let Err(err) = result {
    std::panic::resume_unwind(err);
  }
}
