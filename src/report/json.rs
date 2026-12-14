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
//! File: json.rs
//! Author: taylanot
//! ============================================================

use std::{fs, path::Path};

use crate::audit::models::AuditReport;

pub fn write(
  report: &AuditReport,
  output: &Path,
  dockerfile: &Path,
) -> Result<(), String> {
  let parent = dockerfile.parent().ok_or("cannot find parent directory")?;

  let name = parent.file_name().ok_or("cannot get directory name")?;

  let directory = output.join(name);

  fs::create_dir_all(&directory).map_err(|e| e.to_string())?;

  let file = directory.join("audit-report.json");

  let json =
    serde_json::to_string_pretty(report).map_err(|e| e.to_string())?;

  fs::write(file, json).map_err(|e| e.to_string())?;

  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::audit::models::AuditReport;
  use std::fs;
  use tempfile::tempdir;

  #[test]
  fn writes_audit_report() {
    let temp = tempdir().unwrap();

    let output = temp.path().join("output");

    let dockerfile = temp.path().join("my-image").join("Dockerfile");

    fs::create_dir_all(dockerfile.parent().unwrap()).unwrap();

    let report = AuditReport {
      description: None,
      python_packages: None,
      r_packages: None,
    };

    write(&report, &output, &dockerfile).unwrap();

    let report_file = output.join("my-image").join("audit-report.json");

    assert!(report_file.exists());
  }

  #[test]
  fn writes_valid_json() {
    let temp = tempdir().unwrap();

    let output = temp.path().join("output");

    let dockerfile = temp.path().join("project").join("Dockerfile");

    fs::create_dir_all(dockerfile.parent().unwrap()).unwrap();

    let report = AuditReport {
      description: None,
      python_packages: None,
      r_packages: None,
    };

    write(&report, &output, &dockerfile).unwrap();

    let file = output.join("project").join("audit-report.json");

    let contents = fs::read_to_string(file).unwrap();

    let parsed: AuditReport = serde_json::from_str(&contents).unwrap();

    assert_eq!(parsed.python_packages, None);
    assert_eq!(parsed.r_packages, None);
  }

  #[test]
  fn fails_when_dockerfile_has_no_parent() {
    let temp = tempdir().unwrap();

    let report = AuditReport {
      description: None,
      python_packages: None,
      r_packages: None,
    };

    // Path with no parent component
    let dockerfile = Path::new("");

    let result = write(&report, temp.path(), dockerfile);

    assert!(result.is_err());
  }

  #[test]
  fn uses_dockerfile_parent_directory_name() {
    let temp = tempdir().unwrap();

    let output = temp.path().join("reports");

    let dockerfile = temp.path().join("my-container").join("Dockerfile");

    fs::create_dir_all(dockerfile.parent().unwrap()).unwrap();

    let report = AuditReport {
      description: None,
      python_packages: None,
      r_packages: None,
    };

    write(&report, &output, &dockerfile).unwrap();

    assert!(output.join("my-container").join("audit-report.json").exists());
  }
}
