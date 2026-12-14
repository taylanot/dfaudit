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
//! File: integ.rs
//! Author: taylanot
//! ============================================================

use std::fs;
use std::process::Command;

use dfaudit::container::podman::Podman;
use dfaudit::container::traits::ContainerEngine;

fn podman_available() -> bool {
  Command::new("podman")
    .arg("--version")
    .output()
    .map(|output| output.status.success())
    .unwrap_or(false)
}

#[test]
#[ignore = "requires podman; run with `cargo test -- --ignored`"]
fn integ_all_good() {
  if !podman_available() {
    eprintln!("Skipping test: Podman is not available");
    return;
  }

  let temp = tempfile::tempdir().expect("failed to create temp directory");

  let containerfile = temp.path().join("Containerfile");

  fs::write(
    &containerfile,
    r#"
        FROM alpine
        CMD ["echo", "hello"]
        "#,
  )
  .expect("failed to create Containerfile");

  let podman = Podman::new(0);

  podman.build(&containerfile).expect("build failed");

  let output = podman.run("temp-image", &[]).expect("run failed");

  assert_eq!(String::from_utf8_lossy(&output).trim(), "hello");

  podman.remove("temp-image").expect("remove failed");
}

#[test]
fn integ_missing_file() {
  if !podman_available() {
    eprintln!("Skipping test: Podman is not available");
    return;
  }

  let podman = Podman::new(0);

  let result = podman.build(std::path::Path::new("missing/Containerfile"));

  assert!(result.is_err());
}
