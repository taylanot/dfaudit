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
//! File: python.rs
//! Author: taylanot
//! ============================================================

use crate::container::traits::ContainerEngine;

use super::models::Package;

pub fn audit<C: ContainerEngine + ?Sized>(
  engine: &C,
  image: &str,
) -> Result<Option<Vec<Package>>, String> {
  let output =
    engine.run(image, &["python3", "-m", "pip", "list", "--format=json"]);

  let output = match output {
    Ok(data) => data,

    Err(_) => return Ok(None),
  };

  let packages = serde_json::from_slice::<Vec<Package>>(&output)
    .map_err(|e| format!("failed parsing python packages: {}", e))?;

  Ok(Some(packages))
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::audit::test_utils::MockEngine;

  const CMD: &[&str] = &["python3", "-m", "pip", "list", "--format=json"];

  #[test]
  fn parse_packages() {
    let engine = MockEngine::new().with_response(
      CMD,
      Ok(br#"[{"name":"requests","version":"2.32.0"}]"#.to_vec()),
    );

    let packages = audit(&engine, "image").unwrap().unwrap();

    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].name, "requests");
    assert_eq!(packages[0].version, "2.32.0");
  }

  #[test]
  fn python_missing() {
    let engine = MockEngine::new().with_response(CMD, Err("not found".into()));

    let result = audit(&engine, "image").unwrap();

    assert_eq!(result, None);
  }

  #[test]
  fn invalid_json() {
    let engine =
      MockEngine::new().with_response(CMD, Ok(b"not json".to_vec()));

    assert!(audit(&engine, "image").is_err());
  }
}
