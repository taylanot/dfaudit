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
//! File: models.rs
//! Author: taylanot
//! ============================================================

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AuditReport {
  pub description: Option<String>,

  pub python_packages: Option<Vec<Package>>,

  pub r_packages: Option<Vec<Package>>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Package {
  pub name: String,

  pub version: String,
}

impl AuditReport {
  pub fn sort_packages(&mut self) {
    let sort_fn = |pkgs: &mut Vec<Package>| {
      pkgs.sort_by(|a, b| {
        a.name
          .to_lowercase()
          .cmp(&b.name.to_lowercase())
          .then_with(|| a.name.cmp(&b.name))
      });
    };

    if let Some(pkgs) = &mut self.python_packages {
      sort_fn(pkgs);
    }

    if let Some(pkgs) = &mut self.r_packages {
      sort_fn(pkgs);
    }
  }
}
