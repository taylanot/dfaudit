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
//! File: descrip.rs
//! Author: taylanot
//! ============================================================

use regex::Regex;
use std::path::PathBuf;

pub fn get_description(file: &PathBuf) -> Result<Option<String>, String> {
  let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;

  let re =
    Regex::new(r#"LABEL\s+(\w+)="([^"]*)""#).map_err(|e| e.to_string())?;

  for cap in re.captures_iter(&text) {
    let label = &cap[1];
    let value = &cap[2];

    if label == "description" {
      return Ok(Some(value.to_string()));
    }
  }

  Ok(None)
}

#[cfg(test)]
mod tests {

  use super::*;
  use std::fs;

  #[test]
  fn description_found() {
    let path = PathBuf::from("with");

    fs::write(
      &path,
      r#"
          LABEL name="my-app"
          LABEL description="A web server image"
          LABEL version="1.0"
          "#,
    )
    .unwrap();

    let result = get_description(&path).unwrap();

    assert_eq!(result, Some("A web server image".to_string()));

    fs::remove_file(path).unwrap();
  }

  #[test]
  fn description_not_found() {
    let path = PathBuf::from("without");

    fs::write(
      &path,
      r#"
          LABEL name="my-app"
          LABEL version="1.0"
          "#,
    )
    .unwrap();

    let result = get_description(&path).unwrap();

    assert_eq!(result, None);

    fs::remove_file(path).unwrap();
  }
}
