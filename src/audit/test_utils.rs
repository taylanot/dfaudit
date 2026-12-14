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
//! File: test_utils.rs
//! Author: taylanot
//! ============================================================

use std::collections::HashMap;
use std::path::Path;

use crate::container::traits::ContainerEngine;

pub struct MockEngine {
  responses: HashMap<Vec<String>, Result<Vec<u8>, String>>,
}

impl MockEngine {
  pub fn new() -> Self {
    Self {
      responses: HashMap::new(),
    }
  }

  pub fn with_response(
    mut self,
    command: &[&str],
    response: Result<Vec<u8>, String>,
  ) -> Self {
    self
      .responses
      .insert(command.iter().map(|s| s.to_string()).collect(), response);

    self
  }
}

impl ContainerEngine for MockEngine {
  fn build(&self, _file: &Path) -> Result<(), String> {
    Ok(())
  }

  fn run(&self, _image: &str, command: &[&str]) -> Result<Vec<u8>, String> {
    self
      .responses
      .get(&command.iter().map(|s| s.to_string()).collect::<Vec<_>>())
      .expect("unexpected command")
      .clone()
  }

  fn remove(&self, _image: &str) -> Result<(), String> {
    Ok(())
  }

  fn clean(&self) -> Result<(), String> {
    Ok(())
  }
}
